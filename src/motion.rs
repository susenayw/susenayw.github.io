use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use js_sys::{Array, Function, Object, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::{
    Animation, CanvasRenderingContext2d, Element, HtmlCanvasElement, HtmlDialogElement,
    HtmlElement, PointerEvent, WheelEvent, Window,
};

use crate::data::{ALL_ASA_PANEL_COUNT, PageId, asa_panel_src, panels_for};
use crate::dot_field::DotField;

#[derive(Clone, Copy)]
pub struct PanelRef {
    pub depth: f32,
    pub dragged: bool,
}

type PanelList = Vec<(HtmlElement, Rc<RefCell<PanelRef>>)>;
type WheelHandler = Rc<dyn Fn(&WheelEvent)>;
type RafCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

pub struct MotionController {
    dot_field: DotField,
    reduced_motion: bool,
    current_theme: String,
    accent_rgb: (f32, f32, f32),
    active_page: PageId,
    panels: HashMap<String, PanelList>,
    top_z: Rc<RefCell<i32>>,
    is_dealing: bool,
    hidden_pages: HashSet<String>,
    active_wheel_resize: Option<WheelHandler>,
}

impl MotionController {
    pub fn new(w: f32, h: f32, reduced_motion: bool, theme: &str) -> Self {
        let accent_rgb = if theme == "light" {
            (190.0, 18.0, 60.0)
        } else {
            (244.0, 63.0, 94.0)
        };
        Self {
            dot_field: DotField::new(w, h, 20.0),
            reduced_motion,
            current_theme: theme.to_string(),
            accent_rgb,
            active_page: PageId::Home,
            panels: HashMap::new(),
            top_z: Rc::new(RefCell::new(10)),
            is_dealing: false,
            hidden_pages: HashSet::new(),
            active_wheel_resize: None,
        }
    }

    pub fn set_theme(&mut self, theme: &str) {
        self.current_theme = theme.to_string();
    }

    pub fn set_accent_rgb(&mut self, rgb: (f32, f32, f32)) {
        self.accent_rgb = rgb;
    }

    pub fn pulse(&mut self, x: f32, y: f32) {
        if let Some(win) = web_sys::window()
            && let Some(perf) = win.performance()
        {
            self.dot_field.pulse(x, y, perf.now());
        }
    }
}

fn mix_dot_color(t: f32, dark: bool, accent_rgb: (f32, f32, f32)) -> String {
    if t <= 0.01 {
        return if dark { "#EAEAEF" } else { "#0F0F0F" }.to_string();
    }
    let (r1, g1, b1) = accent_rgb;
    if t >= 0.99 {
        return format!(
            "rgb({},{},{})",
            r1.round() as u8,
            g1.round() as u8,
            b1.round() as u8
        );
    }
    let (r0, g0, b0) = if dark {
        (234.0, 234.0, 239.0)
    } else {
        (15.0, 15.0, 15.0)
    };
    let r = (r0 + (r1 - r0) * t).round() as u8;
    let g = (g0 + (g1 - g0) * t).round() as u8;
    let b = (b0 + (b1 - b0) * t).round() as u8;
    format!("rgb({r},{g},{b})")
}

pub fn run_waapi(
    el: &Element,
    keyframes: &[Vec<(&str, &str)>],
    duration_ms: f64,
    easing: &str,
    fill: &str,
) -> Option<Animation> {
    run_waapi_delayed(el, keyframes, duration_ms, 0.0, easing, fill)
}

pub fn run_waapi_delayed(
    el: &Element,
    keyframes: &[Vec<(&str, &str)>],
    duration_ms: f64,
    delay_ms: f64,
    easing: &str,
    fill: &str,
) -> Option<Animation> {
    let kf_arr = Array::new();
    for frame in keyframes {
        let obj = Object::new();
        for (k, v) in frame {
            if *k == "offset"
                && let Ok(num) = v.parse::<f64>()
            {
                let _ = Reflect::set(&obj, &JsValue::from_str(k), &JsValue::from_f64(num));
                continue;
            }
            let _ = Reflect::set(&obj, &JsValue::from_str(k), &JsValue::from_str(v));
        }
        kf_arr.push(&obj);
    }
    let opts = Object::new();
    let _ = Reflect::set(
        &opts,
        &JsValue::from_str("duration"),
        &JsValue::from_f64(duration_ms),
    );
    if delay_ms > 0.0 {
        let _ = Reflect::set(
            &opts,
            &JsValue::from_str("delay"),
            &JsValue::from_f64(delay_ms),
        );
    }
    let _ = Reflect::set(
        &opts,
        &JsValue::from_str("easing"),
        &JsValue::from_str(easing),
    );
    let _ = Reflect::set(&opts, &JsValue::from_str("fill"), &JsValue::from_str(fill));

    let func = Reflect::get(el, &JsValue::from_str("animate"))
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let args = Array::of2(&kf_arr, &opts);
    let anim_val = func.apply(el, &args).ok()?;
    anim_val.dyn_into::<Animation>().ok()
}

pub fn prefers_reduced_motion(win: &Window) -> bool {
    win.match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

pub fn setup_canvas_and_panels(ctrl: Rc<RefCell<MotionController>>) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };

    // Canvas resize & 60fps loop
    let Some(canvas_el) = doc.get_element_by_id("dotCanvas") else {
        return;
    };
    let Ok(canvas) = canvas_el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };

    let resize_canvas = {
        let win = win.clone();
        let canvas = canvas.clone();
        let ctx = ctx.clone();
        let ctrl = ctrl.clone();
        Rc::new(move || {
            let dpr = win.device_pixel_ratio().min(2.0);
            let w = win
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1280.0);
            let h = win
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(800.0);
            canvas.set_width((w * dpr).max(1.0) as u32);
            canvas.set_height((h * dpr).max(1.0) as u32);
            let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
            ctrl.borrow_mut().dot_field.resize(w as f32, h as f32);
        })
    };
    resize_canvas();

    let on_resize = Closure::<dyn FnMut()>::new({
        let resize_canvas = resize_canvas.clone();
        move || resize_canvas()
    });
    let _ = win.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
    on_resize.forget();

    // Draw loop
    let f: RafCallback = Rc::new(RefCell::new(None));
    let g = f.clone();
    {
        let win_loop = win.clone();
        let canvas_loop = canvas.clone();
        let ctx_loop = ctx.clone();
        let ctrl_loop = ctrl.clone();
        *g.borrow_mut() = Some(Closure::new(move |now: f64| {
            let w = win_loop
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1280.0);
            let h = win_loop
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(800.0);
            ctx_loop.clear_rect(0.0, 0.0, w, h);

            let (dark, reduced, accent_rgb) = {
                let c = ctrl_loop.borrow();
                (c.current_theme == "dark", c.reduced_motion, c.accent_rgb)
            };

            {
                let mut c = ctrl_loop.borrow_mut();
                let data = c.dot_field.compute_frame(now);
                let mut i = 0;
                while i + 4 < data.len() {
                    let x = f64::from(data[i]);
                    let y = f64::from(data[i + 1]);
                    let r = f64::from(data[i + 2]);
                    let alpha = f64::from(data[i + 3]);
                    let pink_mix = data[i + 4];
                    ctx_loop.set_global_alpha(alpha);
                    ctx_loop.set_fill_style_str(&mix_dot_color(pink_mix, dark, accent_rgb));
                    ctx_loop.begin_path();
                    let _ = ctx_loop.arc(x, y, r, 0.0, std::f64::consts::TAU);
                    ctx_loop.fill();
                    i += 5;
                }
            }
            ctx_loop.set_global_alpha(1.0);
            let _ = canvas_loop;
            if !reduced && let Some(cb) = f.borrow().as_ref() {
                let _ = win_loop.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));
    }
    if let Some(cb) = g.borrow().as_ref() {
        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
    }

    // Build persistent draggable + wheel/pinch resizable manga panels
    if let Some(layer) = doc.get_element_by_id("panelsLayer") {
        let top_z = ctrl.borrow().top_z.clone();
        for &page_id in &PageId::ALL {
            let Ok(group_el) = doc.create_element("div") else {
                continue;
            };
            let class_name = if page_id == PageId::Home {
                "panels-group is-active"
            } else {
                "panels-group"
            };
            group_el.set_class_name(class_name);
            let _ = group_el.set_attribute("data-page", page_id.as_str());

            let mut refs = Vec::new();
            for p in panels_for(page_id) {
                let Ok(el_raw) = doc.create_element("div") else {
                    continue;
                };
                let Ok(el) = el_raw.dyn_into::<HtmlElement>() else {
                    continue;
                };
                el.set_class_name("manga-panel");
                let _ = el.set_attribute("style", p.style);
                let _ = el
                    .style()
                    .set_property("--rot", &format!("{}deg", p.rotate));
                el.set_inner_html(&format!(r#"<img src="{}" alt="{}" />"#, p.src, p.alt));

                let pref = Rc::new(RefCell::new(PanelRef {
                    depth: p.depth,
                    dragged: false,
                }));

                bind_panel_interactions(&win, &el, pref.clone(), ctrl.clone(), top_z.clone());
                let _ = group_el.append_child(&el);
                refs.push((el, pref));
            }
            let _ = layer.append_child(&group_el);
            ctrl.borrow_mut()
                .panels
                .insert(page_id.as_str().to_string(), refs);
        }
    }

    // Global wheel capture for held left-click panel resize
    let on_wheel = Closure::<dyn FnMut(WheelEvent)>::new({
        let ctrl = ctrl.clone();
        move |e: WheelEvent| {
            let handler = ctrl.borrow().active_wheel_resize.clone();
            if let Some(cb) = handler {
                e.prevent_default();
                e.stop_propagation();
                cb(&e);
            }
        }
    });
    let _ = win.add_event_listener_with_callback_and_bool(
        "wheel",
        on_wheel.as_ref().unchecked_ref(),
        true,
    );
    on_wheel.forget();

    // Pointer move: dot-matrix hover + panel parallax
    let on_pmove = Closure::<dyn FnMut(PointerEvent)>::new({
        let win = win.clone();
        let ctrl = ctrl.clone();
        move |e: PointerEvent| {
            let in_playground = win
                .document()
                .and_then(|d| d.query_selector(".site.in-playground").ok().flatten())
                .is_some();

            let in_quiet = in_playground
                || e.target()
                    .and_then(|t| t.dyn_into::<Element>().ok())
                    .and_then(|el| {
                        el.closest(
                            ".spine-nav, .toolbox-rows, .activity-sections, .porto-placeholder, .pg-grid, .pg-edge-btn, .footbar, a, button, dialog",
                        )
                        .ok()
                        .flatten()
                    })
                    .is_some();

            let mut c = ctrl.borrow_mut();
            if in_quiet {
                c.dot_field.set_pointer(-999.0, -999.0, false);
            } else {
                c.dot_field
                    .set_pointer(e.client_x() as f32, e.client_y() as f32, true);
            }

            if !c.reduced_motion && !c.is_dealing {
                let w = win
                    .inner_width()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1280.0);
                let h = win
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(800.0);
                let nx = f64::from(e.client_x()) / w - 0.5;
                let ny = f64::from(e.client_y()) / h - 0.5;
                let key = c.active_page.as_str().to_string();
                if let Some(list) = c.panels.get(&key) {
                    for (el, pref) in list {
                        let p = *pref.borrow();
                        if p.dragged || el.class_list().contains("is-dragging") {
                            continue;
                        }
                        let _ = el
                            .style()
                            .set_property("--px", &format!("{:.1}px", -nx * f64::from(p.depth)));
                        let _ = el
                            .style()
                            .set_property("--py", &format!("{:.1}px", -ny * f64::from(p.depth)));
                    }
                }
            }
        }
    });
    let _ = win.add_event_listener_with_callback("pointermove", on_pmove.as_ref().unchecked_ref());
    on_pmove.forget();

    let on_pleave = Closure::<dyn FnMut()>::new({
        let ctrl = ctrl.clone();
        move || {
            ctrl.borrow_mut()
                .dot_field
                .set_pointer(-999.0, -999.0, false);
        }
    });
    let _ =
        win.add_event_listener_with_callback("pointerleave", on_pleave.as_ref().unchecked_ref());
    on_pleave.forget();

    let on_blur = Closure::<dyn FnMut()>::new({
        let ctrl = ctrl.clone();
        move || {
            ctrl.borrow_mut().active_wheel_resize = None;
        }
    });
    let _ = win.add_event_listener_with_callback("blur", on_blur.as_ref().unchecked_ref());
    on_blur.forget();
}

#[derive(Default)]
struct DragState {
    pointers: HashMap<i32, (f64, f64)>,
    base_width: f64,
    start_x: f64,
    start_y: f64,
    orig_left: f64,
    orig_top: f64,
    last_x: f64,
    last_y: f64,
    moved: bool,
    pinch_dist: f64,
    pinch_width: f64,
    pinch_mid_x: f64,
    pinch_mid_y: f64,
    pinch_left: f64,
    pinch_top: f64,
}

fn bind_panel_interactions(
    win: &Window,
    el: &HtmlElement,
    pref: Rc<RefCell<PanelRef>>,
    ctrl: Rc<RefCell<MotionController>>,
    top_z: Rc<RefCell<i32>>,
) {
    let state = Rc::new(RefCell::new(DragState::default()));

    let lock_coords = |win: &Window, el: &HtmlElement, st: &mut DragState| {
        if st.base_width == 0.0 {
            st.base_width = f64::from(el.offset_width()).max(120.0);
        }
        let right = el.style().get_property_value("right").unwrap_or_default();
        let left = el.style().get_property_value("left").unwrap_or_default();
        if right != "auto" || left.is_empty() {
            let rect = el.get_bounding_client_rect();
            let cur_w = f64::from(el.offset_width()).max(rect.width());
            let cur_h = f64::from(el.offset_height()).max(rect.height());
            let locked_left = rect.left() + (rect.width() - cur_w) / 2.0;
            let locked_top = rect.top() + (rect.height() - cur_h) / 2.0;
            let _ = el.style().set_property("right", "auto");
            let _ = el.style().set_property("bottom", "auto");
            let _ = el.style().set_property("left", &format!("{locked_left}px"));
            let _ = el.style().set_property("top", &format!("{locked_top}px"));
            let _ = el.style().set_property("width", &format!("{cur_w}px"));
        }
        let _ = win;
    };

    let get_bounds = |win: &Window, el: &HtmlElement, st: &DragState| -> (f64, f64) {
        let vw = win
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0);
        let ref_w = if st.base_width > 0.0 {
            st.base_width
        } else {
            f64::from(el.offset_width()).max(120.0)
        };
        let min_w = (ref_w * 0.5).round().max(56.0);
        let max_w = (vw * 0.52).round().min((ref_w * 2.8).round().max(380.0));
        (min_w, max_w)
    };

    let on_wheel_cb: Rc<dyn Fn(&WheelEvent)> = Rc::new({
        let win = win.clone();
        let el = el.clone();
        let state = state.clone();
        let pref = pref.clone();
        move |e: &WheelEvent| {
            let mut st = state.borrow_mut();
            let vw = win
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1280.0);
            let vh = win
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(800.0);
            let (min_w, max_w) = get_bounds(&win, &el, &st);
            let raw_w = f64::from(el.offset_width());
            let old_w = if raw_w > 0.0 {
                raw_w
            } else if st.base_width > 0.0 {
                st.base_width
            } else {
                120.0
            };
            let raw_h = f64::from(el.offset_height());
            let old_h = if raw_h > 0.0 { raw_h } else { old_w };
            let clamped = e.delta_y().clamp(-160.0, 160.0);
            let factor = (-clamped * 0.0011).exp();
            let new_w = (old_w * factor).clamp(min_w, max_w);
            let ratio = new_w / old_w;
            let new_h = old_h * ratio;

            let cur_left: f64 = el
                .style()
                .get_property_value("left")
                .unwrap_or_default()
                .trim_end_matches("px")
                .parse()
                .unwrap_or(0.0);
            let cur_top: f64 = el
                .style()
                .get_property_value("top")
                .unwrap_or_default()
                .trim_end_matches("px")
                .parse()
                .unwrap_or(0.0);

            let ax = f64::from(e.client_x());
            let ay = f64::from(e.client_y());
            let next_left = (ax - (ax - cur_left) * ratio).clamp(0.0, (vw - new_w).max(0.0));
            let next_top = (ay - (ay - cur_top) * ratio).clamp(0.0, (vh - new_h).max(0.0));

            let _ = el.style().set_property("width", &format!("{new_w}px"));
            let _ = el.style().set_property("left", &format!("{next_left}px"));
            let _ = el.style().set_property("top", &format!("{next_top}px"));

            st.orig_left = next_left;
            st.orig_top = next_top;
            st.start_x = st.last_x;
            st.start_y = st.last_y;
            st.moved = true;
            pref.borrow_mut().dragged = true;
            let _ = el.style().set_property("--px", "0px");
            let _ = el.style().set_property("--py", "0px");
        }
    });

    let on_down = Closure::<dyn FnMut(PointerEvent)>::new({
        let win = win.clone();
        let el = el.clone();
        let state = state.clone();
        let pref = pref.clone();
        let ctrl = ctrl.clone();
        let top_z = top_z.clone();
        let on_wheel_cb = on_wheel_cb.clone();
        move |e: PointerEvent| {
            if e.pointer_type() == "mouse" && e.button() != 0 {
                return;
            }
            e.stop_propagation();
            let mut st = state.borrow_mut();
            lock_coords(&win, &el, &mut st);
            st.pointers.insert(
                e.pointer_id(),
                (f64::from(e.client_x()), f64::from(e.client_y())),
            );
            let _ = el.set_pointer_capture(e.pointer_id());

            if st.pointers.len() == 1 {
                st.start_x = f64::from(e.client_x());
                st.start_y = f64::from(e.client_y());
                st.last_x = st.start_x;
                st.last_y = st.start_y;
                st.orig_left = el
                    .style()
                    .get_property_value("left")
                    .unwrap_or_default()
                    .trim_end_matches("px")
                    .parse()
                    .unwrap_or(0.0);
                st.orig_top = el
                    .style()
                    .get_property_value("top")
                    .unwrap_or_default()
                    .trim_end_matches("px")
                    .parse()
                    .unwrap_or(0.0);
                st.moved = false;

                let mut z = top_z.borrow_mut();
                *z += 1;
                let _ = el.style().set_property("z-index", &z.to_string());
                let _ = el.class_list().add_1("is-dragging");
                if e.pointer_type() != "touch" {
                    ctrl.borrow_mut().active_wheel_resize = Some(on_wheel_cb.clone());
                }
            } else if st.pointers.len() == 2 {
                ctrl.borrow_mut().active_wheel_resize = None;
                let pts: Vec<(f64, f64)> = st.pointers.values().copied().collect();
                let (x1, y1) = pts[0];
                let (x2, y2) = pts[1];
                st.pinch_dist = (x2 - x1).hypot(y2 - y1).max(10.0);
                let raw_w = f64::from(el.offset_width());
                st.pinch_width = if raw_w > 0.0 {
                    raw_w
                } else if st.base_width > 0.0 {
                    st.base_width
                } else {
                    120.0
                };
                st.pinch_mid_x = f64::midpoint(x1, x2);
                st.pinch_mid_y = f64::midpoint(y1, y2);
                st.pinch_left = el
                    .style()
                    .get_property_value("left")
                    .unwrap_or_default()
                    .trim_end_matches("px")
                    .parse()
                    .unwrap_or(0.0);
                st.pinch_top = el
                    .style()
                    .get_property_value("top")
                    .unwrap_or_default()
                    .trim_end_matches("px")
                    .parse()
                    .unwrap_or(0.0);
                st.moved = true;
                pref.borrow_mut().dragged = true;
                let _ = el.style().set_property("--px", "0px");
                let _ = el.style().set_property("--py", "0px");
            }
        }
    });
    let _ = el.add_event_listener_with_callback("pointerdown", on_down.as_ref().unchecked_ref());
    on_down.forget();

    let on_move = Closure::<dyn FnMut(PointerEvent)>::new({
        let win = win.clone();
        let el = el.clone();
        let state = state.clone();
        let pref = pref.clone();
        move |e: PointerEvent| {
            let mut st = state.borrow_mut();
            if !st.pointers.contains_key(&e.pointer_id()) {
                return;
            }
            st.pointers.insert(
                e.pointer_id(),
                (f64::from(e.client_x()), f64::from(e.client_y())),
            );

            let vw = win
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1280.0);
            let vh = win
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(800.0);

            if st.pointers.len() >= 2 {
                let pts: Vec<(f64, f64)> = st.pointers.values().copied().collect();
                let (x1, y1) = pts[0];
                let (x2, y2) = pts[1];
                let dist = (x2 - x1).hypot(y2 - y1);
                let mid_x = f64::midpoint(x1, x2);
                let mid_y = f64::midpoint(y1, y2);
                let (min_w, max_w) = get_bounds(&win, &el, &st);
                let new_w = (st.pinch_width * (dist / st.pinch_dist)).clamp(min_w, max_w);
                let ratio = new_w / st.pinch_width;
                let cur_h = f64::from(el.offset_height());
                let cur_w = f64::from(el.offset_width());
                let aspect = if cur_w > 0.0 && cur_h > 0.0 {
                    cur_h / cur_w
                } else {
                    1.0
                };
                let new_h = new_w * aspect;
                let next_left = (mid_x - (st.pinch_mid_x - st.pinch_left) * ratio)
                    .clamp(0.0, (vw - new_w).max(0.0));
                let next_top = (mid_y - (st.pinch_mid_y - st.pinch_top) * ratio)
                    .clamp(0.0, (vh - new_h).max(0.0));
                let _ = el.style().set_property("width", &format!("{new_w}px"));
                let _ = el.style().set_property("left", &format!("{next_left}px"));
                let _ = el.style().set_property("top", &format!("{next_top}px"));
                return;
            }

            if !el.class_list().contains("is-dragging") {
                return;
            }
            st.last_x = f64::from(e.client_x());
            st.last_y = f64::from(e.client_y());
            let dx = st.last_x - st.start_x;
            let dy = st.last_y - st.start_y;
            if dx.hypot(dy) > 4.0 {
                st.moved = true;
                pref.borrow_mut().dragged = true;
                let _ = el.style().set_property("--px", "0px");
                let _ = el.style().set_property("--py", "0px");
            }
            let max_left = (vw - f64::from(el.offset_width())).max(0.0);
            let max_top = (vh - f64::from(el.offset_height())).max(0.0);
            let _ = el.style().set_property(
                "left",
                &format!("{}px", (st.orig_left + dx).clamp(0.0, max_left)),
            );
            let _ = el.style().set_property(
                "top",
                &format!("{}px", (st.orig_top + dy).clamp(0.0, max_top)),
            );
        }
    });
    let _ = el.add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref());
    on_move.forget();

    let finish = Rc::new({
        let el = el.clone();
        let state = state.clone();
        let ctrl = ctrl.clone();
        move |e: PointerEvent| {
            let mut st = state.borrow_mut();
            if st.pointers.remove(&e.pointer_id()).is_none() {
                return;
            }
            if el.has_pointer_capture(e.pointer_id()) {
                let _ = el.release_pointer_capture(e.pointer_id());
            }
            if st.pointers.len() == 1 {
                if let Some(&(rx, ry)) = st.pointers.values().next() {
                    st.start_x = rx;
                    st.start_y = ry;
                    st.last_x = rx;
                    st.last_y = ry;
                    st.orig_left = el
                        .style()
                        .get_property_value("left")
                        .unwrap_or_default()
                        .trim_end_matches("px")
                        .parse()
                        .unwrap_or(0.0);
                    st.orig_top = el
                        .style()
                        .get_property_value("top")
                        .unwrap_or_default()
                        .trim_end_matches("px")
                        .parse()
                        .unwrap_or(0.0);
                }
                return;
            }
            if st.pointers.is_empty() {
                let _ = el.class_list().remove_1("is-dragging");
                let mut c = ctrl.borrow_mut();
                c.active_wheel_resize = None;
                if !st.moved {
                    let r = el.get_bounding_client_rect();
                    c.pulse(
                        (r.left() + r.width() / 2.0) as f32,
                        (r.top() + r.height() / 2.0) as f32,
                    );
                }
            }
        }
    });

    let on_up = Closure::<dyn FnMut(PointerEvent)>::new({
        let finish = finish.clone();
        move |e: PointerEvent| finish(e)
    });
    let _ = el.add_event_listener_with_callback("pointerup", on_up.as_ref().unchecked_ref());
    on_up.forget();

    let on_cancel = Closure::<dyn FnMut(PointerEvent)>::new({
        let finish = finish.clone();
        move |e: PointerEvent| finish(e)
    });
    let _ =
        el.add_event_listener_with_callback("pointercancel", on_cancel.as_ref().unchecked_ref());
    on_cancel.forget();
}

