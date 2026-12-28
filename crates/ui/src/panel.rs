//! The panel: a box with a title.

use leptos::prelude::*;

use crate::heading::{Heading, heading_title};

/// A titled panel; its title is the page heading unless `heading` says otherwise. With
/// `right` (a back link, say), the title is a title line ending in it.
#[component]
pub fn Panel(
    #[prop(into)] title: String,
    #[prop(optional)] heading: Heading,
    /// The `data-testid` of the title, when it is the page heading.
    #[prop(optional_no_strip)]
    testid: Option<&'static str>,
    /// What stands at the right end of the title.
    #[prop(optional_no_strip)]
    right: Option<AnyView>,
    children: Children,
) -> impl IntoView {
    let title = heading_title(heading, title, testid.map(str::to_owned));
    let title = match right {
        Some(right) => view! {
            <div class="title-line">
                {title}
                <span class="title-rule" aria-hidden="true"></span>
                {right}
            </div>
        }
        .into_any(),
        None => title,
    };
    view! {
        <section class="panel">
            {title}
            <div class="panel-body prose">{children()}</div>
        </section>
    }
}
