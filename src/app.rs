use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlDialogElement, HtmlElement, KeyboardEvent, MouseEvent, WheelEvent};

use crate::data::{
    AVATAR, BIO, CHIPS, CONTRIBUTION_DAYS, EMAIL, FOCUS, HANDLE, NAME, PORTFOLIO_PROJECTS, PageId,
    ROLE, SOCIALS, SPOKEN_LANGUAGES, STATS_CONTRIBUTIONS, STATS_FOLLOWERS, STATS_REPOS,
    THEME_PALETTES, TOOLBOX, contrast_fg_for_hex, palette_by_id, parse_hex_rgb,
};
use crate::icons::icon_svg;
use crate::motion::{
    MotionController, close_dialog_flip, close_menu_morph, on_menu_contextmenu, open_dialog_flip,
    open_menu_morph, prefers_reduced_motion, setup_canvas_and_panels, switch_panel_group,
};
use crate::playground::{DemoControlState, DemoId, start_demo_loop};
use crate::presence::{DiscordState, SpotifyState, fetch_presence};

fn default_cal_prompt() -> &'static str {
    let is_mobile = web_sys::window().is_some_and(|w| {
        let vw = w
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0);
        let vh = w
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(800.0);
        let coarse = w
            .match_media("(pointer: coarse)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches());
        coarse || vw <= 680.0 || (vw <= 820.0 && vw / vh.max(1.0) <= 0.75)
    });
    if is_mobile {
        "Tap a day"
    } else {
        "Hover a day"
    }
}

fn mobile_tab_icon(page: PageId) -> &'static str {
    match page {
        PageId::Home => {
            r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10.5 12 3l9 7.5"/><path d="M5.5 9.5V20h13V9.5"/></svg>"#
        }
        PageId::Focus => {
            r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/></svg>"#
        }
        PageId::Toolbox => {
            r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>"#
        }
        PageId::Activity => {
            r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 12 7.5 12 10.5 5 14 19 16.5 12 21 12"/></svg>"#
        }
        PageId::Portfolio => {
            r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 3 21 8.2 12 13.4 3 8.2 12 3"/><polyline points="3 13.5 12 18.7 21 13.5"/></svg>"#
        }
    }
}

fn open_external(url: &str) {
    if let Some(win) = web_sys::window() {
        let _ = win.open_with_url_and_target_and_features(url, "_blank", "noopener,noreferrer");
    }
}

fn kinetic_chars(text: &'static str) -> impl IntoView {
    text.chars()
        .enumerate()
        .map(|(i, ch)| {
            let s = ch.to_string();
            let style = format!("--mg-i: {i};");
            view! {
                <span class="mg-mask"><span class="mg-glyph" style=style>{s}</span></span>
            }
        })
        .collect_view()
}

fn kinetic_words(text: &'static str) -> impl IntoView {
    text.split(' ')
        .enumerate()
        .map(|(i, word)| {
            let style = format!("--mg-i: {i};");
            view! {
                <span class="mg-mask mg-word-gap"><span class="mg-glyph" style=style>{word}</span></span>
            }
        })
        .collect_view()
}

