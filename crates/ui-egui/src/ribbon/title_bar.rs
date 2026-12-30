//! The window title, Quick Access Toolbar and presentation actions.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::theme::Variant;
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::contract::{BodyCx, Props as _, Show as _, ShowContainer as _};
use craft::ui::shell::{Title, TitleBar, UnsavedMark};
use serde_json::json;

use crate::SlideApp;
use crate::icons::Icon;

/// Shows the document title and command bars using the host's window frame.
pub fn title_bar(app: &mut SlideApp, ui: &mut egui::Ui, _cx: &mut BodyCx<'_>) {
    let text = app.session.active().map(|doc| doc.title().to_string()).unwrap_or_else(|| "DeckFlow".into());
    let dirty = app.session.active().is_some_and(|doc| doc.is_dirty());
    let title = if dirty { Title::unsaved(text).mark(UnsavedMark::Edited) } else { Title::new(text) };
    let dark = app.ui.brightness == crate::state::Brightness::Dark;
    let mut switch_appearance = false;
    // The bar under the OS frame still carries the document's title, centred.
    craft::ui::layout_components::Stack::new().theme(bar_theme(ui.ctx())).fill_width().show(ui, |ui, _| { TitleBar::new().title_when_native().show_titled(
        ui,
        title.clone(),
        |ui, _| super::qat::bar(app, ui),
        |ui, _| {
            // Keep the appearance control visually quiet while exposing its current state and action to assistive technology.
            let appearance_label = if dark { tl!("Dark appearance, switch to light") } else { tl!("Light appearance, switch to dark") };
            switch_appearance = IconButton::new(IconId::new("contrast")).label(appearance_label).show(ui).clicked();
            ToggleButton::command(CommandRef::with_params("view.pane", json!({"pane": "comments", "toggle": true})))
                .label(tl!("Comments"))
                .icon(Icon::CommentsBubble.id())
                .icon_only()
                .show(ui);
            Button::command(CommandRef::new("show.fromCurrent")).label(tl!("  Present  ").trim()).variant(Variant::PRIMARY).show(ui);
            IconButton::command(Icon::Search.id(), "app.palette").label(tl!("Search commands")).show(ui);
        },
    ); });
    if switch_appearance {
        let _ = app.run("view.dark", json!({}));
    }
}

/// The bar's own theme: the dark ink set (white text and icons) over the app's orange-red, in both modes.
fn bar_theme(ctx: &egui::Context) -> craft::ui::contract::ThemeScope {
    use craft::theme::{ColorToken, Mode, Rgba, ThemeDef};
    static BARS: std::sync::LazyLock<[std::sync::Arc<ThemeDef>; 2]> = std::sync::LazyLock::new(|| {
        [Rgba::rgb(0xC4, 0x3E, 0x1C), Rgba::rgb(0x9E, 0x34, 0x18)].map(|blue| {
            let mut def = craft::theme::builtins().iter().find(|t| t.id.as_str() == craft::theme::SUITE_DEFAULT).or(craft::theme::builtins().first()).cloned().unwrap_or_else(|| craft::theme::builtins()[0].clone());
            def.pins.dark.colors.insert(ColorToken::SurfaceChrome, blue);
            // A new version, so the token cache does not take it for the theme it was copied from.
            def.version = def.version.wrapping_add(u32::from(blue.0[0]) + 1);
            def.apps.clear();
            std::sync::Arc::new(def)
        })
    });
    let [light, dark] = &*BARS;
    let def = if ctx.global_style().visuals.dark_mode { dark } else { light };
    craft::ui::contract::ThemeScope::new().mode(Mode::Dark).theme(std::sync::Arc::clone(def))
}
