//! Buttons and links drawn as buttons.

use leptos::prelude::*;
use tss_ui::{Button, ButtonLook, ButtonSize, LinkButton, LinkLook, TextField};

use super::Part;

#[component]
pub fn Buttons() -> impl IntoView {
    view! {
        <Part id="button" name="Button">
            <form class="form-buttons">
                <Button>"Save"</Button>
                <Button look=ButtonLook::Fill>"Close for good"</Button>
                <Button look=ButtonLook::Quiet>"Benachrichtigungen heute ändern"</Button>
                <Button look=ButtonLook::Row>"Take"</Button>
                <Button size=ButtonSize::Compact>"Small"</Button>
                <Button look=ButtonLook::Quiet size=ButtonSize::Compact>"Small aside"</Button>
                <Button look=ButtonLook::Fill size=ButtonSize::Compact>"Small, for good"</Button>
                <Button disabled=true>"Disabled"</Button>
                <Button look=ButtonLook::Fill disabled=true>"Disabled"</Button>
                <Button look=ButtonLook::Quiet pressed=true>"Follows"</Button>
                <Button look=ButtonLook::Quiet pressed=false>"Does not follow"</Button>
                <Button look=ButtonLook::Quiet size=ButtonSize::Compact pressed=true>
                    "Small, follows"
                </Button>
                <Button look=ButtonLook::Fill pressed=true>"Filled, follows"</Button>
            </form>
            <LiveButtons/>
            <Symbols/>
        </Part>
        <Part id="link-button" name="LinkButton">
            <p class="form-buttons">
                <LinkButton href="#link-button">"Go"</LinkButton>
                <LinkButton href="#link-button" look=LinkLook::Quiet>"Aside"</LinkButton>
                <LinkButton href="#link-button" look=LinkLook::Row>"Take"</LinkButton>
            </p>
            <p class="form-buttons">
                <LinkButton href="#link-button" size=ButtonSize::Compact>"Small"</LinkButton>
                <LinkButton href="#link-button" look=LinkLook::Quiet size=ButtonSize::Compact>
                    "Small aside"
                </LinkButton>
            </p>
        </Part>
    }
}

/// Buttons that are only a symbol: one that changes with its state, one that opens a part.
#[component]
fn Symbols() -> impl IntoView {
    let plays = RwSignal::new(false);
    let open = RwSignal::new(false);
    let name = move || if plays.get() { "Pause" } else { "Play" }.to_owned();
    let shape = move || {
        if plays.get() {
            "M3 2h4v12H3zM9 2h4v12H9z"
        } else {
            "M3 1.5L14 8L3 14.5z"
        }
    };
    view! {
        <div class="form-buttons">
            <Button
                look=ButtonLook::Symbol
                label=Signal::derive(name)
                on_press=move || plays.update(|on| *on = !*on)
                testid="symbol-play"
            >
                <svg viewBox="0 0 16 16" aria-hidden="true">
                    <path d=shape></path>
                </svg>
            </Button>
            <Button
                look=ButtonLook::Symbol
                label="Details"
                expanded=open
                on_press=move || open.update(|on| *on = !*on)
                testid="symbol-open"
            >
                {move || if open.get() { "▾" } else { "▸" }}
            </Button>
            <Button look=ButtonLook::Symbol label="Remove" disabled=true>"✕"</Button>
        </div>
        <Show when=move || open.get()>
            <p class="hint" data-testid="symbol-part">"These are the details."</p>
        </Show>
    }
}

/// Buttons that act in the browser, inside a form that counts how often it was sent.
#[component]
fn LiveButtons() -> impl IntoView {
    let playing = RwSignal::new(false);
    let presses = RwSignal::new(0_u32);
    let sent = RwSignal::new(0_u32);
    let locked = RwSignal::new(true);
    let play = move || {
        playing.update(|on| *on = !*on);
        presses.update(|n| *n += 1);
    };
    view! {
        <form
            class="form"
            data-testid="live-form"
            on:submit=move |event| {
                event.prevent_default();
                sent.update(|n| *n += 1);
            }
        >
            <TextField label="Press Enter here" id="live-text" name="live-text"/>
            <div class="form-buttons">
                <Button
                    on_press=play
                    pressed=playing
                    label=Signal::derive(move || {
                        if playing.get() { "Pause" } else { "Play" }.to_owned()
                    })
                    testid="play"
                >
                    {move || if playing.get() { "❚❚" } else { "▶" }}
                </Button>
                <Button
                    look=ButtonLook::Quiet
                    on_press=move || presses.update(|n| *n += 1)
                    disabled=locked
                    testid="locked"
                >
                    "Press"
                </Button>
                <Button
                    look=ButtonLook::Quiet
                    on_press=move || locked.set(false)
                    testid="unlock"
                >
                    "Unlock"
                </Button>
                <Button testid="send">"Send"</Button>
            </div>
            <p class="hint">
                "Pressed: " <span data-testid="presses">{presses}</span> ", sent: "
                <span data-testid="sent">{sent}</span>
            </p>
        </form>
    }
}
