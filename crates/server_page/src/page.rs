//! What both sides render.

use leptos::prelude::*;
use tss_ui::{Button, Checkbox, Heading, Menu, Panel, Select, SelectOption, TextArea, TextField};

/// The page.
#[component]
pub fn Page() -> impl IntoView {
    let speed = RwSignal::new("b".to_owned());
    // Built before their dropdown, as a page does that maps a list of its own.
    let speeds = ["a", "b"]
        .map(|value| view! { <SelectOption value=value>{value}</SelectOption> })
        .collect_view();
    view! {
        <main class="main">
            <Menu label="Jump to" testid="menu">
                {(1..=40)
                    .map(|n| view! { <a href="#end">{format!("Entry {n}")}</a> })
                    .collect_view()}
            </Menu>
            <Panel title="From the server">
                <form class="form" action="/static.html">
                    <TextField label="Text" id="text" name="text"/>
                    <TextArea label="Lines" id="lines" name="lines" rows=3 value="a < b"/>
                    <Select label="Pick" id="pick" name="pick" value="b">
                        <SelectOption value="a">"A"</SelectOption>
                        <SelectOption value="b">"B"</SelectOption>
                    </Select>
                    <Checkbox name="sure">"Sure"</Checkbox>
                    <Button>"Send"</Button>
                </form>
                <Select
                    label="Speed"
                    id="speed"
                    value=speed
                    on_change=move |value: String| speed.set(value)
                >
                    {speeds}
                </Select>
            </Panel>
            <Panel title="The end" heading=Heading::Section>
                <p id="end">"Nothing more."</p>
            </Panel>
        </main>
    }
}
