//! Leptos components in a terminal look: Commit Mono, square corners, three colour schemes.
//!
//! The components hold no text: every label, hint and message comes in as a prop. Their look
//! is the stylesheet `tss_ui_assets::CSS`. The site chooses the features of Leptos (`ssr`,
//! `hydrate`, `csr`); this crate turns on none.

mod button;
mod form;
mod heading;
mod menu;
mod panel;
mod rows;
mod slider;
mod state;
mod tabs;

pub use button::{Button, ButtonLook, ButtonSize, LinkButton, LinkLook};
pub use form::{
    Checkbox, ChoiceGroup, FieldError, FormError, Radio, Select, SelectOption, TextArea, TextField,
    TextKind,
};
pub use heading::{Heading, SectionHeading, TitleLine, heading_title};
pub use menu::Menu;
pub use panel::Panel;
pub use rows::{Cell, CellPlace, HeadCell, Row, RowHead, RowList};
pub use slider::{Slider, SliderMark};
pub use state::{StateBox, StateTone};
pub use tabs::{TabLink, TabRow};
