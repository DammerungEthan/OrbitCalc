# OrbitCalc

An orbital mechanics calculator and visualizer for Keplerian orbits, written in
Rust, for students, educators and space science enthusiasts.

> **Status:** early development. The calculation library is implemented and
> tested. There is **no graphical application yet**; see [Roadmap](#roadmap).

## Screenshots

None yet: the interface has not been built.

## Features

- Elliptic (including circular), parabolic and hyperbolic orbits.
- Periapsis, apoapsis, semi-major and semi-minor axes, semi-latus rectum.
- Orbital, circular and escape velocity; vis-viva equation.
- Specific and total energy; specific and total angular momentum.
- Period, mean motion, time since periapsis and its inverse.
- True, eccentric, hyperbolic and mean anomaly conversions.
- Sun, Moon and the eight planets, plus custom `μ` or central-body mass.
- Input validation with descriptive errors and detection of singular elements.

## Installation

Requires a recent stable Rust toolchain with the 2024 edition (developed with
Rust 1.101). Install it with [rustup](https://rustup.rs/).

## Build instructions

```sh
cargo build --release
cargo test
```

Tested on Linux. Windows has not been tested yet.

## Usage

OrbitCalc is currently a library. Inputs and outputs are SI; angles are radians.

```rust
use orbitcalc::physics::{BodyId, OrbitShape, orbital_period};

fn main() -> Result<(), orbitcalc::physics::OrbitError> {
    let earth = BodyId::Earth.data();
    let orbit = OrbitShape::from_apsides(7_000e3, 42_000e3)?;
    let seconds = orbital_period::period(earth.mu, orbit)?;
    println!("period: {:.2} h", seconds / 3600.0);
    Ok(())
}
```

## Mathematical foundations

`μ = GM`, `p` is the semi-latus rectum, `e` the eccentricity, `ν` the true
anomaly and `a` the semi-major axis (negative for hyperbolas).

| Quantity | Equation |
|---|---|
| Orbit equation | `r = p / (1 + e cos ν)` |
| Semi-latus rectum | `p = a(1 − e²) = r_p(1 + e)` |
| Vis-viva | `v² = μ(2/r − 1/a)` |
| Circular / escape velocity | `√(μ/r)` / `√(2μ/r)` |
| Specific energy | `ε = −μ/(2a)` (0 for a parabola) |
| Specific angular momentum | `h = √(μp)` |
| Angular momentum | `L = m h`, with `m` the **orbiting** body's mass |
| Period (ellipse) | `T = 2π√(a³/μ)` |
| Kepler (ellipse) | `M = E − e sin E` |
| Kepler (hyperbola) | `M = e sinh H − H` |
| Barker (parabola) | `D + D³/3 = 2√(μ/p³) t`, `D = tan(ν/2)` |

### Assumptions

- Two point masses, and the orbiting body's mass is negligible (`m ≪ M`).
- Gravitational parameters are for each planet alone, without its moons.

### Reference data

Gravitational parameters come from JPL
([astrodynamic parameters](https://ssd.jpl.nasa.gov/astro_par.html),
[satellite physical parameters](https://ssd.jpl.nasa.gov/sats/phys_par/)),
planet radii and rotation periods from JPL
([planetary physical parameters](https://ssd.jpl.nasa.gov/planets/phys_par.html)),
and Sun and Moon radii and rotation periods from NASA NSSDC fact sheets. Each
entry in `src/physics/celestial_bodies.rs` records its source.

## Supported orbital models

Unperturbed two-body Keplerian conics.

## Limitations

- No N-body effects, oblateness (J2), drag, radiation pressure or maneuvers.
- The library does not check whether an orbit intersects the central body.
- `0 < |e − 1| < 1e-8` is rejected; use `e = 1` exactly.
- Rectilinear (zero angular momentum) trajectories are not supported.
- Double precision only. For very eccentric ellipses, times just before
  periapsis are resolved less finely (about `1e-7` rad at `e = 0.99999`).

## Roadmap

1. ~~Mathematical foundation~~
2. Desktop interface (`eframe`/`egui`)
3. Interactive 2D orbit visualization
4. Integration, refinement and Windows testing

## License

[MIT](LICENSE)