pub fn switch_panel_group(
    ctrl: &Rc<RefCell<MotionController>>,
    target: PageId,
    prev: PageId,
    dir: &str,
    animate: bool,
) {
    let hidden_pages = {
        let mut c = ctrl.borrow_mut();
        c.active_page = target;
        c.hidden_pages.clone()
    };
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(groups) = doc.query_selector_all(".panels-group") else {
        return;
    };
    for i in 0..groups.length() {
        let Some(node) = groups.item(i) else { continue };
        let Ok(group) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let cl = group.class_list();
        let _ = cl.remove_4(
            "is-entering-down",
            "is-entering-up",
            "is-leaving-down",
            "is-leaving-up",
        );
        let id = group.get_attribute("data-page").unwrap_or_default();
        let is_hidden = hidden_pages.contains(&id);
        if id == target.as_str() {
            let _ = cl.add_1("is-active");
            if animate && !is_hidden {
                let _ = group.offset_width();
                let _ = cl.add_1(if dir == "down" {
                    "is-entering-down"
                } else {
                    "is-entering-up"
                });
            }
        } else if id == prev.as_str() && animate && !is_hidden {
            let _ = cl.remove_1("is-active");
            let _ = group.offset_width();
            let _ = cl.add_1(if dir == "down" {
                "is-leaving-down"
            } else {
                "is-leaving-up"
            });
        } else {
            let _ = cl.remove_1("is-active");
        }
    }
}

