# Adding battle tests

Start with a single observable interaction and a control. Use the applicable [pinned game revision](README.md) for each target. Check that the chosen routine actually participates in the interaction on that branch.

## Evidence order

1. Check CSE's features, FAQ, changelog, [issues](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues), pull requests and explicit maintainer decisions at the tested revision. Intentional differences take precedence over retail. A report is a lead. Use code and history to explain what ran. The implementation alone cannot establish an expectation.
2. Check [Linathan’s Battle Mechanics Mega List](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0). Match the generation, game and conditions. Prefer an exact reproducible cartridge interaction over a general statement.
3. Use the [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/) for general mechanics. Record the article revision and applicable generation. If unavailable, use its [1 June 2025 archive](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601).
4. Resolve gaps against [Bulbapedia](https://bulbapedia.bulbagarden.net/), [Smogon](https://www.smogon.com/forums/), [The Cave of Dragonflies](https://www.dragonflycave.com/) and [Pokémon Database](https://pokemondb.net/).
5. Count [Showdown](https://github.com/smogon/pokemon-showdown) and [@pkmn/sim](https://www.npmjs.com/package/@pkmn/sim) together as one simulator implementation.

Map each new test or group to evidence in [docs/sources.md](docs/sources.md). Explain conflicting sources and your choice. Cite the specific rule and keep a link to the CSE revision. An existing PC test helps design the setup. Its expected value may use a different generation or a Polished Crystal option.

## Where a case belongs

* Put common rules under `tests/common/` and register the module in `tests/common/mod.rs`. For branch-specific rules use `tests/core.rs`, `tests/gen3.rs` or a child module of the applicable target.
* Use `Battle::new(PROFILE, side)` for a fresh machine. Test both values in `SIDES`. Use `load_move` or `species` for a 16-bit game index. Never assume that an in-memory ID equals a Pokédex number.
* Use the same inputs for the control except for the condition under test. Include neighboring integer values at rounding boundaries. Keep the expected result independent of ROM data and identify the failing input in the assertion.
* If a discrepancy survives a fixture check, retain the intended assertion. Record commit, reproduction command, expected and actual results, controls, evidence and uncertainties in [docs/regressions.md](docs/regressions.md). Mark only that case with a reasoned `#[ignore]` after reproducing it. Keep controls active and recheck ignored cases on every pin update. Remove the attribute when resolved.

## Another generation

Add `scripts/<target>.rev` with the full commit, a ROM-gated integration target in `Cargo.toml`, a Cargo alias, and `tests/<target>.rs`. The test binary name selects the checkout. Register the layout check in `src/rom.rs`. Validate the build tool version, bank layout, RAM fields, ID conversions and observation points before reusing helpers. Import only applicable groups, splitting the shared module if needed. Add the target to the workflow matrix, README and evidence index. Run both the old and new targets.

## Before submitting

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
cargo battle --no-fail-fast
cargo battle --no-fail-fast -- --ignored
```

Compare the last command's failures with the recorded results. Keep ROMs, saves, symbol files and local source checkouts out of Git.
