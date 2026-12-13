use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlDialogElement, HtmlInputElement, KeyboardEvent, MouseEvent, WheelEvent};

use crate::data::{
    AVATAR, BIO, CHIPS, CONTRIBUTION_DAYS, EMAIL, FOCUS, HANDLE, NAME, ROLE, SOCIALS,
    SPOKEN_LANGUAGES, STATS_CONTRIBUTIONS, STATS_FOLLOWERS, STATS_REPOS, TOOLBOX, PageId,
};
use crate::dot_field::fuzzy_match;
use crate::icons::icon_svg;
use crate::motion::{
    MotionController, close_dialog_flip, close_menu_morph, open_dialog_flip, open_menu_morph,
    prefers_reduced_motion, setup_canvas_and_panels, switch_panel_group,
};
use crate::presence::{DiscordState, SpotifyState, fetch_presence};

#[derive(Clone, PartialEq, Eq)]
struct CmdItem {
    name: String,
    group: String,
    key_hint: String,
    action: CmdAction,
}

#[derive(Clone, PartialEq, Eq)]
enum CmdAction {
    Navigate(PageId),
    ToggleTheme,
    OpenEmail,
    CopyEmail,
    OpenUrl(String),
    Pulse,
}

fn highlight_match(text: &str, indices: &[usize]) -> String {
    if indices.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + indices.len() * 13);
    for (i, ch) in text.chars().enumerate() {
        if indices.contains(&i) {
            out.push_str("<mark>");
            out.push(ch);
            out.push_str("</mark>");
        } else {
            out.push(ch);
        }
    }
    out
}

fn open_external(url: &str) {
    if let Some(win) = web_sys::window() {
        let _ = win.open_with_url_and_target_and_features(url, "_blank", "noopener,noreferrer");
    }
}