fn rand_range(min: f64, max: f64) -> f64 {
    min + js_sys::Math::random() * (max - min)
}

fn shuffled_asa_deck() -> Vec<usize> {
    let mut deck: Vec<usize> = (1..=ALL_ASA_PANEL_COUNT).collect();
    for i in (1..deck.len()).rev() {
        let j = (js_sys::Math::random() * (i + 1) as f64).floor() as usize;
        deck.swap(i, j.min(i));
    }
    deck
}

fn generate_table_spots(count: usize, vw: f64, vh: f64) -> Vec<(f64, f64, f64, f64)> {
    let mut spots: Vec<(f64, f64, f64, f64)> = Vec::with_capacity(count);
    let pad_l = (vw * 0.055).max(36.0);
    let pad_r = (vw * 0.115).max(116.0); // Stay clear of right-edge spine nav
    let pad_t = 76.0;
    let pad_b = 88.0;

    for i in 0..count {
        let w = rand_range(102.0, 148.0).min(vw * 0.24);
        let h_est = w * 1.05;
        let min_x = pad_l;
        let max_x = (vw - pad_r - w).max(min_x + 12.0);
        let min_y = pad_t;
        let max_y = (vh - pad_b - h_est).max(min_y + 12.0);

        // Spread cards across table sectors with rejection sampling so they scatter naturally
        let mut best_x = rand_range(min_x, max_x);
        let mut best_y = rand_range(min_y, max_y);
        let mut best_dist = -1.0_f64;

        for _ in 0..24 {
            // Bias slightly toward evenly distributed horizontal bands while remaining fully random
            let band_w = (max_x - min_x) / count.max(1) as f64;
            let cand_x = if js_sys::Math::random() < 0.65 {
                let bx0 = min_x + band_w * i as f64;
                let bx1 = (bx0 + band_w).min(max_x);
                rand_range(bx0.min(max_x), bx1.max(bx0.min(max_x)))
            } else {
                rand_range(min_x, max_x)
            };
            let cand_y = rand_range(min_y, max_y);

            let nearest = spots
                .iter()
                .map(|&(sx, sy, _, _)| (cand_x - sx).hypot(cand_y - sy))
                .fold(f64::INFINITY, f64::min);

            if nearest > best_dist {
                best_dist = nearest;
                best_x = cand_x;
                best_y = cand_y;
            }
            if nearest > w * 1.45 {
                break;
            }
        }

        let rot = rand_range(-17.0, 17.0);
        spots.push((best_x, best_y, w, rot));
    }
    spots
}

