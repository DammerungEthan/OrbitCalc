//! Interface languages.
//!
//! Short interface texts are written in both languages where they are used, with
//! [`Lang::pick`], so that none can be left untranslated. Names that come from
//! the physics and model layers (bodies, quantities, calculations) are kept in
//! English there and translated here with [`Lang::term`].

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Es,
}

impl Lang {
    pub const ALL: [Self; 2] = [Self::En, Self::Es];

    /// ISO 639-1 code, used to remember the choice.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }

    /// Accepts a language code or a locale name such as `es_PE.UTF-8`.
    pub fn from_locale(locale: &str) -> Option<Self> {
        let language = locale.split(['_', '-', '.']).next()?;
        Self::ALL.into_iter().find(|l| l.code() == language)
    }

    /// The language's own name.
    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
        }
    }

    pub fn pick<'a>(self, english: &'a str, spanish: &'a str) -> &'a str {
        match self {
            Self::En => english,
            Self::Es => spanish,
        }
    }

    /// Translates a name from the model layer; unknown ones stay in English.
    pub fn term(self, english: &'static str) -> &'static str {
        match self {
            Self::En => english,
            Self::Es => spanish(english).unwrap_or(english),
        }
    }
}

/// Spanish for the English names used by the physics and model layers.
pub fn spanish(english: &str) -> Option<&'static str> {
    Some(match english {
        // Bodies.
        "Sun" => "Sol",
        "Mercury" => "Mercurio",
        "Venus" => "Venus",
        "Earth" => "Tierra",
        "Moon" => "Luna",
        "Mars" => "Marte",
        "Jupiter" => "Júpiter",
        "Saturn" => "Saturno",
        "Uranus" => "Urano",
        "Neptune" => "Neptuno",
        "Custom body (μ)" => "Cuerpo propio (μ)",
        "Custom body (mass)" => "Cuerpo propio (masa)",
        // Example orbits.
        "Low Earth orbit (LEO)" => "Órbita baja (LEO)",
        "Geostationary (GEO)" => "Geoestacionaria (GEO)",
        "Molniya" => "Molniya",
        "Sun-synchronous" => "Heliosíncrona",
        "Earth escape" => "Escape de la Tierra",
        // Calculation groups.
        "Orbital geometry" => "Geometría orbital",
        "Orbital dynamics" => "Dinámica orbital",
        "Orbital timing" => "Tiempos orbitales",
        // Calculations.
        "Semi-latus rectum" => "Semilado recto",
        "Semi-major axis" => "Semieje mayor",
        "Semi-minor axis" => "Semieje menor",
        "Eccentricity" => "Excentricidad",
        "Periapsis distance" => "Distancia al periapsis",
        "Apoapsis distance" => "Distancia al apoapsis",
        "Radius" => "Radio",
        "Orbital velocity (vis-viva)" => "Velocidad orbital (vis-viva)",
        "Circular velocity at r" => "Velocidad circular en r",
        "Escape velocity at r" => "Velocidad de escape en r",
        "Flight path angle" => "Ángulo de trayectoria",
        "Specific orbital energy" => "Energía orbital específica",
        "Specific angular momentum" => "Momento angular específico",
        "Total orbital energy" => "Energía orbital total",
        "Orbital angular momentum" => "Momento angular orbital",
        "Orbital period" => "Periodo orbital",
        "Mean motion" => "Movimiento medio",
        "Eccentric anomaly" => "Anomalía excéntrica",
        "Hyperbolic anomaly" => "Anomalía hiperbólica",
        "Mean anomaly" => "Anomalía media",
        "Time since periapsis" => "Tiempo desde el periapsis",
        // Formulas containing words.
        "not defined for a parabola" => "no definida en una parábola",
        // Quantities named in error messages.
        "semi-major axis" => "el semieje mayor",
        "eccentricity" => "la excentricidad",
        "periapsis distance" => "la distancia al periapsis",
        "central-body mass" => "la masa del cuerpo central",
        "gravitational parameter" => "el parámetro gravitacional",
        "spacecraft mass" => "la masa de la nave",
        "semi-latus rectum" => "el semilado recto",
        "radius" => "el radio",
        "velocity" => "la velocidad",
        "position" => "la posición",
        "circular velocity" => "la velocidad circular",
        "escape velocity" => "la velocidad de escape",
        "speed" => "la rapidez",
        "specific energy" => "la energía específica",
        "specific angular momentum" => "el momento angular específico",
        "orbital energy" => "la energía orbital",
        "angular momentum" => "el momento angular",
        "period" => "el periodo",
        "mean motion" => "el movimiento medio",
        "time from periapsis" => "el tiempo desde el periapsis",
        _ => return None,
    })
}
