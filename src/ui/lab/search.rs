//! The left column: finding objects, downloading their tables and importing.

use std::sync::mpsc::{Receiver, TryRecvError};

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{
    Approach, Object, Search, approaches_url, parse_approaches, parse_search, search_url,
    vectors_url,
};
use orbitcalc::physics::time::{Calendar, utc_to_tdb};

use super::super::widgets::format_number;
use super::store::{self, Tables};
use super::{Loaded, date_fields};
use crate::net::{self, Answers, NetError};

/// Horizons' name of the Earth as a target.
const EARTH: &str = "399";
/// Lunar distance, m, used only to phrase distances.
pub const LUNAR_DISTANCE: f64 = 384_400e3;

enum Pending {
    Approaches,
    /// A search, and the date to download around if it finds one object.
    Search(Option<f64>),
    Download {
        name: String,
    },
}

enum Status {
    Idle,
    Failed(NetError),
    /// An answer or a file that could not be read, with the reason.
    Bad(String),
    NotFound,
}

pub struct Finder {
    name: String,
    months: u32,
    max_lunar: f64,
    /// UTC day to download a named object around.
    around: Calendar,
    approaches: Vec<Approach>,
    /// When the approaches were asked for, UTC.
    asked: Option<Calendar>,
    several: Vec<(String, String)>,
    object: Option<Object>,
    job: Option<(Receiver<Answers>, Pending)>,
    status: Status,
    saved: Option<Vec<(String, String)>>,
    path: String,
    text: String,
}

impl Default for Finder {
    fn default() -> Self {
        let mut around = Calendar::from_julian_day(net::now());
        (around.hour, around.minute, around.second) = (0, 0, 0);
        Self {
            name: String::new(),
            months: 3,
            max_lunar: 10.0,
            around,
            approaches: Vec::new(),
            asked: None,
            several: Vec::new(),
            object: None,
            job: None,
            status: Status::Idle,
            saved: None,
            path: String::new(),
            text: String::new(),
        }
    }
}

impl Finder {
    fn start(&mut self, ctx: &egui::Context, urls: Vec<String>, pending: Pending) {
        let ctx = ctx.clone();
        let answers = net::fetch(urls, move || ctx.request_repaint());
        self.job = Some((answers, pending));
        self.status = Status::Idle;
    }

    /// Asks for the tables of an object around a TDB instant.
    fn download(&mut self, ctx: &egui::Context, object: &Object, around: f64) {
        let command = format!("DES={};", object.spk_id);
        // Whole days, so that the rows fall on round times.
        let day = (around - 0.5).round() + 0.5;
        let (near_from, near_to) = (day - 3.0, day + 3.0);
        let (far_from, far_to) = (day - 200.0, day + 200.0);
        let urls = vec![
            vectors_url(&command, "500@399", near_from, near_to, "10m"),
            vectors_url(&command, "500@10", far_from, far_to, "2d"),
            vectors_url(EARTH, "500@10", far_from, far_to, "2d"),
        ];
        let date = Calendar::from_julian_day(day).date;
        let name = format!(
            "{}_{:04}-{:02}-{:02}",
            object.spk_id, date.year, date.month, date.day
        );
        self.start(ctx, urls, Pending::Download { name });
    }

    /// Takes the answers that have arrived.
    fn receive(&mut self, ctx: &egui::Context, lang: Lang) -> Option<Loaded> {
        let (answers, _) = self.job.as_ref()?;
        let answers = match answers.try_recv() {
            Ok(answers) => answers,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(NetError::Unreachable),
        };
        let (_, pending) = self.job.take()?;
        let mut answers = match answers {
            Ok(answers) => answers.into_iter(),
            Err(error) => {
                self.status = Status::Failed(error);
                return None;
            }
        };
        let first = answers.next().unwrap_or_default();
        match pending {
            Pending::Approaches => match parse_approaches(&first) {
                Ok(list) => {
                    self.asked = Some(Calendar::from_julian_day(net::now()));
                    if list.is_empty() {
                        self.status = Status::NotFound;
                    }
                    self.approaches = list;
                }
                Err(error) => self.status = Status::Bad(error.message(lang)),
            },
            Pending::Search(around) => match parse_search(&first) {
                Ok(Search::Found(object)) => {
                    self.several.clear();
                    if let Some(around) = around {
                        self.download(ctx, &object, around);
                    }
                    self.object = Some(object);
                }
                Ok(Search::Several(list)) => self.several = list,
                Ok(Search::NotFound) => self.status = Status::NotFound,
                Err(error) => self.status = Status::Bad(error.message(lang)),
            },
            Pending::Download { name } => {
                let tables = Tables {
                    near: first,
                    sun: answers.next().zip(answers.next()),
                };
                return match Loaded::read(&tables) {
                    Ok(loaded) => {
                        if let Err(error) = store::save(&name, &tables) {
                            self.status = Status::Bad(error.to_string());
                        }
                        self.saved = None;
                        Some(loaded)
                    }
                    Err(error) => {
                        // Horizons explains itself in words when it has no table.
                        let said: String = tables
                            .near
                            .lines()
                            .filter(|l| !l.trim().is_empty() && !l.starts_with("API"))
                            .take(6)
                            .collect::<Vec<_>>()
                            .join("\n");
                        self.status = Status::Bad(format!("{}\n{said}", error.message(lang)));
                        None
                    }
                };
            }
        }
        None
    }

