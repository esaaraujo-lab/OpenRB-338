//! The modular rack's menus (Module 5, Passo 2): the Add instrument menu from a
//! right-click on the background and from the `+` button, the module menu from
//! a right-click on a band, and the fixed rows' menu — the add tests in both
//! skins (the classic has no `+` button and no bands, so its add comes from the
//! background menu).

#![cfg(feature = "rack-modular")]

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect};
use orb_engine::rack::{KitSource, ModuleKind};
use orb_engine::studio::DedicatedOwner;
use orb_ui::app::App;
use orb_ui::browser::Mode;
use orb_ui::layout;
use orb_ui::layout::PANEL_H;
use orb_ui::menu::Cmd;
use orb_ui::model::Panel;
use orb_ui::rack_layout::Owner;
use orb_ui::settings::Theme;

struct Harness {
    ctx: egui::Context,
    app: App,
    time: f64,
    pos: Pos2,
}

impl Harness {
    fn new() -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut h = Self {
            ctx,
            app: App::new(Panel::new(), None),
            time: 0.0,
            pos: Pos2::ZERO,
        };
        h.frame(vec![]);
        h
    }

    /// A frame with the window sized to the skin showing now, so the panel stays
    /// 1:1 as the rack grows (a taller skin needs a taller window).
    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.016;
        let mut events = events;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let size = self.app.skin_size();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    /// The theme, applied: two frames, so the window resizes to the new skin
    /// before any click (the first frame applies the theme, the second sizes
    /// the window to it).
    fn set_theme(&mut self, theme: Theme) {
        self.app.command(Cmd::SetTheme(theme));
        self.frame(vec![]);
        self.frame(vec![]);
    }

    /// The center of a control of the base table, panel pixels = points.
    fn center(id: &str) -> Pos2 {
        let c = layout::controls().into_iter().find(|c| c.id == id).unwrap();
        Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
    }

    /// The center of a control of the skin showing now (the runtime layout, so
    /// it follows the `+` button when the rack grows).
    fn skin_center(&self, id: &str) -> Pos2 {
        let r = self.app.skin_control_rect(id).unwrap();
        r.center()
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        self.frame(vec![Event::PointerMoved(p)]);
    }

    fn down(&mut self, button: PointerButton) {
        let pos = self.pos;
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn up(&mut self, button: PointerButton) {
        let pos = self.pos;
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn click_at(&mut self, p: Pos2) {
        self.move_to(p);
        self.down(PointerButton::Primary);
        self.up(PointerButton::Primary);
    }

    fn secondary_click_at(&mut self, p: Pos2) {
        self.move_to(p);
        self.down(PointerButton::Secondary);
        self.up(PointerButton::Secondary);
    }

    /// The Add menu, opened by a right-click on empty rack space: the first
    /// 303's free right margin (no control there; outside the row's focus area,
    /// so the target is the rack itself). Not the 909 row's margin: the `+`
    /// button sits there while the rack has no modules.
    fn open_add_menu(&mut self) {
        self.secondary_click_at(Pos2::new(567.0, 222.0));
        self.frame(vec![]);
    }

    /// A menu item's rect, where the menu drew it last.
    fn menu_hit(&self, label: &str) -> Rect {
        self.app
            .rack_menu_hit(label)
            .unwrap_or_else(|| panic!("no menu item {label}"))
    }

    /// The Add menu, open: a disabled click may or may not close it, so open it
    /// only when it is not already open.
    fn ensure_add_menu(&mut self) {
        if self.app.rack_menu_hit("TB-303").is_none() {
            self.open_add_menu();
        }
    }

    fn click_menu_item(&mut self, label: &str) {
        let p = self.menu_hit(label).center();
        self.click_at(p);
        self.frame(vec![]);
    }
}

/// The five items of the Add menu.
const ADD_ITEMS: [&str; 5] = ["TB-303", "TR-808", "TR-909", "3-M4T1C", "VSTi…"];

/// The six items of a module's menu.
const MODULE_ITEMS: [&str; 6] = [
    "Duplicate",
    "Remove",
    "Add dedicated FX rack",
    "Collapse",
    "Pattern editor",
    "Load mod/kit…",
];

/// The Add menu opens from a right-click on the background, in both skins.
#[test]
fn right_click_on_the_background_opens_the_add_menu_in_both_skins() {
    for theme in [Theme::Modern, Theme::Classic] {
        let mut h = Harness::new();
        h.set_theme(theme);
        h.open_add_menu();
        for item in ADD_ITEMS {
            assert!(h.app.rack_menu_hit(item).is_some(), "{theme:?}: {item}");
        }
    }
}

/// The `+` button opens the same menu (modern only: the classic has no `+`).
#[test]
fn the_plus_button_opens_the_same_menu() {
    let mut h = Harness::new();
    h.click_at(Harness::center("rack.add"));
    h.frame(vec![]);
    for item in ADD_ITEMS {
        assert!(h.app.rack_menu_hit(item).is_some(), "{item}");
    }
}

/// Choosing an 808 adds it, marks the song modified, in both skins.
#[test]
fn choosing_an_808_adds_it_in_both_skins() {
    for theme in [Theme::Modern, Theme::Classic] {
        let mut h = Harness::new();
        h.set_theme(theme);
        h.open_add_menu();
        h.click_menu_item("TR-808");
        assert_eq!(h.app.modules.len(), 1, "{theme:?}");
        assert_eq!(h.app.modules[0].kind, ModuleKind::Tr808);
        assert_eq!(h.app.modules[0].id, 1);
        assert!(h.app.doc.modified, "{theme:?}");
    }
}

/// A disabled item adds nothing: the second sampler and the VSTi (next phase).
#[test]
fn disabled_items_add_nothing() {
    let mut h = Harness::new();
    h.open_add_menu();
    h.click_menu_item("3-M4T1C");
    assert!(h.app.modules.is_empty());
    h.ensure_add_menu();
    h.click_menu_item("VSTi…");
    assert!(h.app.modules.is_empty());
}

/// A full rack disables every Add item.
#[test]
fn a_full_rack_disables_every_add_item() {
    let mut h = Harness::new();
    for _ in 0..8 {
        h.app.command(Cmd::AddModule(ModuleKind::Tb303));
    }
    h.frame(vec![]);
    assert_eq!(h.app.modules.len(), 8);
    h.open_add_menu();
    for item in ADD_ITEMS {
        assert!(h.app.rack_menu_hit(item).is_some(), "{item}");
    }
    h.click_menu_item("TB-303");
    assert_eq!(h.app.modules.len(), 8);
}

/// A right-click on a module band opens its menu with the six items.
#[test]
fn right_click_on_a_module_opens_its_menu_with_six_items() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tr808));
    h.frame(vec![]);
    h.frame(vec![]);
    // the band's empty space: right of its plate (456..526), clear of the `+`
    // button, which moved to the band's free right margin
    h.secondary_click_at(Pos2::new(490.0, 797.0));
    h.frame(vec![]);
    for item in MODULE_ITEMS {
        assert!(h.app.rack_menu_hit(item).is_some(), "{item}");
    }
}

