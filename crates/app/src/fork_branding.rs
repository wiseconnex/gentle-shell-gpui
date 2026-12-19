//! Fork-local wise flow branding, the whole of it in one small module so a
//! future rebase reapplies it by hand: the product display name and the
//! 4-petal mark that draws where the upstream banner
//! drew the Gentle Shell pixel rose and the pixel "Gentle Shell" wordmark
//! (`crate::shared::banner`, left untouched).
//!
//! Deliberately out of scope here: package, crate and binary names, the
//! Gentle Shell engine strings (the backend is still Gentle Shell), the
//! macOS bundle and update paths, and the `<config>/Gentle Shell` data
//! directory, which stays put so existing settings keep loading. GPUI text
//! rendering can't gradient a wordmark, so the hero now draws the official
//! SVG wordmark next to the mark.

use gpui_kit::*;

/// The fork's product display name: window title and app menu.
pub const PRODUCT_NAME: &str = "wise flow";

/// The asset path of the fork's 4-petal mark, served from
/// [`AppAssets`](crate::shared::assets::AppAssets).
pub const MARK_PATH: &str = "fork/wise-code.svg";
/// The mark's bytes, embedded from `assets/fork/`.
pub const MARK_SVG: &[u8] = include_bytes!("../assets/fork/wise-code.svg");

/// The fork's 4-petal mark, `size` px across, in its own gold.
pub fn mark(size: f32) -> AnyElement {
    img(MARK_PATH).flex_none().size(px(size)).into_any_element()
}

/// The asset path of the official "wise flow" wordmark
/// (`WiseFlow-Logo.svg`, viewBox 3330x470), served from
/// [`AppAssets`](crate::shared::assets::AppAssets).
pub const WORDMARK_PATH: &str = "fork/wise-flow-wordmark.svg";
/// The wordmark's bytes, embedded from `assets/fork/`.
pub const WORDMARK_SVG: &[u8] = include_bytes!("../assets/fork/wise-flow-wordmark.svg");

/// The wordmark SVG's aspect ratio (viewBox 3330x470).
const WORDMARK_ASPECT: f32 = 3330. / 470.;

/// The hero lockup that replaces the upstream banner wherever it drew
/// (session hero, welcome, finale): the mark beside the official SVG
/// wordmark, fading in with `reveal` (0..=1) at the same pace the
/// banner was given (`banner::WRITE`), so the reveal code still runs.
pub fn hero_mark(scale: f32, reveal: f32) -> AnyElement {
    /// The mark's height per `scale` unit (the pixel wordmark stood 22).
    const MARK_UNITS: f32 = 26.;
    /// The wordmark image's height per `scale` unit (the text drew at 15).
    const WORD_UNITS: f32 = 14.;
    /// Space between the mark and the wordmark per `scale` unit.
    const GAP_UNITS: f32 = 6.;

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(scale * GAP_UNITS))
        .opacity(reveal.clamp(0., 1.))
        .child(mark(scale * MARK_UNITS))
        .child(
            img(WORDMARK_PATH)
                .flex_none()
                .h(px(scale * WORD_UNITS))
                .w(px(scale * WORD_UNITS * WORDMARK_ASPECT)),
        )
        .into_any_element()
}
