<p align="center">
  <img src="packaging/linux/orbitcalc.svg" width="96" alt="">
</p>

<h1 align="center">OrbitCalc</h1>

<p align="center">
  Calculate and <em>see</em> Keplerian orbits: change an element, watch the orbit answer.
</p>

<p align="center">
  <a href="https://github.com/DammerungEthan/OrbitCalc/actions/workflows/ci.yml"><img src="https://github.com/DammerungEthan/OrbitCalc/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="Apache 2.0 license"></a>
</p>

<p align="center">
  <a href="https://dammerungethan.github.io/OrbitCalc/">Try it in the browser</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="docs/GUIA.md">Guía en español</a>
</p>

OrbitCalc is a desktop orbital mechanics calculator and visualizer written in
Rust, for students, educators and space enthusiasts. Pick a central body, set the
six orbital elements and get the drawing, the numbers and the formulas behind
them, in English, Spanish or Portuguese. It works offline, and it also
[runs in the browser](https://dammerungethan.github.io/OrbitCalc/).

> **Pre-alpha.** The current version is 0.5.1: expect rough edges and changes. It
> fixes a J2 position prediction that drifted hundreds of km a day in 0.5.0, so
> update if you have that one.

![The orbit simulator showing an elliptic orbit around Earth](docs/simulator.png)

## Quick start

You need a recent stable Rust toolchain with the 2024 edition (developed with
Rust 1.101), which you can get from [rustup](https://rustup.rs/).

```sh
git clone https://github.com/DammerungEthan/OrbitCalc.git
cd OrbitCalc
cargo run --release
```

Then open **Examples** and load *Molniya*, switch to **3D**, and drag to look
around.

## What you can do

| | |
|---|---|
| **Any conic** | Circular, elliptic, parabolic and hyperbolic orbits around the Sun, the Moon, the eight planets or a custom body (by `μ` or mass). |
| **2D view** | The orbital plane to scale: foci, apsides, axes, asymptotes, radius and velocity vectors, direction of motion. |
| **3D view** | Reference plane, line of nodes, orbit normal and the arcs of `i`, `Ω`, `ω` and `ν`, with preset viewpoints. |
| **Other views** | The velocity hodograph, the effective potential and the areas swept in equal times. |
| **Compare** | Pin an orbit and change another: differences, and a plain explanation of why. |
| **Animation** | The spacecraft moves in orbital time, from real time to ×10 000 000. |
| **Real objects** | Follow asteroids from JPL data and compare their published path with the two-body prediction. |
| **Predictions** | State at a future time, next apsides, nodes and impact, when an altitude is reached, and a CSV table. |
| **Ground track** | The path over a turning planet or the Moon, and its passes over a point on the ground. |
| **Learn** | Lessons with derivations, figures and questions; so far one pilot lesson, on the rocket equation, written with AI and not yet reviewed by a person. |
| **Beyond two bodies** | J2 drift, atmospheric decay, Lagrange points and transfers between planets, each apart and with its limits stated. |
| **Calculations** | Every result with its formula and the values that went into it. |
| **Save and share** | The last orbit and view are restored; orbits export to and import from JSON. |
| **Accessibility** | Keyboard control, light theme, colour-blind safe colours and interface size. |

Built-in examples: low Earth, geostationary, Molniya, Sun-synchronous and Earth
escape. Invalid input is explained next to the field, and you are warned when a
trajectory would hit the body.

## Tour

### Orientation in space

![3D view of a Molniya orbit with its angles](docs/view3d.png)

### Open trajectories

![A hyperbolic escape from Earth with its asymptotes](docs/hyperbola.png)

### Predictions

![State after one hour, upcoming events and altitude crossings](docs/predictions.png)

### Show your work

![Formulas and results on the Calculations page](docs/calculations.png)

## Using the application

| Action | How |
|---|---|
| Move the spacecraft | Drag the `ν` slider, or press **Play** |
| Launch the spacecraft (2D) | Drag the tip of the velocity arrow; `Esc` cancels |
| Move the spacecraft or an apsis (2D) | Drag it |
| Zoom | Mouse wheel, or the **−** / **+** buttons |
| Pan (2D) | Drag |
| Rotate (3D) | Drag |
| Pan (3D) | Right-drag or Shift-drag |
| Fit the orbit again | Double-click or **Reset view** |

Inputs are in km, degrees and kg, with `.` as the decimal separator. The view
follows the orbit until you zoom or pan; after that the scale stays fixed, so you
can compare orbits. The [user guide](docs/GUIDE.md) explains every screen and how
to read it.

## Maneuvers and classroom use

Chain impulsive burns against a `Δv` budget, plan Hohmann and bi-elliptic
transfers, solve challenges the program checks, generate exercises from a seed,
see each formula worked step by step, and share an orbit as a one-line code or a
report with its figure.

## Installation

Download the [latest release](https://github.com/DammerungEthan/OrbitCalc/releases/latest);
no sign-in or Rust toolchain needed. `SHA256SUMS` lists the checksum of each file.

| File | For |
|---|---|
| `OrbitCalc-x86_64.AppImage` | Linux |
| `orbitcalc-linux-x86_64` | Linux, plain binary |
| `orbitcalc-windows-x86_64.exe` | Windows |

On Linux, make the file executable before running it:

```sh
chmod +x OrbitCalc-x86_64.AppImage
./OrbitCalc-x86_64.AppImage
```

The Linux files need `glibc` 2.39 or newer, so they may not start on older
distributions. To package the AppImage yourself (needs `curl` and
`libxkbcommon-x11-0`), run `packaging/linux/build-appimage.sh`, optionally with
the path of an already built binary.

### Platforms

| Platform | State |
|---|---|
| Linux, X11 | Checked on a virtual display |
| Linux, Wayland | Supported in the build, not yet tried: [help wanted](https://github.com/DammerungEthan/OrbitCalc/issues/2) |
| Windows | Built and tested in CI, interface not yet tried by hand: [help wanted](https://github.com/DammerungEthan/OrbitCalc/issues/1) |
| Web | Tried in Firefox and Edge |

The desktop application needs OpenGL; no dedicated GPU is required.

**Can you help?** We have not been able to try OrbitCalc on Windows or Wayland.
If you use either one, run it and say how it went in the
[Windows issue](https://github.com/DammerungEthan/OrbitCalc/issues/1) or the [Wayland issue](https://github.com/DammerungEthan/OrbitCalc/issues/2). A short "it works" is
useful too.

## Web version

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.132   # as wasm-bindgen in Cargo.lock
scripts/web.sh                                     # writes dist/web
python3 -m http.server -d dist/web                 # then open localhost:8000
```

It is published at <https://dammerungethan.github.io/OrbitCalc/> by the **Web**
workflow, run by hand. The address holds the orbit, so a link shares it.

## Use it as a library

The physics is independent of the interface and works in SI units and radians:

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

## The model

OrbitCalc solves the unperturbed two-body problem: two point masses, with the
orbiting one negligible (`m ≪ M`). `μ = GM`, `p` is the semi-latus rectum, `e`
the eccentricity, `ν` the true anomaly and `a` the semi-major axis (negative for
hyperbolas).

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

### Limitations

**Not for mission planning.** Real orbits drift from these results.

- The simulator has no N-body effects, oblateness, drag or radiation pressure.
  The **Advanced physics** page and the optional J2 drift are separate, simple
  models of some of them.
- `0 < |e − 1| < 1e-8` is rejected; use `e = 1` exactly.
- Rectilinear (zero angular momentum) trajectories are not supported.
- Double precision only.
- The laboratory draws published JPL paths; its predictions are two-body only.
- The 3D view draws the central body as a plain sphere, and its reference plane
  is not tied to any epoch.

### Reference data

Gravitational parameters come from JPL
([astrodynamic parameters](https://ssd.jpl.nasa.gov/astro_par.html),
[satellite physical parameters](https://ssd.jpl.nasa.gov/sats/phys_par/)) and are
for each planet alone, without its moons. Planet radii and rotation periods come
from JPL
([planetary physical parameters](https://ssd.jpl.nasa.gov/planets/phys_par.html)),
and those of the Sun and Moon from NASA NSSDC fact sheets. Each entry in
[`celestial_bodies.rs`](src/physics/celestial_bodies.rs) records its source.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
scripts/smoke.sh   # after a release build; needs Xvfb, scrot and python3
```

| Folder | Contents |
|---|---|
| `src/physics/` | Keplerian mechanics and body data |
| `src/models/` | Input in display units to results; predictions, orbit files, examples |
| `src/ui/`, `src/visualization/` | `egui` pages and the 2D and 3D drawings |
| `tests/` | Checks against reference values, numerical integration of Newton's laws and JPL Horizons states |
| `docs/` | User guides and screenshots |

CI runs these checks on Linux and Windows. The design decisions and the
improvement plan are in [AGENTS.md](AGENTS.md) (in Spanish), and the current state
in [PROJECT_STATUS.md](PROJECT_STATUS.md).

## Contributing

Found a mistake or have an idea? Use **Send feedback** in the application, or
open the [issue forms](https://github.com/DammerungEthan/OrbitCalc/issues/new/choose).

Help is welcome, with or without an AI assistant. Start with
[CONTRIBUTING.md](CONTRIBUTING.md) ([en español](CONTRIBUTING.es.md)).

## Roadmap

- **Now:** reports from Windows and Wayland users.
- **Ideas:** the plan in [AGENTS.md](AGENTS.md).

## License

[Apache 2.0](LICENSE). If you redistribute OrbitCalc, or something built from
it, keep the credits in [NOTICE](NOTICE) where your users or readers can see
them. Versions up to 0.4.0 were released under the MIT license.

The libraries, fonts and data that OrbitCalc includes keep their own licenses:
[THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). OrbitCalc is developed with
AI assistance and is not affiliated with or endorsed by NASA, JPL, Caltech or
the authors of the works it cites.
