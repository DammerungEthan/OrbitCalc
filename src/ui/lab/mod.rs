//! Real objects: their published trajectories from JPL, followed in time and
//! compared with the two-body prediction.

mod search;
mod store;
mod views;

use std::time::Duration;

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{Closest, HorizonsError, Trajectory};
use orbitcalc::physics::ephemeris::Date;
use orbitcalc::physics::time::{Calendar, tdb_to_utc, utc_to_tdb};

use crate::net;

/// A trajectory ready to show.
pub struct Loaded {
    near: Trajectory,
    /// Object and Earth seen from the Sun.
    sun: Option<(Trajectory, Trajectory)>,
    closest: Closest,
}

impl Loaded {
    fn read(tables: &store::Tables) -> Result<Self, HorizonsError> {
        let near = Trajectory::parse(&tables.near)?;
        let sun = match &tables.sun {
            Some((object, earth)) => Some((Trajectory::parse(object)?, Trajectory::parse(earth)?)),
            None => None,
        };
        let closest = near.closest();
        Ok(Self { near, sun, closest })
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Tab {
    #[default]
    Follow,
    Compare,
    Sun,
}

#[derive(Default)]
pub struct Lab {
    finder: search::Finder,
    loaded: Option<Loaded>,
    tab: Tab,
    /// The shown instant, TDB.
    at: f64,
    /// Keep showing the present.
    live: bool,
    /// Where the prediction starts, TDB.
    start: f64,
}

impl Lab {
    fn open(&mut self, loaded: Loaded) {
        let (first, last) = loaded.near.span();
        let now = utc_to_tdb(net::now());
        // The present if the table covers it, else the closest approach.
        self.live = (first..=last).contains(&now);
        self.at = if self.live {
            now
        } else {
            loaded.closest.julian_day
        };
        self.start = (loaded.closest.julian_day - 1.0).max(first);
        self.loaded = Some(loaded);
    }
}

/// Year, month and day, and optionally the time, as editable numbers.
pub fn date_fields(ui: &mut egui::Ui, when: &mut Calendar, with_time: bool) -> bool {
    let mut changed = false;
    let Date { year, month, day } = &mut when.date;
    ui.horizontal(|ui| {
        let mut field = |ui: &mut egui::Ui, value: egui::DragValue<'_>| {
            changed |= ui.add(value).changed();
        };
        field(ui, egui::DragValue::new(year).range(1900..=2200));
        field(ui, egui::DragValue::new(month).range(1..=12));
        field(ui, egui::DragValue::new(day).range(1..=31));
        if with_time {
            field(
                ui,
                egui::DragValue::new(&mut when.hour)
                    .range(0..=23)
                    .suffix(" h"),
            );
            field(
                ui,
                egui::DragValue::new(&mut when.minute)
                    .range(0..=59)
                    .suffix(" min"),
            );
        }
    });
    changed
}

/// The instant shown, and the controls to change it.
fn clock(ui: &mut egui::Ui, lang: Lang, lab: &mut Lab) {
    let Some(loaded) = &lab.loaded else { return };
    let (first, last) = loaded.near.span();
    let now = utc_to_tdb(net::now());
    let covered = (first..=last).contains(&now);
    if lab.live && covered {
        lab.at = now;
        // Once a second is the one exception to not redrawing at rest.
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    } else {
        lab.live = false;
    }
    let closest = loaded.closest.julian_day;
    ui.horizontal_wrapped(|ui| {
        let label = lang.pick("Real time", "Tiempo real");
        ui.add_enabled_ui(covered, |ui| {
            ui.toggle_value(&mut lab.live, label)
                .on_disabled_hover_text(lang.pick(
                    "The table does not cover the present: download the object around today.",
                    "La tabla no cubre el presente: descarga el objeto alrededor de hoy.",
                ));
        });
        if ui
            .button(lang.pick("Closest approach", "Máximo acercamiento"))
            .clicked()
        {
            lab.at = closest;
            lab.live = false;
        }
        let slider = egui::Slider::new(&mut lab.at, first..=last).show_value(false);
        if ui.add(slider).changed() {
            lab.live = false;
        }
        let mut shown = Calendar::from_julian_day(tdb_to_utc(lab.at));
        if date_fields(ui, &mut shown, true) && shown.date.is_valid() {
            lab.at = utc_to_tdb(shown.julian_day()).clamp(first, last);
            lab.live = false;
        }
    });
    ui.monospace(format!(
        "{} UTC  ·  {} TDB",
        Calendar::from_julian_day(tdb_to_utc(lab.at)),
        Calendar::from_julian_day(lab.at)
    ));
}

pub fn show(ui: &mut egui::Ui, lang: Lang, lab: &mut Lab) {
    egui::Panel::left("lab_search")
        .default_size(330.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    if let Some(loaded) = lab.finder.show(ui, lang) {
                        lab.open(loaded);
                    }
                });
        });
    egui::CentralPanel::default().show(ui, |ui| {
        ui.weak(lang.pick(
            "For learning only: no impact probabilities, not a warning service.",
            "Solo para aprender: no calcula probabilidades de impacto ni es una alerta.",
        ));
        let Some(loaded) = &lab.loaded else {
            ui.label(lang.pick(
                "Choose an object on the left, open a saved one or import a Horizons table.",
                "Elige un objeto a la izquierda, abre uno guardado o importa una tabla de \
                 Horizons.",
            ));
            return;
        };
        let (first, last) = loaded.near.span();
        ui.heading(&loaded.near.target);
        ui.weak(format!(
            "NASA/JPL Horizons · {} {} · {} {} – {} (TDB)",
            lang.pick("computed", "calculada el"),
            loaded.near.retrieved,
            lang.pick("table", "tabla"),
            Calendar::from_julian_day(first),
            Calendar::from_julian_day(last),
        ));
        ui.horizontal(|ui| {
            for (tab, name) in [
                (Tab::Follow, lang.pick("Follow", "Seguir")),
                (
                    Tab::Compare,
                    lang.pick("Predicted vs published", "Predicha y publicada"),
                ),
                (Tab::Sun, lang.pick("Round the Sun", "Alrededor del Sol")),
            ] {
                ui.selectable_value(&mut lab.tab, tab, name);
            }
        });
        clock(ui, lang, lab);
        ui.separator();
        let Some(loaded) = &lab.loaded else { return };
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| match lab.tab {
                Tab::Follow => views::follow(ui, lang, loaded, lab.at),
                Tab::Compare => views::compare(ui, lang, loaded, &mut lab.start, lab.at),
                Tab::Sun => views::around_the_sun(ui, lang, loaded, lab.at),
            });
    });
}
