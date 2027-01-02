//! Colours of the drawings, for the dark and light themes, each with a set
//! that stays apart for colour-blind eyes (Okabe and Ito).

use std::sync::atomic::{AtomicU8, Ordering};

use eframe::egui::Color32;

pub struct Palette {
    pub canvas: Color32,
    pub orbit: Color32,
    pub body: Color32,
    pub spacecraft: Color32,
    pub apsis: Color32,
    pub velocity: Color32,
    pub reference: Color32,
    pub text: Color32,
    pub caption: Color32,
    /// The pinned orbit and those left behind by burns.
    pub ghost: Color32,
    /// Axes, graticules and other background lines.
    pub faint: Color32,
    pub angle: Color32,
    pub edge: Color32,
    /// Focus mark and targets.
    pub strong: Color32,
    pub success: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const DARK: Palette = Palette {
    canvas: rgb(12, 14, 20),
    orbit: rgb(90, 180, 255),
    body: rgb(70, 105, 160),
    spacecraft: rgb(255, 190, 60),
    apsis: rgb(120, 220, 160),
    velocity: rgb(240, 110, 110),
    reference: Color32::from_gray(160),
    text: Color32::from_gray(200),
    caption: Color32::from_gray(140),
    ghost: rgb(190, 130, 200),
    faint: Color32::from_gray(72),
    angle: rgb(200, 160, 255),
    edge: rgb(150, 185, 230),
    strong: Color32::WHITE,
    success: rgb(120, 220, 160),
};

const DARK_SAFE: Palette = Palette {
    orbit: rgb(86, 180, 233),
    spacecraft: rgb(230, 159, 0),
    apsis: rgb(0, 190, 140),
    velocity: rgb(240, 228, 66),
    ghost: rgb(204, 121, 167),
    success: rgb(0, 190, 140),
    ..DARK
};

const LIGHT: Palette = Palette {
    canvas: rgb(252, 252, 253),
    orbit: rgb(20, 100, 190),
    body: rgb(150, 178, 220),
    spacecraft: rgb(190, 105, 0),
    apsis: rgb(20, 120, 70),
    velocity: rgb(190, 40, 40),
    reference: Color32::from_gray(100),
    text: Color32::from_gray(35),
    caption: Color32::from_gray(90),
    ghost: rgb(130, 60, 150),
    faint: Color32::from_gray(205),
    angle: rgb(110, 70, 180),
    edge: rgb(60, 100, 160),
    strong: Color32::BLACK,
    success: rgb(20, 120, 70),
};

const LIGHT_SAFE: Palette = Palette {
    orbit: rgb(0, 114, 178),
    spacecraft: rgb(176, 112, 0),
    apsis: rgb(0, 130, 100),
    velocity: rgb(213, 94, 0),
    ghost: rgb(160, 70, 125),
    success: rgb(0, 130, 100),
    ..LIGHT
};

/// Bit 0: light theme. Bit 1: colour-blind set.
static CHOICE: AtomicU8 = AtomicU8::new(0);

pub fn choose(light: bool, safe: bool) {
    CHOICE.store(u8::from(light) | u8::from(safe) << 1, Ordering::Relaxed);
}

pub fn colors() -> &'static Palette {
    match CHOICE.load(Ordering::Relaxed) {
        1 => &LIGHT,
        2 => &DARK_SAFE,
        3 => &LIGHT_SAFE,
        _ => &DARK,
    }
}
