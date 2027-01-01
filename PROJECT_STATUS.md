# Project status

## Current phase

**Phase 2 (desktop interface): complete.** Phase 3 has not started.

## Completed

- Phase 1: Keplerian mechanics library, body data, tests.
- Phase 2: eframe application with navigation, body selector, six element
  inputs with per-field errors, results, calculations, reference data, About.
- CI for Linux and Windows.

## Pending

- Phase 3: 2D renderer, zoom, pan, reference elements and labels.
- Phase 4: refinement, screenshots.

## Known bugs

None known.

## Architecture

```
src/lib.rs     physics/ and models/, neither depends on a UI
  models/      orbit (input to solution), calculations
src/main.rs    app.rs and ui/ (eframe)
tests/         reference_orbits, validation_and_edge_cases, models
```

Input validation lives in `physics` and `models`; there is no separate
`validation/` module.

## Decisions

- Orbits are stored as `(p, e)`, which stays finite for parabolas.
- `a < 0` for hyperbolas.
- Angular momentum `L` uses the orbiting body's mass; the central-body mass only
  determines `μ`.

## Test status

24 tests pass; clippy (`-D warnings`) and `fmt` are clean. The interface was
checked by hand on Linux (X11).

## Next task

Phase 3: orbit visualization.
