//! The slider for a value on a scale.

use leptos::prelude::*;
use leptos::{ev, html};

/// A place on a [`Slider`] that stands out.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderMark {
    /// Where: 0 is the start of the scale, 1 its end. A mark elsewhere is left out.
    pub at: f64,
    /// The class the site gives it its `color` with.
    pub class: String,
}

/// A slider, with marks on its scale. Keys, touch and screen readers are the browser's.
///
/// The slider shows what `value` says: a move that the page does not take jumps back.
#[component]
pub fn Slider(
    /// What it sets.
    #[prop(into)]
    label: String,
    /// The start of the scale.
    min: f64,
    /// The end of the scale.
    max: f64,
    /// The smallest move.
    step: f64,
    /// The value: at the start, or, for a state, always.
    #[prop(into)]
    value: Signal<f64>,
    /// What screen readers read instead of the number.
    #[prop(optional, into)]
    value_text: Option<Signal<String>>,
    /// The marks.
    #[prop(optional, into)]
    marks: Signal<Vec<SliderMark>>,
    /// Called with each value on the way while a person moves it.
    #[prop(optional, into)]
    on_input: Option<Callback<(f64,)>>,
    /// Called after each move by a person once they let go, and after each key, with the value they
    /// chose last, whatever `value` has become meanwhile. Also if it was disabled meanwhile.
    #[prop(optional, into)]
    on_change: Option<Callback<(f64,)>>,
    /// Whether it is shown but cannot be moved.
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// The `data-testid` of the slider.
    #[prop(optional, into)]
    testid: Option<String>,
) -> impl IntoView {
    let element = NodeRef::<html::Input>::new();
    let show_state = move || {
        if let Some(element) = element.get_untracked() {
            element.set_value(&value.get_untracked().to_string());
        }
    };
    // The attribute only says where the thumb starts; this moves it.
    Effect::new(move || {
        element.track();
        value.track();
        show_state();
    });
    let tell = move |told: Option<Callback<(f64,)>>, value: f64| {
        if let Some(told) = told {
            told.run((value,));
            show_state();
        }
    };
    // What a person chose and has not let go yet. The browser's own `change` is not enough: it
    // compares with the value before, so it is silent after a move there and back, and it has the
    // page's value if that changed last.
    let chosen = StoredValue::new(None::<f64>);
    let choose = move |event: ev::Event| {
        if let Ok(value) = event_target_value(&event).parse() {
            chosen.set_value(Some(value));
            tell(on_input, value);
        }
    };
    let let_go = move || {
        if let Some(value) = chosen.try_update_value(Option::take).flatten() {
            tell(on_change, value);
        }
    };
    // On the window, since a finger may let go beside the slider.
    Effect::new(move || {
        let listeners = [
            window_event_listener(ev::pointerup, move |_| let_go()),
            window_event_listener(ev::pointercancel, move |_| let_go()),
        ];
        on_cleanup(move || listeners.into_iter().for_each(WindowListenerHandle::remove));
    });
    let mark = |mark: SliderMark| {
        let style = format!("left:{}%", mark.at * 100.0);
        view! { <i class=mark.class style=style></i> }
    };
    let shown_marks = move || {
        let mut marks = marks.get();
        marks.retain(|mark| (0.0..=1.0).contains(&mark.at));
        marks.into_iter().map(mark).collect_view()
    };
    view! {
        <span class="slider">
            <input
                type="range"
                node_ref=element
                min=min.to_string()
                max=max.to_string()
                step=step.to_string()
                value=value.get_untracked().to_string()
                disabled=move || disabled.get()
                aria-label=label
                aria-valuetext=move || value_text.map(|text| text.get())
                data-testid=testid
                on:input=choose
                on:change=move |_| let_go()
            />
            <span class="slider-marks" aria-hidden="true">
                {shown_marks}
            </span>
        </span>
    }
}
