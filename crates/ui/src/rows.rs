//! The row list: a table on a wide screen, stacked rows on a narrow one.

use leptos::prelude::*;

/// Where a cell of a [`RowList`] goes when the rows stack on a narrow screen.
///
/// On a wide screen every cell is a column, and the heading cells line up with them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellPlace {
    /// A line of its own, at the full width: the date or the name.
    #[default]
    Lead,
    /// A line of its own under the lead cells, smaller and muted; an empty one is left out.
    Meta,
    /// A state box: right-aligned as a column, and a line of its own after the meta cells
    /// when the row stacks.
    Status,
    /// An action such as a button: right-aligned as a column, and at the right of the meta
    /// lines, centred beside them, when the row stacks.
    End,
}

impl CellPlace {
    /// The class of a cell in this place.
    fn class(self) -> &'static str {
        match self {
            Self::Lead => "cell lead",
            Self::Meta => "cell meta",
            Self::Status => "cell status",
            Self::End => "cell end",
        }
    }
}

/// The class of a cell in `place`, with `extra` added.
fn cell_class(place: CellPlace, extra: Option<&'static str>) -> String {
    extra.map_or_else(
        || place.class().to_owned(),
        |extra| format!("{} {extra}", place.class()),
    )
}

/// A list of rows that reads as a table on a wide screen and stacks each row on a narrow
/// one; it holds a [`RowHead`] and [`Row`]s.
///
/// `class` names the list for its columns, which the site's own stylesheet
/// sets on `.row-list.<class>` (`grid-template-columns`).
#[component]
pub fn RowList(
    /// The class that sets the columns of this list, added to `row-list`.
    class: &'static str,
    /// The `data-testid` of the list.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("row-list {class}") role="table" data-testid=testid>
            {children()}
        </div>
    }
}

/// The heading row of a [`RowList`], of [`HeadCell`]s; a narrow screen hides it.
#[component]
pub fn RowHead(
    /// The `data-testid` of the row.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="row row-head" role="row" data-testid=testid>
            {children()}
        </div>
    }
}

/// One heading of a [`RowHead`]; its `place` is that of the cells under it.
#[component]
pub fn HeadCell(
    /// Where the cells under this heading go.
    #[prop(optional)]
    place: CellPlace,
    /// A class added to the cell.
    #[prop(optional)]
    class: Option<&'static str>,
    /// How the list is sorted by this column, for a sortable one.
    #[prop(optional)]
    aria_sort: Option<&'static str>,
    /// The `data-testid` of the heading.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <span
            class=cell_class(place, class)
            role="columnheader"
            aria-sort=aria_sort
            data-testid=testid
        >
            {children()}
        </span>
    }
}

/// One row of a [`RowList`], of [`Cell`]s in the order of the headings.
#[component]
pub fn Row(
    /// The `data-testid` of the row.
    #[prop(optional, into)]
    testid: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="row" role="row" data-testid=testid>
            {children()}
        </div>
    }
}

/// One cell of a [`Row`]. On a wide screen a cell that does not fit is cut with an ellipsis;
/// give it a `title` when it can be long.
#[component]
pub fn Cell(
    /// Where the cell goes when the row stacks.
    #[prop(optional)]
    place: CellPlace,
    /// A class added to the cell.
    #[prop(optional)]
    class: Option<&'static str>,
    /// The full text, shown on hover where the cell is cut.
    #[prop(optional, into)]
    title: Option<String>,
    /// The `data-testid` of the cell.
    #[prop(optional, into)]
    testid: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = cell_class(place, class);
    match children {
        Some(children) => view! {
            <span class=class role="cell" title=title data-testid=testid>
                {children()}
            </span>
        }
        .into_any(),
        None => view! { <span class=class role="cell" title=title data-testid=testid></span> }
            .into_any(),
    }
}
