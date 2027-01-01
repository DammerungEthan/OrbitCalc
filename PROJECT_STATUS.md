# Project status

## Current phase

**Phase 4 (refinement): in progress.** Only hands-on testing is left.

## Completed

- Phase 1: Keplerian mechanics library, body data, tests.
- Phase 2: eframe application with navigation, body selector, six element
  inputs with per-field errors, results, calculations, reference data, About.
- Phase 3: 2D renderer with adaptive conic sampling, zoom, pan, reset,
  reference elements, labels, radius and velocity vectors, scale bar.
- CI for Linux and Windows.

- Phase 4: collision-free label placement, error messages in display units,
  correct units for open-orbit anomalies, release binaries from CI, and a test
  that recomputes each shown result from its listed values.

- English and Spanish interface (`src/i18n.rs`), Settings window with About,
  and user guides in `docs/`.

- Animation in orbital time (`models/playback.rs`), with play/pause and speed.

## Pending

- Open the application on Windows and on a Wayland session.

## Known bugs

- Labels can still cross orbit lines and markers; one with no free place is
  hidden.

## Architecture

```
src/lib.rs          i18n, physics/ and models/, none depends on a UI
  models/           orbit (input to solution), calculations, playback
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

39 tests pass; clippy (`-D warnings`) and `fmt` are clean. The interface was
checked with screenshots on Linux (X11, virtual display). Idle CPU use is zero.

## Next task

Try the CI binary on Windows, then tag version 0.1.0.
