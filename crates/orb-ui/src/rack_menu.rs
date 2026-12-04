//! The modular rack's menus (Module 5, Passo 2): the Add instrument menu (a
//! right-click on the rack's background, or the `+` button's primary click) and
//! each module's menu (a right-click on its band), plus the fixed rows' menu.
//!
//! The menus use egui 0.37's native popups: `Response::context_menu` for the
//! background and the bands (secondary click, at the pointer) and `Popup::menu`
//! for the `+` button (primary click, anchored to the button). The Add menu's
//! contents are one function (`add_menu_contents`), shared by both anchors.
//!
//! Hit-test order is controls first, then the module bands, then the rack
//! background: the background and band areas are installed BEFORE `panel_input`
//! (`App::show`), because egui gives the click to the widget added last — so a
//! right-click on a control opens no menu (Decide 2) and a right-click on empty
//! panel space opens the rack's. A right-click on a module band's empty space
//! opens that module's menu; the band's controls win over the band's area.

use egui::{Pos2, Ui};

use orb_engine::rack::{MAX_MODULES, ModuleKind};

use crate::app::{App, View};
use crate::drum_editor::Machine;
use crate::menu::Cmd;
use crate::skin::Layout;

/// What a rack menu acts on (Module 5, Passo 2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuTarget {
    /// Empty rack space: the Add instrument menu.
    #[default]
    Rack,
    /// A fixed row: its module menu.
    Fixed(FixedRow),
    /// A module: its module menu.
    Module(u32),
}

/// A fixed row of the rack, by its focus row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedRow {
    /// The 303s: 0 is the first, 1 the second.
    Tb303(usize),
    Tr808,
    Tr909,
    Sampler,
}

impl FixedRow {
    /// The row's focus row (Module 5, Passo 3): 0 and 1 are the two 303s, 2 the
    /// 808, 3 the 909, 4 the 3-M4T1C.
    pub fn row(self) -> usize {
        match self {
            FixedRow::Tb303(k) => k,
            FixedRow::Tr808 => 2,
            FixedRow::Tr909 => 3,
            FixedRow::Sampler => 4,
        }
    }
}

impl MenuTarget {
    /// The row or module the target collapses (Module 5, Passo 3): the rack
    /// itself has none.
    pub fn owner(self) -> Option<crate::rack_layout::Owner> {
        match self {
            MenuTarget::Fixed(f) => Some(crate::rack_layout::Owner::Fixed(f.row())),
            MenuTarget::Module(id) => Some(crate::rack_layout::Owner::Module(id)),
            MenuTarget::Rack => None,
        }
    }
}

impl App {
    /// Where the rack menu drew its item `label` last (for tests; `Browser::hit`).
    pub fn rack_menu_hit(&self, label: &str) -> Option<egui::Rect> {
        self.rack_menu_hits.get(label).copied()
    }

    /// The size of the skin showing now, panel units (for tests): the window
    /// that shows the whole rack, grown with its modules.
    pub fn skin_size(&self) -> egui::Vec2 {
        self.skin().layout().size
    }

    /// Where the skin showing now puts the control `id` (for tests): the
    /// runtime layout, so it follows the `+` button when the rack grows.
    pub fn skin_control_rect(&self, id: &str) -> Option<egui::Rect> {
        self.skin()
            .layout()
            .controls
            .iter()
            .find(|c| c.id == id)
            .map(|c| {
                egui::Rect::from_min_size(egui::Pos2::new(c.x, c.y), egui::Vec2::new(c.w, c.h))
            })
    }

    /// The Add instrument menu's contents (Module 5, Passo 2): the five
    /// instruments, then how many of the eight slots are used. Shared by the
    /// rack background's context menu and the `+` button's popup.
    pub(crate) fn add_menu_contents(&mut self, ui: &mut Ui) {
        let used = self.modules.len();
        let full = used >= MAX_MODULES;
        for (kind, label) in [
            (ModuleKind::Tb303, "TB-303"),
            (ModuleKind::Tr808, "TR-808"),
            (ModuleKind::Tr909, "TR-909"),
            (ModuleKind::Sampler, "3-M4T1C"),
        ] {
            // a second sampler has no home yet: one sampler per song
            let enabled = !full && kind != ModuleKind::Sampler;
            let r = ui.add_enabled(enabled, egui::Button::new(label));
            self.rack_menu_hits.insert(label.to_string(), r.rect);
            if r.clicked() {
                self.command(Cmd::AddModule(kind));
                ui.close();
            }
            if !enabled {
                r.on_disabled_hover_text(if full {
                    "Rack full (8 modules)"
                } else {
                    "a second sampler has no home yet"
                });
            }
        }
        // the VSTi slot lands with its host (Passo 4): shown disabled until then
        let r = ui.add_enabled(false, egui::Button::new("VSTi…"));
        self.rack_menu_hits.insert("VSTi…".to_string(), r.rect);
        r.on_disabled_hover_text("next phase: the VSTi slot lands with its host");
        ui.separator();
        ui.label(if full {
            "Rack full (8 modules)".to_string()
        } else {
            format!("{used} of {MAX_MODULES} slots used")
        });
    }

