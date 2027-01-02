//! Application state and page dispatch.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{InputError, OrbitInput, Playback, Solution, export_orbit, import_orbit};
use serde::{Deserialize, Serialize};

use crate::ui::{self, Page};
use crate::visualization::{View, ViewSettings, palette};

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
    /// The orbit kept on screen to compare with.
    pub pinned: Option<Solution>,
    /// What `pinned` was solved from, to remember it.
    pub pinned_input: Option<OrbitInput>,
    /// The input before the last change made on the drawing and after it, to
    /// undo it.
    pub gesture: Option<(OrbitInput, OrbitInput)>,
}

impl OrbitState {
    fn new(lang: Lang, input: OrbitInput) -> Self {
        Self {
            input,
            lang,
            solved: input.solve(),
            solved_input: input,
            playback: None,
            playback_speed: DEFAULT_SPEED,
            pinned: None,
            pinned_input: None,
            gesture: None,
        }
    }

    /// Pins `input` for comparison, or unpins. An invalid input pins nothing.
    pub fn pin(&mut self, input: Option<OrbitInput>) {
        self.pinned = input.and_then(|i| i.solve().ok());
        self.pinned_input = self.pinned.and(input);
    }

    /// The orbit to go back to, while the changed one is still shown. Moving
    /// along it does not count as an edit.
    pub fn before_gesture(&self) -> Option<OrbitInput> {
        let (before, after) = self.gesture?;
        let mut current = self.input;
        current.true_anomaly_deg = after.true_anomaly_deg;
        (current == after).then_some(before)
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

/// Key of the rest of what is remembered.
const SESSION_KEY: &str = "session";

/// The orbit and view of the last session.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Session {
    /// The last valid orbit, as the text of an orbit file.
    orbit: String,
    view: ViewSettings,
    speed: Option<f64>,
    /// The pinned orbit as the text of an orbit file; empty if none.
    pinned: String,
    appearance: Appearance,
    /// Questions of the lessons answered right.
    solved: std::collections::BTreeSet<String>,
}

/// Theme, colours and size of the interface.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub light: bool,
    /// Colours that stay apart for colour-blind eyes.
    pub safe_colors: bool,
    /// Size of everything, 1 being normal; 0 means not chosen.
    pub scale: f32,
}

impl Appearance {
    pub fn apply(self, ctx: &egui::Context) {
        ctx.set_theme(if self.light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
        palette::choose(self.light, self.safe_colors);
        if self.scale > 0.0 {
            ctx.set_zoom_factor(self.scale.clamp(0.7, 2.0));
        }
    }
}

/// The remembered language, else the system's, else English.
fn initial_language(storage: Option<&dyn eframe::Storage>) -> Lang {
    #[cfg(target_arch = "wasm32")]
    let system = crate::web::language();
    #[cfg(not(target_arch = "wasm32"))]
    let system = None::<String>;
    storage
        .and_then(|s| s.get_string(LANGUAGE_KEY))
        .into_iter()
        .chain(system)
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
    maneuvers: ui::maneuvers::Maneuvers,
    learn: ui::learn::Learn,
    challenges: ui::challenges::Challenges,
    exercises: ui::exercises::Exercises,
    settings_open: bool,
    appearance: Appearance,
    ground_track: ui::ground_track::Track,
    advanced: ui::advanced::Advanced,
    lab: ui::lab::Lab,
    files: ui::files::Files,
    /// Last valid orbit, as file text.
    orbit_text: String,
    /// What storage holds, to write only changes.
    saved: String,
}

impl OrbitApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        });
        // A missing or damaged session starts from the defaults.
        let session: Session = cc
            .storage
            .and_then(|s| s.get_string(SESSION_KEY))
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let input = import_orbit(&session.orbit).unwrap_or_default();
        // A shared address wins over what the browser remembers.
        #[cfg(target_arch = "wasm32")]
        let input = crate::web::address_orbit().unwrap_or(input);
        let mut state = OrbitState::new(initial_language(cc.storage), input);
        if let Some(speed) = session.speed.filter(|s| s.is_finite()) {
            state.playback_speed = speed.clamp(1.0, 1e7);
        }
        state.pin(import_orbit(&session.pinned).ok());
        let mut view = View::default();
        view.apply(session.view);
        session.appearance.apply(&cc.egui_ctx);
        let mut app = Self {
            page: Page::Simulator,
            state,
            view,
            forecast: Default::default(),
            maneuvers: Default::default(),
            learn: ui::learn::Learn::new(session.solved),
            challenges: Default::default(),
            exercises: Default::default(),
            settings_open: false,
            appearance: session.appearance,
            ground_track: Default::default(),
            advanced: Default::default(),
            lab: Default::default(),
            files: Default::default(),
            orbit_text: String::new(),
            saved: String::new(),
        };
        app.saved = app.session();
        app.share();
        app
    }

    /// In the browser, the address carries the current orbit.
    fn share(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Ok(code) = orbitcalc::models::orbit_code(&self.state.input) {
            crate::web::set_address(&code);
        }
    }

    /// The session as stored text. An invalid orbit keeps the last valid one.
    fn session(&mut self) -> String {
        if let Ok(text) = export_orbit(&self.state.input) {
            self.orbit_text = text;
        }
        let session = Session {
            orbit: self.orbit_text.clone(),
            view: self.view.settings(),
            speed: Some(self.state.playback_speed),
            pinned: self
                .state
                .pinned_input
                .and_then(|input| export_orbit(&input).ok())
                .unwrap_or_default(),
            appearance: self.appearance,
            solved: self.learn.solved.clone(),
        };
        serde_json::to_string(&session).unwrap_or_default()
    }
}

