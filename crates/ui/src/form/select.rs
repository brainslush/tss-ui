//! The dropdown for choosing a value.

use leptos::context::Provider;
use leptos::html;
use leptos::prelude::*;

use super::error::{FieldError, error_parts};

/// What a [`Select`] tells its [`SelectOption`]s.
#[derive(Clone, Copy)]
struct Picked {
    /// The value the state names; `None` when each option says itself whether it is picked.
    value: Option<Signal<String>>,
    /// Counts the options that came or went.
    options: RwSignal<u32>,
}

/// A dropdown of [`SelectOption`]s with its label, an optional hint and its error.
///
/// Without `id` the label is not shown but read to screen readers, for a dropdown whose row
/// already says what it picks (the role of a person in a list of people).
///
/// `value` names the picked option, at the start or, for a state, whenever it changes. With
/// `on_change` the page is told what a person picked, and the box shows what `value` says, so a
/// page that does not take the change leaves it as it was. In the browser a value that no
/// option has shows an empty box; the server's HTML shows the first option until then.
#[component]
pub fn Select(
    /// The label: shown when the select has an `id`, else its `aria-label`.
    #[prop(into)]
    label: String,
    /// The element id, which the label points at.
    #[prop(optional, into)]
    id: Option<String>,
    /// The form field name; none for a dropdown that no form sends.
    #[prop(optional, into)]
    name: Option<String>,
    /// The value of the picked option. Without it the options' own `selected` counts.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    /// Called with the value a person picked.
    #[prop(optional, into)]
    on_change: Option<Callback<(String,)>>,
    /// Whether the dropdown is shown but cannot be changed (and is not sent).
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// A muted line under the select.
    #[prop(optional, into)]
    hint: Option<String>,
    /// The `data-testid` of the select.
    #[prop(optional, into)]
    testid: Option<String>,
    /// The field's error.
    #[prop(optional)]
    error: Option<FieldError>,
    /// The `data-testid` of the error message.
    #[prop(optional, into)]
    error_testid: String,
    children: Children,
) -> impl IntoView {
    let (invalid, describedby, message) = error_parts(error, error_testid);
    let (shown, aria_label) = match &id {
        Some(id) => (Some(view! { <label for=id.clone()>{label}</label> }), None),
        None => (None, Some(label)),
    };
    let element = NodeRef::<html::Select>::new();
    let options = RwSignal::new(0);
    // Shows what the state says. The browser picks an option of its own whenever one comes or
    // goes, so this runs then too.
    let show_state = move || {
        if let (Some(value), Some(element)) = (value, element.get_untracked()) {
            element.set_value(&value.get_untracked());
        }
    };
    Effect::new(move || {
        options.track();
        element.track();
        if let Some(value) = value {
            value.track();
        }
        show_state();
    });
    view! {
        {shown}
        <select
            node_ref=element
            id=id
            name=name
            disabled=move || disabled.get()
            aria-label=aria_label
            data-testid=testid
            aria-invalid=invalid
            aria-describedby=describedby
            on:change=move |event| {
                if let Some(on_change) = on_change {
                    on_change.run((event_target_value(&event),));
                    show_state();
                }
            }
        >
            <Provider value=Picked { value, options }>{children()}</Provider>
        </select>
        {hint.map(|hint| view! { <small class="hint">{hint}</small> })}
        {message}
    }
}

/// One choice of a [`Select`].
#[component]
pub fn SelectOption(
    /// The value sent.
    #[prop(into)]
    value: String,
    /// Whether the choice is picked, in a [`Select`] without a `value`.
    #[prop(optional)]
    selected: bool,
    children: Children,
) -> impl IntoView {
    // Asked when the option is drawn, not here: a page may build its options before the
    // `Select` that holds them. It tracks nothing, so it runs once per option.
    let is_selected = {
        let value = value.clone();
        move || {
            let Some(Picked {
                value: picked,
                options,
            }) = use_context::<Picked>()
            else {
                return selected;
            };
            options.update(|n| *n = n.wrapping_add(1));
            on_cleanup(move || {
                options.try_update(|n| *n = n.wrapping_add(1));
            });
            picked.map_or(selected, |picked| {
                picked.with_untracked(|picked| *picked == value)
            })
        }
    };
    view! {
        <option value=value selected=is_selected>
            {children()}
        </option>
    }
}
