//! One section per component, with its parts.

mod buttons;
mod choices;
mod fields;
mod lists;
mod menus;
mod sliders;
mod tabs;
mod titles;

pub use buttons::Buttons;
pub use choices::Choices;
pub use fields::Fields;
pub use lists::Lists;
pub use menus::Menus;
pub use sliders::Sliders;
pub use tabs::Tabs;
pub use titles::Titles;

use leptos::prelude::*;
use tss_ui::{FieldError, Heading, Panel};

/// The section of one component, in a panel named after it.
#[component]
fn Part(
    /// The component's name in kebab-case, the element id.
    id: &'static str,
    /// The component's name.
    name: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <section id=id>
            <Panel title=name heading=Heading::Section>
                {children()}
            </Panel>
        </section>
    }
}

/// The error of the field `name`.
fn wrong(name: &str) -> FieldError {
    FieldError::new(
        name,
        Some("This value does not fit; choose another one, please.".to_owned()),
    )
}