/// Duplicate copies the kind and the kit with a new id, right after the original.
#[test]
fn duplicate_copies_kind_and_kit_with_a_new_id() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tr808));
    h.frame(vec![]);
    h.frame(vec![]);
    h.secondary_click_at(Pos2::new(490.0, 797.0));
    h.frame(vec![]);
    h.click_menu_item("Duplicate");
    assert_eq!(h.app.modules.len(), 2);
    assert_eq!(h.app.modules[0].kind, ModuleKind::Tr808);
    assert_eq!(h.app.modules[1].kind, ModuleKind::Tr808);
    assert_eq!(h.app.modules[0].kit, h.app.modules[1].kit);
    assert_ne!(h.app.modules[0].id, h.app.modules[1].id);
    assert_eq!(h.app.modules[1].id, 2);
    assert!(h.app.doc.modified);
}

/// Remove takes the module and leaves the rest.
#[test]
fn remove_takes_the_module() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tr808));
    h.app.command(Cmd::AddModule(ModuleKind::Tr909));
    h.frame(vec![]);
    h.frame(vec![]);
    // the first band is the 808's
    h.secondary_click_at(Pos2::new(490.0, 797.0));
    h.frame(vec![]);
    h.click_menu_item("Remove");
    assert_eq!(h.app.modules.len(), 1);
    assert_eq!(h.app.modules[0].kind, ModuleKind::Tr909);
    assert!(h.app.doc.modified);
}

/// A fixed row's menu: Duplicate adds a module of its kind, Remove is disabled.
#[test]
fn a_fixed_rows_menu_duplicates_but_does_not_remove() {
    let mut h = Harness::new();
    // the 909 row's free right margin: no control there, inside its focus area
    h.secondary_click_at(Pos2::new(490.0, 567.0));
    h.frame(vec![]);
    for item in MODULE_ITEMS {
        assert!(h.app.rack_menu_hit(item).is_some(), "{item}");
    }
    h.click_menu_item("Remove");
    assert!(h.app.modules.is_empty());
    if h.app.rack_menu_hit("Duplicate").is_none() {
        h.secondary_click_at(Pos2::new(490.0, 567.0));
        h.frame(vec![]);
    }
    h.click_menu_item("Duplicate");
    assert_eq!(h.app.modules.len(), 1);
    assert_eq!(h.app.modules[0].kind, ModuleKind::Tr909);
    assert!(h.app.doc.modified);
}

/// The `+` button follows the rack: after a module, it sits after the last band.
#[test]
fn the_plus_button_follows_the_rack() {
    let mut h = Harness::new();
    h.open_add_menu();
    h.click_menu_item("TR-808");
    h.frame(vec![]);
    // the button moved to the first band's free right margin
    let p = h.skin_center("rack.add");
    assert_eq!(p, Pos2::new(567.0, 797.0));
    h.click_at(p);
    h.frame(vec![]);
    for item in ADD_ITEMS {
        assert!(h.app.rack_menu_hit(item).is_some(), "{item}");
    }
}