fn menu_deck_anchor(doc: &web_sys::Document, vw: f64) -> (f64, f64) {
    if let Some(btn) = doc.get_element_by_id("openCmdBtn") {
        let r = btn.get_bounding_client_rect();
        (r.left() + r.width() * 0.5, r.top() + r.height() * 0.5)
    } else {
        (vw - 44.0, 34.0)
    }
}

fn pulse_menu_btn(doc: &web_sys::Document, is_hide: bool) {
    if let Some(btn) = doc.get_element_by_id("openCmdBtn") {
        let frames: Vec<Vec<(&str, &str)>> = if is_hide {
            vec![
                vec![
                    ("transform", "scale(1) rotate(0deg)"),
                    ("color", "var(--ink-3)"),
                ],
                vec![
                    ("transform", "scale(0.8) rotate(-10deg)"),
                    ("color", "var(--accent)"),
                ],
                vec![
                    ("transform", "scale(1.16) rotate(4deg)"),
                    ("color", "var(--accent)"),
                ],
                vec![
                    ("transform", "scale(1) rotate(0deg)"),
                    ("color", "var(--ink-3)"),
                ],
            ]
        } else {
            vec![
                vec![("transform", "scale(1) rotate(0deg)")],
                vec![("transform", "scale(0.84) rotate(-8deg)")],
                vec![("transform", "scale(1.12) rotate(5deg)")],
                vec![("transform", "scale(1) rotate(0deg)")],
            ]
        };
        let _ = run_waapi(
            &btn,
            &frames,
            if is_hide { 420.0 } else { 300.0 },
            "cubic-bezier(0.22, 1, 0.36, 1)",
            "none",
        );
    }
}

