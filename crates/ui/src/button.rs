//! Buttons, and links drawn as buttons.

use leptos::prelude::*;

/// How a [`LinkButton`] is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkLook {
    /// Outlined in the accent colour: the main action.
    #[default]
    Accent,
    /// Outlined in the border colour, in the text colour: a side action.
    Quiet,
    /// `[ Take ]`, no box: the action repeated on every row of a list. It has one size.
    Row,
}

/// How big a [`Button`] or a [`LinkButton`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    /// As tall as a form button: the main action of a page.
    #[default]
    Regular,
    /// One text line tall: actions in a header, such as "Close".
    Compact,
}

/// A link drawn as a button.
#[component]
pub fn LinkButton(
    /// Where the link goes.
    #[prop(into)]
    href: String,
    /// How it is drawn.
    #[prop(optional)]
    look: LinkLook,
    /// How big it is.
    #[prop(optional)]
    size: ButtonSize,
    /// The `data-testid` of the link.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    let class = match (look, size) {
        (LinkLook::Accent, ButtonSize::Regular) => "button",
        (LinkLook::Quiet, ButtonSize::Regular) => "button quiet",
        (LinkLook::Accent, ButtonSize::Compact) => "button compact",
        (LinkLook::Quiet, ButtonSize::Compact) => "button compact quiet",
        (LinkLook::Row, _) => "row-action",
    };
    view! {
        <a class=class href=href data-testid=testid>
            {children()}
        </a>
    }
}

/// How a [`Button`] is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonLook {
    /// Outlined in the accent colour.
    #[default]
    Plain,
    /// Filled: the one action that ends a form for good (close, save changes).
    Fill,
    /// Outlined in the border colour, in the text colour: a side action (Log out).
    Quiet,
    /// `[ Take ]`, no box: the action repeated on every row of a list. It has one size.
    Row,
    /// Only a symbol, no box: play, close. It has one size and needs a `label`.
    Symbol,
}

/// The class of a button; `None` for the plain one, which needs none.
fn button_class(look: ButtonLook, size: ButtonSize, pressed: bool) -> Option<String> {
    let looks: &[&str] = match (look, size) {
        (ButtonLook::Plain, ButtonSize::Regular) => &[],
        (ButtonLook::Plain, ButtonSize::Compact) => &["compact"],
        (ButtonLook::Fill, ButtonSize::Regular) => &["fill"],
        (ButtonLook::Fill, ButtonSize::Compact) => &["compact", "fill"],
        (ButtonLook::Quiet, ButtonSize::Regular) => &["quiet"],
        (ButtonLook::Quiet, ButtonSize::Compact) => &["compact", "quiet"],
        (ButtonLook::Row, _) => &["row-action"],
        (ButtonLook::Symbol, _) => &["symbol"],
    };
    let classes: Vec<_> = looks
        .iter()
        .copied()
        .chain(pressed.then_some("pressed"))
        .collect();
    (!classes.is_empty()).then(|| classes.join(" "))
}

/// A button. It sends its form, or, with `on_press`, acts in the browser and sends none.
#[component]
pub fn Button(
    /// How the button is drawn.
    #[prop(optional)]
    look: ButtonLook,
    /// How big it is.
    #[prop(optional)]
    size: ButtonSize,
    /// What a click does, instead of sending the form.
    #[prop(optional, into)]
    on_press: Option<Callback<()>>,
    /// Whether it cannot be used now.
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// For a button that stays on until the next click, such as "follow": whether it is on.
    #[prop(optional, into)]
    pressed: Option<Signal<bool>>,
    /// For a button that opens a part of the page: whether that is open.
    #[prop(optional, into)]
    expanded: Option<Signal<bool>>,
    /// The field name sent with the button, to tell two buttons of a form apart.
    #[prop(optional)]
    name: Option<&'static str>,
    /// The value sent under `name`.
    #[prop(optional)]
    value: Option<&'static str>,
    /// Where the form goes when this button sends it, instead of the form's `action`.
    #[prop(optional, into)]
    formaction: Option<String>,
    /// The `id` of the form this button sends, when the button is outside it.
    #[prop(optional)]
    form: Option<&'static str>,
    /// What screen readers read instead of the text, when the text is shortened or a symbol.
    #[prop(optional, into)]
    label: Option<Signal<String>>,
    /// The `data-testid` of the button.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    debug_assert!(
        look != ButtonLook::Symbol || label.is_some(),
        "a symbol says nothing to a screen reader: give the button a label"
    );
    let is_pressed = move || pressed.map(|pressed| pressed.get());
    let class = move || button_class(look, size, is_pressed().unwrap_or_default());
    let button = view! {
        <button
            type=if on_press.is_some() { "button" } else { "submit" }
            name=name
            value=value
            formaction=formaction
            form=form
            disabled=move || disabled.get()
            aria-pressed=move || is_pressed().map(|on| if on { "true" } else { "false" })
            aria-expanded=move || {
                expanded.map(|open| if open.get() { "true" } else { "false" })
            }
            aria-label=move || label.map(|label| label.get())
            data-testid=testid
            on:click=move |_| {
                if let Some(on_press) = on_press {
                    on_press.run(());
                }
            }
        >
            {children()}
        </button>
    };
    // Leptos writes `class=""` for a class without a value, so a button that never has one
    // gets no attribute at all.
    if pressed.is_some() || button_class(look, size, false).is_some() {
        button
            .add_any_attr(leptos::tachys::html::class::class(class))
            .into_any()
    } else {
        button.into_any()
    }
}
