# Project status

## Current phase

**Phase 1 (mathematical foundation): complete.** Phase 2 has not started.

## Completed

- Validated orbit shapes (ellipse, parabola, hyperbola) and six Keplerian
  elements, with singularity detection.
- Geometry, velocities, energy, angular momentum, period, mean motion.
- Anomaly conversions, Kepler solvers, time of flight and its inverse.
- Body table (10 bodies) with sources; custom mass to `μ`.

## Pending

- Phase 2: eframe application, navigation, parameter controls, results, unit
  conversion and degree input, reference data and About views.
- Phase 3: 2D renderer, zoom, pan, reference elements and labels.
- Phase 4: integration, Windows testing, screenshots.

## Known bugs

None known.

## Architecture

```
src/lib.rs
src/physics/   no UI dependencies
  anomalies, celestial_bodies, constants, error, orbital_elements,
  orbital_energy, orbital_geometry, orbital_period, orbital_velocity
tests/         reference_orbits, validation_and_edge_cases
```

`ui/`, `visualization/`, `models/` and `validation/` will be created only when
they have content. Validation currently lives in `physics`, next to the types it
protects.

## Decisions

- Orbits are stored as `(p, e)`, which stays finite for parabolas.
- `a < 0` for hyperbolas.
- Angular momentum `L` uses the orbiting body's mass; the central-body mass only
  determines `μ`.

## Test status

17 tests pass; `cargo clippy --all-targets -- -D warnings` and
`cargo fmt --check` are clean. Linux only.

## Next task

Phase 2: add `eframe` (latest seen: 0.38.1; verify compatibility), `main.rs` and
the navigation shell.
