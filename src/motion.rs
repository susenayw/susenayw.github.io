use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use js_sys::{Array, Function, Object, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{
    Animation, CanvasRenderingContext2d, Element, HtmlCanvasElement, HtmlDialogElement,
    HtmlElement, PointerEvent, WheelEvent, Window,
};

use crate::data::{panels_for, PageId};
use crate::dot_field::DotField;

#[derive(Clone, Copy)]
pub struct PanelRef {
    pub depth: f32,
    pub dragged: bool,
}

pub struct MotionController {
    dot_field: DotField,
    reduced_motion: bool,
    current_theme: String,
    active_page: PageId,
    panels: HashMap<String, Vec<(HtmlElement, PanelRef)>>,
    active_wheel_resize: Option<Rc<dyn Fn(&WheelEvent)>>,
}

impl MotionController {
    pub fn new(w: f32, h: f32, reduced_motion: bool, theme: &str) -> Self {
        Self {
            dot_field: DotField::new(w, h, 20.0),
            reduced_motion,
            current_theme: theme.to_string(),
            active_page: PageId::Home,
            panels: HashMap::new(),
            active_wheel_resize: None,
        }
    }

    pub fn set_theme(&mut self, theme: &str) {
        self.current_theme = theme.to_string();
    }

    pub fn pulse(&mut self, x: f32, y: f32) {
        if let Some(win) = web_sys::window()
            && let Some(perf) = win.performance()
        {
            self.dot_field.pulse(x, y, perf.now());
        }
    }
}

fn mix_dot_color(t: f32, dark: bool) -> String {
    if t <= 0.01 {
        return if dark { "#EAEAEF" } else { "#0F0F0F" }.to_string();
    }
    if t >= 0.99 {
        return if dark { "#F43F5E" } else { "#E11D48" }.to_string();
    }
    let (r0, g0, b0) = if dark { (234.0, 234.0, 239.0) } else { (15.0, 15.0, 15.0) };
    let (r1, g1, b1) = if dark { (244.0, 63.0, 94.0) } else { (225.0, 29.0, 72.0) };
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
    let kf_arr = Array::new();
    for frame in keyframes {
        let obj = Object::new();
        for (k, v) in frame {
            let _ = Reflect::set(&obj, &JsValue::from_str(k), &JsValue::from_str(v));
        }
        kf_arr.push(&obj);
    }
    let opts = Object::new();
    let _ = Reflect::set(&opts, &JsValue::from_str("duration"), &JsValue::from_f64(duration_ms));
    let _ = Reflect::set(&opts, &JsValue::from_str("easing"), &JsValue::from_str(easing));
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

pub fn setup_canvas_and_panels(
    ctrl: Rc<RefCell<MotionController>>,
) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };

    // Canvas resize & 60fps loop
    let Some(canvas_el) = doc.get_element_by_id("dotCanvas") else { return };
    let Ok(canvas) = canvas_el.dyn_into::<HtmlCanvasElement>() else { return };
    let Ok(Some(ctx_obj)) = canvas.get_context("2d") else { return };
    let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else { return };

    let resize_canvas = {
        let win = win.clone();
        let canvas = canvas.clone();
        let ctx = ctx.clone();
        let ctrl = ctrl.clone();
        Rc::new(move || {
            let dpr = win.device_pixel_ratio().min(2.0);
            let w = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
            let h = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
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
    let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();
    {
        let win_loop = win.clone();
        let canvas_loop = canvas.clone();
        let ctx_loop = ctx.clone();
        let ctrl_loop = ctrl.clone();
        *g.borrow_mut() = Some(Closure::new(move |now: f64| {
            let w = win_loop.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
            let h = win_loop.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
            ctx_loop.clear_rect(0.0, 0.0, w, h);

            let (dark, reduced) = {
                let c = ctrl_loop.borrow();
                (c.current_theme == "dark", c.reduced_motion)
            };

            {
                let mut c = ctrl_loop.borrow_mut();
                let data = c.dot_field.compute_frame(now);
                let mut i = 0;
                while i + 4 < data.len() {
                    let x = data[i] as f64;
                    let y = data[i + 1] as f64;
                    let r = data[i + 2] as f64;
                    let alpha = data[i + 3] as f64;
                    let pink_mix = data[i + 4];
                    ctx_loop.set_global_alpha(alpha);
                    ctx_loop.set_fill_style_str(&mix_dot_color(pink_mix, dark));
                    ctx_loop.begin_path();
                    let _ = ctx_loop.arc(x, y, r, 0.0, std::f64::consts::TAU);
                    ctx_loop.fill();
                    i += 5;
                }
            }
            ctx_loop.set_global_alpha(1.0);
            let _ = canvas_loop;
            if !reduced
                && let Some(cb) = f.borrow().as_ref()
            {
                let _ = win_loop.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));
    }
    if let Some(cb) = g.borrow().as_ref() {
        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
    }

    // Build persistent draggable + wheel/pinch resizable manga panels
    if let Some(layer) = doc.get_element_by_id("panelsLayer") {
        let top_z = Rc::new(RefCell::new(10i32));
        for &page_id in &PageId::ALL {
            let Ok(group_el) = doc.create_element("div") else { continue };
            let class_name = if page_id == PageId::Home {
                "panels-group is-active"
            } else {
                "panels-group"
            };
            group_el.set_class_name(class_name);
            let _ = group_el.set_attribute("data-page", page_id.as_str());

            let mut refs = Vec::new();
            for p in panels_for(page_id) {
                let Ok(el_raw) = doc.create_element("div") else { continue };
                let Ok(el) = el_raw.dyn_into::<HtmlElement>() else { continue };
                el.set_class_name("manga-panel");
                let _ = el.set_attribute("style", p.style);
                let _ = el.style().set_property("--rot", &format!("{}deg", p.rotate));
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
            // Store references for parallax
            let snapshot: Vec<(HtmlElement, PanelRef)> =
                refs.into_iter().map(|(e, r)| (e, *r.borrow())).collect();
            ctrl.borrow_mut().panels.insert(page_id.as_str().to_string(), snapshot);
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
            let in_quiet = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|el| {
                    el.closest(
                        ".spine-nav, .toolbox-rows, .activity-sections, .porto-placeholder, .footbar, a, button, dialog",
                    )
                    .ok()
                    .flatten()
                })
                .is_some();

            let mut c = ctrl.borrow_mut();
            if in_quiet {
                c.dot_field.set_pointer(-999.0, -999.0, false);
            } else {
                c.dot_field.set_pointer(e.client_x() as f32, e.client_y() as f32, true);
            }

            if !c.reduced_motion {
                let w = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
                let h = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
                let nx = e.client_x() as f64 / w - 0.5;
                let ny = e.client_y() as f64 / h - 0.5;
                let key = c.active_page.as_str().to_string();
                if let Some(list) = c.panels.get(&key) {
                    for (el, pref) in list {
                        if pref.dragged || el.class_list().contains("is-dragging") {
                            continue;
                        }
                        let _ = el
                            .style()
                            .set_property("--px", &format!("{:.1}px", -nx * pref.depth as f64));
                        let _ = el
                            .style()
                            .set_property("--py", &format!("{:.1}px", -ny * pref.depth as f64));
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
            ctrl.borrow_mut().dot_field.set_pointer(-999.0, -999.0, false);
        }
    });
    let _ = win.add_event_listener_with_callback("pointerleave", on_pleave.as_ref().unchecked_ref());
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
            st.base_width = (el.offset_width() as f64).max(120.0);
        }
        let right = el.style().get_property_value("right").unwrap_or_default();
        let left = el.style().get_property_value("left").unwrap_or_default();
        if right != "auto" || left.is_empty() {
            let rect = el.get_bounding_client_rect();
            let cur_w = (el.offset_width() as f64).max(rect.width());
            let cur_h = (el.offset_height() as f64).max(rect.height());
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
        let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
        let ref_w = if st.base_width > 0.0 {
            st.base_width
        } else {
            (el.offset_width() as f64).max(120.0)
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
            let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
            let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
            let (min_w, max_w) = get_bounds(&win, &el, &st);
            let raw_w = el.offset_width() as f64;
            let old_w = if raw_w > 0.0 {
                raw_w
            } else if st.base_width > 0.0 {
                st.base_width
            } else {
                120.0
            };
            let raw_h = el.offset_height() as f64;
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

            let ax = e.client_x() as f64;
            let ay = e.client_y() as f64;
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
            st.pointers
                .insert(e.pointer_id(), (e.client_x() as f64, e.client_y() as f64));
            let _ = el.set_pointer_capture(e.pointer_id());

            if st.pointers.len() == 1 {
                st.start_x = e.client_x() as f64;
                st.start_y = e.client_y() as f64;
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
                let raw_w = el.offset_width() as f64;
                st.pinch_width = if raw_w > 0.0 {
                    raw_w
                } else if st.base_width > 0.0 {
                    st.base_width
                } else {
                    120.0
                };
                st.pinch_mid_x = (x1 + x2) / 2.0;
                st.pinch_mid_y = (y1 + y2) / 2.0;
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
            st.pointers
                .insert(e.pointer_id(), (e.client_x() as f64, e.client_y() as f64));

            let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
            let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);

            if st.pointers.len() >= 2 {
                let pts: Vec<(f64, f64)> = st.pointers.values().copied().collect();
                let (x1, y1) = pts[0];
                let (x2, y2) = pts[1];
                let dist = (x2 - x1).hypot(y2 - y1);
                let mid_x = (x1 + x2) / 2.0;
                let mid_y = (y1 + y2) / 2.0;
                let (min_w, max_w) = get_bounds(&win, &el, &st);
                let new_w = (st.pinch_width * (dist / st.pinch_dist)).clamp(min_w, max_w);
                let ratio = new_w / st.pinch_width;
                let cur_h = el.offset_height() as f64;
                let cur_w = el.offset_width() as f64;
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
            st.last_x = e.client_x() as f64;
            st.last_y = e.client_y() as f64;
            let dx = st.last_x - st.start_x;
            let dy = st.last_y - st.start_y;
            if dx.hypot(dy) > 4.0 {
                st.moved = true;
                pref.borrow_mut().dragged = true;
                let _ = el.style().set_property("--px", "0px");
                let _ = el.style().set_property("--py", "0px");
            }
            let max_left = (vw - el.offset_width() as f64).max(0.0);
            let max_top = (vh - el.offset_height() as f64).max(0.0);
            let _ = el
                .style()
                .set_property("left", &format!("{}px", (st.orig_left + dx).clamp(0.0, max_left)));
            let _ = el
                .style()
                .set_property("top", &format!("{}px", (st.orig_top + dy).clamp(0.0, max_top)));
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
                    c.pulse((r.left() + r.width() / 2.0) as f32, (r.top() + r.height() / 2.0) as f32);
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
    let _ = el.add_event_listener_with_callback("pointercancel", on_cancel.as_ref().unchecked_ref());
    on_cancel.forget();
}

pub fn switch_panel_group(ctrl: &Rc<RefCell<MotionController>>, target: PageId, prev: PageId, dir: &str, animate: bool) {
    ctrl.borrow_mut().active_page = target;
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
    let Ok(groups) = doc.query_selector_all(".panels-group") else { return };
    for i in 0..groups.length() {
        let Some(node) = groups.item(i) else { continue };
        let Ok(group) = node.dyn_into::<HtmlElement>() else { continue };
        let cl = group.class_list();
        let _ = cl.remove_4("is-entering-down", "is-entering-up", "is-leaving-down", "is-leaving-up");
        let id = group.get_attribute("data-page").unwrap_or_default();
        if id == target.as_str() {
            let _ = cl.add_1("is-active");
            if animate {
                let _ = group.offset_width();
                let _ = cl.add_1(if dir == "down" { "is-entering-down" } else { "is-entering-up" });
            }
        } else if id == prev.as_str() && animate {
            let _ = cl.remove_1("is-active");
            let _ = group.offset_width();
            let _ = cl.add_1(if dir == "down" { "is-leaving-down" } else { "is-leaving-up" });
        } else {
            let _ = cl.remove_1("is-active");
        }
    }
}

pub fn open_dialog_flip(dialog_id: &str, panel_id: &str, trigger_id: &str, is_lightbox: bool) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(dialog) = doc.get_element_by_id(dialog_id).and_then(|e| e.dyn_into::<HtmlDialogElement>().ok()) else { return };
    let Some(panel) = doc.get_element_by_id(panel_id) else { return };
    let Some(trigger) = doc.get_element_by_id(trigger_id) else { return };
    if dialog.open() {
        return;
    }

    let _ = dialog.class_list().remove_2("is-open", "is-closing");
    let _ = dialog.show_modal();
    if is_lightbox {
        let _ = trigger.class_list().add_1("is-morphing");
    } else if let Some(inp) = doc.get_element_by_id("cmdInput").and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
        let _ = inp.focus();
    }

    if prefers_reduced_motion(&win) {
        let _ = dialog.class_list().add_1("is-open");
        return;
    }

    let from_rect = trigger.get_bounding_client_rect();
    let to_rect = panel.get_bounding_client_rect();
    let start_tf = if to_rect.width() > 0.0 && from_rect.width() > 0.0 {
        if is_lightbox {
            let dx = from_rect.left() + from_rect.width() / 2.0 - (to_rect.left() + to_rect.width() / 2.0);
            let dy = from_rect.top() + from_rect.height() / 2.0 - (to_rect.top() + to_rect.height() / 2.0);
            let s = from_rect.width() / to_rect.width();
            format!("translate3d({dx:.2}px, {dy:.2}px, 0) scale({s:.4})")
        } else {
            let dx = (from_rect.left() + from_rect.width() / 2.0 - (to_rect.left() + to_rect.width() / 2.0)) * 0.42;
            let dy = (from_rect.top() + from_rect.height() / 2.0 - (to_rect.top() + to_rect.height() / 2.0)) * 0.42;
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

    let frames = if is_lightbox {
        vec![
            vec![("transform", start_tf.as_str())],
            vec![("transform", "translate3d(0, 0, 0) scale(1)")],
        ]
    } else {
        vec![
            vec![("opacity", "0"), ("transform", start_tf.as_str())],
            vec![("opacity", "1"), ("transform", "translate3d(0, 0, 0) scale(1)")],
        ]
    };
    let _ = run_waapi(
        &panel,
        &frames,
        if is_lightbox { 420.0 } else { 380.0 },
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
    let Some(dialog) = doc.get_element_by_id(dialog_id).and_then(|e| e.dyn_into::<HtmlDialogElement>().ok()) else { return };
    let Some(panel) = doc.get_element_by_id(panel_id) else { return };
    let Some(trigger) = doc.get_element_by_id(trigger_id) else { return };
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

    let from_rect = trigger.get_bounding_client_rect();
    let to_rect = panel.get_bounding_client_rect();
    let end_tf = if to_rect.width() > 0.0 && from_rect.width() > 0.0 {
        if is_lightbox {
            let dx = from_rect.left() + from_rect.width() / 2.0 - (to_rect.left() + to_rect.width() / 2.0);
            let dy = from_rect.top() + from_rect.height() / 2.0 - (to_rect.top() + to_rect.height() / 2.0);
            let s = from_rect.width() / to_rect.width();
            format!("translate3d({dx:.2}px, {dy:.2}px, 0) scale({s:.4})")
        } else {
            let dx = (from_rect.left() + from_rect.width() / 2.0 - (to_rect.left() + to_rect.width() / 2.0)) * 0.42;
            let dy = (from_rect.top() + from_rect.height() / 2.0 - (to_rect.top() + to_rect.height() / 2.0)) * 0.42;
            format!("translate3d({dx:.2}px, {dy:.2}px, 0) scale(0.86)")
        }
    } else {
        "translate3d(0, -18px, 0) scale(0.92)".to_string()
    };

    let _ = dialog.class_list().remove_1("is-open");
    let _ = dialog.class_list().add_1("is-closing");

    let frames = if is_lightbox {
        vec![
            vec![("transform", "translate3d(0, 0, 0) scale(1)")],
            vec![("transform", end_tf.as_str())],
        ]
    } else {
        vec![
            vec![("opacity", "1"), ("transform", "translate3d(0, 0, 0) scale(1)")],
            vec![("opacity", "0"), ("transform", end_tf.as_str())],
        ]
    };

    let dur = if is_lightbox { 340.0 } else { 260.0 };
    if let Some(anim) = run_waapi(&panel, &frames, dur, "cubic-bezier(0.32, 0.72, 0, 1)", "none") {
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
