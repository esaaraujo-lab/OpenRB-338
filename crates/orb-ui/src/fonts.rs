//! The windows' font: Inter (`crates/orb-ui-art/fonts`, SIL Open Font License 1.1, see
//! `crates/orb-ui-art/fonts/LICENSE.txt`) for every proportional text of egui: the menus, the
//! dialogs, the GENERATE menu, the status line. Monospace stays egui's own. The panel's labels
//! are drawn in Inter too, as outlines in the art (orb-ui-art's `font.rs`).
//!
//! A copy of the ORB-338X fork's `fonts.rs`, with the same `include_bytes!` idea pointed at
//! the TTF this workspace already has (no duplicate) and `egui` instead of `eframe::egui`:
//! the plugin's editor takes orb-ui without the `app` feature, so there is no eframe here.

use std::sync::Arc;

use egui::{self, FontData, FontDefinitions, FontFamily};

/// Inter Medium: a little heavier than Regular, so the small light-on-dark text stays clear.
pub const INTER: &[u8] = include_bytes!("../../orb-ui-art/fonts/Inter-Medium.ttf");

/// The font definitions with Inter first for proportional text.
pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert("Inter".into(), Arc::new(FontData::from_static(INTER)));
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".into());
    fonts
}

/// Sets Inter as the context's proportional font (once, at the start). The installed fonts
/// come before any system fallback, and a registered font provider (the editor's system
/// fonts) stays registered behind them: `set_fonts` replaces the definitions only.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(definitions());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inter_is_first_for_proportional_text() {
        let fonts = definitions();
        assert!(fonts.font_data.contains_key("Inter"));
        assert_eq!(
            fonts.families[&FontFamily::Proportional]
                .first()
                .map(String::as_str),
            Some("Inter")
        );
        // egui's own fonts stay in the definitions behind it
        assert!(fonts.families[&FontFamily::Proportional].len() > 1);
    }
}