fn page_group_el(doc: &web_sys::Document, page_key: &str) -> Option<Element> {
    doc.query_selector(&format!(r#".panels-group[data-page="{page_key}"]"#))
        .ok()
        .flatten()
}

/// Right-click Easter egg entry point on `#openCmdBtn`:
/// - `Shift + Right-Click`: hides ONLY the current page's Asa cards with the dedicated curved
///   tuck-to-corner motion (or deals them back out if the current page is hidden).
/// - Plain `Right-Click`: gathers the current page's Asa cards and flings fresh randomized cards
///   from all 50 cutouts across the table (also un-hides the current page if hidden).
pub fn on_menu_contextmenu(ctrl: Rc<RefCell<MotionController>>, shift_key: bool) {
    if shift_key {
        let is_hidden = {
            let c = ctrl.borrow();
            c.hidden_pages.contains(c.active_page.as_str())
        };
        if is_hidden {
            deal_asa_cards(ctrl);
        } else {
            hide_asa_cards(ctrl);
        }
    } else {
        deal_asa_cards(ctrl);
    }
}

/// Dedicated hide motion (`Shift + Right-Click` on `#openCmdBtn`):
/// Every Asa card on the current page does a brief anticipation lift, then swoops along a curved
/// staggered arc into the top-right corner and tucks cleanly into `#openCmdBtn` with zero post-hide flash.
/// Only affects the current page — other pages stay untouched.
pub fn hide_asa_cards(ctrl: Rc<RefCell<MotionController>>) {
    let active_key = {
        let mut c = ctrl.borrow_mut();
        let key = c.active_page.as_str().to_string();
        if c.is_dealing || c.hidden_pages.contains(&key) {
            return;
        }
        c.is_dealing = true;
        key
    };

    let Some(win) = web_sys::window() else {
        ctrl.borrow_mut().is_dealing = false;
        return;
    };
    let Some(doc) = win.document() else {
        ctrl.borrow_mut().is_dealing = false;
        return;
    };

    let vw = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    let (deck_cx, deck_cy) = menu_deck_anchor(&doc, vw);

    let active_panels: Vec<(HtmlElement, Rc<RefCell<PanelRef>>)> = ctrl
        .borrow()
        .panels
        .get(&active_key)
        .cloned()
        .unwrap_or_default();

    // Portfolio has 0 cards — nothing to hide on this page
    if active_panels.is_empty() {
        ctrl.borrow_mut().is_dealing = false;
        return;
    }

    pulse_menu_btn(&doc, true);

    let mut hide_anims: Vec<Animation> = Vec::new();
    for (i, (el, _)) in active_panels.iter().enumerate() {
        let rect = el.get_bounding_client_rect();
        let cx = rect.left() + rect.width() * 0.5;
        let cy = rect.top() + rect.height() * 0.5;
        let dx = deck_cx - cx;
        let dy = deck_cy - cy;
        let dist = dx.hypot(dy).max(1.0);

        let cur_rot_raw = el
            .style()
            .get_property_value("--rot")
            .unwrap_or_else(|_| "0deg".to_string());
        let cur_rot: f64 = cur_rot_raw
            .trim()
            .trim_end_matches("deg")
            .parse()
            .unwrap_or(0.0);

        // Beat 1: subtle anticipation lift away from the corner before swooping in
        let back_x = -(dx / dist) * 14.0;
        let back_y = -(dy / dist) * 14.0;
        let perp_sign = if i % 2 == 0 { 1.0 } else { -1.0 };

        // Beat 2: graceful curved arc midpoint toward the top-right corner
        let arc_mag = (dist * 0.14).min(64.0) * perp_sign;
        let mid_x = dx * 0.54 + (-dy / dist) * arc_mag;
        let mid_y = dy * 0.54 + (dx / dist) * arc_mag;

        let rot0 = format!("{cur_rot:.1}deg");
        let rot1 = format!("{:.1}deg", cur_rot - 6.0 * perp_sign);
        let rot2 = format!("{:.1}deg", cur_rot + 24.0 * perp_sign);
        let rot3 = format!("{:.1}deg", cur_rot + 52.0 * perp_sign);

        let f0 = format!("translate3d(0px, 0px, 0) rotate({rot0}) scale(1)");
        let f1 = format!("translate3d({back_x:.1}px, {back_y:.1}px, 0) rotate({rot1}) scale(1.06)");
        let f2 = format!("translate3d({mid_x:.1}px, {mid_y:.1}px, 0) rotate({rot2}) scale(0.66)");
        let f3 = format!("translate3d({dx:.1}px, {dy:.1}px, 0) rotate({rot3}) scale(0.14)");

        if let Some(anim) = run_waapi_delayed(
            el,
            &[
                vec![
                    ("transform", f0.as_str()),
                    ("opacity", "1"),
                    ("offset", "0"),
                ],
                vec![
                    ("transform", f1.as_str()),
                    ("opacity", "1"),
                    ("offset", "0.18"),
                ],
                vec![
                    ("transform", f2.as_str()),
                    ("opacity", "0.9"),
                    ("offset", "0.62"),
                ],
                vec![
                    ("transform", f3.as_str()),
                    ("opacity", "0"),
                    ("offset", "1"),
                ],
            ],
            480.0,
            (i as f64) * 48.0,
            "cubic-bezier(0.38, 0.02, 0.24, 1)",
            "forwards",
        ) {
            hide_anims.push(anim);
        }
    }

    // Complete cleanly on the last card's WAAPI `finish` event (with fallback timeout)
    // and lock opacity=0 + instant .is-cards-hidden on THIS page's group BEFORE cancelling WAAPI fill.
    let anims_cell = Rc::new(RefCell::new(Some(hide_anims)));
    let finish_fn = Rc::new(RefCell::new(Some(Box::new({
        let ctrl_done = ctrl.clone();
        let doc_done = doc.clone();
        let page_key_done = active_key.clone();
        let active_panels_done = active_panels.clone();
        let anims_cell = anims_cell.clone();
        move || {
            for (el, _) in &active_panels_done {
                let _ = el.style().set_property("opacity", "0");
            }
            if let Some(group) = page_group_el(&doc_done, &page_key_done) {
                let _ = group.class_list().add_1("is-cards-hidden");
                let _ = group.get_bounding_client_rect();
            }
            if let Some(anims) = anims_cell.borrow_mut().take() {
                for anim in anims {
                    anim.cancel();
                }
            }
            let mut c = ctrl_done.borrow_mut();
            c.hidden_pages.insert(page_key_done);
            c.is_dealing = false;
            c.pulse(deck_cx as f32, deck_cy as f32);
        }
    }) as Box<dyn FnOnce()>)));

    let attached_finish =
        if let Some(last_anim) = anims_cell.borrow().as_ref().and_then(|v| v.last()).cloned() {
            let on_finish = Closure::once({
                let finish_fn = finish_fn.clone();
                move || {
                    if let Some(f) = finish_fn.borrow_mut().take() {
                        f();
                    }
                }
            });
            let _ = last_anim
                .add_event_listener_with_callback("finish", on_finish.as_ref().unchecked_ref());
            on_finish.forget();
            true
        } else {
            false
        };

    let fallback_ms = if attached_finish {
        640 + ((active_panels.len().saturating_sub(1)) as i32) * 48
    } else {
        40
    };
    let fb_cb = Closure::once({
        let finish_fn = finish_fn.clone();
        move || {
            if let Some(f) = finish_fn.borrow_mut().take() {
                f();
            }
        }
    });
    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
        fb_cb.as_ref().unchecked_ref(),
        fallback_ms,
    );
    fb_cb.forget();
}

/// Quick Right-Click on `#openCmdBtn`:
/// Gathers the current page's Asa cards into the top-right corner, then flings fresh randomized
/// Asa cards (from all 50 cutouts) across the table. Other pages keep their original placements,
/// and Portfolio stays clean (0 cards). Also un-hides the current page cleanly if hidden.
pub fn deal_asa_cards(ctrl: Rc<RefCell<MotionController>>) {
    let (active_key, was_hidden) = {
        let mut c = ctrl.borrow_mut();
        if c.is_dealing {
            return;
        }
        let key = c.active_page.as_str().to_string();
        let hidden = c.hidden_pages.remove(&key);
        c.is_dealing = true;
        (key, hidden)
    };

    let Some(win) = web_sys::window() else {
        ctrl.borrow_mut().is_dealing = false;
        return;
    };
    let Some(doc) = win.document() else {
        ctrl.borrow_mut().is_dealing = false;
        return;
    };

    let vw = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    let vh = win
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0);
    let (deck_cx, deck_cy) = menu_deck_anchor(&doc, vw);

    let active_panels: Vec<(HtmlElement, Rc<RefCell<PanelRef>>)> = ctrl
        .borrow()
        .panels
        .get(&active_key)
        .cloned()
        .unwrap_or_default();

    // Portfolio intentionally has 0 Asa pictures — never spawn cards there.
    if active_panels.is_empty() {
        ctrl.borrow_mut().is_dealing = false;
        return;
    }

    pulse_menu_btn(&doc, false);

    // Avoid duplicating any Asa cutout currently shown on other pages
    let mut used_elsewhere: Vec<String> = Vec::new();
    for (k, list) in &ctrl.borrow().panels {
        if k == &active_key {
            continue;
        }
        for (el, _) in list {
            if let Ok(Some(img)) = el.query_selector("img")
                && let Some(src) = img.get_attribute("src")
            {
                used_elsewhere.push(src);
            }
        }
    }

    let deck = shuffled_asa_deck();
    let mut chosen_ids: Vec<usize> = Vec::with_capacity(active_panels.len());
    for id in deck {
        let src = asa_panel_src(id);
        if !used_elsewhere.contains(&src) {
            chosen_ids.push(id);
            if chosen_ids.len() >= active_panels.len() {
                break;
            }
        }
    }
    while chosen_ids.len() < active_panels.len() {
        chosen_ids
            .push(((js_sys::Math::random() * ALL_ASA_PANEL_COUNT as f64).floor() as usize) + 1);
    }

    for &id in &chosen_ids {
        if let Ok(img) = doc.create_element("img") {
            let _ = img.set_attribute("src", &asa_panel_src(id));
        }
    }

    // Phase 1: Snappy gather to top-right corner (skipped when restoring this page from hidden)
    let mut gather_anims: Vec<Animation> = Vec::new();
    if !was_hidden {
        for (i, (el, _)) in active_panels.iter().enumerate() {
            let rect = el.get_bounding_client_rect();
            let cx = rect.left() + rect.width() * 0.5;
            let cy = rect.top() + rect.height() * 0.5;
            let dx = deck_cx - cx;
            let dy = deck_cy - cy;
            let cur_rot = el
                .style()
                .get_property_value("--rot")
                .unwrap_or_else(|_| "0deg".to_string());
            let cur_rot = if cur_rot.trim().is_empty() {
                "0deg"
            } else {
                cur_rot.trim()
            };
            let spin_to = format!("{:.1}deg", rand_range(-28.0, 28.0));
            let start_tf = format!("translate3d(0px, 0px, 0) rotate({cur_rot}) scale(1)");
            let end_tf =
                format!("translate3d({dx:.1}px, {dy:.1}px, 0) rotate({spin_to}) scale(0.2)");

            if let Some(anim) = run_waapi_delayed(
                el,
                &[
                    vec![("transform", start_tf.as_str()), ("opacity", "1")],
                    vec![("transform", end_tf.as_str()), ("opacity", "0")],
                ],
                280.0,
                (i as f64) * 24.0,
                "cubic-bezier(0.55, 0.04, 0.68, 0.28)",
                "forwards",
            ) {
                gather_anims.push(anim);
            }
        }
    }

    let gather_wait_ms = if was_hidden {
        40
    } else {
        295 + ((active_panels.len().saturating_sub(1)) as i32) * 24
    };

    // Phase 2: Fling fresh randomized Asa cards out across the current page
    let win_deal = win.clone();
    let doc_deal = doc.clone();
    let ctrl_deal = ctrl.clone();
    let page_key_deal = active_key.clone();
    let deal_cb = Closure::once(move || {
        for anim in gather_anims {
            anim.cancel();
        }
        for (el, _) in &active_panels {
            let _ = el.style().remove_property("opacity");
        }
        if let Some(group) = page_group_el(&doc_deal, &page_key_deal) {
            let _ = group.class_list().remove_1("is-cards-hidden");
        }

        ctrl_deal.borrow_mut().pulse(deck_cx as f32, deck_cy as f32);

        let top_z = ctrl_deal.borrow().top_z.clone();
        let spots = generate_table_spots(active_panels.len(), vw, vh);

        for (i, ((el, pref), &panel_id)) in active_panels.iter().zip(chosen_ids.iter()).enumerate()
        {
            let (tx, ty, tw, trot) = spots[i];
            let src = asa_panel_src(panel_id);
            let alt = format!("Manga cutout {panel_id:02}");

            if let Ok(Some(img)) = el.query_selector("img") {
                let _ = img.set_attribute("src", &src);
                let _ = img.set_attribute("alt", &alt);
            }

            let _ = el.style().remove_property("opacity");
            let _ = el.style().set_property("right", "auto");
            let _ = el.style().set_property("bottom", "auto");
            let _ = el.style().set_property("left", &format!("{tx:.1}px"));
            let _ = el.style().set_property("top", &format!("{ty:.1}px"));
            let _ = el.style().set_property("width", &format!("{tw:.1}px"));
            let _ = el.style().set_property("--rot", &format!("{trot:.1}deg"));
            let _ = el.style().set_property("--px", "0px");
            let _ = el.style().set_property("--py", "0px");
            pref.borrow_mut().dragged = false;

            let mut z = top_z.borrow_mut();
            *z += 1;
            let _ = el.style().set_property("z-index", &z.to_string());
            drop(z);

            let card_cx = tx + tw * 0.5;
            let card_cy = ty + tw * 0.5;
            let from_dx = deck_cx - card_cx;
            let from_dy = deck_cy - card_cy;

            let dist = from_dx.hypot(from_dy).max(1.0);
            let perp_sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            let arc_mag = (dist * 0.08).min(48.0) * perp_sign;
            let arc_dx = from_dx * 0.36 + (-from_dy / dist) * arc_mag;
            let arc_dy = from_dy * 0.36 + (from_dx / dist) * arc_mag;

            let spin_start = trot + rand_range(42.0, 92.0) * perp_sign;
            let spin_mid = trot + rand_range(10.0, 22.0) * perp_sign;

            let f0 = format!(
                "translate3d({from_dx:.1}px, {from_dy:.1}px, 0) rotate({spin_start:.1}deg) scale(0.24)"
            );
            let f1 = format!(
                "translate3d({arc_dx:.1}px, {arc_dy:.1}px, 0) rotate({spin_mid:.1}deg) scale(1.06)"
            );
            let f2 = format!("translate3d(0px, 0px, 0) rotate({trot:.1}deg) scale(1)");

            let _ = run_waapi_delayed(
                el,
                &[
                    vec![("transform", f0.as_str()), ("opacity", "0")],
                    vec![("transform", f1.as_str()), ("opacity", "1")],
                    vec![("transform", f2.as_str()), ("opacity", "1")],
                ],
                620.0,
                (i as f64) * 72.0,
                "cubic-bezier(0.16, 1, 0.3, 1)",
                "backwards",
            );
        }

        let unlock_ms = 660 + (active_panels.len().saturating_sub(1) as i32) * 72;
        let ctrl_unlock = ctrl_deal.clone();
        let unlock_cb = Closure::once(move || {
            ctrl_unlock.borrow_mut().is_dealing = false;
        });
        let _ = win_deal.set_timeout_with_callback_and_timeout_and_arguments_0(
            unlock_cb.as_ref().unchecked_ref(),
            unlock_ms,
        );
        unlock_cb.forget();
    });

    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
        deal_cb.as_ref().unchecked_ref(),
        gather_wait_ms,
    );
    deal_cb.forget();
}

