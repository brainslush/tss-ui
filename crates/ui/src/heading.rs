//! Titles: the title line and the headings of panels and sections.

use leptos::prelude::*;

/// The heading level of a title: the page's one `<h1>`, or a section `<h2>` under it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Heading {
    /// The page's one `<h1>`.
    #[default]
    Page,
    /// A section `<h2>` of a page that has its own `<h1>`.
    Section,
    /// The page's one `<h1>`, read by screen readers but not shown: the tab above already
    /// names the panel. Meant for a `Panel`; a [`TitleLine`] with it shows only its rule and
    /// children.
    Hidden,
}

/// A title, a rule and, at the right, `children` (usually a [`StateBox`]).
///
/// When the children do not fit beside the title they move to a line of their own at the
/// right; the title wraps by words and never shrinks below its longest word.
#[component]
pub fn TitleLine(
    /// The title text.
    #[prop(into)]
    title: String,
    /// The heading level of the title.
    #[prop(optional)]
    heading: Heading,
    /// The `data-testid` of the heading.
    #[prop(into)]
    testid: String,
    children: Children,
) -> impl IntoView {
    let title = heading_title(heading, title, Some(testid));
    view! {
        <div class="title-line">
            {title}
            <span class="title-rule" aria-hidden="true"></span>
            {children()}
        </div>
    }
}

/// The heading element of a panel or title line: `title` at the level `heading` asks for.
#[must_use]
pub fn heading_title(heading: Heading, title: String, testid: Option<String>) -> AnyView {
    match heading {
        Heading::Page => {
            view! { <h1 class="panel-title data" data-testid=testid>{title}</h1> }.into_any()
        }
        Heading::Section => {
            view! { <h2 class="panel-title data" data-testid=testid>{title}</h2> }.into_any()
        }
        Heading::Hidden => {
            view! { <h1 class="visually-hidden" data-testid=testid>{title}</h1> }.into_any()
        }
    }
}

/// A heading inside a panel, drawn like the panel's own title.
#[component]
pub fn SectionHeading(children: Children) -> impl IntoView {
    view! { <h2 class="panel-title data">{children()}</h2> }
}