impl eframe::App for OrbitApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let lang = self.state.lang;
        // Ctrl+Page Up and Down turn the pages.
        for (key, step) in [(egui::Key::PageUp, -1), (egui::Key::PageDown, 1)] {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key)) {
                self.page = self.page.after(step);
            }
        }
        ui::navigation::show(ui, lang, &mut self.page, &mut self.settings_open);
        self.state.refresh();
        match self.page {
            Page::Simulator => {
                ui::simulator::show(
                    ui,
                    &mut self.state,
                    &mut self.view,
                    &mut self.files,
                    &self.forecast,
                );
            }
            Page::Parameters => ui::parameters::show(ui, &mut self.state),
            Page::Calculations => ui::calculations::show(ui, &self.state),
            Page::Predictions => {
                if let Some(nu) = ui::predictions::show(ui, &self.state, &mut self.forecast) {
                    self.state.input.true_anomaly_deg = nu;
                    self.page = Page::Simulator;
                }
            }
            Page::GroundTrack => ui::ground_track::show(
                ui,
                &self.state,
                &mut self.ground_track,
                self.forecast.reference(),
            ),
            Page::Laboratory => ui::lab::show(ui, lang, &mut self.lab),
            Page::Advanced => ui::advanced::show(ui, &self.state, &mut self.advanced),
            Page::Maneuvers => {
                if let Some((start, end)) =
                    ui::maneuvers::show(ui, &self.state, &mut self.maneuvers)
                {
                    self.state.pin(Some(start));
                    self.state.input = end;
                    self.page = Page::Simulator;
                    self.view.fit();
                }
            }
            Page::Learn => {
                if let Some(ui::learn::Tool::Maneuvers) = ui::learn::show(ui, lang, &mut self.learn)
                {
                    self.maneuvers.open_assistant();
                    self.page = Page::Maneuvers;
                }
            }
            Page::Challenges => ui::challenges::show(ui, lang, &mut self.challenges),
            Page::Exercises => ui::exercises::show(ui, lang, &mut self.exercises),
            Page::ReferenceData => ui::reference_data::show(ui, lang),
        }
        if self.settings_open {
            let before = self.appearance;
            ui::settings::show(
                ui.ctx(),
                &mut self.state.lang,
                &mut self.appearance,
                &mut self.settings_open,
            );
            if self.appearance != before {
                self.appearance.apply(ui.ctx());
                ui.ctx().request_repaint();
            }
        }
        if ui::files::show(ui.ctx(), &mut self.state, &mut self.files) {
            self.view.fit();
            ui.ctx().request_repaint();
        }
        ui::files::capture(ui.ctx(), &mut self.files, self.view.canvas());
        // Write changes at once: eframe's own save only happens on a clean exit
        // or while frames are being drawn. Wait for a drag or animation to end.
        let settled = self.state.playback.is_none() && !ui.input(|i| i.pointer.any_down());
        if (self.state.lang != lang || (settled && self.session() != self.saved))
            && let Some(storage) = frame.storage_mut()
        {
            self.save(storage);
            storage.flush();
            self.share();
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
        self.saved = self.session();
        storage.set_string(SESSION_KEY, self.saved.clone());
    }
}
