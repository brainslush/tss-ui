//! Every class a component sets is styled.

use std::collections::BTreeSet;
use std::path::PathBuf;

use leptos::prelude::*;
use tss_ui::{Button, ButtonLook, ButtonSize, Menu, Slider};
use tss_ui_assets::CSS;

/// Classes that are not styled here, and why.
const WITHOUT_A_RULE: &[&str] = &[
    // The class a site gives a list for its columns, a checkbox or a cell; made up in the cases.
    "things", "wide", "count",
];

/// The stylesheet without comments and without what `:not(...)` excludes: a class named only
/// there has no look of its own.
fn selectors() -> String {
    let mut css = String::new();
    let mut rest = CSS;
    while let Some(start) = rest.find("/*") {
        css.push_str(&rest[..start]);
        rest = rest[start..]
            .split_once("*/")
            .map_or("", |(_, after)| after);
    }
    css.push_str(rest);
    while let Some(start) = css.find(":not(") {
        let mut depth = 0;
        let end = css[start..]
            .char_indices()
            .find(|(_, c)| {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                *c == ')' && depth == 0
            })
            .map_or(css.len(), |(at, _)| start + at + 1);
        css.replace_range(start..end, "");
    }
    css
}

/// The looks that the recorded HTML does not have.
fn new_looks() -> String {
    Owner::new().with(|| {
        view! {
            <Button look=ButtonLook::Row>"Take"</Button>
            <Button size=ButtonSize::Compact pressed=true>"Follow"</Button>
            <Button look=ButtonLook::Symbol label="Play">"▶"</Button>
            <Slider label="Time" min=0.0 max=1.0 step=1.0 value=0.0/>
            <Menu label="Jump to">"entries"</Menu>
        }
        .into_view()
        .to_html()
    })
}

#[test]
fn every_class_has_a_rule() {
    let css = selectors();
    let styled: BTreeSet<_> = css
        .split('.')
        .skip(1)
        .map(|rest| {
            rest.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                .next()
                .unwrap_or_default()
        })
        .collect();
    let mut pages = vec![new_looks()];
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/html");
    let mut missing = BTreeSet::new();
    for file in std::fs::read_dir(folder).unwrap() {
        pages.push(std::fs::read_to_string(file.unwrap().path()).unwrap());
    }
    for html in pages {
        for classes in html.split("class=\"").skip(1) {
            for class in classes.split('"').next().unwrap().split_whitespace() {
                if !styled.contains(class) && !WITHOUT_A_RULE.contains(&class) {
                    missing.insert(class.to_owned());
                }
            }
        }
    }
    assert!(missing.is_empty(), "no rule for {missing:?}");
}
