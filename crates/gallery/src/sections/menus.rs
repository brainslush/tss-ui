//! The menu.

use leptos::prelude::*;
use tss_ui::{Button, Menu};

use super::Part;

#[component]
pub fn Menus() -> impl IntoView {
    let picked = RwSignal::new(0_u32);
    let entries = (1..=40)
        .map(|n| {
            view! {
                <Button on_press=move || picked.set(n) testid=format!("entry-{n}")>
                    {format!("Entry {n}")}
                </Button>
            }
        })
        .collect_view();
    view! {
        <Part id="menu" name="Menu">
            <div class="form-buttons">
                <Menu label="Jump to" testid="long-menu">
                    {entries}
                </Menu>
                <Menu label="Hauptserver mit einem sehr langen Namen" testid="short-menu">
                    <a href="#menu" aria-current="page">"Hauptserver mit einem sehr langen Namen"</a>
                    <a href="#menu">"Testserver"</a>
                </Menu>
            </div>
            <p class="hint">"Picked: " <span data-testid="picked">{picked}</span></p>
        </Part>
    }
}