    fn import(&mut self, lang: Lang, text: String) -> Option<Loaded> {
        match Loaded::read(&Tables {
            near: text,
            sun: None,
        }) {
            Ok(loaded) => {
                self.status = Status::Idle;
                Some(loaded)
            }
            Err(error) => {
                self.status = Status::Bad(error.message(lang));
                None
            }
        }
    }

    fn status(&self, ui: &mut egui::Ui, lang: Lang) {
        let text = match &self.status {
            Status::Idle => return,
            Status::Failed(NetError::Unreachable) => lang
                .pick(
                    "JPL could not be reached. Check the connection; saved objects still work.",
                    "No se pudo contactar con JPL. Revisa la conexión; lo guardado sigue \
                     funcionando.",
                )
                .to_owned(),
            Status::Failed(NetError::Status(code)) => format!(
                "{} (HTTP {code})",
                lang.pick("JPL refused the request.", "JPL rechazó la petición.")
            ),
            Status::Bad(text) => text.clone(),
            Status::NotFound => lang
                .pick("Nothing found.", "No se encontró nada.")
                .to_owned(),
        };
        ui.colored_label(ui.visuals().error_fg_color, text);
    }

    /// Returns newly loaded trajectories.
    pub fn show(&mut self, ui: &mut egui::Ui, lang: Lang) -> Option<Loaded> {
        let ctx = ui.ctx().clone();
        let mut loaded = self.receive(&ctx, lang);
        self.status(ui, lang);
        if self.job.is_some() {
            ui.horizontal(|ui| {
                // Not a spinner: that would redraw without pause.
                ui.label(lang.pick("Asking JPL…", "Consultando a JPL…"));
            });
        }
        if net::ONLINE {
            let idle = self.job.is_none();
            ui.add_enabled_ui(idle, |ui| {
                self.by_approach(ui, lang);
                ui.separator();
                self.by_name(ui, lang);
            });
            ui.separator();
            loaded = loaded.or_else(|| self.saved(ui, lang));
        } else {
            ui.label(lang.pick(
                "The browser cannot ask JPL. Download a table from Horizons and paste it below, \
                 or use the desktop application.",
                "El navegador no puede consultar a JPL. Descarga una tabla de Horizons y pégala \
                 abajo, o usa la aplicación de escritorio.",
            ));
        }
        ui.separator();
        loaded.or_else(|| self.files(ui, lang))
    }

