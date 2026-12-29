//! The page around the sections.

use leptos::prelude::*;
use tss_ui::{TabLink, TabRow};

use crate::scheme::Scheme;
use crate::sections;

/// The whole gallery.
#[component]
pub fn Gallery() -> impl IntoView {
    let scheme = Scheme::of_search(&window().location().search().unwrap_or_default());
    if let Some(html) = document().document_element() {
        html.set_class_name(scheme.class());
    }
    view! {
        <style>{tss_ui_assets::CSS}</style>
        <main class="main">
            <h1>"tss-ui gallery"</h1>
            <TabRow label="Colour schemes" testid="schemes">
                <TabLink href="/?scheme=a" current=scheme == Scheme::A>"Scheme a"</TabLink>
                <TabLink href="/?scheme=b" current=scheme == Scheme::B>"Scheme b"</TabLink>
                <TabLink href="/?scheme=c" current=scheme == Scheme::C>"Scheme c"</TabLink>
            </TabRow>
            <sections::Buttons/>
            <sections::Menus/>
            <sections::Titles/>
            <sections::Tabs/>
            <sections::Fields/>
            <sections::Choices/>
            <sections::Sliders/>
            <sections::Lists/>
        </main>
    }
}
