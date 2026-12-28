//! A page rendered on the server: how the components are before, or without, WebAssembly, and
//! after it took over. `mise run e2e` serves it as `/static.html` and `/hydrated.html`.

mod page;

/// Prints the page; with the argument `script` it loads the script that takes it over.
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use leptos::prelude::*;

    let body = Owner::new().with(|| page::Page().into_view().to_html());
    let script = if std::env::args().nth(1).as_deref() == Some("script") {
        "<script type=\"module\">import start from \"/server_page.js\"; \
         await start({ module_or_path: \"/server_page_bg.wasm\" }); \
         document.documentElement.dataset.ready = \"\";</script>"
    } else {
        ""
    };
    println!(
        "<!doctype html><html lang=\"en\" class=\"scheme-a\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>tss-ui from the server</title><style>{}</style>{script}</head>\
         <body>{body}</body></html>",
        tss_ui_assets::CSS
    );
}

/// Takes the page over.
#[cfg(target_arch = "wasm32")]
fn main() {
    leptos::mount::hydrate_body(page::Page);
}
