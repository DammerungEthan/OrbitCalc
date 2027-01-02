//! The point of a rotating body that lies under the spacecraft.

use std::f64::consts::{PI, TAU};

use super::orbital_elements::wrap_pi;

/// Latitude and east longitude, radians, under `position` (reference frame,
/// `+Z` along the rotation axis) after `time` seconds. The prime meridian is
/// taken to point along `+X` at time zero. A negative period turns backwards.
pub fn sub_point(position: [f64; 3], rotation_period: f64, time: f64) -> (f64, f64) {
    let [x, y, z] = position;
    let latitude = z.atan2(x.hypot(y));
    let turned = TAU * (time / rotation_period);
    let longitude = wrap_pi(y.atan2(x) - turned);
    debug_assert!(longitude <= PI);
    (latitude, longitude)
}