pub fn open_dialog_flip(dialog_id: &str, panel_id: &str, trigger_id: &str, is_lightbox: bool) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(dialog) = doc
        .get_element_by_id(dialog_id)
        .and_then(|e| e.dyn_into::<HtmlDialogElement>().ok())
    else {
        return;
    };
    let Some(panel) = doc.get_element_by_id(panel_id) else {
        return;
    };
    let Some(trigger) = doc.get_element_by_id(trigger_id) else {
        return;
    };
    if dialog.open() {
        return;
    }

    let _ = dialog.class_list().remove_2("is-open", "is-closing");
    let _ = dialog.show_modal();
    if is_lightbox {
        let _ = trigger.class_list().add_1("is-morphing");
    } else if let Some(inp) = doc
        .get_element_by_id("cmdInput")
        .and_then(|e| e.dyn_into::<HtmlElement>().ok())
    {
        let _ = inp.focus();
    }

    if prefers_reduced_motion(&win) {
        let _ = dialog.class_list().add_1("is-open");
        return;
    }

    let vw = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    let vh = win
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0);
    let is_mobile_sheet =
        !is_lightbox && (vw <= 680.0 || (vw <= 820.0 && vw / vh.max(1.0) <= 0.75));

    let from_rect = trigger.get_bounding_client_rect();
    let to_rect = panel.get_bounding_client_rect();
    let start_tf = if is_mobile_sheet {
        "translate3d(0, 100%, 0)".to_string()
    } else if to_rect.width() > 0.0 && from_rect.width() > 0.0 {
        if is_lightbox {
            let dx = from_rect.left() + from_rect.width() / 2.0
                - (to_rect.left() + to_rect.width() / 2.0);
            let dy = from_rect.top() + from_rect.height() / 2.0
                - (to_rect.top() + to_rect.height() / 2.0);
            let s = from_rect.width() / to_rect.width();
            format!("translate3d({dx:.2}px, {dy:.2}px, 0) scale({s:.4})")
        } else {
            let dx = (from_rect.left() + from_rect.width() / 2.0
                - (to_rect.left() + to_rect.width() / 2.0))
                * 0.42;
            let dy = (from_rect.top() + from_rect.height() / 2.0
                - (to_rect.top() + to_rect.height() / 2.0))
                * 0.42;
            format!("translate3d({dx:.2}px, {dy:.2}px, 0) scale(0.86)")
        }
    } else {
        "translate3d(0, -18px, 0) scale(0.92)".to_string()
    };

    let dlg_c = dialog.clone();
    let raf = Closure::once(move || {
        let _ = dlg_c.class_list().add_1("is-open");
    });
    let _ = win.request_animation_frame(raf.as_ref().unchecked_ref());
    raf.forget();

    let frames = if is_lightbox || is_mobile_sheet {
        vec![
            vec![("transform", start_tf.as_str())],
            vec![("transform", "translate3d(0, 0, 0) scale(1)")],
        ]
    } else {
        vec![
            vec![("opacity", "0"), ("transform", start_tf.as_str())],
            vec![
                ("opacity", "1"),
                ("transform", "translate3d(0, 0, 0) scale(1)"),
            ],
        ]
    };
    let _ = run_waapi(
        &panel,
        &frames,
        if is_lightbox {
            420.0
        } else if is_mobile_sheet {
            340.0
        } else {
            380.0
        },
        "cubic-bezier(0.22, 1, 0.36, 1)",
        "none",
    );
}

