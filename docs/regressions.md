# Separate regression tests

**12 checks failed on [Core 5a45cbe7][game-5a45cbe7] and 12 checks failed on [Gen3 a7d64730][game-a7d64730].**

Core passed 483 of 495 checks. Gen3 passed 486 of 498 checks.
The tables below give the 24 failures in one group.
A check is one Rust battle test on one game revision. Harness unit tests are counted separately.
The [previous report](https://github.com/vulcandth/cse-test-suite/blob/079c12d24efdcb18bd36e4c42d8570742b98e6c5/docs/regressions.md) combined both sides and both moves in each of three checks per build.
The same results now have separate tests so a fix can apply to one side or move at a time.

Each **Cause** explains the operation behind the result.
A **Possible correction** describes a change to test. A **Rule to confirm** identifies an open design decision.
The failure tables give results from unmodified CSE builds.
Each row shows one failed check. **Expected** gives the rule from the [source index](sources.md).
**Actual** gives the measured result. **Game commit** links to the exact source for that observation.
The control tables show only tests that passed.

| Test group | Failed checks | Difference on the reference game |
| --- | ---: | --- |
| [Flail and Reversal with more than 255 HP](#flail-and-reversal-with-more-than-255-hp) | 24 | Both moves change to a lower power one HP early at three limits. |

## Flail and Reversal with more than 255 HP

**Cause.** The [Core calculation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L3302-L3356) and [Gen3 calculation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3206-L3260) shift the product and maximum HP right twice when maximum HP exceeds 255.
The divisor loses its low two bits. The effective maximum is 324 for 325 HP and 520 for 522 HP.
At 115 of 325 HP, the quotient changes from 16 to 17 because the division uses 1,380 divided by 81.

**Possible correction.** Retain the full maximum HP as the divisor and discard the fraction after division.

**Rule to confirm.** Check whether Core should retain the inherited rounding behavior. The [earlier optimization](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/067d05eb11438415acc4df30950c0450a746f048) does not specify a different power rule.

The [Flail](../tests/battles/power/flail.rs) and [Reversal](../tests/battles/power/reversal.rs) tests read the power in register D at entry to `BattleCommand_DamageCalc`.
[きしかいせい](https://wiki.pokemonwiki.com/wiki/きしかいせい), revision 685835, gives the [power ranges](sources.md#flail-and-reversal).
Multiply current HP by 48 and divide by maximum HP. Discard the fraction.
[じたばた](https://wiki.pokemonwiki.com/wiki/じたばた), revision 715297, gives Flail the same calculation.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Reversal at 115 of 325 HP. | Power 80. | Power 40. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::reversal::power_80_at_115_of_325_hp::player --> <!-- observed 40, expected 80 --> |
| Opponent. Reversal at 115 of 325 HP. | Power 80. | Power 40. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::reversal::power_80_at_115_of_325_hp::opponent --> <!-- observed 40, expected 80 --> |
| Player. Reversal at 223 of 325 HP. | Power 40. | Power 20. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::reversal::power_40_at_223_of_325_hp::player --> <!-- observed 20, expected 40 --> |
| Opponent. Reversal at 223 of 325 HP. | Power 40. | Power 20. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::reversal::power_40_at_223_of_325_hp::opponent --> <!-- observed 20, expected 40 --> |
| Player. Reversal at 358 of 522 HP. | Power 40. | Power 20. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::reversal::power_40_at_358_of_522_hp::player --> <!-- observed 20, expected 40 --> |
| Opponent. Reversal at 358 of 522 HP. | Power 40. | Power 20. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::reversal::power_40_at_358_of_522_hp::opponent --> <!-- observed 20, expected 40 --> |
| Player. Flail at 115 of 325 HP. | Power 80. | Power 40. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::flail::power_80_at_115_of_325_hp::player --> <!-- observed 40, expected 80 --> |
| Opponent. Flail at 115 of 325 HP. | Power 80. | Power 40. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::flail::power_80_at_115_of_325_hp::opponent --> <!-- observed 40, expected 80 --> |
| Player. Flail at 223 of 325 HP. | Power 40. | Power 20. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::flail::power_40_at_223_of_325_hp::player --> <!-- observed 20, expected 40 --> |
| Opponent. Flail at 223 of 325 HP. | Power 40. | Power 20. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::flail::power_40_at_223_of_325_hp::opponent --> <!-- observed 20, expected 40 --> |
| Player. Flail at 358 of 522 HP. | Power 40. | Power 20. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::flail::power_40_at_358_of_522_hp::player --> <!-- observed 20, expected 40 --> |
| Opponent. Flail at 358 of 522 HP. | Power 40. | Power 20. | [Core 5a45cbe7][game-5a45cbe7] <!-- test power::flail::power_40_at_358_of_522_hp::opponent --> <!-- observed 20, expected 40 --> |
| Player. Reversal at 115 of 325 HP. | Power 80. | Power 40. | [Gen3 a7d64730][game-a7d64730] <!-- test power::reversal::power_80_at_115_of_325_hp::player --> <!-- observed 40, expected 80 --> |
| Opponent. Reversal at 115 of 325 HP. | Power 80. | Power 40. | [Gen3 a7d64730][game-a7d64730] <!-- test power::reversal::power_80_at_115_of_325_hp::opponent --> <!-- observed 40, expected 80 --> |
| Player. Reversal at 223 of 325 HP. | Power 40. | Power 20. | [Gen3 a7d64730][game-a7d64730] <!-- test power::reversal::power_40_at_223_of_325_hp::player --> <!-- observed 20, expected 40 --> |
| Opponent. Reversal at 223 of 325 HP. | Power 40. | Power 20. | [Gen3 a7d64730][game-a7d64730] <!-- test power::reversal::power_40_at_223_of_325_hp::opponent --> <!-- observed 20, expected 40 --> |
| Player. Reversal at 358 of 522 HP. | Power 40. | Power 20. | [Gen3 a7d64730][game-a7d64730] <!-- test power::reversal::power_40_at_358_of_522_hp::player --> <!-- observed 20, expected 40 --> |
| Opponent. Reversal at 358 of 522 HP. | Power 40. | Power 20. | [Gen3 a7d64730][game-a7d64730] <!-- test power::reversal::power_40_at_358_of_522_hp::opponent --> <!-- observed 20, expected 40 --> |
| Player. Flail at 115 of 325 HP. | Power 80. | Power 40. | [Gen3 a7d64730][game-a7d64730] <!-- test power::flail::power_80_at_115_of_325_hp::player --> <!-- observed 40, expected 80 --> |
| Opponent. Flail at 115 of 325 HP. | Power 80. | Power 40. | [Gen3 a7d64730][game-a7d64730] <!-- test power::flail::power_80_at_115_of_325_hp::opponent --> <!-- observed 40, expected 80 --> |
| Player. Flail at 223 of 325 HP. | Power 40. | Power 20. | [Gen3 a7d64730][game-a7d64730] <!-- test power::flail::power_40_at_223_of_325_hp::player --> <!-- observed 20, expected 40 --> |
| Opponent. Flail at 223 of 325 HP. | Power 40. | Power 20. | [Gen3 a7d64730][game-a7d64730] <!-- test power::flail::power_40_at_223_of_325_hp::opponent --> <!-- observed 20, expected 40 --> |
| Player. Flail at 358 of 522 HP. | Power 40. | Power 20. | [Gen3 a7d64730][game-a7d64730] <!-- test power::flail::power_40_at_358_of_522_hp::player --> <!-- observed 20, expected 40 --> |
| Opponent. Flail at 358 of 522 HP. | Power 40. | Power 20. | [Gen3 a7d64730][game-a7d64730] <!-- test power::flail::power_40_at_358_of_522_hp::opponent --> <!-- observed 20, expected 40 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| User has 114 or 116 of 325 HP. | Power is 80 at 114 HP and 40 at 116 HP. |
| User has 222 or 224 of 325 HP. | Power is 40 at 222 HP and 20 at 224 HP. |
| User has 357 or 359 of 522 HP. | Power is 40 at 357 HP and 20 at 359 HP. |
| Only maximum HP changes to 324 or 520. | Power is 40 at 115/324, 20 at 223/324 and 20 at 358/520. |
| User has 97 or 316 maximum HP. | All five boundaries match on both sides for both moves on each branch. |

## Repeat the checks

1. [Build the reference games](../README.md#run-the-tests).
2. Run `cargo battle --no-fail-fast` for the ordinary tests and passing controls.
3. Run `cargo regressions` for all separate checks, or `cargo gen3 -- --ignored` for one branch.
4. Compare each failure with the applicable table. `python scripts/check-regressions.py gen3` repeats the run and checks the report automatically.
5. On a new revision, repeat each check and its controls. Update commit links only after checking the new revision.
6. Verify the cause, check the evidence and record the new result. For a resolved case remove its row and ignore setting. Keep the test and its expected result. Update totals and remove empty groups.

A failure gives `cargo regressions` a nonzero exit code.
The [GitHub job](../.github/workflows/test.yml) checks each test name and the observed and expected values in the HTML comments.
A new pass, a missing check, a changed result or a harness error requires review.

[game-5a45cbe7]: https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7
[game-a7d64730]: https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/a7d64730b8a0059f9d2730f31c9bee747aa19de4
