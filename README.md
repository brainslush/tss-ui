# tss-ui

Leptos components and CSS in the terminal look of the Tactical Stealth Squad site: Commit Mono, square corners, three colour schemes. Used by tss-page and the hotwash viewer.

The name may change once the library is more complete. `mise run gallery` shows every component.

## Using it
Pin one revision for both crates, so that components, stylesheet and fonts fit together, and the same Leptos version:

```toml
[dependencies]
leptos = "=0.8.23" # with ssr, hydrate or csr: the site chooses
tss_ui = { git = "https://github.com/brainslush/tss-ui", rev = "…" }
tss_ui_assets = { git = "https://github.com/brainslush/tss-ui", rev = "…" }
```

- Serve `tss_ui_assets::CSS` as the first stylesheet, and each of `FONTS` as `/fonts/<file>` with `FONT_LICENCE` beside them.
- Put `scheme-a`, `scheme-b` or `scheme-c` as a class on `<html>`.
- A site with its own bar over the top or the bottom of the screen sets `--covered-top` or `--covered-bottom` on `:root` to its height, so that no menu opens under it.
- The stylesheet also styles plain `button`, `input`, `select`, `textarea` and `a`.

The components hold no text and take a fixed value or a state:

```rust
// In a form: sent with it, works without WebAssembly.
view! { <Checkbox name="names" checked=true>"Show names"</Checkbox> }

// Live in the browser: shows the state and reports what a person does.
let names = RwSignal::new(true);
view! {
    <Checkbox checked=names on_change=move |on: bool| names.set(on)>"Show names"</Checkbox>
    <Button on_press=move || names.set(false)>"Hide all"</Button>
}
```

On a site with islands, `on_press`, `on_change`, a followed state and the fitting of a `Menu` work inside an `#[island]` only; outside of one a component is what the server sent. A `Menu` still opens there, at most half as tall as the screen.

For choosing a value there is `Select`; for one on a scale, such as a time, there is `Slider`; for a list of links or actions there is `Menu`.

## Licence
Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
