//! Titles, boxes and panels.

use leptos::prelude::*;
use tss_ui::{Heading, LinkButton, Panel, SectionHeading, StateBox, StateTone, TitleLine};

use super::Part;

#[component]
pub fn Titles() -> impl IntoView {
    view! {
        <Part id="title-line" name="TitleLine">
            <TitleLine title="A title" heading=Heading::Section testid="title-short">
                <StateBox tone=StateTone::Open>"open · 4 / 9"</StateBox>
            </TitleLine>
            <TitleLine
                title="Donaudampfschifffahrtsgesellschaft and a few more words"
                heading=Heading::Section
                testid="title-long"
            >
                <StateBox>"closed · 12 / 40"</StateBox>
            </TitleLine>
            <TitleLine title="Not shown" heading=Heading::Hidden testid="title-hidden">
                <LinkButton href="#title-line">"Beside a hidden title"</LinkButton>
            </TitleLine>
        </Part>
        <Part id="section-heading" name="SectionHeading">
            <SectionHeading>"A heading inside a panel"</SectionHeading>
            <p>"The text under it."</p>
        </Part>
        <Part id="state-box" name="StateBox">
            <p>
                <StateBox>"closed"</StateBox>
                " "
                <StateBox tone=StateTone::Open>"open · 4 / 9"</StateBox>
                " "
                <StateBox tone=StateTone::Started>"running"</StateBox>
            </p>
        </Part>
        <section id="panel">
            <Panel
                title="Panel"
                heading=Heading::Section
                right=Some(view! { <LinkButton href="#panel">"Back"</LinkButton> }.into_any())
            >
                <p>"A box with a title, here with a link at its right end."</p>
            </Panel>
        </section>
    }
}
