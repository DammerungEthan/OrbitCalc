# OrbitCalc

An orbital mechanics calculator and visualizer for Keplerian orbits, written in
Rust, for students, educators and space science enthusiasts.

> **Status:** version 0.2 in development. Calculations, desktop interface and 2D
> and 3D visualization work on Linux; see [Roadmap](#roadmap).

See the **[user guide](docs/GUIDE.md)** ([en español](docs/GUIA.md)) for how to
use the application and read what it shows.

## Screenshots

![Elliptic orbit around Earth](docs/simulator.png)

![3D view of the orbit in the reference frame](docs/view3d.png)

![Hyperbolic trajectory with its asymptotes](docs/hyperbola.png)

## Features

- Elliptic (including circular), parabolic and hyperbolic orbits.
- Periapsis, apoapsis, semi-major and semi-minor axes, semi-latus rectum.
- Orbital, circular and escape velocity; vis-viva equation.
- Specific and total energy; specific and total angular momentum.
- Period, mean motion, time since periapsis and its inverse.
- True, eccentric, hyperbolic and mean anomaly conversions.
- Sun, Moon and the eight planets, plus custom `μ` or central-body mass.
- Input validation with descriptive errors and detection of singular elements.
- Warning when a trajectory would hit the central body.
- 2D view of the orbital plane, drawn to scale: focus, geometric centre,
  apsides, axes, asymptotes, radius and velocity vectors, direction of motion.
- 3D view of the reference frame (orthographic): reference plane, axes, line of
  nodes, orbit normal and arcs for `i`, `Ω`, `ω` and `ν`, with preset views.
- Zoom, pan, view reset, and toggles for reference lines, labels and vectors.
- Predictions: state at a future time, upcoming apsides, nodes and impact, when
  an altitude is reached, and a table that copies as CSV.
- Calculation pages showing each formula, the values used and the result.
- Animation of the spacecraft in orbital time, at an adjustable speed.
- Example orbits: low Earth, geostationary, Molniya, Sun-synchronous, escape.
- Export and import orbits as JSON files; the last orbit and view are restored.
- English and Spanish interface, chosen in *Settings* and remembered.

## Installation

Requires a recent stable Rust toolchain with the 2024 edition (developed with
Rust 1.101). Install it with [rustup](https://rustup.rs/).

On Linux, running the application needs an X11 or Wayland session with OpenGL.
No dedicated GPU is required.

Each CI run also attaches release binaries for Linux and Windows: open the run
under **Actions** and download `orbitcalc-Linux` or `orbitcalc-Windows`
(GitHub asks you to sign in, and keeps them for a limited time). On Linux, make the file executable with `chmod +x orbitcalc`.

## Build instructions

```sh
cargo build --release
cargo test
```

CI builds and tests on Linux and Windows.

To package a Linux AppImage in `dist/` (needs `curl` and `libxkbcommon-x11-0`):

```sh
packaging/linux/build-appimage.sh
```

The AppImage needs a `glibc` as recent as the binary requires (2.39 when built on
Debian 13), so it may not start on older distributions.

## Usage

```sh
cargo run --release
```

- **Orbit Simulator:** choose the central body, edit the elements and move the
  spacecraft with the true anomaly slider, or press *Play* to watch it move at
  the true rate. The slider beside it sets orbital seconds per real second.
- **3D:** switch with *2D / 3D*. Drag to rotate, right-drag (or Shift-drag) to
  move, or use the preset view buttons.
- **View (2D):** drag to pan, scroll to zoom, double-click or *Reset view* to fit.
  The view follows the orbit automatically until you pan or zoom; after that the
  scale stays fixed, so you can compare orbits.
- **Orbital Parameters:** the same inputs with explanations, plus spacecraft mass.
- **Predictions:** where the spacecraft will be and when, counted from its
  current position.
- **Calculations:** open *Values used* under a formula to inspect its inputs.
- **Reference Data:** body properties, with links to their sources.
- **Settings:** language, and *About* with a link to the guide. The first start
  uses the system language if it is Spanish or English.

Inputs use km, degrees and kg, with `.` as the decimal separator.

The `orbitcalc` crate can also be used as a library (SI units, radians):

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
| Perifocal to reference frame | `r = R3(Ω) R1(i) R3(ω) r_pf` |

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
- `0 < |e − 1| < 1e-8` is rejected; use `e = 1` exactly.
- Rectilinear (zero angular momentum) trajectories are not supported.
- Double precision only.
- The 3D view draws the central body as a plain sphere: no surface, rotation or
  axial tilt. The reference plane is not tied to any particular epoch.

## Roadmap

1. ~~Mathematical foundation~~
2. ~~Desktop interface~~
3. ~~Interactive 2D orbit visualization~~
4. Refinement and hands-on testing on Windows and Wayland
5. ~~3D view (0.2)~~

## License

[MIT](LICENSE)