    /// A module's menu (Module 5, Passo 2): duplicate, remove, add dedicated FX
    /// rack, collapse, pattern editor, load mod/kit. The dedicated rack lands in
    /// Passo 5 and the plugin pattern editor in Passo 6, which show disabled
    /// until then; the pattern editor opens the fixed row's editor for a fixed
    /// row and stays disabled for a module's own 303/808/909 (the existing editor
    /// edits the fixed row, not the module).
    pub(crate) fn module_menu_contents(&mut self, ui: &mut Ui) {
        let target = self.rack_menu_target;
        let full = self.modules.len() >= MAX_MODULES;
        let kind = match target {
            MenuTarget::Module(id) => self.modules.iter().find(|m| m.id == id).map(|m| m.kind),
            MenuTarget::Fixed(FixedRow::Tb303(_)) => Some(ModuleKind::Tb303),
            MenuTarget::Fixed(FixedRow::Tr808) => Some(ModuleKind::Tr808),
            MenuTarget::Fixed(FixedRow::Tr909) => Some(ModuleKind::Tr909),
            MenuTarget::Fixed(FixedRow::Sampler) => Some(ModuleKind::Sampler),
            MenuTarget::Rack => None,
        };
        // Duplicate: a module copies itself; a fixed machine (not the sampler)
        // is duplicated as a module of its kind, the fixed row stays
        let can_duplicate = !full
            && !matches!(
                target,
                MenuTarget::Rack | MenuTarget::Fixed(FixedRow::Sampler)
            );
        let r = ui.add_enabled(can_duplicate, egui::Button::new("Duplicate"));
        self.rack_menu_hits.insert("Duplicate".to_string(), r.rect);
        if r.clicked() {
            match target {
                MenuTarget::Module(id) => {
                    self.command(Cmd::DuplicateModule(id));
                }
                MenuTarget::Fixed(_) => {
                    if let Some(kind) = kind {
                        self.command(Cmd::AddModule(kind));
                    }
                }
                MenuTarget::Rack => {}
            }
            ui.close();
        }
        // Remove: modules only; the fixed machines stay
        let is_module = matches!(target, MenuTarget::Module(_));
        let r = ui.add_enabled(is_module, egui::Button::new("Remove"));
        self.rack_menu_hits.insert("Remove".to_string(), r.rect);
        if r.clicked() {
            if let MenuTarget::Module(id) = target {
                self.command(Cmd::RemoveModule(id));
            }
            ui.close();
        }
        // Add dedicated FX rack (Passo 5): the owner's own PCF/Delay/Dist/Comp
        // before the Master, in both skins (the rack sounds and persists in the
        // classic too; only its band is modern-only, like the module bands). The
        // label toggles to Remove when the owner already has one.
        let has_rack = target.owner().is_some_and(|o| self.has_dedicated_fx(o));
        let label = if has_rack {
            "Remove dedicated FX rack"
        } else {
            "Add dedicated FX rack"
        };
        let r = ui.add_enabled(target != MenuTarget::Rack, egui::Button::new(label));
        self.rack_menu_hits.insert(label.to_string(), r.rect);
        if r.clicked()
            && let Some(owner) = target.owner()
        {
            self.command(Cmd::ToggleDedicatedFx(owner));
            ui.close();
        }
        // Collapse (Passo 3): the row's plate becomes its 24 px bar, or the bar
        // becomes the plate again. Modern only (the plan's §2.3): the classic
        // skin keeps the fixed rack, so the item is disabled there.
        let modern = self.theme() != crate::settings::Theme::Classic;
        let collapsed = match target {
            MenuTarget::Fixed(f) => self.is_collapsed_row(f.row()),
            MenuTarget::Module(id) => self
                .collapsed
                .contains(&crate::rack_layout::Owner::Module(id)),
            MenuTarget::Rack => false,
        };
        let label = if collapsed { "Expand" } else { "Collapse" };
        let r = ui.add_enabled(
            modern && target != MenuTarget::Rack,
            egui::Button::new(label),
        );
        self.rack_menu_hits.insert(label.to_string(), r.rect);
        if r.clicked()
            && let Some(owner) = target.owner()
        {
            self.command(Cmd::ToggleCollapse(owner));
            ui.close();
        }
        // Pattern editor: the fixed row's editor; disabled for the sampler (it has
        // no pattern editor) and for a module (Passo 6 wires the plugin's)
        let editor = match target {
            MenuTarget::Fixed(FixedRow::Tb303(k)) => Some(Cmd::PatternEditor(k)),
            MenuTarget::Fixed(FixedRow::Tr808) => Some(Cmd::DrumEditor(Machine::Tr808)),
            MenuTarget::Fixed(FixedRow::Tr909) => Some(Cmd::DrumEditor(Machine::Tr909)),
            _ => None,
        };
        let r = ui.add_enabled(editor.is_some(), egui::Button::new("Pattern editor"));
        self.rack_menu_hits
            .insert("Pattern editor".to_string(), r.rect);
        if r.clicked() {
            if let Some(cmd) = editor {
                self.command(cmd);
            }
            ui.close();
        }
        // Load mod/kit: drums only, and only a module's own kit — the fixed
        // machines keep the song's kit
        let can_load_kit = matches!(target, MenuTarget::Module(_))
            && matches!(kind, Some(ModuleKind::Tr808 | ModuleKind::Tr909));
        let r = ui.add_enabled(can_load_kit, egui::Button::new("Load mod/kit…"));
        self.rack_menu_hits
            .insert("Load mod/kit…".to_string(), r.rect);
        if r.clicked() {
            if let MenuTarget::Module(id) = target {
                self.command(Cmd::LoadKitForModule(id));
            }
            ui.close();
        }
    }

