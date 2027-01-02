//! The ideal rocket: no drag, and an exhaust speed that does not change.

/// Standard gravity, m/s², exact by definition. It only converts specific
/// impulse into a speed: it is not the local gravity.
pub const STANDARD_GRAVITY: f64 = 9.806_65;

/// Effective exhaust speed, m/s, of a specific impulse in seconds.
pub fn exhaust_speed(specific_impulse: f64) -> f64 {
    specific_impulse * STANDARD_GRAVITY
}

/// Tsiolkovsky: change of speed from `initial` to `final_mass` with no outside
/// force. Any mass unit, the same for both.
pub fn delta_v(exhaust_speed: f64, initial: f64, final_mass: f64) -> f64 {
    exhaust_speed * (initial / final_mass).ln()
}

/// Propellant needed to give `delta_v` to what is left, `final_mass`.
pub fn propellant(exhaust_speed: f64, final_mass: f64, delta_v: f64) -> f64 {
    final_mass * (delta_v / exhaust_speed).exp_m1()
}

/// Speed gained going straight up in uniform gravity without air, after
/// burning for `burn_time` seconds.
pub fn vertical_delta_v(
    exhaust_speed: f64,
    initial: f64,
    final_mass: f64,
    gravity: f64,
    burn_time: f64,
) -> f64 {
    delta_v(exhaust_speed, initial, final_mass) - gravity * burn_time
}

/// The most a single stage can gain, carrying nothing, if `structure` is the
/// dry fraction of its full mass.
pub fn single_stage_limit(exhaust_speed: f64, structure: f64) -> f64 {
    -exhaust_speed * structure.ln()
}
