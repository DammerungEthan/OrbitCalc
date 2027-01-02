# Contributing to OrbitCalc

*[Leer en español](CONTRIBUTING.es.md)*

Thank you for helping. You can contribute with or without an AI assistant: the
rules and the review are the same for both. Issues and pull requests are welcome
in English or Spanish.

## Ways to help

- **Try it** on [Windows](https://github.com/DammerungEthan/OrbitCalc/issues/1) or
  [Wayland](https://github.com/DammerungEthan/OrbitCalc/issues/2) and say how it
  went. No programming needed.
- **Report a bug:** your system, the orbit (export it from *Orbit file…*), what
  you expected and what happened. A screenshot helps.
- **Improve the text:** the guides in `docs/` or a translation.
- **Write code:** the plan is in [AGENTS.md](AGENTS.md) (in Spanish) and the
  current state in [PROJECT_STATUS.md](PROJECT_STATUS.md).

For anything large, open an issue first. New physics beyond the two-body problem
(J2, drag, three bodies, transfers between planets) needs the maintainer's
approval before any work starts.

## Set up

You need a recent stable [Rust](https://rustup.rs/) with the 2024 edition.

```sh
git clone https://github.com/DammerungEthan/OrbitCalc.git
cd OrbitCalc
cargo run --release
```

## Before a pull request

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs these on Linux and Windows, and checks on Linux that the window draws
(`scripts/smoke.sh`, which needs Xvfb, scrot and python3).

If you pipe the tests, for example into `grep`, the exit code is lost; use
`set -o pipefail`.

## Code rules

- `src/physics/` and `src/models/` do not depend on the interface. New
  calculations go there.
- Every new calculation has a test with values obtained **outside** this library:
  a textbook, a published case or an independent computation. Say where they come
  from.
- SI units and radians inside; km, degrees and kg only in `models/` and the
  interface.
- Orbits are stored as `(p, e)`; `a < 0` for hyperbolas.
- All visible text is in English and Spanish (`Lang::pick`, or `Lang::term` for
  names from `models/`). If you only know one, say so in the pull request.
- Errors reach the interface as a kind of error, not as fixed sentences.
- Geometry is drawn from the exact equations, without perspective.
- At rest the application does not redraw; only the animation asks for frames.
- The `egui` font lacks some symbols (`⚙` and `⁻` show as boxes).
- Do not weaken a test to make it pass.

## Changes to the interface

Tests do not cover the drawing. Run the application, try the change in 2D and 3D
and in both languages, and **look**. Add a screenshot to the pull request. Update
`docs/GUIDE.md` and `docs/GUIA.md` if what the user sees changed.

## Pull requests

- One topic each, from a branch of your fork into `main`.
- Commit messages in English, in the imperative: `Add equal-time sectors`.
- Say what changed, why, how you checked it and what you could not check.
- **You must say whether you used AI** (see below). This also applies to issues.
- Contributions are published under the [Apache 2.0 license](LICENSE).

## If you use an AI assistant

AI help is welcome. **You are the author**: you answer for every line, as if you
had typed it.

**Declaring it is mandatory.** In the pull request or issue, name the tool and
say what it did (code, tests, text, translation). If you used none, write
"No AI used". A pull request without this statement will not be merged until it
is added.

- Point your tool at [AGENTS.md](AGENTS.md); many read it on their own.
- Read the whole diff before sending it, and be able to explain it.
- Check formulas and test values against a real source. Assistants can invent
  numbers and references, and a test that copies the code's own output proves
  nothing.
- Run the commands above yourself, or read their real output. "Should work" is
  not a result.
- Watch for unrelated edits, new dependencies, deleted or relaxed tests and code
  copied from elsewhere with an incompatible license.
- Do not give the assistant passwords or tokens, and do not let it publish issues,
  comments or releases that you have not read.
