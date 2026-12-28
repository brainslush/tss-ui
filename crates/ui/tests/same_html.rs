//! A site that only uses fixed values gets the HTML it always got.
//!
//! The files in `tests/html` were recorded once, from the code these components come from.
//! They change only when a component is meant to give other HTML for the same call.

use std::collections::BTreeSet;
use std::path::PathBuf;

mod cases;

mod lib_under_test {
    pub use tss_ui::*;
}

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/html")
}

#[test]
fn fixed_values_give_the_recorded_html() {
    for (name, html) in cases::all() {
        let recorded = std::fs::read_to_string(folder().join(format!("{name}.html"))).unwrap();
        assert_eq!(html, recorded, "{name}");
    }
}

/// Leptos does not escape the content of a `<textarea>` on the server.
#[test]
fn text_in_a_text_area_cannot_break_out_of_it() {
    let html = cases::text_area_with("a & b</textarea><script>");
    assert!(
        html.contains(">a &amp; b&lt;/textarea&gt;&lt;script&gt;</textarea>"),
        "{html}"
    );
}

#[test]
fn every_recorded_file_has_a_case() {
    let files: BTreeSet<_> = std::fs::read_dir(folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    let cases: BTreeSet<_> = cases::all()
        .into_iter()
        .map(|(name, _)| format!("{name}.html"))
        .collect();
    assert_eq!(files, cases);
}
