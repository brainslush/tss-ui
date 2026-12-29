# tss-ui: guide for humans and coding agents

Leptos components and CSS in the terminal look of the Tactical Stealth Squad site: Commit Mono, square corners, three colour schemes (a, b, c). Used by tss-page and the hotwash viewer. Design: the hotwash design (`docs/superpowers/specs/2026-12-26-hotwash-design.md` in [brainslush/hotwash](https://github.com/brainslush/hotwash)), §6.7.

Status: the components, their CSS and the gallery are in. The sites do not use them yet: tss-page switches over, and the hotwash viewer starts with them. The name may change once the library is more complete.

## Crates
| Crate | Owns |
|---|---|
| `tss_ui` (`crates/ui`) | the components |
| `tss_ui_assets` (`crates/assets`) | the stylesheet and the fonts as constants, without any dependency |
| `gallery` (`crates/gallery`) | a page in the browser with every component, not used by any site |
| `server_page` (`crates/server_page`) | a page from the server, with and without the script that takes it over, for the browser checks |

## Components
- Titles: `TitleLine`, `SectionHeading`, `Panel`, `StateBox`
- Buttons: `Button` (also one that is only a symbol, or that opens a part of the page), `LinkButton`, `Menu` (a list of links and actions)
- Navigation: `TabRow` with `TabLink`
- Forms: `TextField`, `TextArea`, `Select` with `SelectOption` (choosing a value), `Checkbox`, `Radio`, `ChoiceGroup`, `FormError`, `FieldError`
- Values on a scale: `Slider` with `SliderMark`
- Lists: `RowList` with `RowHead`, `HeadCell`, `Row`, `Cell`

**Look here before writing one in a site.** Something missing is proposed to the owner first, as a component or as a prop of an existing one; do not write a second one beside it, and do not add one for later.

## Rules
- Components hold no text. Every label, hint and message comes in as a prop; callers translate (tss-page passes its `t!` strings).
- Leptos is pinned `=0.8.23`, the same version as tss-page, and moves in lockstep with it.
- No dependency on tss-page, hotwash or any caller. `tss_ui` turns on no Leptos feature (`ssr`, `hydrate`, `csr`): the site chooses.
- One component for a fixed value and for a live state: the prop is a `Signal<T>` with `into`, which takes both, and what a person does comes out through a callback (`on_press`, `on_change`). With a callback the state decides what is shown: a change the page does not take jumps back.
- With fixed values the server's HTML stays as recorded in `crates/ui/tests/html`. Changing such a file is a change for every site; say so in the commit.
- Text goes into `<textarea>` escaped by us: Leptos does not do it on the server.
- Nothing that opens may leave the screen on a phone: a `Menu` scrolls inside.
- CSS class names and custom properties are the public contract. Renaming one is a breaking change.
- Every component appears in the gallery, in every colour scheme. A new component without a gallery entry is not done.
- Both builds are checked: server-side rendering and the browser (wasm) build.

## Parse, don't validate
Parse every input once at the boundary into a domain type. Domain types have private fields and a parser returning `Result`; there is no other way to construct them.

```rust
pub struct SchemeName(Scheme); // a, b or c

impl FromStr for SchemeName {
    type Err = UnknownScheme;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s { "a" => Ok(Self(Scheme::A)), "b" => Ok(Self(Scheme::B)), "c" => Ok(Self(Scheme::C)), _ => Err(UnknownScheme(s.into())) }
    }
}
```

Use enums and typestate for states, so invalid states cannot be represented. Every parser gets `proptest` tests.

## Tests
- **What to test:** our own decisions only: parsers, rules, format contracts, the playback model. Do not test what a dependency already does (serde, parquet, arrow, axum, Leptos, std). A round trip is tested only for our own formats.
- **How many:** one test per rule, named after the rule. Before adding a test, search the tests for that rule; add a case to an existing table test or proptest instead of writing a near-copy. Test through the crate's public API, not private helpers. A test that repeats another one at a different layer is deleted.
- **When to run:** while working, `mise run test:changed` (the changed crates and the crates that depend on them). Until that task exists: `mise exec -- cargo nextest run -p <crate>`. `mise run check` runs once, before handing work back or committing. Subagents run only `test:changed`; the agent that coordinates runs the full gate, once. hk runs the fast checks, not the tests.
- **Review:** a reviewer checks new tests against these rules. `cargo-mutants` may be run by hand on one crate to find code no test catches; it is not part of the gate.

## The gate and workflow
- **Definition of done: `mise run check` exits 0.** It runs `check:fmt`, `check:clippy` (pedantic, `-D warnings`), `check:clippy-wasm` (the browser build), `check:test` (nextest), `check:deny`, `check:machete`, `check:typos`, `check:gitleaks` and `check:private`. `check:arch` (xtask) comes with issue #3.
- Run cargo only through `mise run ...` or `mise exec -- ...`. The toolchain is pinned in `mise.toml` and `rust-toolchain.toml`.
- Git hooks run through `hk` (fmt, clippy, typos, gitleaks, private names before commit); `mise install` installs them. Do not bypass them.
- Designs and implementation plans (`docs/superpowers/`) are working notes: git-ignored, never committed. What others need to know goes into the docs and the issues.
- Commits: short imperative subject, then a blank line and the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` when an agent wrote the change. Never push unless asked.
- Lints (workspace-wide, once crates exist): `clippy::pedantic` warn, `unsafe_code` forbid, `unwrap_used` and `expect_used` denied outside tests.
- `mise run gallery` serves the gallery on `http://127.0.0.1:3200`.
- **Browser checks: `mise run e2e`** (Playwright, not part of `check`; run it after every change of a component or of the CSS): the gallery in every scheme at 320, 360, 768 and 1280 px (overflow, squeezed text, overlaps, font, tap targets, contrast), the live components, the menu on a phone, and a page from the server, without a script and taken over by one.
- `mise run shots` takes pictures of the gallery into `target/shots`. The checks find broken geometry, not a wrong look: look at them after a change of the look.

## Public repo rules
This repo is public. Nothing may enter it, in files, commit messages, issues or PRs, that:
- names the private companion tool, its repo, its viewer or its map cache. Write "a private companion tool";
- is game-derived data (map packs, models, textures, terrain files) or a real recorded run. Fixtures are synthetic or from the VR world;
- names host names, IPs, passwords, players or Steam IDs.

Public texts are English. `check:private` reads a git-ignored `.private-words` file (one word per line, `#` comments) and fails when a word appears in a file or a commit message. Without the file it is skipped; keep a copy in every working copy.

## Rust guidelines
We follow the [Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines). Rules we apply, and how each is checked ("clippy" = the gate catches it, "review" = a reviewer checks it):

| Rule | Checked by |
|---|---|
| M-UNSAFE, M-UNSOUND: no unsafe code | clippy (`unsafe_code = "forbid"`) |
| M-STATIC-VERIFICATION: use the compiler and lints | clippy (pedantic, `-D warnings`) |
| M-PANIC-ON-BUG: bugs panic, expected failures are errors; no `unwrap`/`expect` in production code | clippy (`unwrap_used`, `expect_used`) |
| M-LINT-OVERRIDE-EXPECT: use `#[expect]`, not `#[allow]` | review |
| M-STRONG-TYPES, M-STRONG-TYPES-GUARD: proper type family, newtypes guard invariants | review |
| M-ERRORS-CANONICAL-STRUCTS: errors are canonical structs or typed enums | review |
| M-DI-HIERARCHY: prefer types over generics, generics over `dyn` | review |
| M-AVOID-STATICS: no global state; wire dependencies in the binary | review |
| M-DONT-LEAK-TYPES: do not leak external types in public APIs | review |
| M-PUBLIC-DEBUG: public types implement `Debug` | review |
| M-LOG-NOT-PRINT: production code uses telemetry, not `println!` | review |
| M-FIRST-DOC-SENTENCE: doc comments start with one short sentence | review |
| M-CARGO-WORKSPACE: shared settings come from the workspace `Cargo.toml` | review |
| M-TAUTOLOGICAL-TESTS: tests must not restate the implementation | review |
