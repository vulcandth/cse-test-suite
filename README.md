# cse-test-suite

[![Test](https://github.com/vulcandth/cse-test-suite/actions/workflows/test.yml/badge.svg)](https://github.com/vulcandth/cse-test-suite/actions/workflows/test.yml)

Run battle mechanics from [CrystalShireEngine](https://github.com/fellowship-of-the-roms/CrystalShireEngine) in a Game Boy Color emulator.
Each target builds a different game revision. Both targets run the [shared tests](tests/battles), then apply their own generation rules.

| Target | CSE revision | Branch-specific checks |
| --- | --- | --- |
| [Core](tests/battles/core.rs) | [`5a45cbe7d`](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7) | Generation II Hidden Power DVs and fixed-power Low Kick |
| [Gen3](tests/battles/gen3.rs) | [`a7d64730b`](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/a7d64730b8a0059f9d2730f31c9bee747aa19de4) | Generation III Hidden Power IVs, Low Kick weight bands and 16-bit species indexes |

Shared checks cover all 289 single-type matchups in both directions, dual types, Foresight, fixed damage, Flail, Reversal, Substitute, seven stat stages, Mist, Reflect and Light Screen.
The [source index](docs/sources.md) explains the expected results. [Known discrepancies](docs/regressions.md) include three HP boundaries on each branch.

## Run the tests

Install Rust 1.88 or newer, Git, Bash, GNU Make, a C compiler, standard Unix build tools and [RGBDS 1.0.4](https://github.com/gbdev/rgbds/releases/tag/v1.0.4).
Put the four RGBDS executables on your PATH or in `.local/rgbds/`. On Windows, use MSYS2 UCRT64 or WSL for the build. See [CSE installation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/INSTALL.md) for platform help.

```sh
git clone https://github.com/vulcandth/cse-test-suite.git
cd cse-test-suite
bash scripts/build-rom.sh core
cargo core
bash scripts/build-rom.sh gen3
cargo gen3
```

One checkout is enough to run its target. The script fetches the pinned commit into `.local/<target>` and builds `pokecrystal.gbc` with its matching `.sym`. It refuses a different HEAD or tracked source edits. Move an old checkout aside before changing pins. Build products stay local. No game save is needed.

| Command | Scope |
| --- | --- |
| `cargo test --locked` | Harness unit tests without a game build |
| `cargo battle` | Harness and both default battle suites |
| `cargo core type_chart` | Core type matchups |
| `cargo gen3 low_kick` | Gen3 weight checks |
| `cargo gen3 -- --list` | Test names |
| `cargo regressions` | Only documented discrepancies on both branches |
| `cargo gen3 power::reversal::power_80_at_115_of_325_hp -- --ignored` | One Gen3 regression on each side |
| `cargo battle --no-fail-fast -- --include-ignored` | All tests, including known failures |

CI builds each branch independently. The default tests must pass. A separate step verifies the names and values of every known discrepancy against the report. Running `cargo regressions` directly returns a failing status while the discrepancies remain.

## What runs

The [Rust harness](src/battle.rs) runs the compiled routines with [vibe-emu-core](https://crates.io/crates/vibe-emu-core/1.0.0).
It initializes RAM and the stack, resolves labels from the build's symbol table and uses CSE's own move and species ID conversion. Each test checks the player and enemy sides. The tests observe registers and battle RAM at specific points, including power before damage calculation. They do not drive menus, play complete turns, simulate link peers or verify animation timing.

Based on [vulcandth/pc-test-suite at 32c81cb](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb). The RGBDS symbol reader and emulator call pattern are adapted from [rom.rs](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/src/rom.rs) and [emulator.rs](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/src/emulator.rs). The [type chart](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/tests/battles/type_chart.rs) and [power tests](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/tests/battles/power) supplied test designs. Expected results are reviewed separately for CSE.

See [Contributing](CONTRIBUTING.md) to add a case or a generation.
