//! Application state and page dispatch.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{InputError, OrbitInput, Playback, Solution};

use crate::ui::{self, Page};
use crate::visualization::View;

/// Fast enough to see a low orbit go round in a few seconds.
const DEFAULT_SPEED: f64 = 1_000.0;

/// The edited input and its cached solution, shared by all pages.
pub struct OrbitState {
    pub input: OrbitInput,
    pub lang: Lang,
    pub solved: Result<Solution, InputError>,
    solved_input: OrbitInput,
    /// Running animation, if any.
    pub playback: Option<Playback>,
    /// Orbital seconds per real second.
    pub playback_speed: f64,
}

impl OrbitState {
    fn new(lang: Lang) -> Self {
        let input = OrbitInput::default();
        Self {
            input,
            lang,
            solved: input.solve(),
            solved_input: input,
            playback: None,
            playback_speed: DEFAULT_SPEED,
        }
    }

    /// Solves again only if the input changed.
    pub fn refresh(&mut self) {
        if self.input != self.solved_input {
            self.solved = self.input.solve();
            self.solved_input = self.input;
        }
    }

    /// Starts or pauses the animation.
    pub fn toggle_playback(&mut self) {
        self.playback = match (&self.playback, &self.solved) {
            (None, Ok(solution)) => Playback::start(&self.input, solution),
            _ => None,
        };
    }

    /// Moves the spacecraft by one frame lasting `real_seconds`.
    pub fn animate(&mut self, real_seconds: f32) {
        if let Some(mut playback) = self.playback.take() {
            // A long stall must not make the spacecraft jump.
            let seconds = f64::from(real_seconds.min(0.1)) * self.playback_speed;
            if playback.advance(&mut self.input, seconds) {
                self.playback = Some(playback);
            }
            self.refresh();
        }
    }

    /// The error message for `field`, if that field is the invalid one.
    pub fn error_for(&self, field: orbitcalc::models::Field) -> Option<String> {
        match &self.solved {
            Err(error) if error.field == field => Some(error.message(self.lang)),
            _ => None,
        }
    }
}

/// Key of the chosen language in eframe's storage.
const LANGUAGE_KEY: &str = "language";

/// The remembered language, else the system's, else English.
fn initial_language(storage: Option<&dyn eframe::Storage>) -> Lang {
    storage
        .and_then(|s| s.get_string(LANGUAGE_KEY))
        .into_iter()
        .chain(
            ["LC_ALL", "LC_MESSAGES", "LANG"]
                .into_iter()
                .filter_map(|name| std::env::var(name).ok())
                .filter(|value| !value.is_empty()),
        )
        .next()
        .and_then(|locale| Lang::from_locale(&locale))
        .unwrap_or_default()
}

pub struct OrbitApp {
    page: Page,
    state: OrbitState,
    view: View,
    forecast: ui::predictions::Forecast,
    settings_open: bool,
}

impl OrbitApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        });
        Self {
            page: Page::Simulator,
            state: OrbitState::new(initial_language(cc.storage)),
            view: View::default(),
            forecast: Default::default(),
            settings_open: false,
        }
    }
}

impl eframe::App for OrbitApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let lang = self.state.lang;
        ui::navigation::show(ui, lang, &mut self.page, &mut self.settings_open);
        self.state.refresh();
        match self.page {
            Page::Simulator => ui::simulator::show(ui, &mut self.state, &mut self.view),
            Page::Parameters => ui::parameters::show(ui, &mut self.state),
            Page::Calculations => ui::calculations::show(ui, &self.state),
            Page::Predictions => {
                if let Some(nu) = ui::predictions::show(ui, &self.state, &mut self.forecast) {
                    self.state.input.true_anomaly_deg = nu;
                    self.page = Page::Simulator;
                }
            }
            Page::ReferenceData => ui::reference_data::show(ui, lang),
        }
        if self.settings_open {
            ui::settings::show(ui.ctx(), &mut self.state.lang, &mut self.settings_open);
        }
        // Write a language change at once: eframe's own save only happens on a
        // clean exit or while frames are being drawn.
        if self.state.lang != lang
            && let Some(storage) = frame.storage_mut()
        {
            self.save(storage);
            storage.flush();
        }
        // Leaving the simulator pauses the animation.
        if self.page != Page::Simulator {
            self.state.playback = None;
        }
        if self.state.playback.is_some() {
            ui.ctx().request_repaint();
        }
        // Edits made this frame must show in the next one.
        if self.state.input != self.state.solved_input || self.state.lang != lang {
            ui.ctx().request_repaint();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(LANGUAGE_KEY, self.state.lang.code().to_owned());
    }
}
