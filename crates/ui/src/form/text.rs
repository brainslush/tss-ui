//! Text inputs with their label, hint and error.

use leptos::prelude::*;

use super::error::{FieldError, error_parts};

/// What a [`TextField`] takes: the input type and the keyboard a phone shows for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextKind {
    /// Free text.
    #[default]
    Text,
    /// An email address.
    Email,
    /// Digits typed as text, such as a login code or a list of hours: the number keyboard,
    /// without the spin buttons of a number input.
    Digits,
    /// A count from 0 up, with spin buttons.
    Count,
    /// A web address typed as text: the address keyboard, without the browser's own check
    /// of the address.
    Url,
    /// A local date and time.
    DateTime,
}

impl TextKind {
    /// The `type` of the input.
    fn input_type(self) -> &'static str {
        match self {
            Self::Text | Self::Digits | Self::Url => "text",
            Self::Email => "email",
            Self::Count => "number",
            Self::DateTime => "datetime-local",
        }
    }

    /// The `inputmode` of the input, the keyboard a phone shows.
    fn input_mode(self) -> Option<&'static str> {
        match self {
            Self::Digits => Some("numeric"),
            Self::Url => Some("url"),
            Self::Text | Self::Email | Self::Count | Self::DateTime => None,
        }
    }
}

/// A labelled one-line input with an optional hint and its error, as siblings in a `.form`.
#[component]
pub fn TextField(
    /// The visible label.
    #[prop(into)]
    label: String,
    /// The element id, which the label points at.
    #[prop(into)]
    id: String,
    /// The form field name.
    #[prop(into)]
    name: String,
    /// What the input takes.
    #[prop(optional)]
    kind: TextKind,
    /// The value shown.
    #[prop(optional, into)]
    value: Option<String>,
    /// The `autocomplete` of the input.
    #[prop(optional)]
    autocomplete: Option<&'static str>,
    /// Whether the browser asks for a value before sending.
    #[prop(optional)]
    required: bool,
    /// The most characters the input takes.
    #[prop(optional)]
    maxlength: Option<u16>,
    /// The `step` of the input (`"1"` makes a date and time take seconds).
    #[prop(optional)]
    step: Option<&'static str>,
    /// A muted line under the input.
    #[prop(optional, into)]
    hint: Option<String>,
    /// The `data-testid` of the input.
    #[prop(optional, into)]
    testid: Option<String>,
    /// The field's error.
    #[prop(optional)]
    error: Option<FieldError>,
    /// The `data-testid` of the error message.
    #[prop(optional, into)]
    error_testid: String,
) -> impl IntoView {
    let (invalid, describedby, message) = error_parts(error, error_testid);
    view! {
        <label for=id.clone()>{label}</label>
        <input
            id=id
            name=name
            type=kind.input_type()
            inputmode=kind.input_mode()
            min=(kind == TextKind::Count).then_some("0")
            autocomplete=autocomplete
            required=required
            maxlength=maxlength.map(|n| n.to_string())
            step=step
            value=value
            data-testid=testid
            aria-invalid=invalid
            aria-describedby=describedby
        />
        {hint.map(|hint| view! { <small class="hint">{hint}</small> })}
        {message}
    }
}

/// A labelled multi-line input and its error.
#[component]
pub fn TextArea(
    /// The visible label.
    #[prop(into)]
    label: String,
    /// The element id, which the label points at.
    #[prop(into)]
    id: String,
    /// The form field name.
    #[prop(into)]
    name: String,
    /// The visible lines.
    rows: u8,
    /// The text shown.
    #[prop(into)]
    value: String,
    /// The `data-testid` of the textarea.
    #[prop(optional, into)]
    testid: Option<String>,
    /// The field's error.
    #[prop(optional)]
    error: Option<FieldError>,
    /// The `data-testid` of the error message.
    #[prop(optional, into)]
    error_testid: String,
) -> impl IntoView {
    let (invalid, describedby, message) = error_parts(error, error_testid);
    view! {
        <label for=id.clone()>{label}</label>
        <textarea
            id=id
            name=name
            rows=rows.to_string()
            data-testid=testid
            aria-invalid=invalid
            aria-describedby=describedby
        >
            {textarea_content(value)}
        </textarea>
        {message}
    }
}

/// The content of a `<textarea>` on the server, escaped: Leptos leaves it as it is, so a
/// `</textarea>` in the text would end the element and what follows would become HTML.
#[cfg(not(target_arch = "wasm32"))]
fn textarea_content(text: String) -> String {
    if text.contains(['&', '<', '>']) {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    } else {
        text
    }
}

/// The content of a `<textarea>` in the browser, where it is set as text, not as HTML.
#[cfg(target_arch = "wasm32")]
fn textarea_content(text: String) -> String {
    text
}