pub fn open_menu_morph() {
    open_dialog_flip("cmdDialog", "cmdPanel", "openCmdBtn", false);
}

pub fn close_menu_morph(on_done: Option<Box<dyn FnOnce()>>) {
    close_dialog_flip("cmdDialog", "cmdPanel", "openCmdBtn", false, on_done);
}

pub fn close_dialog_flip(
    dialog_id: &str,
    panel_id: &str,
    trigger_id: &str,
    is_lightbox: bool,
    on_done: Option<Box<dyn FnOnce()>>,
) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(dialog) = doc
        .get_element_by_id(dialog_id)
        .and_then(|e| e.dyn_into::<HtmlDialogElement>().ok())
    else {
        return;
    };
    let Some(panel) = doc.get_element_by_id(panel_id) else {
        return;
    };
    let Some(trigger) = doc.get_element_by_id(trigger_id) else {
        return;
    };
    if !dialog.open() || dialog.class_list().contains("is-closing") {
        return;
    }

    let finish = Rc::new(RefCell::new(Some(Box::new({
        let dialog = dialog.clone();
        let trigger = trigger.clone();
        move || {
            let _ = dialog.class_list().remove_2("is-open", "is-closing");
            if dialog.open() {
                dialog.close();
            }
            if is_lightbox {
                let _ = trigger.class_list().remove_1("is-morphing");
            }
            if let Some(cb) = on_done {
                cb();
            }
        }
    }) as Box<dyn FnOnce()>)));

    if prefers_reduced_motion(&win) {
        if let Some(f) = finish.borrow_mut().take() {
            f();
        }
        return;
    }

    let vw = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    let vh = win
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0);
    let is_mobile_sheet =
        !is_lightbox && (vw <= 680.0 || (vw <= 820.0 && vw / vh.max(1.0) <= 0.75));

    let from_rect = trigger.get_bounding_client_rect();
    let to_rect = panel.get_bounding_client_rect();
    let end_tf = if is_mobile_sheet {
        "translate3d(0, 100%, 0)".to_string()
    } else if to_rect.width() > 0.0 && from_rect.width() > 0.0 {
        if is_lightbox {
            let dx = from_rect.left() + from_rect.width() / 2.0
                - (to_rect.left() + to_rect.width() / 2.0);
            let dy = from_rect.top() + from_rect.height() / 2.0
                - (to_rect.top() + to_rect.height() / 2.0);
            let s = from_rect.width() / to_rect.width();
            format!("translate3d({dx:.2}px, {dy:.2}px, 0) scale({s:.4})")
        } else {
            let dx = (from_rect.left() + from_rect.width() / 2.0
                - (to_rect.left() + to_rect.width() / 2.0))
                * 0.42;
            let dy = (from_rect.top() + from_rect.height() / 2.0
                - (to_rect.top() + to_rect.height() / 2.0))
                * 0.42;
            format!("translate3d({dx:.2}px, {dy:.2}px, 0) scale(0.86)")
        }
    } else {
        "translate3d(0, -18px, 0) scale(0.92)".to_string()
    };

    let _ = dialog.class_list().remove_1("is-open");
    let _ = dialog.class_list().add_1("is-closing");

    let frames = if is_lightbox || is_mobile_sheet {
        vec![
            vec![("transform", "translate3d(0, 0, 0) scale(1)")],
            vec![("transform", end_tf.as_str())],
        ]
    } else {
        vec![
            vec![
                ("opacity", "1"),
                ("transform", "translate3d(0, 0, 0) scale(1)"),
            ],
            vec![("opacity", "0"), ("transform", end_tf.as_str())],
        ]
    };

    let dur = if is_lightbox { 340.0 } else { 260.0 };
    if let Some(anim) = run_waapi(
        &panel,
        &frames,
        dur,
        "cubic-bezier(0.32, 0.72, 0, 1)",
        "none",
    ) {
        let on_finish = Closure::once({
            let finish = finish.clone();
            move || {
                if let Some(f) = finish.borrow_mut().take() {
                    f();
                }
            }
        });
        let _ = anim.add_event_listener_with_callback("finish", on_finish.as_ref().unchecked_ref());
        on_finish.forget();
    } else if let Some(f) = finish.borrow_mut().take() {
        f();
    }
}