    /// A fixed row's menu target, by its focus row (Module 5, Passo 5): shared by
    /// the row hit-test and the dedicated band hit-test below.
    fn fixed_target(row: usize) -> MenuTarget {
        match row {
            0 => MenuTarget::Fixed(FixedRow::Tb303(0)),
            1 => MenuTarget::Fixed(FixedRow::Tb303(1)),
            2 => MenuTarget::Fixed(FixedRow::Tr808),
            3 => MenuTarget::Fixed(FixedRow::Tr909),
            _ => MenuTarget::Fixed(FixedRow::Sampler),
        }
    }

    /// What a right-click at panel point `p` targets (Module 5, Passo 2): a
    /// module band first (the bands are below the fixed rows), then a dedicated
    /// FX band (its owner's menu, Passo 5), then the fixed row under it, else
    /// the rack itself.
    fn target_at(&self, layout: &Layout, p: Pos2) -> MenuTarget {
        if let Some(band) = self
            .rack_bands
            .iter()
            .find(|b| p.y >= b.y && p.y < b.y + b.height)
        {
            return MenuTarget::Module(band.id);
        }
        if let Some(fx) = self
            .rack_fx_bands
            .iter()
            .find(|b| p.y >= b.y && p.y < b.y + b.height)
        {
            return match fx.owner {
                crate::rack_layout::Owner::Fixed(row) => Self::fixed_target(row),
                crate::rack_layout::Owner::Module(id) => MenuTarget::Module(id),
            };
        }
        match layout.row_at(p) {
            Some(row) => Self::fixed_target(row),
            None => MenuTarget::Rack,
        }
    }

    /// The rack menu's hit areas (Module 5, Passo 2): the background over the
    /// whole panel and one area per module band. Installed BEFORE `panel_input`
    /// (see `App::show`): egui gives the click to the widget added last, so the
    /// controls win over these areas and a right-click on a control opens no
    /// menu. A right-click on a band's empty space opens that module's menu; a
    /// right-click anywhere else opens the rack's menu for the row under it (a
    /// fixed row's module menu) or the Add menu (empty space).
    pub(crate) fn rack_background_input(&mut self, ui: &mut Ui, view: &View, layout: &Layout) {
        // the background: the whole panel, under everything else
        let bg = ui.interact(
            view.rect(0.0, 0.0, layout.size.x, layout.size.y),
            egui::Id::unique("rack_background"),
            egui::Sense::click(),
        );
        if bg.secondary_clicked()
            && let Some(p) = bg.interact_pointer_pos()
        {
            self.rack_menu_target = self.target_at(layout, view.to_panel(p));
        }
        bg.context_menu(|ui| {
            if self.rack_menu_target == MenuTarget::Rack {
                self.add_menu_contents(ui);
            } else {
                self.module_menu_contents(ui);
            }
        });
        // one area per module band, over the background and under the band's controls
        let bands: Vec<(u32, f32, f32)> = self
            .rack_bands
            .iter()
            .map(|b| (b.id, b.y, b.height))
            .collect();
        for (n, (id, y, height)) in bands.into_iter().enumerate() {
            let r = ui.interact(
                view.rect(16.0, y, 592.0, height),
                egui::Id::unique(("rack_band", id, n)),
                egui::Sense::click(),
            );
            if r.secondary_clicked() {
                self.rack_menu_target = MenuTarget::Module(id);
            }
            r.context_menu(|ui| {
                self.rack_menu_target = MenuTarget::Module(id);
                self.module_menu_contents(ui);
            });
        }
    }
}
