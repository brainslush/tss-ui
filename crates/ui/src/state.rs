//! The state box.

use leptos::prelude::*;

/// What a [`StateBox`] reports, which sets its colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StateTone {
    /// Closed, past or plain information: muted.
    #[default]
    Neutral,
    /// Open for sign-up: the success colour.
    Open,
    /// Running now: the warning colour.
    Started,
}

/// A small outlined box with a state or a count, such as `open · 4 / 9`.
#[component]
pub fn StateBox(
    /// What the box reports.
    #[prop(optional)]
    tone: StateTone,
    /// The `data-testid` of the box.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <span
            class="state-box"
            class:open=tone == StateTone::Open
            class:started=tone == StateTone::Started
            data-testid=testid
        >
            {children()}
        </span>
    }
}
