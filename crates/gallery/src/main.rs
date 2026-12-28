//! The gallery: every component of `tss_ui` in every colour scheme.

#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(target_arch = "wasm32")]
mod scheme;
#[cfg(target_arch = "wasm32")]
mod sections;

#[cfg(target_arch = "wasm32")]
fn main() {
    leptos::mount::mount_to_body(page::Gallery);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}
