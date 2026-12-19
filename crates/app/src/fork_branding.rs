//! Fork-local wise flow branding, the whole of it in one small module so a
//! future rebase reapplies it by hand: the product display name, the gold
//! brand accent, and the 4-petal mark that draws where the upstream banner
//! drew the Gentle Shell pixel rose and the pixel "Gentle Shell" wordmark
//! (`crate::shared::banner`, left untouched).
//!
//! Deliberately out of scope here: package, crate and binary names, the
//! Gentle Shell engine strings (the backend is still Gentle Shell), the
//! macOS bundle and update paths, and the `<config>/Gentle Shell` data
//! directory, which stays put so existing settings keep loading. GPUI text
//! rendering can't gradient a wordmark, so "wise flow" draws flat in the
//! gold accent.

use gpui_kit::*;

/// The fork's product display name: window title and app menu.
pub const PRODUCT_NAME: &str = "wise flow";

/// The asset path of the fork's 4-petal mark, served from
/// [`AppAssets`](crate::shared::assets::AppAssets).
pub const MARK_PATH: &str = "fork/wise-code.svg";
/// The mark's bytes, embedded from `assets/fork/`.
pub const MARK_SVG: &[u8] = include_bytes!("../assets/fork/wise-code.svg");

/// The fork's brand accent, gold `#e2c187`: what a brand surface takes
/// where the upstream theme accent (`ui::petal()`) colored it.
pub fn brand_accent() -> Hsla {
    Hsla::from(rgb(0xe2c187))
}

/// The fork's 4-petal mark, `size` px across, in its own gold.
pub fn mark(size: f32) -> AnyElement {
    img(MARK_PATH).flex_none().size(px(size)).into_any_element()
}

/// The hero lockup that replaces the upstream banner wherever it drew
/// (session hero, welcome, finale): the mark beside the wordmark, both in
/// the gold accent, fading in with `reveal` (0..=1) at the same pace the
/// banner was given (`banner::WRITE`), so the reveal code still runs.
pub fn hero_mark(scale: f32, reveal: f32) -> AnyElement {
    /// The mark's height per `scale` unit (the pixel wordmark stood 22).
    const MARK_UNITS: f32 = 26.;
    /// The wordmark's font size per `scale` unit.
    const WORD_UNITS: f32 = 15.;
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
            div()
                .font_family(crate::shared::ui::mono())
                .text_size(px(scale * WORD_UNITS))
                .text_color(brand_accent())
                .child(PRODUCT_NAME),
        )
        .into_any_element()
}
