//! What the server sends for the props that follow a state.

use leptos::prelude::*;
use tss_ui::{
    Button, ButtonLook, ButtonSize, Checkbox, LinkButton, LinkLook, Select, SelectOption,
};

/// The server's HTML of a view.
fn html<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    Owner::new().with(|| view().into_view().to_html())
}

/// Asserts that `html` holds each of `parts`.
#[track_caller]
fn assert_has(html: &str, parts: &[&str]) {
    for part in parts {
        assert!(html.contains(part), "no {part} in {html}");
    }
}

#[test]
fn the_action_of_a_row_has_its_own_look_and_one_size() {
    let button =
        html(|| view! { <Button look=ButtonLook::Row size=ButtonSize::Compact>"Take"</Button> });
    assert_has(&button, &[r#"class="row-action""#]);
    let link = html(|| {
        view! { <LinkButton href="/" look=LinkLook::Row size=ButtonSize::Compact>"Take"</LinkButton> }
    });
    assert_has(&link, &[r#"class="row-action""#]);
}

#[test]
fn a_button_can_be_small() {
    let plain = html(|| view! { <Button size=ButtonSize::Compact>"Go"</Button> });
    assert_has(&plain, &[r#"class="compact""#]);
    let quiet = html(|| {
        view! { <Button look=ButtonLook::Quiet size=ButtonSize::Compact>"Go"</Button> }
    });
    assert_has(&quiet, &[r#"class="compact quiet""#]);
}

#[test]
fn a_button_that_acts_itself_sends_no_form() {
    let html = html(|| view! { <Button on_press=|| ()>"Play"</Button> });
    assert_has(&html, &[r#"type="button""#]);
}

#[test]
fn a_button_that_stays_on_says_so() {
    let on = html(|| view! { <Button look=ButtonLook::Quiet pressed=true>"Follow"</Button> });
    assert_has(&on, &[r#"aria-pressed="true""#, r#"class="quiet pressed""#]);
    let off = html(|| view! { <Button pressed=RwSignal::new(false)>"Follow"</Button> });
    assert_has(&off, &[r#"aria-pressed="false""#]);
    assert!(!off.contains(r#"class="pressed"#), "{off}");
}

#[test]
fn a_disabled_button_is_disabled_from_the_start() {
    let html = html(
        || view! { <Button disabled=RwSignal::new(true) label=RwSignal::new("Play".to_owned())>"▶"</Button> },
    );
    assert_has(&html, &[" disabled", r#"aria-label="Play""#]);
}

#[test]
fn a_control_that_no_form_sends_needs_no_name() {
    let html = html(|| {
        view! {
            <Checkbox checked=RwSignal::new(true)>"On"</Checkbox>
            <Select label="Pick" value="a">
                <SelectOption value="a">"A"</SelectOption>
            </Select>
        }
    });
    assert!(!html.contains(" name="), "{html}");
    assert_has(&html, &[r#"<input type="checkbox" checked>"#]);
}

#[test]
fn the_state_of_a_dropdown_picks_its_option_and_no_other_dropdowns() {
    let html = html(|| {
        view! {
            <Select label="Live" value=RwSignal::new("b".to_owned()) disabled=true>
                <SelectOption value="a" selected=true>"A"</SelectOption>
                <SelectOption value="b">"B"</SelectOption>
            </Select>
            <Select label="Fixed" name="fixed">
                <SelectOption value="a" selected=true>"A"</SelectOption>
                <SelectOption value="b">"B"</SelectOption>
            </Select>
        }
    });
    let (live, fixed) = html.split_once("</select>").unwrap();
    assert_has(
        live,
        &[
            r#"<option value="a">"#,
            r#"<option value="b" selected>"#,
            " disabled",
        ],
    );
    assert_has(
        fixed,
        &[r#"<option value="a" selected>"#, r#"<option value="b">"#],
    );
}
