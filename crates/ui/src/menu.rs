//! The menu: a button that opens a list of links and actions.

use leptos::prelude::*;
use leptos::{ev, html};
use web_sys::{HtmlDetailsElement, HtmlDivElement, HtmlElement};

/// The room between the list and the edge of the screen, in pixels.
const GAP: f64 = 4.0;

/// A button that opens a list of links or actions, for example a list of places to jump to.
/// It holds no value; for choosing one there is [`Select`](crate::Select).
///
/// The children are plain links and [`Button`](crate::Button)s. The list never leaves the
/// screen: it scrolls when it is longer than the free space, and opens upwards when there is
/// more room above. Escape, a click outside and picking an entry close it. Without
/// WebAssembly it still opens, at most half as tall as the screen; so it does on a site with
/// islands when it stands outside of one.
///
/// A site with a bar over the top or the bottom of the screen says how much it covers in
/// `--covered-top` and `--covered-bottom` on `:root`, so that the list ends before it.
#[component]
pub fn Menu(
    /// The text of the button; its `title` too, because a long one is cut.
    #[prop(into)]
    label: Signal<String>,
    /// The `data-testid` of the menu.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    let menu = NodeRef::<html::Details>::new();
    let button = NodeRef::<html::Summary>::new();
    let list = NodeRef::<html::Div>::new();
    let keep_on_screen = move || {
        if let (Some(menu), Some(list)) = (menu.get_untracked(), list.get_untracked()) {
            place(&menu, &list);
        }
    };
    let close = move || {
        let Some(menu) = menu.get_untracked().filter(HtmlDetailsElement::open) else {
            return;
        };
        // The focus goes back to the button, unless the entry moved it elsewhere: inside a
        // closed list it would be lost.
        let inside = document()
            .active_element()
            .is_some_and(|focused| menu.contains(Some(&focused)));
        menu.set_open(false);
        if let (true, Some(button)) = (inside, button.get_untracked()) {
            // A failure leaves the focus where it is.
            let _ = button.focus();
        }
    };
    // Effects run in the browser only.
    Effect::new(move || {
        // It may have been opened before WebAssembly ran.
        keep_on_screen();
        let listeners = [
            window_event_listener(ev::click, move |event| {
                let outside = menu
                    .get_untracked()
                    .is_some_and(|menu| !menu.contains(Some(&event_target(&event))));
                if outside {
                    close();
                }
            }),
            window_event_listener(ev::keydown, move |event| {
                if event.key() == "Escape" {
                    close();
                }
            }),
            window_event_listener(ev::resize, move |_| keep_on_screen()),
            window_event_listener(ev::scroll, move |_| keep_on_screen()),
        ];
        on_cleanup(move || listeners.into_iter().for_each(WindowListenerHandle::remove));
    });
    view! {
        <details class="menu" data-testid=testid node_ref=menu on:toggle=move |_| keep_on_screen()>
            <summary title=move || label.get() node_ref=button>
                {move || label.get()}
            </summary>
            <div
                class="menu-list"
                node_ref=list
                on:click=move |event| {
                    let entry = event_target::<HtmlElement>(&event).closest("a, button");
                    if entry.is_ok_and(|entry| entry.is_some()) {
                        close();
                    }
                }
            >
                {children()}
            </div>
        </details>
    }
}

/// How many pixels of the screen the site's own bars cover at the top and at the bottom. The
/// stylesheet puts `--covered-top` and `--covered-bottom` into the scroll margins of the list,
/// because the browser gives those in pixels, whatever unit the site wrote.
fn covered(list: &HtmlDivElement) -> (f64, f64) {
    let style = window().get_computed_style(list).ok().flatten();
    let pixels = |property| {
        let value = style.as_ref()?.get_property_value(property).ok()?;
        value.strip_suffix("px")?.parse().ok()
    };
    (
        pixels("scroll-margin-top").unwrap_or_default(),
        pixels("scroll-margin-bottom").unwrap_or_default(),
    )
}

/// Fits the open `list` of `menu` into the free space of the screen.
fn place(menu: &HtmlDetailsElement, list: &HtmlDivElement) {
    let page = document().document_element();
    let Some(page) = page.filter(|_| menu.open()) else {
        return;
    };
    let (width, height) = (
        f64::from(page.client_width()),
        f64::from(page.client_height()),
    );
    let button = menu.get_bounding_client_rect();
    let (covered_top, covered_bottom) = covered(list);
    let above = button.top() - covered_top - GAP;
    let below = height - covered_bottom - button.bottom() - GAP;
    let borders = list.offset_height() - list.client_height();
    let wanted = f64::from(list.scroll_height() + borders);
    let up = wanted > below && above > below;
    let room = if up { above } else { below }.clamp(0.0, height);
    let style = HtmlElement::style(list);
    // Setting a property fails only for a priority that does not exist.
    let _ = style.set_property("max-height", &format!("{room}px"));
    let _ = style.set_property("top", if up { "auto" } else { "100%" });
    let _ = style.set_property("bottom", if up { "100%" } else { "auto" });
    // From where it stands without a shift, back to the left as far as it hangs over.
    let over = button.left() + f64::from(list.offset_width()) + GAP - width;
    let shift = over.clamp(0.0, (button.left() - GAP).max(0.0));
    let _ = style.set_property("left", &format!("{}px", -shift));
}