#[component]
pub fn App() -> impl IntoView {
    let (current_page, set_current_page) = signal(PageId::Home);
    let (prev_page, set_prev_page) = signal(PageId::Home);
    let (nav_dir, set_nav_dir) = signal("down");
    let (is_leaving, set_is_leaving) = signal(false);
    let (is_entering, set_is_entering) = signal(false);
    let (in_playground, set_in_playground) = signal(false);
    let (pg_transition, set_pg_transition) = signal("");
    let (active_demo, set_active_demo) = signal(None::<DemoId>);
    let (demo_closing, set_demo_closing) = signal(false);
    let (selected_project, set_selected_project) = signal(0_usize);
    let (live_preview_idx, set_live_preview_idx) = signal(None::<usize>);
    let (preview_closing, set_preview_closing) = signal(false);
    let (preview_transition, set_preview_transition) = signal("");
    let (demo_word, set_demo_word) = signal("SUWS".to_string());
    let (demo_snappy, set_demo_snappy) = signal(true);
    let (demo_preset, set_demo_preset) = signal(0_u8);
    let (demo_wind, set_demo_wind) = signal(false);
    let (demo_corners, set_demo_corners) = signal(false);
    let (demo_repel, set_demo_repel) = signal(false);
    let demo_ctrl = StoredValue::new_local(None::<Rc<RefCell<DemoControlState>>>);

    let initial_theme = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("suws-theme").ok().flatten())
        .filter(|v| v == "light")
        .unwrap_or_else(|| "dark".to_string());
    let initial_palette = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("suws-palette").ok().flatten())
        .filter(|v| THEME_PALETTES.iter().any(|p| p.id == v))
        .unwrap_or_else(|| "obsidian-crimson".to_string());
    let initial_radius = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("suws-radius").ok().flatten())
        .filter(|v| matches!(v.as_str(), "sharp" | "crisp" | "soft"))
        .unwrap_or_else(|| "crisp".to_string());
    let initial_custom_accent = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("suws-custom-accent").ok().flatten())
        .filter(|v| parse_hex_rgb(v).is_some())
        .unwrap_or_default();

    let (theme, set_theme) = signal(initial_theme.clone());
    let (palette_id, set_palette_id) = signal(initial_palette.clone());
    let (radius_mode, set_radius_mode) = signal(initial_radius.clone());
    let (custom_accent, set_custom_accent) = signal(initial_custom_accent.clone());
    let (cal_readout, set_cal_readout) = signal(default_cal_prompt().to_string());
    let (toast_msg, set_toast_msg) = signal(String::new());
    let (toast_show, set_toast_show) = signal(false);

    let (discord, set_discord) = signal(DiscordState::default());
    let (spotify, set_spotify) = signal(SpotifyState::default());

    let win_init = web_sys::window();
    let w0 = win_init
        .as_ref()
        .and_then(|w| w.inner_width().ok()?.as_f64())
        .unwrap_or(1280.0) as f32;
    let h0 = win_init
        .as_ref()
        .and_then(|w| w.inner_height().ok()?.as_f64())
        .unwrap_or(800.0) as f32;
    let reduced0 = win_init.as_ref().is_some_and(prefers_reduced_motion);

    let ctrl = StoredValue::new_local(Rc::new(RefCell::new(MotionController::new(
        w0,
        h0,
        reduced0,
        &initial_theme,
    ))));

    let sync_theme_dom = move |mode: &str, pal: &str, rad: &str, custom: &str| {
        let spec = palette_by_id(pal);
        let accent_rgb = if !custom.is_empty()
            && let Some((r, g, b)) = parse_hex_rgb(custom)
        {
            (f32::from(r), f32::from(g), f32::from(b))
        } else if mode == "light" {
            spec.light_accent_rgb
        } else {
            spec.dark_accent_rgb
        };
        ctrl.with_value(|c| {
            let mut m = c.borrow_mut();
            m.set_theme(mode);
            m.set_accent_rgb(accent_rgb);
        });
        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document()
                && let Some(root) = doc.document_element()
            {
                let _ = root.set_attribute("data-theme", mode);
                let _ = root.set_attribute("data-palette", pal);
                let _ = root.set_attribute("data-radius", rad);
                let _ = root.set_attribute("data-custom-accent", custom);
                if let Ok(root_html) = root.dyn_into::<HtmlElement>() {
                    let style = root_html.style();
                    if custom.is_empty() {
                        let _ = style.remove_property("--accent");
                        let _ = style.remove_property("--accent-solid");
                        let _ = style.remove_property("--accent-fg");
                        let _ = style.remove_property("--accent-pale");
                        let _ = style.remove_property("--accent-soft");
                    } else {
                        let fg = contrast_fg_for_hex(custom);
                        let _ = style.set_property("--accent", custom);
                        let _ = style.set_property("--accent-solid", custom);
                        let _ = style.set_property("--accent-fg", fg);
                        let _ = style.set_property(
                            "--accent-pale",
                            &format!("color-mix(in oklab, {custom} 16%, transparent)"),
                        );
                        let _ = style.set_property(
                            "--accent-soft",
                            &format!("color-mix(in oklab, {custom} 78%, var(--ink))"),
                        );
                    }
                }
            }
            if let Ok(Some(st)) = win.local_storage() {
                let _ = st.set_item("suws-theme", mode);
                let _ = st.set_item("suws-palette", pal);
                let _ = st.set_item("suws-radius", rad);
                let _ = st.set_item("suws-custom-accent", custom);
            }
        }
    };

    let apply_theme = move |next: &str| {
        set_theme.set(next.to_string());
        sync_theme_dom(
            next,
            &palette_id.get_untracked(),
            &radius_mode.get_untracked(),
            &custom_accent.get_untracked(),
        );
    };
    let apply_palette = move |next: &str| {
        set_palette_id.set(next.to_string());
        set_custom_accent.set(String::new());
        sync_theme_dom(
            &theme.get_untracked(),
            next,
            &radius_mode.get_untracked(),
            "",
        );
    };
    let apply_radius = move |next: &str| {
        set_radius_mode.set(next.to_string());
        sync_theme_dom(
            &theme.get_untracked(),
            &palette_id.get_untracked(),
            next,
            &custom_accent.get_untracked(),
        );
    };
    let apply_custom_accent = move |next: &str| {
        set_custom_accent.set(next.to_string());
        sync_theme_dom(
            &theme.get_untracked(),
            &palette_id.get_untracked(),
            &radius_mode.get_untracked(),
            next,
        );
    };
    let reset_theme_defaults = move || {
        set_theme.set("dark".to_string());
        set_palette_id.set("obsidian-crimson".to_string());
        set_radius_mode.set("crisp".to_string());
        set_custom_accent.set(String::new());
        sync_theme_dom("dark", "obsidian-crimson", "crisp", "");
    };
    sync_theme_dom(
        &initial_theme,
        &initial_palette,
        &initial_radius,
        &initial_custom_accent,
    );

    let toast_timer = StoredValue::new_local(None::<i32>);
    let show_toast = move |msg: &str| {
        set_toast_msg.set(msg.to_string());
        set_toast_show.set(true);
        if let Some(win) = web_sys::window() {
            toast_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            let cb = Closure::once(move || {
                set_toast_show.set(false);
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1800,
            ) {
                toast_timer.set_value(Some(tid));
            }
            cb.forget();
        }
    };

    let leave_timer = StoredValue::new_local(None::<i32>);
    let enter_timer = StoredValue::new_local(None::<i32>);
    let pg_timer = StoredValue::new_local(None::<i32>);
    let demo_close_timer = StoredValue::new_local(None::<i32>);
    let preview_close_timer = StoredValue::new_local(None::<i32>);
    let preview_tr_timer = StoredValue::new_local(None::<i32>);

    let finish_close_preview = move || {
        if let Some(win) = web_sys::window() {
            preview_close_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
        }
        set_preview_closing.set(false);
        set_live_preview_idx.set(None);
    };

    let close_preview = move || {
        if live_preview_idx.get_untracked().is_none() || preview_closing.get_untracked() {
            return;
        }
        set_preview_closing.set(true);
        set_preview_transition.set("to-portfolio");
        if let Some(win) = web_sys::window() {
            preview_close_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            preview_tr_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            let cb = Closure::once(move || {
                finish_close_preview();
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                310,
            ) {
                preview_close_timer.set_value(Some(tid));
            }
            cb.forget();
            let tr_cb = Closure::once(move || {
                set_preview_transition.set("");
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                tr_cb.as_ref().unchecked_ref(),
                720,
            ) {
                preview_tr_timer.set_value(Some(tid));
            }
            tr_cb.forget();
        } else {
            finish_close_preview();
            set_preview_transition.set("");
        }
    };

    let open_preview = move |idx: usize| {
        finish_close_preview();
        set_live_preview_idx.set(Some(idx));
        set_preview_transition.set("to-preview");
        if let Some(win) = web_sys::window() {
            preview_tr_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            let tr_cb = Closure::once(move || {
                set_preview_transition.set("");
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                tr_cb.as_ref().unchecked_ref(),
                720,
            ) {
                preview_tr_timer.set_value(Some(tid));
            }
            tr_cb.forget();
        }
    };

    let finish_close_demo = move || {
        if let Some(win) = web_sys::window() {
            demo_close_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
        }
        demo_ctrl.update_value(|slot| {
            if let Some(st) = slot.take() {
                st.borrow_mut().running = false;
            }
        });
        set_demo_closing.set(false);
        set_active_demo.set(None);
    };

    let close_demo = move || {
        if active_demo.get_untracked().is_none() || demo_closing.get_untracked() {
            return;
        }
        set_demo_closing.set(true);
        if let Some(win) = web_sys::window() {
            demo_close_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            let cb = Closure::once(move || {
                finish_close_demo();
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                260,
            ) {
                demo_close_timer.set_value(Some(tid));
            }
            cb.forget();
        } else {
            finish_close_demo();
        }
    };

    let open_demo = move |id: DemoId| {
        finish_close_demo();
        let st = Rc::new(RefCell::new(DemoControlState::default()));
        set_demo_word.set("SUWS".to_string());
        set_demo_snappy.set(true);
        set_demo_preset.set(0);
        set_demo_wind.set(false);
        set_demo_corners.set(false);
        set_demo_repel.set(false);
        demo_ctrl.set_value(Some(st.clone()));
        set_active_demo.set(Some(id));

        if let Some(win) = web_sys::window() {
            let cb = Closure::once(move || {
                start_demo_loop(id, st);
            });
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
            cb.forget();
        }
    };

    let open_playground = move || {
        if in_playground.get_untracked()
            || current_page.get_untracked() != PageId::Portfolio
            || live_preview_idx.get_untracked().is_some()
        {
            return;
        }
        set_in_playground.set(true);
        set_pg_transition.set("to-playground");
        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document()
                && let Ok(Some(stage)) = doc.query_selector(".stage")
            {
                stage.set_scroll_top(0);
            }
            pg_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            let cb = Closure::once(move || {
                set_pg_transition.set("");
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                720,
            ) {
                pg_timer.set_value(Some(tid));
            }
            cb.forget();
        }
    };

    let close_playground = move || {
        if active_demo.get_untracked().is_some() {
            finish_close_demo();
        }
        if !in_playground.get_untracked() {
            return;
        }
        set_in_playground.set(false);
        set_pg_transition.set("to-portfolio");
        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document()
                && let Ok(Some(stage)) = doc.query_selector(".stage")
            {
                stage.set_scroll_top(0);
            }
            pg_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            let cb = Closure::once(move || {
                set_pg_transition.set("");
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                720,
            ) {
                pg_timer.set_value(Some(tid));
            }
            cb.forget();
        }
    };

    let navigate = move |target: PageId, forced_dir: Option<&'static str>| {
        if active_demo.get_untracked().is_some() {
            finish_close_demo();
        }
        if in_playground.get_untracked() {
            set_in_playground.set(false);
            set_pg_transition.set("");
        }
        let prev = current_page.get_untracked();
        if prev == target {
            return;
        }
        let dir = forced_dir.unwrap_or_else(|| {
            if target.index() >= prev.index() {
                "down"
            } else {
                "up"
            }
        });
        set_prev_page.set(prev);
        set_nav_dir.set(dir);
        set_current_page.set(target);
        set_is_leaving.set(true);
        set_is_entering.set(true);
        ctrl.with_value(|c| switch_panel_group(c, target, prev, dir, true));

        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document()
                && let Ok(Some(stage)) = doc.query_selector(".stage")
            {
                stage.set_scroll_top(0);
            }
            leave_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            enter_timer.update_value(|tid| {
                if let Some(id) = tid.take() {
                    win.clear_timeout_with_handle(id);
                }
            });
            let cb_leave = Closure::once(move || {
                set_is_leaving.set(false);
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb_leave.as_ref().unchecked_ref(),
                170,
            ) {
                leave_timer.set_value(Some(tid));
            }
            cb_leave.forget();

            let cb_enter = Closure::once(move || {
                set_is_entering.set(false);
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb_enter.as_ref().unchecked_ref(),
                840,
            ) {
                enter_timer.set_value(Some(tid));
            }
            cb_enter.forget();
        }
    };

    // Clamped vertical navigation: stops at Home (top) and Portfolio (bottom), no endless wrap
    let step_page = move |dir: &'static str| {
        if in_playground.get_untracked() || live_preview_idx.get_untracked().is_some() {
            return;
        }
        let idx = current_page.get_untracked().index();
        let len = PageId::ALL.len();
        if dir == "down" {
            if idx + 1 < len {
                navigate(PageId::ALL[idx + 1], Some("down"));
            }
        } else if idx > 0 {
            navigate(PageId::ALL[idx - 1], Some("up"));
        }
    };

    // Mount global effects once DOM is rendered
    Effect::new(move |_| {
        ctrl.with_value(|c| setup_canvas_and_panels(c.clone()));

        let Some(win) = web_sys::window() else { return };
        let Some(doc) = win.document() else { return };

        // Enable native light-dismiss on dialogs (`closedby="any"`)
        for id in ["cmdDialog", "lightboxDialog"] {
            if let Some(d) = doc.get_element_by_id(id) {
                let _ = d.set_attribute("closedby", "any");
            }
        }

        // Disable right-click context menu
        let on_ctx = Closure::<dyn FnMut(MouseEvent)>::new(|e: MouseEvent| {
            e.prevent_default();
        });
        let _ =
            doc.add_event_listener_with_callback("contextmenu", on_ctx.as_ref().unchecked_ref());
        on_ctx.forget();

        // Click whitespace -> Rust dot-matrix pulse
        let on_click = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
            let skip = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|el| {
                    el.closest("a, button, dialog, input, .manga-panel")
                        .ok()
                        .flatten()
                })
                .is_some();
            if !skip {
                ctrl.with_value(|c| {
                    c.borrow_mut()
                        .pulse(e.client_x() as f32, e.client_y() as f32)
                });
            }
        });
        let _ = doc.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref());
        on_click.forget();

        // Spine hover wheel navigation
        if let Some(spine) = doc.get_element_by_id("spineNav") {
            let accum = Rc::new(RefCell::new(0.0_f64));
            let last_at = Rc::new(RefCell::new(0.0_f64));
            let on_spine_wheel = Closure::<dyn FnMut(WheelEvent)>::new({
                let win = win.clone();
                move |e: WheelEvent| {
                    e.prevent_default();
                    let now = win.performance().map_or(0.0, |p| p.now());
                    let mut la = last_at.borrow_mut();
                    let mut ac = accum.borrow_mut();
                    if now - *la < 75.0 {
                        *ac = 0.0;
                        return;
                    }
                    *ac += e.delta_y();
                    if ac.abs() >= 20.0 {
                        let dir = if *ac > 0.0 { "down" } else { "up" };
                        *ac = 0.0;
                        *la = now;
                        step_page(dir);
                    }
                }
            });
            let _ = spine.add_event_listener_with_callback_and_bool(
                "wheel",
                on_spine_wheel.as_ref().unchecked_ref(),
                false,
            );
            on_spine_wheel.forget();
        }

        // Global keyboard shortcuts (Ctrl+K, ArrowUp/ArrowDown)
        let on_keydown = Closure::<dyn FnMut(KeyboardEvent)>::new({
            let doc = doc.clone();
            move |e: KeyboardEvent| {
                if (e.ctrl_key() || e.meta_key()) && e.key().to_lowercase() == "k" {
                    e.prevent_default();
                    let is_open = doc
                        .get_element_by_id("cmdDialog")
                        .and_then(|d| d.dyn_into::<HtmlDialogElement>().ok())
                        .is_some_and(|d| d.open());
                    if is_open {
                        close_menu_morph(None);
                    } else {
                        open_menu_morph();
                    }
                    return;
                }

                let modal_open = ["cmdDialog", "lightboxDialog"].iter().any(|id| {
                    doc.get_element_by_id(id)
                        .and_then(|d| d.dyn_into::<HtmlDialogElement>().ok())
                        .is_some_and(|d| d.open())
                });
                if modal_open {
                    return;
                }
                if live_preview_idx.get_untracked().is_some() {
                    if e.key() == "Escape" {
                        e.prevent_default();
                        close_preview();
                    }
                    return;
                }
                if active_demo.get_untracked().is_some() {
                    if e.key() == "Escape" {
                        e.prevent_default();
                        close_demo();
                    }
                    return;
                }
                if let Some(active) = doc.active_element() {
                    let tag = active.tag_name();
                    if tag == "INPUT" || tag == "TEXTAREA" {
                        return;
                    }
                }
                if e.key() == "ArrowDown" || e.key() == "ArrowUp" {
                    e.prevent_default();
                    step_page(if e.key() == "ArrowDown" { "down" } else { "up" });
                } else if e.key() == "ArrowRight"
                    && current_page.get_untracked() == PageId::Portfolio
                    && !in_playground.get_untracked()
                {
                    e.prevent_default();
                    open_playground();
                } else if e.key() == "ArrowLeft" && in_playground.get_untracked() {
                    e.prevent_default();
                    close_playground();
                }
            }
        });
        let _ =
            win.add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref());
        on_keydown.forget();

        // Touch horizontal swipe between Portfolio <-> Playground
        let swipe_start = Rc::new(RefCell::new(None::<(f64, f64)>));
        let on_pdown = Closure::<dyn FnMut(web_sys::PointerEvent)>::new({
            let swipe_start = swipe_start.clone();
            move |e: web_sys::PointerEvent| {
                if e.pointer_type() == "touch" {
                    let in_horiz_strip = e
                        .target()
                        .and_then(|t| t.dyn_into::<Element>().ok())
                        .and_then(|el| el.closest(".porto-index").ok().flatten())
                        .is_some();
                    if in_horiz_strip {
                        *swipe_start.borrow_mut() = None;
                        return;
                    }
                    *swipe_start.borrow_mut() =
                        Some((f64::from(e.client_x()), f64::from(e.client_y())));
                }
            }
        });
        let _ =
            win.add_event_listener_with_callback("pointerdown", on_pdown.as_ref().unchecked_ref());
        on_pdown.forget();

        let on_pup = Closure::<dyn FnMut(web_sys::PointerEvent)>::new({
            let swipe_start = swipe_start.clone();
            move |e: web_sys::PointerEvent| {
                if e.pointer_type() != "touch"
                    || active_demo.get_untracked().is_some()
                    || live_preview_idx.get_untracked().is_some()
                {
                    return;
                }
                if let Some((sx, sy)) = swipe_start.borrow_mut().take() {
                    let dx = f64::from(e.client_x()) - sx;
                    let dy = f64::from(e.client_y()) - sy;
                    if dx.abs() > 55.0 && dx.abs() > dy.abs() * 1.3 {
                        if dx < 0.0
                            && current_page.get_untracked() == PageId::Portfolio
                            && !in_playground.get_untracked()
                        {
                            open_playground();
                        } else if dx > 0.0 && in_playground.get_untracked() {
                            close_playground();
                        }
                    }
                }
            }
        });
        let _ = win.add_event_listener_with_callback("pointerup", on_pup.as_ref().unchecked_ref());
        on_pup.forget();

        // Live Discord + Spotify presence initial fetch + 20s poll
        let load_presence = move || {
            wasm_bindgen_futures::spawn_local(async move {
                let (d, s) = fetch_presence().await;
                if let Some(dc) = d {
                    set_discord.set(dc);
                }
                if let Some(sp) = s {
                    set_spotify.set(sp);
                }
            });
        };
        load_presence();
        let poll_cb = Closure::<dyn FnMut()>::new(load_presence);
        let _ = win.set_interval_with_callback_and_timeout_and_arguments_0(
            poll_cb.as_ref().unchecked_ref(),
            20000,
        );
        poll_cb.forget();
    });

    let page_class = move |p: PageId| -> String {
        let cur = current_page.get();
        let prev = prev_page.get();
        let dir = nav_dir.get();
        let leaving = is_leaving.get();
        let entering = is_entering.get();
        let in_pg = in_playground.get();
        let pg_tr = pg_transition.get();
        let in_pv = live_preview_idx.get().is_some() && !preview_closing.get();
        let pv_tr = preview_transition.get();

        if p == PageId::Portfolio {
            if in_pv {
                return if pv_tr == "to-preview" {
                    "page is-leaving-down".to_string()
                } else {
                    "page".to_string()
                };
            }
            if cur == PageId::Portfolio && pv_tr == "to-portfolio" {
                return "page is-active is-entering-up".to_string();
            }
            if in_pg {
                return if pg_tr == "to-playground" {
                    "page is-leaving-left".to_string()
                } else {
                    "page".to_string()
                };
            }
            if cur == PageId::Portfolio && pg_tr == "to-portfolio" {
                return "page is-active is-entering-left".to_string();
            }
        }

        if in_pg || in_pv {
            return "page".to_string();
        }

        if cur == p {
            if prev != p && entering {
                format!(
                    "page is-active {}",
                    if dir == "down" {
                        "is-entering-down"
                    } else {
                        "is-entering-up"
                    }
                )
            } else {
                "page is-active".to_string()
            }
        } else if prev == p && leaving {
            format!(
                "page {}",
                if dir == "down" {
                    "is-leaving-down"
                } else {
                    "is-leaving-up"
                }
            )
        } else {
            "page".to_string()
        }
    };

    let playground_class = move || -> String {
        let in_pg = in_playground.get();
        let pg_tr = pg_transition.get();
        if in_pg {
            if pg_tr == "to-playground" {
                "page is-active is-entering-right".to_string()
            } else {
                "page is-active".to_string()
            }
        } else if pg_tr == "to-portfolio" {
            "page is-leaving-right".to_string()
        } else {
            "page".to_string()
        }
    };

    let preview_active = move || live_preview_idx.get().is_some() && !preview_closing.get();

    view! {
        <canvas class="dot-canvas" id="dotCanvas" aria-hidden="true"></canvas>
        <div
            class="panels-layer"
            class:is-hidden=move || in_playground.get() || preview_active()
            id="panelsLayer"
            aria-hidden="true"
        ></div>

        <div class=move || if in_playground.get() { "site in-playground" } else { "site" }>
            <header class=move || if preview_active() { "corner-bar is-hidden" } else { "corner-bar" }>
                <div class="mobile-top-left">
                    {move || if in_playground.get() {
                        view! {
                            <button
                                type="button"
                                class="mobile-back-btn"
                                id="mobileExitPlaygroundBtn"
                                aria-label="Back to Portfolio"
                                on:click=move |_| close_playground()
                            >
                                <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <line x1="19" y1="12" x2="5" y2="12" />
                                    <polyline points="12 19 5 12 12 5" />
                                </svg>
                                <span>"Portfolio"</span>
                            </button>
                        }.into_any()
                    } else {
                        view! {
                            <div class="mobile-brand-lockup">
                                <button
                                    type="button"
                                    class="mobile-brand-mark"
                                    aria-label="Go to Home"
                                    on:click=move |_| navigate(PageId::Home, None)
                                >
                                    {NAME}
                                </button>
                            </div>
                        }.into_any()
                    }}
                </div>
                <button
                    class="cmd-trigger"
                    type="button"
                    id="openCmdBtn"
                    aria-label="Open menu"
                    title="Menu"
                    on:click=move |_| {
                        open_menu_morph();
                    }
                    on:contextmenu=move |e: MouseEvent| {
                        e.prevent_default();
                        e.stop_propagation();
                        if !in_playground.get_untracked() && active_demo.get_untracked().is_none() {
                            let shift = e.shift_key();
                            ctrl.with_value(|c| on_menu_contextmenu(c.clone(), shift));
                        }
                    }
                >
                    <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true">
                        <line x1="4" y1="7" x2="20" y2="7" />
                        <line x1="4" y1="12" x2="20" y2="12" />
                        <line x1="4" y1="17" x2="20" y2="17" />
                    </svg>
                </button>
            </header>

            <nav
                class=move || if in_playground.get() || preview_active() { "spine-nav is-hidden" } else { "spine-nav" }
                id="spineNav"
                aria-label="Sections"
                aria-hidden=move || (in_playground.get() || preview_active()).then_some("true")
            >
                <button
                    class="nav-tab"
                    type="button"
                    data-route="home"
                    aria-current=move || (current_page.get() == PageId::Home).then_some("page")
                    on:click=move |_| navigate(PageId::Home, None)
                >
                    <span class="nav-m-icon" aria-hidden="true" inner_html=mobile_tab_icon(PageId::Home)></span>
                    <span class="nav-tick" aria-hidden="true"></span>
                    <span class="nav-label">"Home"</span>
                </button>
                <button
                    class="nav-tab"
                    type="button"
                    data-route="focus"
                    aria-current=move || (current_page.get() == PageId::Focus).then_some("page")
                    on:click=move |_| navigate(PageId::Focus, None)
                >
                    <span class="nav-m-icon" aria-hidden="true" inner_html=mobile_tab_icon(PageId::Focus)></span>
                    <span class="nav-tick" aria-hidden="true"></span>
                    <span class="nav-label">"Focus"</span>
                </button>
                <button
                    class="nav-tab"
                    type="button"
                    data-route="toolbox"
                    aria-current=move || (current_page.get() == PageId::Toolbox).then_some("page")
                    on:click=move |_| navigate(PageId::Toolbox, None)
                >
                    <span class="nav-m-icon" aria-hidden="true" inner_html=mobile_tab_icon(PageId::Toolbox)></span>
                    <span class="nav-tick" aria-hidden="true"></span>
                    <span class="nav-label">"Toolbox"</span>
                </button>
                <button
                    class="nav-tab"
                    type="button"
                    data-route="activity"
                    aria-current=move || (current_page.get() == PageId::Activity).then_some("page")
                    on:click=move |_| navigate(PageId::Activity, None)
                >
                    <span class="nav-m-icon" aria-hidden="true" inner_html=mobile_tab_icon(PageId::Activity)></span>
                    <span class="nav-tick" aria-hidden="true"></span>
                    <span class="nav-label">"Activity"</span>
                </button>
                <span class="nav-divider" aria-hidden="true"></span>
                <button
                    class="nav-tab is-special"
                    type="button"
                    data-route="portfolio"
                    aria-current=move || (current_page.get() == PageId::Portfolio).then_some("page")
                    on:click=move |_| navigate(PageId::Portfolio, None)
                >
                    <span class="nav-m-icon" aria-hidden="true" inner_html=mobile_tab_icon(PageId::Portfolio)></span>
                    <span class="nav-tick" aria-hidden="true"></span>
                    <span class="nav-label">"Portfolio"</span>
                    <span class="nav-special-dot" aria-hidden="true"></span>
                </button>
            </nav>

            <main class="stage">
                // HOME — cohesive full-estate hero where portrait + SUWS + bio + interests connect directly
                <section class=move || page_class(PageId::Home) data-page="home" aria-label="Home">
                    <div class="home-stack">
                        <div class="hero-lockup">
                            <button
                                class="avatar-wrap"
                                type="button"
                                id="avatarBtn"
                                aria-label="View profile picture fullscreen"
                                title="Click to view fullscreen"
                                on:click=move |_| open_dialog_flip("lightboxDialog", "lightboxImg", "avatarBtn", true)
                            >
                                <img src=AVATAR alt=format!("{NAME} profile picture") />
                            </button>

                            <div class="hero-copy">
                                <div class="hero-head-row">
                                    <h1 class="hero-name">{kinetic_chars(NAME)}</h1>
                                    <span class="hero-handle">{HANDLE}</span>
                                </div>
                                <p class="hero-role"><span class="mg-mask"><span class="mg-line">{ROLE}</span></span></p>
                                <p class="hero-bio"><span class="mg-mask"><span class="mg-line">{BIO}</span></span></p>
                                <div class="interest-strip" aria-label="Interests">
                                    {CHIPS.iter().enumerate().map(|(i, c)| view! {
                                        <span class="interest-item" data-tone=c.tone style=format!("--mg-i: {i};")>
                                            <span class="interest-dot" aria-hidden="true"></span>
                                            {c.label}
                                        </span>
                                    }).collect_view()}
                                </div>
                                <p class="lang-strip" aria-label="Spoken languages">
                                    {SPOKEN_LANGUAGES.iter().enumerate().map(|(i, lang)| view! {
                                        <span>{if i > 0 { " · " } else { "" }}</span>
                                        <span class="lang-item" style=format!("--mg-i: {i};")>{*lang}</span>
                                    }).collect_view()}
                                </p>
                            </div>
                        </div>

                        <nav class="mobile-home-links" aria-label="Quick links">
                            {SOCIALS.iter().map(|s| {
                                let url = s.url;
                                let is_email = s.id == "email";
                                let toast_fn = show_toast;
                                view! {
                                    <button
                                        type="button"
                                        class="m-link-pill"
                                        aria-label=s.label
                                        on:click=move |_| {
                                            open_external(url);
                                            if is_email {
                                                if let Some(win) = web_sys::window() {
                                                    let _ = win.navigator().clipboard().write_text(EMAIL);
                                                }
                                                toast_fn(&format!("Opening Gmail · {EMAIL} copied"));
                                            }
                                        }
                                    >
                                        <span class="foot-icon" inner_html=icon_svg(s.icon)></span>
                                        {(s.id != "x").then(|| view! { <span>{s.label}</span> })}
                                    </button>
                                }
                            }).collect_view()}
                        </nav>
                    </div>
                </section>

                // FOCUS
                <section class=move || page_class(PageId::Focus) data-page="focus" aria-label="What I focus on">
                    <div class="subpage-stack">
                        <div class="subpage-head">
                            <h1 class="subpage-title">{kinetic_words("What I focus on")}</h1>
                            <p class="subpage-lead"><span class="mg-mask"><span class="mg-line">"Three areas I keep returning to across product scoping, UX craft, and systems performance."</span></span></p>
                        </div>
                        <div class="focus-list">
                            {FOCUS.iter().enumerate().map(|(i, f)| view! {
                                <article class="focus-row" data-tone=f.tone style=format!("--mg-col: {i};")>
                                    <span class="mg-mask"><span class="focus-num">{f.num}</span></span>
                                    <h2 class="focus-title"><span class="mg-mask"><span class="mg-subline">{f.title}</span></span></h2>
                                    <p class="focus-detail">{f.detail}</p>
                                </article>
                            }).collect_view()}
                        </div>
                    </div>
                </section>

                // TOOLBOX
                <section class=move || page_class(PageId::Toolbox) data-page="toolbox" aria-label="My toolbox">
                    <div class="subpage-stack">
                        <div class="subpage-head">
                            <h1 class="subpage-title">{kinetic_words("My toolbox")}</h1>
                            <p class="subpage-lead"><span class="mg-mask"><span class="mg-line">"Editors, languages, and frameworks I reach for every day."</span></span></p>
                        </div>
                        <div class="toolbox-rows">
                            {TOOLBOX.iter().enumerate().map(|(gi, g)| view! {
                                <section class="tool-section" style=format!("--mg-col: {gi};")>
                                    <h2 class="tool-section-label">{g.title}</h2>
                                    <div class="tool-chips">
                                        {g.items.iter().enumerate().map(|(ii, item)| view! {
                                            <span class="tool-chip" style=format!("--mg-row: {ii};")>
                                                <span class="tool-icon" inner_html=icon_svg(item.icon)></span>
                                                <span>{item.label}</span>
                                            </span>
                                        }).collect_view()}
                                    </div>
                                </section>
                            }).collect_view()}
                        </div>
                    </div>
                </section>

                // ACTIVITY
                <section class=move || page_class(PageId::Activity) data-page="activity" aria-label="Activity">
                    <div class="subpage-stack">
                        <div class="subpage-head">
                            <h1 class="subpage-title">{kinetic_chars("Activity")}</h1>
                            <p class="subpage-lead"><span class="mg-mask"><span class="mg-line">"What I'm listening to, up to, and shipping lately."</span></span></p>
                        </div>
                        <div class="activity-sections">
                            <div class="presence-split">
                                <section class="activity-block" aria-label="Spotify activity">
                                    <div class="activity-block-head">
                                        <h2 class="activity-block-title">
                                            <span class="block-icon" inner_html=icon_svg("spotify")></span>
                                            <span>"Spotify"</span>
                                        </h2>
                                    </div>
                                    <button
                                        type="button"
                                        class=move || if spotify.get().is_live { "spotify-row is-live" } else { "spotify-row" }
                                        id="spinningStrip"
                                        on:click=move |_| open_external(&spotify.get_untracked().href)
                                    >
                                        <img
                                            class=move || if spotify.get().art_url.is_empty() { "spotify-art is-empty" } else { "spotify-art" }
                                            src=move || spotify.get().art_url
                                            alt=move || format!("{} cover", spotify.get().title)
                                            on:error=move |e| {
                                                if let Some(el) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) {
                                                    let _ = el.class_list().add_1("is-empty");
                                                }
                                            }
                                        />
                                        <div class="spotify-meta">
                                            <span class="spotify-track">{move || spotify.get().title}</span>
                                            <span class="spotify-artist">{move || spotify.get().subtitle}</span>
                                        </div>
                                        <span class="spotify-badge">
                                            <span class="spinning-bars" aria-hidden="true"><i></i><i></i><i></i></span>
                                            <span>{move || if spotify.get().is_live { "Spinning" } else { "Last spun" }}</span>
                                        </span>
                                    </button>
                                </section>

                                <section class="activity-block" aria-label="Discord activity">
                                    <div class="activity-block-head">
                                        <h2 class="activity-block-title">
                                            <span class="block-icon" inner_html=icon_svg("discord")></span>
                                            <span>"Discord"</span>
                                        </h2>
                                    </div>
                                    <button
                                        type="button"
                                        class="spotify-row"
                                        id="discordRow"
                                        on:click=move |_| open_external(&discord.get_untracked().href)
                                    >
                                        <img
                                            class=move || if discord.get().avatar_url.is_empty() { "spotify-art is-empty" } else { "spotify-art" }
                                            src=move || discord.get().avatar_url
                                            alt="Discord avatar"
                                            on:error=move |e| {
                                                if let Some(el) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) {
                                                    let _ = el.class_list().add_1("is-empty");
                                                }
                                            }
                                        />
                                        <div class="spotify-meta">
                                            <span class="spotify-track">{move || discord.get().name}</span>
                                            <span class="spotify-artist">{move || discord.get().activity}</span>
                                        </div>
                                        <span class="discord-status-text">
                                            <span class="discord-dot" data-status=move || discord.get().status aria-hidden="true"></span>
                                            <span>{move || discord.get().status}</span>
                                        </span>
                                    </button>
                                </section>
                            </div>

                            <section class="activity-block" aria-label="GitHub activity">
                                <div class="activity-block-head">
                                    <h2 class="activity-block-title">
                                        <span class="block-icon" inner_html=icon_svg("github")></span>
                                        <span>"GitHub"</span>
                                    </h2>
                                </div>
                                <div class="activity-grid">
                                    <div class="stat-list">
                                        <div class="stat-row">
                                            <span class="stat-label">"Contributions this year"</span>
                                            <span class="stat-num">{STATS_CONTRIBUTIONS}</span>
                                        </div>
                                        <div class="stat-row">
                                            <span class="stat-label">"Public repos"</span>
                                            <span class="stat-num">{STATS_REPOS}</span>
                                        </div>
                                        <div class="stat-row">
                                            <span class="stat-label">"Followers"</span>
                                            <span class="stat-num">{STATS_FOLLOWERS}</span>
                                        </div>
                                    </div>
                                    <div class="cal-wrap">
                                        <div class="cal-header">
                                            <span class="cal-title">"Last 21 days"</span>
                                            <span class="cal-readout" id="calReadout">{move || cal_readout.get()}</span>
                                        </div>
                                        <div class="cal-weekdays" aria-hidden="true">
                                            <span>"S"</span><span>"M"</span><span>"T"</span><span>"W"</span><span>"T"</span><span>"F"</span><span>"S"</span>
                                        </div>
                                        <div class="cal-cells" id="calCells" role="list" on:mouseleave=move |_| set_cal_readout.set(default_cal_prompt().to_string())>
                                            {CONTRIBUTION_DAYS.iter().enumerate().map(|(ci, opt)| match opt {
                                                None => view! { <div class="cal-cell is-empty" style=format!("--mg-i: {ci};")></div> }.into_any(),
                                                Some(d) => {
                                                    let lvl = if d.count == 0 { "0" } else if d.count <= 3 { "1" } else if d.count <= 8 { "2" } else { "3" };
                                                    let label = format!(
                                                        "Day {} · {} contrib{}{}",
                                                        d.day,
                                                        d.count,
                                                        if d.count == 1 { "" } else { "s" },
                                                        if d.today { " (today)" } else { "" }
                                                    );
                                                    let cls = if d.today { "cal-cell is-today" } else { "cal-cell" };
                                                    let l1 = label.clone();
                                                    let l2 = label.clone();
                                                    let l3 = label.clone();
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class=cls
                                                            data-level=lvl
                                                            style=format!("--mg-i: {ci};")
                                                            title=label.clone()
                                                            aria-label=label
                                                            on:mouseenter=move |_| set_cal_readout.set(l1.clone())
                                                            on:focus=move |_| set_cal_readout.set(l2.clone())
                                                            on:click=move |_| set_cal_readout.set(l3.clone())
                                                        >
                                                            {d.day}
                                                        </button>
                                                    }.into_any()
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                </div>
                            </section>
                        </div>
                    </div>
                </section>

                // PORTFOLIO
                <section class=move || page_class(PageId::Portfolio) data-page="portfolio" aria-label="Portfolio">
                    <div class="subpage-stack">
                        <div class="porto-head-row">
                            <div class="subpage-head">
                                <h1 class="subpage-title">{kinetic_chars("Portfolio")}</h1>
                            </div>
                            <button
                                type="button"
                                class="pg-enter-btn"
                                id="enterPlaygroundBtn"
                                aria-label="Open Playground"
                                on:click=move |_| open_playground()
                            >
                                <span class="pg-enter-copy">
                                    <span class="pg-enter-label">"Playground"</span>
                                    <span class="pg-enter-meta">"Motion physics & theme lab"</span>
                                </span>
                                <span class="pg-arrow-kbd" aria-hidden="true">"→"</span>
                            </button>
                        </div>
                        <div class="porto-split" role="region" aria-label="Portfolio projects">
                            <nav class="porto-index" aria-label="Project list">
                                {PORTFOLIO_PROJECTS.iter().enumerate().map(|(i, proj)| {
                                    view! {
                                        <button
                                            type="button"
                                            class=move || if selected_project.get() == i { "porto-row is-active" } else { "porto-row" }
                                            on:click=move |_| set_selected_project.set(i)
                                            on:mouseenter=move |_| set_selected_project.set(i)
                                            on:focus=move |_| set_selected_project.set(i)
                                        >
                                            <span class="porto-row-num">{proj.num}</span>
                                            <span class="porto-row-main">
                                                <span class="porto-row-title">{proj.title}</span>
                                                <span class="porto-row-stack">{proj.short_stack}</span>
                                            </span>
                                            <span class="porto-row-year">{proj.year}</span>
                                        </button>
                                    }
                                }).collect_view()}
                                <div class="porto-row-soon" aria-hidden="true">
                                    <span class="porto-row-num">{format!("{:02}", PORTFOLIO_PROJECTS.len() + 1)}</span>
                                    <span class="porto-row-soon-text">
                                        <span class="porto-soon-full">"More shipping soon"</span>
                                        <span class="porto-soon-short">"More soon"</span>
                                        <span class="coming-dots"><span>"."</span><span>"."</span><span>"."</span></span>
                                    </span>
                                </div>
                            </nav>

                            {move || {
                                let idx = selected_project.get().min(PORTFOLIO_PROJECTS.len().saturating_sub(1));
                                let proj = PORTFOLIO_PROJECTS[idx];
                                let repo_url = proj.repo_url;
                                let has_demo = proj.demo_url.is_some();
                                let stack_line = proj.stack.join(" · ");
                                view! {
                                    <article class="porto-stage">
                                        <button
                                            type="button"
                                            class="porto-media"
                                            aria-label=if has_demo { format!("Open live preview of {}", proj.title) } else { format!("Open {} on GitHub", proj.title) }
                                            on:click=move |_| {
                                                if has_demo {
                                                    open_preview(idx);
                                                } else {
                                                    open_external(repo_url);
                                                }
                                            }
                                        >
                                            <img
                                                class="porto-media-img"
                                                src=proj.preview_img
                                                alt=format!("{} icon", proj.title)
                                                loading="eager"
                                            />
                                            <span class="porto-media-tagline">{proj.tagline}</span>
                                        </button>

                                        <div class="porto-meta">
                                            <div class="porto-meta-head">
                                                <div class="porto-meta-title-wrap">
                                                    <span class="porto-meta-num">{proj.num}</span>
                                                    <h2 class="porto-meta-title">{proj.title}</h2>
                                                </div>
                                                <span class="porto-meta-year">{proj.year}</span>
                                            </div>
                                            <p class="porto-meta-desc">{proj.summary}</p>
                                            <p class="porto-meta-stack">{stack_line}</p>
                                            <div class="porto-actions">
                                                {has_demo.then(|| view! {
                                                    <button
                                                        type="button"
                                                        class="porto-btn porto-btn-primary"
                                                        on:click=move |_| open_preview(idx)
                                                    >
                                                        <span>"Live Preview"</span>
                                                        <span aria-hidden="true">"↗"</span>
                                                    </button>
                                                })}
                                                <button
                                                    type="button"
                                                    class="porto-btn porto-btn-ghost"
                                                    on:click=move |_| open_external(repo_url)
                                                >
                                                    <span class="foot-icon" inner_html=icon_svg("github")></span>
                                                    <span>"GitHub"</span>
                                                    <span aria-hidden="true">"↗"</span>
                                                </button>
                                            </div>
                                        </div>
                                    </article>
                                }
                            }}
                        </div>
                    </div>
                </section>

                // PLAYGROUND (FULL-SCREEN HORIZONTAL BRANCH FROM PORTFOLIO)
                <section class=playground_class data-page="playground" aria-label="Playground">
                    <div class="subpage-stack">
                        <div class="subpage-head">
                            <h1 class="subpage-title">{kinetic_chars("Playground")}</h1>
                            <p class="subpage-lead"><span class="mg-mask"><span class="mg-line">"Interactive motion physics & live theme calibration."</span></span></p>
                        </div>
                        <div class="pg-grid" role="region" aria-label="Motion experiments">
                            {DemoId::ALL.into_iter().enumerate().map(|(i, demo)| view! {
                                <button
                                    type="button"
                                    class="pg-card"
                                    data-demo=demo.num()
                                    style=format!("--mg-i: {i};")
                                    on:click=move |_| open_demo(demo)
                                >
                                    <div class="pg-card-head">
                                        <span class="pg-card-num">{demo.num()}</span>
                                        <span class="pg-card-open" aria-hidden="true">"↗"</span>
                                    </div>
                                    <div class="pg-card-visual" aria-hidden="true" inner_html=demo.preview_svg()></div>
                                    <div class="pg-card-foot">
                                        <h2 class="pg-card-title">{demo.title()}</h2>
                                        <p class="pg-card-desc">
                                            <span class="pg-desc-full">{demo.subtitle()}</span>
                                            <span class="pg-desc-short">{demo.short_subtitle()}</span>
                                        </p>
                                    </div>
                                </button>
                            }).collect_view()}
                        </div>
                    </div>
                </section>
            </main>

            // Left-edge vertical rounded rectangle arrow button when inside Playground
            <button
                type="button"
                class=move || if in_playground.get() && active_demo.get().is_none() { "pg-edge-btn is-visible" } else { "pg-edge-btn" }
                id="exitPlaygroundBtn"
                aria-label="Back to Portfolio (Left arrow)"
                title="Back to Portfolio (←)"
                on:click=move |_| close_playground()
            >
                <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <line x1="19" y1="12" x2="5" y2="12" />
                    <polyline points="12 19 5 12 12 5" />
                </svg>
            </button>

            <footer class=move || if in_playground.get() || preview_active() { "footbar is-hidden" } else { "footbar" }>
                <nav class="foot-links" aria-label="Social links">
                    {SOCIALS.iter().filter(|s| s.id != "email" && s.id != "discord").map(|s| {
                        let url = s.url;
                        if s.id == "x" {
                            view! {
                                <button type="button" class="foot-conn foot-conn-icon" aria-label=s.label title=s.sub on:click=move |_| open_external(url)>
                                    <span class="foot-icon" inner_html=icon_svg(s.icon)></span>
                                </button>
                            }.into_any()
                        } else {
                            view! {
                                <button type="button" class="foot-conn" title=s.sub on:click=move |_| open_external(url)>
                                    <span class="foot-icon" inner_html=icon_svg(s.icon)></span>
                                    <span>{s.label}</span>
                                </button>
                            }.into_any()
                        }
                    }).collect_view()}
                </nav>

                <div class="foot-contact" aria-label="Contact">
                    <span class="foot-contact-label">"contact"</span>
                    <nav class="foot-links" aria-label="Contact links">
                        {SOCIALS.iter().filter(|s| s.id == "email" || s.id == "discord").map(|s| {
                            let url = s.url;
                            let is_email = s.id == "email";
                            let toast_fn = show_toast;
                            view! {
                                <button
                                    type="button"
                                    class="foot-conn"
                                    title=if is_email { format!("Compose email in Gmail ({EMAIL})") } else { s.sub.to_string() }
                                    on:click=move |_| {
                                        open_external(url);
                                        if is_email {
                                            if let Some(win) = web_sys::window() {
                                                let _ = win.navigator().clipboard().write_text(EMAIL);
                                            }
                                            toast_fn(&format!("Opening Gmail · {EMAIL} copied"));
                                        }
                                    }
                                >
                                    <span class="foot-icon" inner_html=icon_svg(s.icon)></span>
                                    <span>{s.label}</span>
                                </button>
                            }
                        }).collect_view()}
                    </nav>
                </div>
            </footer>
        </div>

        // Full-screen live project preview overlay (iframe)
        <Show when=move || live_preview_idx.get().is_some()>
            {move || {
                let idx = live_preview_idx.get().unwrap_or(0).min(PORTFOLIO_PROJECTS.len().saturating_sub(1));
                let proj = PORTFOLIO_PROJECTS[idx];
                let demo_url = proj.demo_url.unwrap_or("");
                let repo_url = proj.repo_url;
                view! {
                    <div
                        class=move || if preview_closing.get() { "demo-fullscreen porto-preview-overlay is-closing" } else { "demo-fullscreen porto-preview-overlay" }
                        id="projectPreviewFullscreen"
                        role="dialog"
                        aria-modal="true"
                        aria-label=format!("{} live preview", proj.title)
                    >
                        <div class="demo-topbar porto-preview-bar">
                            <button
                                type="button"
                                class="demo-back-btn"
                                id="previewBackBtn"
                                aria-label="Close live preview"
                                on:click=move |_| close_preview()
                            >
                                <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <line x1="19" y1="12" x2="5" y2="12" />
                                    <polyline points="12 19 5 12 12 5" />
                                </svg>
                                <span>"Back"</span>
                                <kbd class="demo-esc-kbd">"ESC"</kbd>
                            </button>

                            <div class="porto-preview-right">
                                <div class="demo-badge">
                                    <span class="demo-badge-num">{proj.num}</span>
                                    <span class="demo-badge-title">{proj.title}</span>
                                </div>
                                <button
                                    type="button"
                                    class="demo-back-btn porto-preview-repo"
                                    on:click=move |_| open_external(repo_url)
                                >
                                    <span class="foot-icon" inner_html=icon_svg("github")></span>
                                    <span>"GitHub ↗"</span>
                                </button>
                            </div>
                        </div>

                        <div class="porto-preview-body">
                            <iframe
                                class="porto-preview-iframe"
                                src=demo_url
                                title=format!("{} live preview", proj.title)
                            ></iframe>
                        </div>
                    </div>
                }
            }}
        </Show>

        // Full-screen interactive motion demo & Theme Studio overlay (outside .site so it owns top z-index & pointer events)
        <Show when=move || active_demo.get().is_some()>
            {move || {
                let demo = active_demo.get().unwrap_or(DemoId::KineticType);
                let is_theme_studio = demo == DemoId::ThemeStudio;
                view! {
                    <div
                        class=move || {
                            let base = if is_theme_studio {
                                "demo-fullscreen is-theme-studio"
                            } else {
                                "demo-fullscreen"
                            };
                            if demo_closing.get() {
                                format!("{base} is-closing")
                            } else {
                                base.to_string()
                            }
                        }
                        id="demoFullscreen"
                        role="region"
                        aria-label=demo.title()
                    >
                        {(!is_theme_studio).then(|| view! {
                            <canvas class="demo-canvas" id="demoCanvas"></canvas>
                        })}

                        <div class=if is_theme_studio { "demo-topbar theme-studio-topbar" } else { "demo-topbar" }>
                            <button
                                type="button"
                                class="demo-back-btn"
                                id="demoBackBtn"
                                aria-label="Back to Playground (Escape)"
                                on:click=move |_| close_demo()
                            >
                                <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <line x1="19" y1="12" x2="5" y2="12" />
                                    <polyline points="12 19 5 12 12 5" />
                                </svg>
                                <span>"Back"</span>
                                <kbd class="demo-esc-kbd">"ESC"</kbd>
                            </button>

                            <div class="demo-badge">
                                <span class="demo-badge-num">{demo.num()}</span>
                                <span class="demo-badge-title">{demo.title()}</span>
                            </div>
                        </div>

                        {if is_theme_studio {
                            view! {
                                <div class="theme-studio-scroll">
                                    <div class="theme-studio-wrap">
                                        <div class="ts-head">
                                            <h1 class="ts-title">"Theme Studio"</h1>
                                            <p class="ts-lead">"Calibrate polarity, WCAG AA palette, custom accent, and corner geometry live across the entire site."</p>
                                        </div>

                                        <div class="ts-grid">
                                            <section class="ts-block" aria-label="Polarity and Geometry">
                                                <div class="ts-row-split">
                                                    <div class="ts-control-group">
                                                        <h2 class="ts-label">"Polarity"</h2>
                                                        <div class="ts-seg" role="radiogroup" aria-label="Polarity">
                                                            <button
                                                                type="button"
                                                                class=move || if theme.get() == "dark" { "ts-seg-btn is-on" } else { "ts-seg-btn" }
                                                                on:click=move |_| apply_theme("dark")
                                                            >
                                                                "Dark"
                                                            </button>
                                                            <button
                                                                type="button"
                                                                class=move || if theme.get() == "light" { "ts-seg-btn is-on" } else { "ts-seg-btn" }
                                                                on:click=move |_| apply_theme("light")
                                                            >
                                                                "Light"
                                                            </button>
                                                        </div>
                                                    </div>

                                                    <div class="ts-control-group">
                                                        <h2 class="ts-label">"Corners"</h2>
                                                        <div class="ts-seg" role="radiogroup" aria-label="Corner radius">
                                                            {[("sharp", "Sharp"), ("crisp", "Crisp"), ("soft", "Soft")].into_iter().map(|(id, lbl)| {
                                                                view! {
                                                                    <button
                                                                        type="button"
                                                                        class=move || if radius_mode.get() == id { "ts-seg-btn is-on" } else { "ts-seg-btn" }
                                                                        on:click=move |_| apply_radius(id)
                                                                    >
                                                                        {lbl}
                                                                    </button>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                </div>

                                                <div class="ts-control-group">
                                                    <div class="ts-label-row">
                                                        <h2 class="ts-label">"Custom Accent"</h2>
                                                        {move || (!custom_accent.get().is_empty()).then(|| view! {
                                                            <button
                                                                type="button"
                                                                class="ts-text-action"
                                                                on:click=move |_| {
                                                                    apply_custom_accent("");
                                                                    show_toast("Palette accent restored");
                                                                }
                                                            >
                                                                "Clear override"
                                                            </button>
                                                        })}
                                                    </div>
                                                    <div class="ts-accent-row">
                                                        <label class="ts-color-picker">
                                                            <input
                                                                type="color"
                                                                class="ts-color-input"
                                                                aria-label="Pick custom accent color"
                                                                prop:value=move || {
                                                                    let c = custom_accent.get();
                                                                    if !c.is_empty() {
                                                                        c
                                                                    } else {
                                                                        let spec = palette_by_id(&palette_id.get());
                                                                        if theme.get() == "light" {
                                                                            spec.light_accent.to_string()
                                                                        } else {
                                                                            spec.dark_accent.to_string()
                                                                        }
                                                                    }
                                                                }
                                                                on:input=move |e| {
                                                                    let val = event_target_value(&e);
                                                                    apply_custom_accent(&val);
                                                                }
                                                            />
                                                            <span class="ts-color-hex">
                                                                {move || {
                                                                    let c = custom_accent.get();
                                                                    if !c.is_empty() {
                                                                        c.to_uppercase()
                                                                    } else {
                                                                        let spec = palette_by_id(&palette_id.get());
                                                                        if theme.get() == "light" {
                                                                            spec.light_accent.to_uppercase()
                                                                        } else {
                                                                            spec.dark_accent.to_uppercase()
                                                                        }
                                                                    }
                                                                }}
                                                            </span>
                                                        </label>
                                                        <button
                                                            type="button"
                                                            class="ts-reset-btn"
                                                            on:click=move |_| {
                                                                reset_theme_defaults();
                                                                show_toast("Reset to Obsidian Crimson");
                                                            }
                                                        >
                                                            "Reset default"
                                                        </button>
                                                    </div>
                                                </div>
                                            </section>

                                            <section class="ts-block" aria-label="WCAG AA Palettes">
                                                <h2 class="ts-label">"WCAG AA Palettes (10 themes)"</h2>
                                                <div class="ts-palette-grid">
                                                    {THEME_PALETTES.iter().map(|pal| {
                                                        let pid = pal.id;
                                                        let lbl = pal.label;
                                                        let vibe = pal.vibe;
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class=move || if palette_id.get() == pid && custom_accent.get().is_empty() { "ts-pal-card is-on" } else { "ts-pal-card" }
                                                                on:click=move |_| {
                                                                    apply_palette(pid);
                                                                    show_toast(lbl);
                                                                }
                                                            >
                                                                <span class="ts-swatches" aria-hidden="true">
                                                                    <i style=move || format!("background:{}", if theme.get() == "light" { pal.light_bg } else { pal.dark_bg })></i>
                                                                    <i style=move || format!("background:{}", if theme.get() == "light" { pal.light_surface } else { pal.dark_surface })></i>
                                                                    <i style=move || format!("background:{}", if theme.get() == "light" { pal.light_accent } else { pal.dark_accent })></i>
                                                                </span>
                                                                <span class="ts-pal-copy">
                                                                    <span class="ts-pal-name">{lbl}</span>
                                                                    <span class="ts-pal-vibe">{vibe}</span>
                                                                </span>
                                                            </button>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </section>
                                        </div>

                                        <section class="ts-specimen" aria-label="Live contrast specimen">
                                            <div class="ts-spec-head">
                                                <h2 class="ts-spec-title">"Live surface calibration"</h2>
                                                <span class="ts-spec-meta">
                                                    {move || {
                                                        let spec = palette_by_id(&palette_id.get());
                                                        let pol = if theme.get() == "light" { "Light" } else { "Dark" };
                                                        format!("{} · {}", spec.label, pol)
                                                    }}
                                                </span>
                                            </div>
                                            <p class="ts-spec-body">"Tonal surface stepping, crisp 1px hairlines, and readable contrast applied across Home, Focus, Toolbox, Activity, Portfolio, and Playground."</p>
                                            <div class="ts-spec-actions">
                                                <button
                                                    type="button"
                                                    class="porto-btn porto-btn-primary"
                                                    on:click=move |_| close_demo()
                                                >
                                                    "Apply & Back"
                                                </button>
                                                <span class="ts-spec-chip">"Dot ripples synced"</span>
                                            </div>
                                        </section>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="demo-hud" role="toolbar" aria-label="Demo controls">
                                    {match demo {
                                        DemoId::KineticType => view! {
                                            <input
                                                type="text"
                                                class="demo-hud-input"
                                                id="demoWordInput"
                                                maxlength="10"
                                                aria-label="Type word"
                                                placeholder="SUWS"
                                                prop:value=move || demo_word.get()
                                                on:input=move |e| {
                                                    let val = event_target_value(&e);
                                                    set_demo_word.set(val.clone());
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            let mut s = st.borrow_mut();
                                                            s.word = val;
                                                            s.word_dirty = true;
                                                        }
                                                    });
                                                }
                                            />
                                            <button
                                                type="button"
                                                class="demo-hud-btn"
                                                on:click=move |_| {
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            let mut s = st.borrow_mut();
                                                            s.blast_seq = s.blast_seq.wrapping_add(1);
                                                        }
                                                    });
                                                }
                                            >
                                                "Blast"
                                            </button>
                                            <button
                                                type="button"
                                                class=move || if demo_snappy.get() { "demo-hud-btn is-on" } else { "demo-hud-btn" }
                                                on:click=move |_| {
                                                    let next = !demo_snappy.get_untracked();
                                                    set_demo_snappy.set(next);
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            st.borrow_mut().spring_snappy = next;
                                                        }
                                                    });
                                                }
                                            >
                                                {move || if demo_snappy.get() { "Spring: Snappy" } else { "Spring: Soft" }}
                                            </button>
                                        }.into_any(),
                                        DemoId::CurveLab => view! {
                                            {[
                                                (0_u8, "Expo Out"),
                                                (1_u8, "Whip Snap"),
                                                (2_u8, "Spring"),
                                                (3_u8, "Bounce"),
                                            ].into_iter().map(|(idx, label)| view! {
                                                <button
                                                    type="button"
                                                    class=move || if demo_preset.get() == idx { "demo-hud-btn is-on" } else { "demo-hud-btn" }
                                                    on:click=move |_| {
                                                        set_demo_preset.set(idx);
                                                        demo_ctrl.with_value(|slot| {
                                                            if let Some(st) = slot {
                                                                let mut s = st.borrow_mut();
                                                                s.curve_preset = idx;
                                                                s.replay_seq = s.replay_seq.wrapping_add(1);
                                                            }
                                                        });
                                                    }
                                                >
                                                    {label}
                                                </button>
                                            }).collect_view()}
                                            <button
                                                type="button"
                                                class="demo-hud-btn"
                                                on:click=move |_| {
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            let mut s = st.borrow_mut();
                                                            s.replay_seq = s.replay_seq.wrapping_add(1);
                                                        }
                                                    });
                                                }
                                            >
                                                "Replay"
                                            </button>
                                        }.into_any(),
                                        DemoId::VerletMesh => view! {
                                            <button
                                                type="button"
                                                class=move || if demo_wind.get() { "demo-hud-btn is-on" } else { "demo-hud-btn" }
                                                on:click=move |_| {
                                                    let next = !demo_wind.get_untracked();
                                                    set_demo_wind.set(next);
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            st.borrow_mut().wind_on = next;
                                                        }
                                                    });
                                                }
                                            >
                                                {move || if demo_wind.get() { "Wind: On" } else { "Wind: Off" }}
                                            </button>
                                            <button
                                                type="button"
                                                class=move || if demo_corners.get() { "demo-hud-btn is-on" } else { "demo-hud-btn" }
                                                on:click=move |_| {
                                                    let next = !demo_corners.get_untracked();
                                                    set_demo_corners.set(next);
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            st.borrow_mut().pin_corners_only = next;
                                                        }
                                                    });
                                                }
                                            >
                                                {move || if demo_corners.get() { "Pins: 3-Pt" } else { "Pins: Top" }}
                                            </button>
                                            <button
                                                type="button"
                                                class="demo-hud-btn"
                                                on:click=move |_| {
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            let mut s = st.borrow_mut();
                                                            s.reset_seq = s.reset_seq.wrapping_add(1);
                                                        }
                                                    });
                                                }
                                            >
                                                "Reset"
                                            </button>
                                        }.into_any(),
                                        DemoId::BoidsSwarm => view! {
                                            <button
                                                type="button"
                                                class=move || if demo_repel.get() { "demo-hud-btn is-on" } else { "demo-hud-btn" }
                                                on:click=move |_| {
                                                    let next = !demo_repel.get_untracked();
                                                    set_demo_repel.set(next);
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            st.borrow_mut().repel_mode = next;
                                                        }
                                                    });
                                                }
                                            >
                                                {move || if demo_repel.get() { "Mode: Repel" } else { "Mode: Attract" }}
                                            </button>
                                            <button
                                                type="button"
                                                class="demo-hud-btn"
                                                on:click=move |_| {
                                                    demo_ctrl.with_value(|slot| {
                                                        if let Some(st) = slot {
                                                            let mut s = st.borrow_mut();
                                                            s.scatter_seq = s.scatter_seq.wrapping_add(1);
                                                        }
                                                    });
                                                }
                                            >
                                                "Scatter"
                                            </button>
                                        }.into_any(),
                                        DemoId::ThemeStudio => ().into_any(),
                                    }}
                                </div>
                            }.into_any()
                        }}
                    </div>
                }
            }}
        </Show>

        <dialog
            class="cmd-dialog"
            id="cmdDialog"
            aria-label="Menu"
            on:cancel=move |e: web_sys::Event| {
                e.prevent_default();
                close_menu_morph(None);
            }
            on:click=move |e: MouseEvent| {
                let is_bg = e.target()
                    .and_then(|t| t.dyn_into::<Element>().ok())
                    .is_some_and(|el| {
                        let id = el.id();
                        id == "cmdDialog" || id == "cmdStage" || id == "cmdBackdrop"
                    });
                if is_bg {
                    close_menu_morph(None);
                }
            }
        >
            <div class="cmd-backdrop" id="cmdBackdrop"></div>
            <div class="cmd-stage" id="cmdStage">
                <div class="cmd-panel" id="cmdPanel">
                    <div class="cmd-head">
                        <span class="cmd-title-label">"Menu"</span>
                        <button
                            class="cmd-close"
                            type="button"
                            id="cmdCloseBtn"
                            aria-label="Close menu"
                            on:click=move |_| close_menu_morph(None)
                        >
                            <span class="kbd-desktop">"ESC"</span>
                            <span class="lbl-mobile">"Close"</span>
                        </button>
                    </div>

                    <div class="cmd-body">
                        <div class="cmd-section">
                            <span class="cmd-section-label">"Navigate"</span>
                            <div class="cmd-nav-list">
                                {PageId::ALL.iter().enumerate().map(|(i, &page)| {
                                    let num = format!("0{}", i + 1);
                                    let label = page.label();
                                    view! {
                                        <button
                                            type="button"
                                            class="cmd-item"
                                            aria-current=move || (current_page.get() == page).then_some("page")
                                            on:click=move |_| {
                                                close_menu_morph(Some(Box::new(move || navigate(page, None))));
                                            }
                                        >
                                            <span class="cmd-item-left">
                                                <span class="cmd-item-bar" aria-hidden="true"></span>
                                                <span class="cmd-item-name">{label}</span>
                                            </span>
                                            <kbd class="cmd-kbd">{num}</kbd>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div class="cmd-section">
                            <span class="cmd-section-label">"Appearance"</span>
                            <button
                                type="button"
                                class="cmd-item cmd-theme-toggle"
                                on:click=move |_| {
                                    let next = if theme.get_untracked() == "dark" { "light" } else { "dark" };
                                    apply_theme(next);
                                    show_toast(if next == "light" { "Light mode" } else { "Dark mode" });
                                }
                            >
                                <span class="cmd-item-left">
                                    <span class="cmd-item-bar" aria-hidden="true"></span>
                                    <span class="cmd-item-name">
                                        {move || if theme.get() == "dark" { "Switch to Light mode" } else { "Switch to Dark mode" }}
                                    </span>
                                </span>
                                <kbd class="cmd-kbd">{move || if theme.get() == "dark" { "DARK" } else { "LIGHT" }}</kbd>
                            </button>
                            <button
                                type="button"
                                class="cmd-item"
                                on:click=move |_| {
                                    close_menu_morph(Some(Box::new(move || open_demo(DemoId::ThemeStudio))));
                                }
                            >
                                <span class="cmd-item-left">
                                    <span class="cmd-item-bar" aria-hidden="true"></span>
                                    <span class="cmd-item-name">"Theme Studio"</span>
                                </span>
                                <kbd class="cmd-kbd">"05"</kbd>
                            </button>
                        </div>

                        <div class="cmd-section">
                            <span class="cmd-section-label">"Links"</span>
                            <div class="cmd-links-grid">
                                {SOCIALS.iter().map(|s| {
                                    let url = s.url;
                                    let is_email = s.id == "email";
                                    view! {
                                        <button
                                            type="button"
                                            class="cmd-link-chip"
                                            on:click=move |_| {
                                                close_menu_morph(Some(Box::new(move || {
                                                    open_external(url);
                                                    if is_email {
                                                        if let Some(win) = web_sys::window() {
                                                            let _ = win.navigator().clipboard().write_text(EMAIL);
                                                        }
                                                        show_toast(&format!("Opening Gmail · {EMAIL} copied"));
                                                    }
                                                })));
                                            }
                                        >
                                            <span class="foot-icon" inner_html=icon_svg(s.icon)></span>
                                            <span>{s.label}</span>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    </div>

                    <div class="cmd-footer">
                        <span class="cmd-copy">"© 2026 SUWS"</span>
                        <span class="cmd-hints">
                            <kbd>"↑↓"</kbd><span>"pages"</span>
                            <kbd>"ESC"</kbd><span>"close"</span>
                        </span>
                    </div>
                </div>
            </div>
        </dialog>

        <dialog
            class="lightbox-dialog"
            id="lightboxDialog"
            aria-label="Full screen profile picture"
            on:cancel=move |e: web_sys::Event| {
                e.prevent_default();
                close_dialog_flip("lightboxDialog", "lightboxImg", "avatarBtn", true, None);
            }
            on:click=move |e: MouseEvent| {
                let is_bg = e.target()
                    .and_then(|t| t.dyn_into::<Element>().ok())
                    .is_some_and(|el| {
                        let id = el.id();
                        id == "lightboxDialog" || id == "lightboxBackdrop" || id == "lightboxImg" || el.class_list().contains("lightbox-stage")
                    });
                if is_bg {
                    close_dialog_flip("lightboxDialog", "lightboxImg", "avatarBtn", true, None);
                }
            }
        >
            <div class="lightbox-backdrop" id="lightboxBackdrop"></div>
            <button
                class="lightbox-close"
                type="button"
                id="lightboxCloseBtn"
                aria-label="Close full screen view"
                on:click=move |_| close_dialog_flip("lightboxDialog", "lightboxImg", "avatarBtn", true, None)
            >
                "Close"<span class="kbd-desktop">" · Esc"</span>
            </button>
            <div class="lightbox-stage">
                <img class="lightbox-img" id="lightboxImg" src=AVATAR alt=format!("{NAME} profile picture full screen") />
            </div>
        </dialog>

        <div class=move || if toast_show.get() { "toast show" } else { "toast" } id="toast" role="status" aria-live="polite">
            {move || toast_msg.get()}
        </div>
    }
}
