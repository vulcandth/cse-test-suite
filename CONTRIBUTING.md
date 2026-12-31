# Adding battle and PC16 tests

Start with a single observable interaction and a control. Use the applicable [pinned game revision](README.md) for each target. Check that the chosen routine actually participates in the interaction on that branch.

## Evidence order

1. Check CSE's features, FAQ, changelog, [issues](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues), pull requests and explicit maintainer decisions at the tested revision. Intentional differences take precedence over retail. A report is a lead. Use code and history to explain what ran. The implementation alone cannot establish an expectation.
2. Check [Linathan’s Battle Mechanics Mega List](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0). Match the generation, game and conditions. Prefer an exact reproducible cartridge interaction over a general statement.
3. Use the [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/) for general mechanics. Record the article revision and applicable generation. If unavailable, use its [1 June 2025 archive](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601).
4. Resolve gaps against [Bulbapedia](https://bulbapedia.bulbagarden.net/), [Smogon](https://www.smogon.com/forums/), [The Cave of Dragonflies](https://www.dragonflycave.com/) and [Pokémon Database](https://pokemondb.net/).
5. Count [Showdown](https://github.com/smogon/pokemon-showdown) and [@pkmn/sim](https://www.npmjs.com/package/@pkmn/sim) together as one simulator implementation.

Map each new test or group to evidence in [docs/sources.md](docs/sources.md). Explain conflicting sources and your choice. Cite the specific rule and keep a link to the CSE revision. An existing PC test helps design the setup. Its expected value may use a different generation or a Polished Crystal option.

## Before recording a Core discrepancy

Repeat the exact interaction and a one-condition control on [original Crystal](README.md#compare-core-with-original-crystal). Verify the fixture inputs, turn order, random draw and the point where the result is read. Check the CSE change history against the original routine. Distinguish a new discrepancy, an incomplete CSE fix, an inherited game bug and an incorrect expectation. Correct faulty tests. Preserve intended assertions for game bugs.

Add a `**Crystal.**` paragraph to each comparable Core group in [the report](docs/regressions.md). Record the evidence and end that line with `<!-- crystal passes -->` when Crystal meets the expectation, or `<!-- crystal matches -->` when it reproduces the exact failure. Separate groups with different outcomes. Add the matching controls to [the replay list](scripts/crystal-controls.txt). If an interaction has no retail equivalent, document why and check the closest meaningful control. Never substitute a non-comparable fixture.

For cases under [tests/pc16](tests/pc16), add `**PC16.**` and `<!-- pc16 matches -->` or `<!-- pc16 passes -->`. Add the Crystal comparison too when the original implements the same interaction. If the upstream layout affects only a few rows, explain why. Append `<!-- pc16 passes -->` or `<!-- pc16 observed 47, expected 0 -->` after the affected row’s normal result. Put passing controls in [pc16-controls.txt](scripts/pc16-controls.txt). An upstream-only difference needs an explicit value there and an explanation in the source index. Verify with `python scripts/check-regressions.py core --crystal`.

## Where a case belongs

* Add ID and storage routines to `tests/pc16/`. Use the game’s conversion calls for fixtures, check the mapping independently and label deliberate memory stress tests. For saves, verify the writer and reader separately before testing a round trip.
* Put common rules under `tests/battles/` and register the module in `tests/battles/main.rs`. Wrap a branch-specific case in a core_only! or gen3_only! block next to its shared controls.
* Start with `use crate::support::prelude::*`, then `Battle::new(mon(...), mon(...))?` and `b.turn(...)?`. Use `Battle::builder(...).stage(...).start()?` for a starting stage. See [fixtures](tests/battles/fixtures.rs). For either orientation, use `battle`, `builder`, `play`, `held` and `both_sides!` in [support/sides.rs](tests/battles/support/sides.rs).
* A targeted `accuracy_roll`, `critical_roll`, `damage_roll`, `effect_roll` or `speed_tie_roll` must be consumed in the next turn. Use `rolls` for other required raw bytes, or `optional_rolls` for a decision that may be skipped. Check `turn.random_checks` when diagnosing which routine made the request. A neutral attack defaults to a hit, no critical, maximum damage and no optional secondary effect. [Move helpers](tests/battles/support/attacks.rs) keep those assumptions in one place.
* Use `Emulator::new(PROFILE, side)` for a routine-level test. Use `load_move` or `species` for a 16-bit game index. Never assume an in-memory ID equals a Pokédex number. Regenerate the typed identifiers with `python scripts/sync-ids.py` after building both pins.
* Use the same inputs for the control except for the condition under test. Include neighboring integer values at rounding boundaries. Keep the expected result independent of ROM data and identify the failing input in the assertion.
* If a discrepancy survives a fixture check, retain the intended assertion. Record commit, reproduction command, expected and actual results, controls, evidence and uncertainties in [docs/regressions.md](docs/regressions.md). Mark only that case with a reasoned `#[ignore]` after reproducing it. Keep controls active and recheck ignored cases on every pin update. Remove the attribute when resolved.

## Another generation

Add `scripts/<target>.rev` with the full commit, a ROM-gated integration target in `Cargo.toml`, a Cargo alias, and `tests/battles/<target>.rs`. The test root supplies PROFILE and GEN. Add the generation mapping in src/setup.rs. Register the layout check in `src/rom.rs`. Validate the build tool version, bank layout, RAM fields, ID conversions and observation points before reusing helpers. Import only applicable groups, splitting the shared module if needed. Add the target to the workflow matrix, README and evidence index. Run both the old and new targets.

## Before submitting

```sh
cargo fmt --all --check
rustfmt --edition 2024 --check tests/battles/main.rs
python scripts/sync-ids.py --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
cargo battle --no-fail-fast
cargo battle --no-fail-fast -- --ignored
```

Compare the last command's failures with the recorded results. Update the pass counts and totals at the top of the [report](docs/regressions.md) for both branches. Exclude harness unit tests from those counts. Run `python scripts/check-regressions.py gen3` and `python scripts/check-regressions.py core --crystal` to check the totals and each reported outcome.

Keep ROMs, saves, symbol files and local source checkouts out of Git.
