//! The CSS and the fonts of `tss_ui` as constants.
//!
//! A site serves [`CSS`] as its first stylesheet and each of [`FONTS`] as `/fonts/<file>`,
//! where the CSS looks for them.

/// A font file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Font {
    /// The file name under `/fonts/`.
    pub file: &'static str,
    /// The content of the file, WOFF2.
    pub bytes: &'static [u8],
}

/// The whole stylesheet. Its parts are in cascade order: a later one wins a tie.
pub const CSS: &str = concat!(
    include_str!("../css/base.css"),
    include_str!("../css/ui.css"),
    include_str!("../css/page.css"),
    include_str!("../css/forms.css"),
    include_str!("../css/slider.css"),
    include_str!("../css/menu.css"),
    include_str!("../css/tabs.css"),
    include_str!("../css/theme.css"),
);

/// The fonts the stylesheet asks for.
pub const FONTS: &[Font] = &[
    Font {
        file: "CommitMono-400.woff2",
        bytes: include_bytes!("../fonts/CommitMono-400.woff2"),
    },
    Font {
        file: "CommitMono-700.woff2",
        bytes: include_bytes!("../fonts/CommitMono-700.woff2"),
    },
];

/// The licence of the fonts, the SIL Open Font License. A site that serves the fonts serves
/// it with them.
pub const FONT_LICENCE: &str = include_str!("../fonts/OFL-CommitMono.txt");