    fn by_approach(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.strong(lang.pick("Coming close to the Earth", "Se acercan a la Tierra"));
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut self.months)
                    .range(1..=120)
                    .suffix(lang.pick(" months", " meses")),
            );
            ui.add(
                egui::DragValue::new(&mut self.max_lunar)
                    .range(0.1..=20.0)
                    .speed(0.1)
                    .suffix(lang.pick(" lunar distances", " distancias lunares")),
            );
            if ui.button(lang.pick("List", "Listar")).clicked() {
                let now = net::now();
                let from = Calendar::from_julian_day(now);
                let to = Calendar::from_julian_day(now + 30.44 * f64::from(self.months));
                let au = self.max_lunar * LUNAR_DISTANCE / orbitcalc::physics::ephemeris::AU;
                let url = approaches_url(from, to, au);
                self.start(ui.ctx(), vec![url], Pending::Approaches);
            }
        });
        if let Some(asked) = self.asked {
            ui.weak(format!(
                "{} {asked} UTC · NASA/JPL CNEOS",
                lang.pick("Asked on", "Consultado el")
            ));
        }
        let mut chosen = None;
        egui::ScrollArea::vertical()
            .id_salt("approaches")
            .max_height(220.0)
            .show(ui, |ui| {
                for (index, a) in self.approaches.iter().enumerate() {
                    let date = Calendar::from_julian_day(a.julian_day).date;
                    let label = format!(
                        "{:04}-{:02}-{:02}  {}  ({} LD)",
                        date.year,
                        date.month,
                        date.day,
                        a.name,
                        format_number(a.distance / LUNAR_DISTANCE),
                    );
                    if ui.selectable_label(false, label).clicked() {
                        chosen = Some(index);
                    }
                }
            });
        if let Some(a) = chosen.and_then(|i| self.approaches.get(i)) {
            let (url, day) = (search_url(&a.designation), a.julian_day);
            self.start(ui.ctx(), vec![url], Pending::Search(Some(day)));
        }
    }

    fn by_name(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.strong(lang.pick("By name or number", "Por nombre o número"));
        let mut search = None;
        ui.horizontal(|ui| {
            let edit = egui::TextEdit::singleline(&mut self.name)
                .hint_text("Apophis")
                .desired_width(160.0);
            let entered =
                ui.add(edit).lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button(lang.pick("Search", "Buscar")).clicked() || entered {
                search = Some(self.name.clone()).filter(|n| !n.trim().is_empty());
            }
        });
        ui.label(lang.pick("Around the date (UTC)", "Alrededor de la fecha (UTC)"));
        date_fields(ui, &mut self.around, false);
        let around = utc_to_tdb(self.around.julian_day());
        if let Some(name) = search {
            self.object = None;
            self.start(ui.ctx(), vec![search_url(&name)], Pending::Search(None));
        }
        let mut pick = None;
        for (designation, name) in self.several.iter().take(20) {
            if ui.selectable_label(false, name).clicked() {
                pick = Some(designation.clone());
            }
        }
        if let Some(designation) = pick {
            let url = search_url(&designation);
            self.start(ui.ctx(), vec![url], Pending::Search(None));
        }
        let mut wanted = false;
        if let Some(object) = &self.object {
            let epoch = Calendar::from_julian_day(object.epoch).date;
            ui.strong(&object.name);
            ui.monospace(format!(
                "a = {} au\ne = {}\ni = {}°",
                format_number(object.semi_major_axis),
                format_number(object.eccentricity),
                format_number(object.inclination)
            ));
            ui.weak(format!(
                "{} {:04}-{:02}-{:02} (TDB) · NASA/JPL SBDB",
                lang.pick(
                    "Heliocentric elements, epoch",
                    "Elementos heliocéntricos, época"
                ),
                epoch.year,
                epoch.month,
                epoch.day
            ));
            wanted = ui
                .button(lang.pick("Download trajectory", "Descargar trayectoria"))
                .clicked();
        }
        if let (true, Some(object)) = (wanted, self.object.clone()) {
            self.download(ui.ctx(), &object, around);
        }
    }

    fn saved(&mut self, ui: &mut egui::Ui, lang: Lang) -> Option<Loaded> {
        ui.strong(lang.pick("Saved", "Guardados"));
        let saved = self.saved.get_or_insert_with(store::list);
        if saved.is_empty() {
            ui.weak(lang.pick("Nothing yet.", "Todavía nada."));
        }
        let (mut open, mut remove) = (None, None);
        for (name, label) in saved.iter() {
            ui.horizontal(|ui| {
                let hint = lang.pick("Delete this copy", "Borrar esta copia");
                if ui.small_button("×").on_hover_text(hint).clicked() {
                    remove = Some(name.clone());
                }
                if ui.selectable_label(false, label).clicked() {
                    open = Some(name.clone());
                }
            });
        }
        if let Some(name) = remove {
            store::remove(&name);
            self.saved = None;
        }
        let tables = store::load(&open?)?;
        match Loaded::read(&tables) {
            Ok(loaded) => {
                self.status = Status::Idle;
                Some(loaded)
            }
            Err(error) => {
                self.status = Status::Bad(error.message(lang));
                None
            }
        }
    }

    fn files(&mut self, ui: &mut egui::Ui, lang: Lang) -> Option<Loaded> {
        let mut text = None;
        ui.strong(lang.pick("Import a Horizons table", "Importar una tabla de Horizons"));
        if net::ONLINE {
            ui.horizontal(|ui| {
                let hint = lang.pick("Path of the file", "Ruta del archivo");
                let edit = egui::TextEdit::singleline(&mut self.path)
                    .hint_text(hint)
                    .desired_width(180.0);
                ui.add(edit);
                if ui.button(lang.pick("Import", "Importar")).clicked() {
                    match std::fs::read_to_string(self.path.trim()) {
                        Ok(content) => text = Some(content),
                        Err(error) => self.status = Status::Bad(error.to_string()),
                    }
                }
            });
        }
        egui::ScrollArea::vertical()
            .id_salt("pasted")
            .max_height(70.0)
            .show(ui, |ui| {
                let hint = lang.pick("…or paste it here", "…o pégala aquí");
                let edit = egui::TextEdit::multiline(&mut self.text)
                    .hint_text(hint)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY);
                ui.add(edit);
            });
        if ui
            .button(lang.pick("Read the pasted table", "Leer la tabla pegada"))
            .clicked()
        {
            text = Some(self.text.clone());
        }
        self.import(lang, text?)
    }
}
