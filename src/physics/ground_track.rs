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

/// Angle of the spacecraft above the horizon of an observer on a sphere,
/// radians. `under` and `observer` are `[latitude, longitude]` in radians: the
/// point under the spacecraft and the observer. `distance` is from the centre.
pub fn elevation(under: [f64; 2], distance: f64, observer: [f64; 2], radius: f64) -> f64 {
    let [a, b] = [under[0], observer[0]];
    let cos = a.sin() * b.sin() + a.cos() * b.cos() * (under[1] - observer[1]).cos();
    let cos = cos.clamp(-1.0, 1.0);
    let sin = (1.0 - cos * cos).sqrt();
    (cos - radius / distance).atan2(sin)
}

/// A stretch of time during which the spacecraft is high enough.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pass {
    pub rise: f64,
    pub set: f64,
    /// Highest elevation and when it happens.
    pub elevation: f64,
    pub peak: f64,
    /// Already up at the start, or still up at the end: the limit is that of the
    /// search, not a crossing.
    pub rises_before: bool,
    pub sets_after: bool,
}

/// The stretches from `0` to `duration` with `elevation(t) >= minimum`, sampled
/// every `step` or less. Each maximum is refined, so that a pass shorter than a
/// step is still found.
pub fn passes<E>(
    elevation: impl Fn(f64) -> Result<f64, E>,
    duration: f64,
    step: f64,
    minimum: f64,
) -> Result<Vec<Pass>, E> {
    if !(duration > 0.0 && step > 0.0) {
        return Ok(Vec::new());
    }
    let count = (duration / step).ceil() as usize;
    let time = |k: usize| duration * k as f64 / count as f64;
    let values = (0..=count)
        .map(|k| elevation(time(k)))
        .collect::<Result<Vec<_>, E>>()?;
    let mut found: Vec<Pass> = Vec::new();
    for k in 0..=count {
        let highest =
            (k == 0 || values[k] >= values[k - 1]) && (k == count || values[k] > values[k + 1]);
        if !highest {
            continue;
        }
        // A second maximum of a pass already followed to its end.
        if let Some(last) = found.last_mut()
            && time(k) <= last.set
        {
            if values[k] > last.elevation {
                (last.elevation, last.peak) = (values[k], time(k));
            }
            continue;
        }
        // Golden-section search between the neighbouring samples.
        let (mut low, mut high) = (time(k.saturating_sub(1)), time((k + 1).min(count)));
        let golden = (5.0_f64.sqrt() - 1.0) / 2.0;
        for _ in 0..60 {
            let a = high - golden * (high - low);
            let b = low + golden * (high - low);
            if elevation(a)? < elevation(b)? {
                low = a;
            } else {
                high = b;
            }
        }
        let (mut peak, mut best) = (0.5 * (low + high), elevation(0.5 * (low + high))?);
        if values[k] > best {
            (peak, best) = (time(k), values[k]);
        }
        if best < minimum {
            continue;
        }
        // The crossing between an instant high enough and one too low.
        let crossing = |mut up: f64, mut down: f64| -> Result<f64, E> {
            for _ in 0..60 {
                let middle = 0.5 * (up + down);
                if elevation(middle)? >= minimum {
                    up = middle;
                } else {
                    down = middle;
                }
            }
            Ok(0.5 * (up + down))
        };
        let before = (0..=count)
            .rev()
            .find(|&i| time(i) < peak && values[i] < minimum);
        let after = (0..=count).find(|&i| time(i) > peak && values[i] < minimum);
        let rise = match before {
            Some(i) => crossing(time(i + 1).min(peak), time(i))?,
            None => 0.0,
        };
        let set = match after {
            Some(i) => crossing(time(i - 1).max(peak), time(i))?,
            None => duration,
        };
        found.push(Pass {
            rise,
            set,
            elevation: best,
            peak,
            rises_before: before.is_none(),
            sets_after: after.is_none(),
        });
    }
    Ok(found)
}