/// The dedicated item adds the rack from a module's menu, in both skins.
#[test]
fn the_dedicated_item_adds_the_rack_from_the_menu() {
    for theme in [Theme::Modern, Theme::Classic] {
        let mut h = Harness::new();
        h.set_theme(theme);
        h.app.command(Cmd::AddModule(ModuleKind::Tr808));
        h.frame(vec![]);
        h.frame(vec![]);
        // the module's menu: its band's empty space in modern; in classic there
        // is no band, so the fixed 808 row's free margin (its row's menu)
        let p = if theme == Theme::Modern {
            Pos2::new(490.0, 797.0)
        } else {
            let row = h
                .app
                .skin()
                .layout()
                .rows
                .iter()
                .find(|r| r.row() == Some(2))
                .expect("the classic 808 row");
            Pos2::new(490.0, row.y + row.h / 2.0)
        };
        h.secondary_click_at(p);
        h.frame(vec![]);
        h.click_menu_item("Add dedicated FX rack");
        let dedicated = h.app.sampler_settings().dedicated;
        assert_eq!(dedicated.len(), 1, "{theme:?}");
        assert!(h.app.doc.modified, "{theme:?}");
        // modern: the module's rack, with its band below the module's band;
        // classic: the fixed 808's rack, no band, but it still sounds and persists
        if theme == Theme::Modern {
            assert_eq!(dedicated[0].owner, DedicatedOwner::Module(1), "{theme:?}");
            assert_eq!(h.app.skin().layout().size.y, PANEL_H + 230.0);
        } else {
            assert_eq!(dedicated[0].owner, DedicatedOwner::Fixed(2), "{theme:?}");
            assert_eq!(h.app.skin().layout().size.y, 625.0);
        }
    }
}

/// The dedicated item toggles to Remove once the owner has a rack.
#[test]
fn the_dedicated_item_toggles_to_remove() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tr808));
    h.frame(vec![]);
    h.frame(vec![]);
    h.secondary_click_at(Pos2::new(490.0, 797.0));
    h.frame(vec![]);
    h.click_menu_item("Add dedicated FX rack");
    assert_eq!(h.app.sampler_settings().dedicated.len(), 1);
    // the menu again, on the same band: the item reads Remove now
    h.secondary_click_at(Pos2::new(490.0, 797.0));
    h.frame(vec![]);
    assert!(h.app.rack_menu_hit("Remove dedicated FX rack").is_some());
    h.click_menu_item("Remove dedicated FX rack");
    assert!(h.app.sampler_settings().dedicated.is_empty());
    assert_eq!(h.app.skin().layout().size.y, PANEL_H + 115.0);
}

/// A right-click on a dedicated band opens its owner's menu.
#[test]
fn right_click_on_a_dedicated_band_opens_the_owners_menu() {
    let mut h = Harness::new();
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Fixed(2)));
    h.frame(vec![]);
    h.frame(vec![]);
    // the 808's band: the label plate's middle, on no control but the plate
    h.secondary_click_at(Pos2::new(100.0, 567.0));
    h.frame(vec![]);
    for item in [
        "Duplicate",
        "Remove dedicated FX rack",
        "Collapse",
        "Pattern editor",
    ] {
        assert!(h.app.rack_menu_hit(item).is_some(), "{item}");
    }
    // the menu targeted the 808 row: Duplicate adds a module of its kind
    h.click_menu_item("Duplicate");
    assert_eq!(h.app.modules.len(), 1);
    assert_eq!(h.app.modules[0].kind, ModuleKind::Tr808);
}

/// A minimal `.rbm`: a CAT with one INFO chunk whose name is `name`.
fn fake_mod(name: &str) -> Vec<u8> {
    let mut body = vec![0u8; 1280];
    let name = name.as_bytes();
    body[1003..1003 + name.len()].copy_from_slice(name);
    let mut out = Vec::new();
    out.extend_from_slice(b"CAT ");
    out.extend_from_slice(&1292u32.to_be_bytes());
    out.extend_from_slice(b"PRBM");
    out.extend_from_slice(b"INFO");
    out.extend_from_slice(&1280u32.to_be_bytes());
    out.extend_from_slice(&body);
    out
}

/// Load mod/kit writes the chosen mod's INFO name into the module's kit.
#[test]
fn load_mod_kit_writes_the_spec_kit() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tr808));
    h.frame(vec![]);
    h.frame(vec![]);
    let id = h.app.modules[0].id;
    h.app.load_kit_for_module(id);
    assert!(h.app.browsing());
    let path = std::env::temp_dir().join("orb-ui-rack-menu-test.rbm");
    std::fs::write(&path, fake_mod("Test Mod")).unwrap();
    h.app.chosen(Mode::ChooseMod, path.clone());
    assert_eq!(
        h.app.modules[0].kit,
        KitSource::Mod {
            name: "Test Mod".to_string()
        }
    );
    assert!(h.app.doc.modified);
    // `chosen` answers the browser; closing it is the browser loop's job
    assert!(h.app.browsing());
    let _ = std::fs::remove_file(path);
}
