//! Checkboxes and radio buttons.

use leptos::html;
use leptos::prelude::*;

use super::error::{FieldError, error_parts};

/// A group of [`Checkbox`]es or [`Radio`]s under a legend, and the group's error.
#[component]
pub fn ChoiceGroup(
    /// What the group asks.
    #[prop(into)]
    legend: String,
    /// The element id of the group, for a link to it from an error.
    #[prop(optional, into)]
    id: Option<String>,
    /// The group's error.
    #[prop(optional)]
    error: Option<FieldError>,
    /// The `data-testid` of the error message.
    #[prop(optional, into)]
    error_testid: String,
    children: Children,
) -> impl IntoView {
    let (invalid, describedby, message) = error_parts(error, error_testid);
    view! {
        <fieldset id=id aria-invalid=invalid aria-describedby=describedby>
            <legend>{legend}</legend>
            {children()}
        </fieldset>
        {message}
    }
}

/// A checkbox with its text beside it, drawn `[ ]` / `[x]`, and its error.
#[component]
pub fn Checkbox(
    /// The form field name; none for a box that no form sends.
    #[prop(optional, into)]
    name: Option<String>,
    /// The value sent when ticked; `on` when absent.
    #[prop(optional, into)]
    value: Option<String>,
    /// Whether the box is ticked: at the start, or, for a state, always.
    #[prop(optional, into)]
    checked: Signal<bool>,
    /// Called with whether a person ticked it. The box then shows what `checked` says, so a
    /// page that does not take the change leaves it as it was.
    #[prop(optional, into)]
    on_change: Option<Callback<(bool,)>>,
    /// Whether the browser asks for a tick before sending.
    #[prop(optional)]
    required: bool,
    /// Whether the box is shown but cannot be changed (and is not sent).
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// The element id of the checkbox.
    #[prop(optional, into)]
    id: Option<String>,
    /// The `data-testid` of the checkbox.
    #[prop(optional, into)]
    testid: Option<String>,
    /// The `data-testid` of the label around it.
    #[prop(optional, into)]
    label_testid: Option<String>,
    /// More classes on the label, after `check`; none when empty.
    #[prop(optional)]
    class: &'static str,
    /// The label's `title`.
    #[prop(optional, into)]
    title: Option<String>,
    /// The field's error.
    #[prop(optional)]
    error: Option<FieldError>,
    /// The `data-testid` of the error message.
    #[prop(optional, into)]
    error_testid: String,
    children: Children,
) -> impl IntoView {
    let (invalid, describedby, message) = error_parts(error, error_testid);
    let class = if class.is_empty() {
        "check".to_owned()
    } else {
        format!("check {class}")
    };
    let element = NodeRef::<html::Input>::new();
    // The attribute only says how the box starts. A change of the state later moves the box
    // itself; the first run does not, so a tick made before WebAssembly ran stays.
    Effect::new(move |ran: Option<()>| {
        let checked = checked.get();
        if let (true, Some(element)) = (
            ran.is_some() || on_change.is_some(),
            element.get_untracked(),
        ) {
            element.set_checked(checked);
        }
    });
    view! {
        <label class=class data-testid=label_testid title=title>
            <input
                type="checkbox"
                id=id
                name=name
                value=value
                checked=move || checked.get()
                node_ref=element
                required=required
                disabled=move || disabled.get()
                data-testid=testid
                aria-invalid=invalid
                aria-describedby=describedby
                on:change=move |event| {
                    if let Some(on_change) = on_change {
                        on_change.run((event_target_checked(&event),));
                        event_target::<web_sys::HtmlInputElement>(&event)
                            .set_checked(checked.get_untracked());
                    }
                }
            />
            <span>{children()}</span>
        </label>
        {message}
    }
}

/// One radio button with its text beside it, drawn `( )` / `(•)`; goes in a [`ChoiceGroup`].
#[component]
pub fn Radio(
    /// The form field name, the same for the whole group.
    #[prop(into)]
    name: String,
    /// The value sent when picked.
    #[prop(into)]
    value: String,
    /// Whether this one starts picked.
    #[prop(optional)]
    checked: bool,
    /// Whether the browser asks for a pick before sending.
    #[prop(optional)]
    required: bool,
    /// The `data-testid` of the radio button.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <label class="check">
            <input
                type="radio"
                name=name
                value=value
                checked=checked
                required=required
                data-testid=testid
            />
            <span>{children()}</span>
        </label>
    }
}
