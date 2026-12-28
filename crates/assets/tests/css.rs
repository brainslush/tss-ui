//! The stylesheet is complete in itself.

use std::collections::BTreeSet;

use tss_ui_assets::{CSS, FONTS};

/// Every text in `CSS` that starts after `start` and ends before a character `ends` accepts.
fn after<'a>(start: &'a str, ends: impl Fn(char) -> bool + Copy + 'a) -> BTreeSet<&'a str> {
    CSS.split(start)
        .skip(1)
        .map(|rest| rest.split(ends).next().unwrap_or_default())
        .collect()
}

#[test]
fn every_custom_property_used_is_defined() {
    let used = after("var(", |c| c == ')' || c == ',');
    assert!(!used.is_empty(), "the stylesheet uses no custom property");
    let missing: Vec<_> = used
        .into_iter()
        .filter(|name| {
            !CSS.lines()
                .any(|line| line.trim_start().starts_with(&format!("{name}:")))
        })
        .collect();
    assert!(missing.is_empty(), "not defined: {missing:?}");
}

#[test]
fn every_font_the_css_asks_for_is_shipped() {
    let asked = after("url(\"/fonts/", |c| c == '"');
    let shipped: BTreeSet<_> = FONTS.iter().map(|font| font.file).collect();
    assert!(!asked.is_empty(), "the stylesheet asks for no font");
    assert_eq!(asked, shipped);
    for font in FONTS {
        assert!(
            font.bytes.starts_with(b"wOF2"),
            "{} is no WOFF2 file",
            font.file
        );
    }
}
