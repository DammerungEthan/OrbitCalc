//! Application state and page dispatch.

use eframe::egui;
use orbitcalc::models::{InputError, OrbitInput, Solution};

use crate::ui::{self, Page};
use crate::visualization::View;

/// The edited input and its cached solution, shared by all pages.
pub struct OrbitState {
    pub input: OrbitInput,
    pub solved: Result<Solution, InputError>,
    solved_input: OrbitInput,
}

impl OrbitState {
    fn new() -> Self {
        let input = OrbitInput::default();
        Self {
            input,
            solved: input.solve(),
            solved_input: input,
        }
    }

    /// Solves again only if the input changed.
    pub fn refresh(&mut self) {
        if self.input != self.solved_input {
            self.solved = self.input.solve();
            self.solved_input = self.input;
        }
    }

    /// The error message for `field`, if that field is the invalid one.
    pub fn error_for(&self, field: orbitcalc::models::Field) -> Option<&str> {
        match &self.solved {
            Err(error) if error.field == field => Some(&error.message),
            _ => None,
        }
    }
}

pub struct OrbitApp {
    page: Page,
    state: OrbitState,
    view: View,
}

impl OrbitApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        });
        Self {
            page: Page::Simulator,
            state: OrbitState::new(),
            view: View::default(),
        }
    }
}

impl eframe::App for OrbitApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui::navigation::show(ui, &mut self.page);
        self.state.refresh();
        match self.page {
            Page::Simulator => ui::simulator::show(ui, &mut self.state, &mut self.view),
            Page::Parameters => ui::parameters::show(ui, &mut self.state),
            Page::Calculations => ui::calculations::show(ui, &self.state),
            Page::ReferenceData => ui::reference_data::show(ui),
            Page::About => ui::about::show(ui),
        }
        // Edits made this frame must show in the next one.
        if self.state.input != self.state.solved_input {
            ui.ctx().request_repaint();
        }
    }
}
