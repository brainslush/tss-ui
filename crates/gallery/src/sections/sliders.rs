//! The slider.

use leptos::prelude::*;
use tss_ui::{Button, ButtonLook, Slider, SliderMark};

use super::Part;

#[component]
pub fn Sliders() -> impl IntoView {
    let value = RwSignal::new(250.0);
    let inputs = RwSignal::new(0_u32);
    let changes = RwSignal::new(0_u32);
    let refused = RwSignal::new(0_u32);
    let clock = RwSignal::new(0.0);
    let let_go = RwSignal::new(None);
    let marks = [
        (0.0, "hint"),
        (0.5, "error"),
        (0.52, "error"),
        (1.0, "hint"),
    ];
    let marks = marks.map(|(at, class)| SliderMark {
        at,
        class: class.to_owned(),
    });
    view! {
        <Part id="slider" name="Slider">
            <Slider
                label="Time"
                min=0.0
                max=1000.0
                step=1.0
                value=value
                value_text=Signal::derive(move || format!("{} of 1000", value.get()))
                marks=marks.to_vec()
                on_input=move |to: f64| {
                    value.set(to);
                    inputs.update(|n| *n += 1);
                }
                on_change=move |to: f64| {
                    value.set(to);
                    changes.update(|n| *n += 1);
                }
                testid="time"
            />
            <p class="hint">
                "Value: " <span data-testid="time-value">{value}</span></p>
            <p class="hint">
                "Moved: "
                <span data-testid="time-inputs">{inputs}</span> ", let go: "
                <span data-testid="time-changes">{changes}</span>
            </p>
            <Slider
                label="Refuses every move"
                min=0.0
                max=10.0
                step=1.0
                value=5.0
                on_change=move |_: f64| refused.update(|n| *n += 1)
                testid="time-refuses"
            />
            <p class="hint">"Refused: " <span data-testid="time-refused">{refused}</span></p>
            <Slider
                label="Disabled"
                min=0.0
                max=10.0
                step=1.0
                value=5.0
                on_change=move |_: f64| refused.update(|n| *n += 1)
                disabled=true
                testid="time-disabled"
            />
            <Slider
                label="Moved by the page too"
                min=0.0
                max=100.0
                step=1.0
                value=clock
                on_change=move |to: f64| let_go.set(Some(to))
                testid="time-runs"
            />
            <Button
                look=ButtonLook::Quiet
                testid="time-tick"
                on_press=move || clock.update(|t| *t += 1.0)
            >
                "One further"
            </Button>
            <p class="hint">"Let go at: " <span data-testid="time-let-go">{let_go}</span></p>
            <Slider label="No length" min=3.0 max=3.0 step=1.0 value=3.0 testid="time-short"/>
        </Part>
    }
}
