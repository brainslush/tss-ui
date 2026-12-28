//! The row list.

use leptos::prelude::*;
use tss_ui::{
    Cell, CellPlace, HeadCell, LinkButton, LinkLook, Row, RowHead, RowList, StateBox, StateTone,
};

use super::Part;

#[component]
pub fn Lists() -> impl IntoView {
    let rows = [
        ("2027-01-08", "A short name", StateTone::Open, "open"),
        (
            "2027-01-15",
            "Rindfleischetikettierungsüberwachungsaufgabe with some more words after it",
            StateTone::Started,
            "running",
        ),
        ("2027-01-22", "Another name", StateTone::Neutral, "closed"),
    ];
    let rows = rows
        .into_iter()
        .map(|(date, name, tone, state)| {
            view! {
                <Row>
                    <Cell>{date}</Cell>
                    <Cell place=CellPlace::Meta title=name>
                        {name}
                    </Cell>
                    <Cell place=CellPlace::Status>
                        <StateBox tone=tone>{state}</StateBox>
                    </Cell>
                    <Cell place=CellPlace::End>
                        <LinkButton href="#row-list" look=LinkLook::Quiet>
                            "Open"
                        </LinkButton>
                    </Cell>
                </Row>
            }
        })
        .collect_view();
    view! {
        <Part id="row-list" name="RowList, RowHead, HeadCell, Row, Cell">
            <RowList class="things">
                <RowHead>
                    <HeadCell>"Date"</HeadCell>
                    <HeadCell place=CellPlace::Meta aria_sort="ascending">
                        <a href="#row-list">"Name"</a>
                    </HeadCell>
                    <HeadCell place=CellPlace::Status>"State"</HeadCell>
                    <HeadCell place=CellPlace::End>"Action"</HeadCell>
                </RowHead>
                {rows}
            </RowList>
        </Part>
    }
}
