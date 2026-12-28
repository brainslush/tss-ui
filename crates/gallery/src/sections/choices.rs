//! Dropdowns, checkboxes and radio buttons.

use leptos::prelude::*;
use tss_ui::{Button, ButtonLook, Checkbox, ChoiceGroup, Radio, Select, SelectOption};

use super::{Part, wrong};

#[component]
pub fn Choices() -> impl IntoView {
    view! {
        <Part id="select" name="Select, SelectOption">
            <form class="form">
                <Select label="Sort by" id="sort" name="sort" hint="Applies to the whole list.">
                    <SelectOption value="name">"Name"</SelectOption>
                    <SelectOption value="date" selected=true>
                        "Date, the newest first, then by name"
                    </SelectOption>
                </Select>
                <Select
                    label="With an error"
                    id="select-wrong"
                    name="select-wrong"
                    error=wrong("select-wrong")
                    error_testid="select-wrong-error"
                >
                    <SelectOption value="a">"A"</SelectOption>
                </Select>
                <Select label="Disabled" id="select-disabled" disabled=true>
                    <SelectOption value="a">"A"</SelectOption>
                </Select>
            </form>
            <LiveSelect/>
        </Part>
        <Part id="checkbox" name="Checkbox">
            <form class="form">
                <Checkbox name="off">"Off"</Checkbox>
                <Checkbox name="on" checked=true>
                    "On, with a text long enough to wrap beside its box on a narrow phone"
                </Checkbox>
                <Checkbox name="off-disabled" disabled=true>"Off, disabled"</Checkbox>
                <Checkbox name="on-disabled" checked=true disabled=true>"On, disabled"</Checkbox>
                <Checkbox
                    name="check-wrong"
                    error=wrong("check-wrong")
                    error_testid="check-wrong-error"
                >
                    "With an error"
                </Checkbox>
            </form>
            <LiveCheckbox/>
        </Part>
        <Part id="choice-group" name="ChoiceGroup, Radio">
            <form class="form">
                <ChoiceGroup legend="How often?">
                    <Radio name="often" value="daily" checked=true>"Every day"</Radio>
                    <Radio name="often" value="weekly">"Every week"</Radio>
                </ChoiceGroup>
                <ChoiceGroup
                    legend="With an error"
                    id="group-wrong"
                    error=wrong("group-wrong")
                    error_testid="group-wrong-error"
                >
                    <Checkbox name="mail">"By mail"</Checkbox>
                    <Checkbox name="page">"On the page"</Checkbox>
                </ChoiceGroup>
            </form>
        </Part>
    }
}

/// A dropdown that shows a state: `fast` is refused, `any` becomes `slow`.
#[component]
fn LiveSelect() -> impl IntoView {
    let speed = RwSignal::new("normal".to_owned());
    let changes = RwSignal::new(0_u32);
    let more = RwSignal::new(false);
    let set = move |value: &'static str| move || speed.set(value.to_owned());
    view! {
        <div class="form">
            <Select
                label="Speed"
                id="speed"
                value=speed
                on_change=move |value: String| {
                    changes.update(|n| *n += 1);
                    match value.as_str() {
                        "fast" => {}
                        "any" => speed.set("slow".to_owned()),
                        _ => speed.set(value),
                    }
                }
            >
                <SelectOption value="slow">"Slow"</SelectOption>
                <SelectOption value="normal">"Normal"</SelectOption>
                <SelectOption value="fast">"Fast (refused)"</SelectOption>
                <SelectOption value="any">"Any (becomes slow)"</SelectOption>
                {move || {
                    more.get().then(|| view! { <SelectOption value="late">"Late"</SelectOption> })
                }}
            </Select>
            <div class="form-buttons">
                <Button look=ButtonLook::Quiet on_press=set("normal") testid="speed-normal">
                    "Normal"
                </Button>
                <Button look=ButtonLook::Quiet on_press=set("late") testid="speed-late">
                    "Late"
                </Button>
                <Button
                    look=ButtonLook::Quiet
                    on_press=move || more.update(|more| *more = !*more)
                    testid="speed-more"
                >
                    "Add or remove Late"
                </Button>
            </div>
            <p class="hint">
                "Speed: " <span data-testid="speed-state">{speed}</span> ", changes: "
                <span data-testid="speed-changes">{changes}</span>
            </p>
        </div>
    }
}

/// Two boxes for one state, and one that refuses every change.
#[component]
fn LiveCheckbox() -> impl IntoView {
    let names = RwSignal::new(false);
    let changes = RwSignal::new(0_u32);
    let set = move |on: bool| {
        changes.update(|n| *n += 1);
        names.set(on);
    };
    view! {
        <div class="form">
            <Checkbox checked=names on_change=set testid="names">"Show names"</Checkbox>
            <Checkbox checked=names on_change=set testid="names-too">"The same state"</Checkbox>
            <Checkbox checked=true on_change=|_: bool| () testid="refuses">
                "Refuses every change"
            </Checkbox>
            <p class="hint">
                "Names: " <span data-testid="names-state">{names}</span> ", changes: "
                <span data-testid="names-changes">{changes}</span>
            </p>
        </div>
    }
}
