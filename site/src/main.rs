//! The browser app: run with trunk (just serve, just pages).

mod app;
mod runs;

fn main() {
    console_error_panic_hook::set_once();
    xetal_libraries_site::store::install();
    // []TS reads the browser's clock (JavaScript's Date): without it the
    // host has none and Dates' t_oday is error[no-clock].
    xetal_clock::install(std::sync::Arc::new(xetal_webclock::Browser));
    yew::Renderer::<app::App>::new().render();
}