#[component]
pub fn App() -> impl IntoView {
    let (current_page, set_current_page) = signal(PageId::Home);
    let (prev_page, set_prev_page) = signal(PageId::Home);
    let (nav_dir, set_nav_dir) = signal("down");
    let (is_leaving, set_is_leaving) = signal(false);
    let (is_entering, set_is_entering) = signal(false);

    let initial_theme = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("suws-theme").ok().flatten())
        .filter(|v| v == "light")
        .unwrap_or_else(|| "dark".to_string());

    let (theme, set_theme) = signal(initial_theme.clone());
    let (cmd_query, set_cmd_query) = signal(String::new());
    let (cmd_idx, set_cmd_idx) = signal(0usize);
    let (cal_readout, set_cal_readout) = signal("Hover a day".to_string());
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

    let ctrl = StoredValue::new_local(Rc::new(RefCell::new(MotionController::new(w0, h0, reduced0, &initial_theme))));

    let apply_theme = move |next: &str| {
        set_theme.set(next.to_string());
        ctrl.with_value(|c| c.borrow_mut().set_theme(next));
        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document()
                && let Some(root) = doc.document_element()
            {
                let _ = root.set_attribute("data-theme", next);
            }
            if let Ok(Some(st)) = win.local_storage() {
                let _ = st.set_item("suws-theme", next);
            }
        }
    };
    apply_theme(&initial_theme);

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
    let navigate = move |target: PageId, forced_dir: Option<&'static str>| {
        let prev = current_page.get_untracked();
        if prev == target {
            return;
        }
        let dir = forced_dir.unwrap_or_else(|| {
            if target.index() >= prev.index() { "down" } else { "up" }
        });
        set_prev_page.set(prev);
        set_nav_dir.set(dir);
        set_current_page.set(target);
        set_is_leaving.set(true);
        set_is_entering.set(true);
        ctrl.with_value(|c| switch_panel_group(c, target, prev, dir, true));

        if let Some(win) = web_sys::window() {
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
                220,
            ) {
                leave_timer.set_value(Some(tid));
            }
            cb_leave.forget();

            let cb_enter = Closure::once(move || {
                set_is_entering.set(false);
            });
            if let Ok(tid) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb_enter.as_ref().unchecked_ref(),
                580,
            ) {
                enter_timer.set_value(Some(tid));
            }
            cb_enter.forget();
        }
    };

    let step_page = move |dir: &'static str| {
        let idx = current_page.get_untracked().index();
        let len = PageId::ALL.len();
        let next_idx = if dir == "down" { (idx + 1) % len } else { (idx + len - 1) % len };
        navigate(PageId::ALL[next_idx], Some(dir));
    };

    let all_commands = {
        let mut cmds = vec![
            CmdItem { name: "Home".into(), group: "Navigate".into(), key_hint: "01".into(), action: CmdAction::Navigate(PageId::Home) },
            CmdItem { name: "Focus".into(), group: "Navigate".into(), key_hint: "02".into(), action: CmdAction::Navigate(PageId::Focus) },
            CmdItem { name: "Toolbox".into(), group: "Navigate".into(), key_hint: "03".into(), action: CmdAction::Navigate(PageId::Toolbox) },
            CmdItem { name: "Activity".into(), group: "Navigate".into(), key_hint: "04".into(), action: CmdAction::Navigate(PageId::Activity) },
            CmdItem { name: "Portfolio".into(), group: "Featured".into(), key_hint: "05".into(), action: CmdAction::Navigate(PageId::Portfolio) },
            CmdItem { name: "Toggle Light / Dark".into(), group: "Theme".into(), key_hint: "T".into(), action: CmdAction::ToggleTheme },
            CmdItem { name: "Compose Email".into(), group: "Contact".into(), key_hint: "E".into(), action: CmdAction::OpenEmail },
            CmdItem { name: "Copy Email Address".into(), group: "Contact".into(), key_hint: "C".into(), action: CmdAction::CopyEmail },
        ];
        for s in SOCIALS {
            if s.id != "email" {
                cmds.push(CmdItem {
                    name: s.label.into(),
                    group: "Link".into(),
                    key_hint: "↗".into(),
                    action: CmdAction::OpenUrl(s.url.into()),
                });
            }
        }
        cmds.push(CmdItem { name: "Pulse Dot Field".into(), group: "FX".into(), key_hint: "P".into(), action: CmdAction::Pulse });
        cmds
    };

    let filtered_commands = Memo::new({
        let all_commands = all_commands.clone();
        move |_| {
            let q = cmd_query.get();
            let mut scored: Vec<(CmdItem, i32, Vec<usize>)> = all_commands
                .iter()
                .filter_map(|item| {
                    fuzzy_match(&item.name, &q).map(|(score, indices)| (item.clone(), score, indices))
                })
                .collect();
            scored.sort_by(|a, b| b.1.cmp(&a.1));
            scored
        }
    });

    let run_cmd_action = move |action: CmdAction| match action {
        CmdAction::Navigate(p) => navigate(p, None),
        CmdAction::ToggleTheme => {
            let next = if theme.get_untracked() == "dark" { "light" } else { "dark" };
            apply_theme(next);
            show_toast(if next == "light" { "Light mode" } else { "Dark mode" });
        }
        CmdAction::OpenEmail => {
            open_external(&format!("https://mail.google.com/mail/?view=cm&to={EMAIL}"));
            if let Some(win) = web_sys::window() {
                let _ = win.navigator().clipboard().write_text(EMAIL);
            }
            show_toast(&format!("Opening Gmail · {EMAIL} copied"));
        }
        CmdAction::CopyEmail => {
            if let Some(win) = web_sys::window() {
                let _ = win.navigator().clipboard().write_text(EMAIL);
                show_toast(&format!("Copied {EMAIL}"));
            }
        }
        CmdAction::OpenUrl(u) => open_external(&u),
        CmdAction::Pulse => {
            if let Some(win) = web_sys::window() {
                let w = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0) as f32;
                let h = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0) as f32;
                ctrl.with_value(|c| c.borrow_mut().pulse(w * 0.65, h * 0.35));
            }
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
        let _ = doc.add_event_listener_with_callback("contextmenu", on_ctx.as_ref().unchecked_ref());
        on_ctx.forget();

        // Click whitespace -> Rust dot-matrix pulse
        let on_click = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
            let skip = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|el| el.closest("a, button, dialog, input, .manga-panel").ok().flatten())
                .is_some();
            if !skip {
                ctrl.with_value(|c| c.borrow_mut().pulse(e.client_x() as f32, e.client_y() as f32));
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
                    let now = win.performance().map(|p| p.now()).unwrap_or(0.0);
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
                        set_cmd_query.set(String::new());
                        set_cmd_idx.set(0);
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
                if let Some(active) = doc.active_element() {
                    let tag = active.tag_name();
                    if tag == "INPUT" || tag == "TEXTAREA" {
                        return;
                    }
                }
                if e.key() == "ArrowDown" || e.key() == "ArrowUp" {
                    e.prevent_default();
                    step_page(if e.key() == "ArrowDown" { "down" } else { "up" });
                }
            }
        });
        let _ = win.add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref());
        on_keydown.forget();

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
        if cur == p {
            if prev != p && entering {
                format!("page is-active {}", if dir == "down" { "is-entering-down" } else { "is-entering-up" })
            } else {
                "page is-active".to_string()
            }
        } else if prev == p && leaving {
            format!("page {}", if dir == "down" { "is-leaving-down" } else { "is-leaving-up" })
        } else {
            "page".to_string()
        }
    };

    view! {
        <canvas class="dot-canvas" id="dotCanvas" aria-hidden="true"></canvas>
        <div class="panels-layer" id="panelsLayer" aria-hidden="true"></div>

        <div class="site">
            <header class="corner-bar">
                <button
                    class="cmd-trigger"
                    type="button"
                    id="openCmdBtn"
                    aria-label="Open menu (Ctrl+K)"
                    title="Menu (Ctrl+K)"
                    on:click=move |_| {
                        set_cmd_query.set(String::new());
                        set_cmd_idx.set(0);
                        open_menu_morph();
                    }
                >
                    <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true">
                        <line x1="4" y1="7" x2="20" y2="7" />
                        <line x1="4" y1="12" x2="20" y2="12" />
                        <line x1="4" y1="17" x2="20" y2="17" />
                    </svg>
                </button>
            </header>

            <nav class="spine-nav" id="spineNav" aria-label="Sections">
                <button
                    class="nav-tab"
                    type="button"
                    data-route="home"
                    aria-current=move || (current_page.get() == PageId::Home).then_some("page")
                    on:click=move |_| navigate(PageId::Home, None)
                >
                    <span class="nav-tick" aria-hidden="true"></span>"Home"
                </button>
                <button
                    class="nav-tab"
                    type="button"
                    data-route="focus"
                    aria-current=move || (current_page.get() == PageId::Focus).then_some("page")
                    on:click=move |_| navigate(PageId::Focus, None)
                >
                    <span class="nav-tick" aria-hidden="true"></span>"Focus"
                </button>
                <button
                    class="nav-tab"
                    type="button"
                    data-route="toolbox"
                    aria-current=move || (current_page.get() == PageId::Toolbox).then_some("page")
                    on:click=move |_| navigate(PageId::Toolbox, None)
                >
                    <span class="nav-tick" aria-hidden="true"></span>"Toolbox"
                </button>
                <button
                    class="nav-tab"
                    type="button"
                    data-route="activity"
                    aria-current=move || (current_page.get() == PageId::Activity).then_some("page")
                    on:click=move |_| navigate(PageId::Activity, None)
                >
                    <span class="nav-tick" aria-hidden="true"></span>"Activity"
                </button>
                <span class="nav-divider" aria-hidden="true"></span>
                <button
                    class="nav-tab is-special"
                    type="button"
                    data-route="portfolio"
                    aria-current=move || (current_page.get() == PageId::Portfolio).then_some("page")
                    on:click=move |_| navigate(PageId::Portfolio, None)
                >
                    <span class="nav-tick" aria-hidden="true"></span>"Portfolio"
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
                                    <h1 class="hero-name">{NAME}</h1>
                                    <span class="hero-handle">{HANDLE}</span>
                                </div>
                                <p class="hero-role">{ROLE}</p>
                                <p class="hero-bio">{BIO}</p>
                                <div class="interest-strip" aria-label="Interests">
                                    {CHIPS.iter().map(|c| view! {
                                        <span class="interest-item" data-tone=c.tone>
                                            <span class="interest-dot" aria-hidden="true"></span>
                                            {c.label}
                                        </span>
                                    }).collect_view()}
                                </div>
                                <p class="lang-strip" aria-label="Spoken languages">
                                    {SPOKEN_LANGUAGES.iter().enumerate().map(|(i, lang)| view! {
                                        <span>{if i > 0 { " · " } else { "" }}</span>
                                        <span class="lang-item">{*lang}</span>
                                    }).collect_view()}
                                </p>
                            </div>
                        </div>
                    </div>
                </section>

                // FOCUS
                <section class=move || page_class(PageId::Focus) data-page="focus" aria-label="What I focus on">
                    <div class="subpage-stack">
                        <div class="subpage-head">
                            <h1 class="subpage-title">"What I focus on"</h1>
                            <p class="subpage-lead">"Three areas I keep returning to across product scoping, UX craft, and systems performance."</p>
                        </div>
                        <div class="focus-list">
                            {FOCUS.iter().map(|f| view! {
                                <article class="focus-row" data-tone=f.tone>
                                    <span class="focus-num">{f.num}</span>
                                    <h2 class="focus-title">{f.title}</h2>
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
                            <h1 class="subpage-title">"My toolbox"</h1>
                            <p class="subpage-lead">"Editors, languages, and frameworks I reach for every day."</p>
                        </div>
                        <div class="toolbox-rows">
                            {TOOLBOX.iter().map(|g| view! {
                                <section class="tool-section">
                                    <h2 class="tool-section-label">{g.title}</h2>
                                    <div class="tool-chips">
                                        {g.items.iter().map(|item| view! {
                                            <span class="tool-chip">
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
                            <h1 class="subpage-title">"Activity"</h1>
                            <p class="subpage-lead">"What I'm listening to, up to, and shipping lately."</p>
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
                                        <div class="cal-cells" id="calCells" role="list" on:mouseleave=move |_| set_cal_readout.set("Hover a day".to_string())>
                                            {CONTRIBUTION_DAYS.iter().map(|opt| match opt {
                                                None => view! { <div class="cal-cell is-empty"></div> }.into_any(),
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
                        <div class="subpage-head">
                            <h1 class="subpage-title">"Portfolio"</h1>
                        </div>
                        <div class="porto-placeholder" role="region" aria-label="Portfolio placeholder">
                            <p class="porto-coming">
                                "Coming soon"<span class="coming-dots" aria-hidden="true"><span>"."</span><span>"."</span><span>"."</span></span>
                            </p>
                        </div>
                    </div>
                </section>
            </main>

            <footer class="footbar">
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
                            let toast_fn = show_toast.clone();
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
                            on:click=move |_| close_menu_morph(None)
                        >
                            "ESC"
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
                "Close · Esc"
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
