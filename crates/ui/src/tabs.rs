//! Rows of folder tabs.

use leptos::prelude::*;

/// A row of folder tabs: a line runs under the row and the current [`TabLink`] breaks it.
#[component]
pub fn TabRow(
    /// What the row navigates, for screen readers.
    #[prop(into)]
    label: String,
    /// A class that tunes this row, added to `tabs`.
    #[prop(optional)]
    class: Option<&'static str>,
    /// The `data-testid` of the row.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    let class = class.map_or_else(|| "tabs".to_owned(), |extra| format!("tabs {extra}"));
    view! {
        <nav class=class aria-label=label data-testid=testid>
            {children()}
        </nav>
    }
}

/// One tab of a [`TabRow`].
#[component]
pub fn TabLink(
    /// Where the tab goes.
    #[prop(into)]
    href: String,
    /// Whether this is the page shown.
    current: bool,
    /// The `data-testid` of the tab.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <a href=href data-testid=testid aria-current=current.then_some("page")>
            {children()}
        </a>
    }
}
