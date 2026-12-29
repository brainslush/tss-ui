//! What the server sends for a slider.

use leptos::prelude::*;
use tss_ui::{Slider, SliderMark};

/// The server's HTML of a view.
fn html<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    Owner::new().with(|| view().into_view().to_html())
}

fn marked(at: &[f64]) -> String {
    let mark = |at: &f64| SliderMark {
        at: *at,
        class: "west".to_owned(),
    };
    let marks: Vec<_> = at.iter().map(mark).collect();
    html(move || {
        view! { <Slider label="Time" min=0.0 max=10.0 step=1.0 value=5.0 marks=marks/> }
    })
}

#[test]
fn a_slider_has_a_name_and_a_text() {
    let html = html(|| {
        view! {
            <Slider
                label="Time"
                min=60.0
                max=600.0
                step=0.5
                value=RwSignal::new(90.5)
                value_text="1:30 of 10:00"
                disabled=true
            />
        }
    });
    for part in [
        r#"type="range""#,
        r#"aria-label="Time""#,
        r#"aria-valuetext="1:30 of 10:00""#,
        r#"min="60""#,
        r#"max="600""#,
        r#"step="0.5""#,
        r#"value="90.5""#,
        " disabled",
    ] {
        assert!(html.contains(part), "no {part} in {html}");
    }
}

#[test]
fn a_mark_stands_at_its_share() {
    let html = marked(&[0.0, 0.5, 1.0]);
    let (_, marks) = html.split_once(r#"aria-hidden="true""#).unwrap();
    for left in ["left:0%", "left:50%", "left:100%"] {
        assert!(marks.contains(left), "no {left} in {html}");
    }
    assert_eq!(marks.matches(r#"class="west""#).count(), 3, "{html}");
}

#[test]
fn a_mark_off_the_slider_is_left_out() {
    let html = marked(&[-0.1, 1.1, f64::NAN, f64::INFINITY]);
    assert!(!html.contains("west"), "{html}");
}
