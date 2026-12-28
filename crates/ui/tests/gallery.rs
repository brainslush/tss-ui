//! A component that is not in the gallery is not done.

use std::path::{Path, PathBuf};

/// The text of every Rust file under `folder`.
fn sources(folder: &Path) -> String {
    let mut text = String::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            text.push_str(&sources(&path));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            text.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
        }
    }
    text
}

#[test]
fn every_component_is_in_the_gallery() {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let components = sources(&crates.join("ui/src"));
    let gallery = sources(&crates.join("gallery/src"));
    let names: Vec<_> = components
        .split("#[component]")
        .skip(1)
        .filter_map(|rest| rest.split_once("fn ")?.1.split(['(', '<']).next())
        .collect();
    assert!(names.len() > 20, "found only {names:?}");
    let missing: Vec<_> = names
        .into_iter()
        .filter(|name| {
            !gallery
                .split(&format!("<{name}"))
                .skip(1)
                .any(|rest| rest.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/'))
        })
        .collect();
    assert!(missing.is_empty(), "not in the gallery: {missing:?}");
}
