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

/// The same burn added up piece by piece, without the logarithm: the propellant
/// leaves in `steps` equal parts and each gives `v_e·dm/m`, with `m` the mass
/// before it. Returns `[mass, speed gained]` after each part; the total tends to
/// [`delta_v`] from below as the parts get smaller.
pub fn burn_in_steps(
    exhaust_speed: f64,
    initial: f64,
    final_mass: f64,
    steps: u32,
) -> Vec<[f64; 2]> {
    let steps = steps.max(1);
    let part = (initial - final_mass) / f64::from(steps);
    let mut speed = 0.0;
    std::iter::once([initial, 0.0])
        .chain((0..steps).map(|k| {
            let mass = initial - part * f64::from(k);
            speed += exhaust_speed * part / mass;
            [mass - part, speed]
        }))
        .collect()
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
