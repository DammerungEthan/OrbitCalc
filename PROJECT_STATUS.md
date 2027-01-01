# Project status

## Current phase

**Phases 1–3 complete.** Phase 4 (refinement) has not started.

## Completed

- Phase 1: Keplerian mechanics library, body data, tests.
- Phase 2: eframe application with navigation, body selector, six element
  inputs with per-field errors, results, calculations, reference data, About.
- Phase 3: 2D renderer with adaptive conic sampling, zoom, pan, reset,
  reference elements, labels, radius and velocity vectors, scale bar.
- CI for Linux and Windows.

## Pending

- Phase 4: hands-on testing on Windows and Wayland, refinement.

## Known bugs

- Labels can overlap in small windows or for unusual orbit proportions.
- Physics error messages start in lower case.

## Architecture

```
src/lib.rs          physics/ and models/, neither depends on a UI
  models/           orbit (input to solution), calculations
src/main.rs         app.rs, ui/ (pages), visualization/ (eframe)
  visualization/    camera, curve, orbit_renderer, annotations
tests/              reference_orbits, validation_and_edge_cases, models
```

Input validation lives in `physics` and `models`; there is no separate
`validation/` module.

## Decisions

- Orbits are stored as `(p, e)`, which stays finite for parabolas.
- `a < 0` for hyperbolas.
- Angular momentum `L` uses the orbiting body's mass; the central-body mass only
  determines `μ`.

## Test status

29 tests pass; clippy (`-D warnings`) and `fmt` are clean. The interface was
checked with screenshots on Linux (X11, virtual display).

## Next task

Phase 4: try the application on Windows and on a real desktop session.
