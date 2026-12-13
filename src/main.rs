mod app;
mod data;
mod dot_field;
mod icons;
mod motion;
mod playground;
mod presence;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
