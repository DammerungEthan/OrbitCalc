# Project status

## Current phase

**Version 0.5.0.** Phases A to G of the plan are done, except hands-on testing
on Windows and Wayland.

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

- 0.2: orthographic 3D view (`physics/orientation.rs`,
  `visualization/camera3d.rs`, `renderer3d.rs`).
- Predictions page (`models/prediction.rs`, `ui/predictions.rs`): future state,
  events up to any impact, altitude crossings, CSV table.

- Phase A of the plan in `AGENTS.md`: the orbit, view, speed and language are
  remembered; orbit files (`models/saved.rs`); example orbits
  (`models/examples.rs`); `widgets` and `renderer3d` split into modules; Linux
  AppImage script; CI cache and interface smoke test (`scripts/smoke.sh`). The
  smoke test passes in CI, and a cached run takes about 1.5 min instead of 5.5.

- Release 0.2.0 published with Linux and Windows binaries and SHA-256 sums,
  before the hands-on testing below.

- Phase B, started while Phase A still lacks the hands-on tests: hodograph and
  effective potential (`physics/representations.rs`,
  `visualization/spaces.rs`), and equal-time sectors as a layer of the 2D view
  (second law).
- Phase B closed: a pinned orbit to compare with (`ui/comparison.rs`) and
  rule-based explanations of the differences (`models/comparison.rs`).

- Release 0.3.0 published with the phase B views, also before the hands-on
  testing below.

- Phase C: elements from a state vector; launching the spacecraft and dragging
  it and the apsides on the 2D view; chained burns with budget, undo and redo
  (`models/maneuver.rs`); Hohmann and bi-elliptic assistant
  (`physics/transfers.rs`).
- Phase D: worked substitutions, challenges and seeded exercises
  (`models/challenge.rs`, `models/exercise.rs`), orbit codes, and reports with
  an SVG figure (`models/code.rs`, `models/report.rs`). Figures are SVG only.
- Phase E: web version (`src/web.rs`, `web/`, `scripts/web.sh`) with the orbit
  in the address; ground track (`ui/ground_track.rs`); keyboard control, light
  theme, colour-blind safe colours and size (`visualization/palette.rs`);
  Portuguese through a catalog keyed by the English text (`src/i18n/pt.rs`).
- Phase F: J2 drift, atmospheric decay, three-body problem and Lagrange points,
  interplanetary transfers (`ui/advanced/`, `models/perturbed.rs`,
  `models/interplanetary.rs`). J2 is optional in predictions and ground track.
- Phase G: laboratory of real objects (`physics/time.rs`, `models/horizons.rs`,
  `models/jpl.rs`, `ui/lab/`, `net.rs`), with recorded JPL answers in
  `tests/data/`; dated predictions.

- 0.5.0: the predicted position can be marked on the
  drawing; keys for what is dragged (`models::nudge`); labels keep off lines and
  markers where they can; the drawing can be saved as PNG; passes over a point
  on the ground (`physics/ground_track.rs`, `tests/passes.rs`). The passes are
  checked against a separate script and the in-view time of Larson & Wertz
  §5.3, quoted from memory: check it against the book.

- Learn page, first step of phase H (`docs/PROPUESTA.md`): lesson format
  (`models/lesson.rs`), formula subset and drawing (`models/formula.rs`,
  `visualization/math.rs`), one pilot lesson on the rocket equation in
  `content/`, and solved questions remembered. The lesson is marked unreviewed;
  its reading references (book chapters) were written from memory.

- Legal review (2027-01-01, not by a lawyer): third-party notices
  (`scripts/licenses.py`, shown in Settings and packaged), contact in the
  User-Agent sent to JPL, non-affiliation and AI notices, no OpenStax.

- After 0.5.0, not released: independent verification (`tests/verification.rs`:
  Newton's laws integrated numerically, geometry written apart, JPL Horizons
  states), a fix of the `J2` position prediction, which used the osculating
  axis as the mean one and drifted hundreds of km a day, and links to send
  improvements and corrections. The pilot lesson gained two more interactive
  figures and an exercise solved with the Maneuvers page.

## Pending

- **Next (noted 2027-01-02, not started):** commit, push to GitHub, release
  0.5.1 marked as pre-alpha (it carries the `J2` prediction fix that 0.5.0
  lacks) and update the web version.
- The binaries of releases 0.2.0 to 0.4.0 lacked the third-party notices and
  were removed when 0.5.0 was published.
- Other programs are also called OrbitCalc; no registration was found in a web
  search, which is not a trademark search.
- The maintainer has to approve the pilot lesson before more are written.

- The web version has been tried in Firefox only.
- The Portuguese text has not been reviewed by a native speaker.
- Open the application on Windows and on a Wayland session. The maintainer
  cannot, so reports are requested in [the Windows issue](https://github.com/DammerungEthan/OrbitCalc/issues/1) and
  [the Wayland issue](https://github.com/DammerungEthan/OrbitCalc/issues/2).

## Known bugs

- A label still crosses a line when all its places do; the grid of the 3D
  reference plane is not avoided, on purpose. One with no free place is hidden.

## Architecture

```
src/lib.rs          i18n, physics/ and models/, none depends on a UI
  models/           orbit (input to solution), calculations, playback
src/main.rs         app.rs, ui/ (pages), visualization/ (eframe)
  visualization/    camera, camera3d, curve, orbit_renderer, renderer3d, annotations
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

130 tests pass; clippy (`-D warnings`) and `fmt` are clean. The interface was
checked with screenshots on Linux (X11, virtual display). Idle CPU use is zero.

## Next task

None approved. The Windows and Wayland issues had no reports on 2027-01-01.
