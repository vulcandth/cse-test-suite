# Separate regression tests

**12 checks failed on [Core 5a45cbe7][game-5a45cbe7] and 46 checks failed on [Gen3 a7d64730][game-a7d64730].**

Core passed 1,404 of 1,416 checks. Gen3 passed 1,695 of 1,741 checks.
The tables below give the 58 failures in 7 groups.
A check is one Rust battle test on one game revision. Harness unit tests are counted separately.

The [previous report](https://github.com/vulcandth/cse-test-suite/blob/a03fe0e/docs/regressions.md) recorded 12 failures on each branch.
Those Flail and Reversal checks still fail on the same revisions. The other 34 failures come from new tests.

Each **Cause** explains the operation behind the result.
A **Possible correction** describes a change to test. A **Rule to confirm** identifies an open design decision.
The failure tables give results from unmodified CSE builds.
Each row shows one failed check. **Expected** gives the rule from the [source index](sources.md).
**Actual** gives the measured result. **Game commit** links to the exact source for that observation.
The control tables show only tests that passed.

| Test group | Failed checks | Difference on the reference game |
| --- | ---: | --- |
| [Flail and Reversal with more than 255 HP](#flail-and-reversal-with-more-than-255-hp) | 24 | Both moves change to a lower power one HP early at three limits. |
| [Link and Battle Tower opponent data](#link-and-battle-tower-opponent-data) | 2 | Gen3 reads the opponent's caught location as its level and shifts the following fields. |
| [Stockpile PP and the power of Dive and Leaf Blade](#stockpile-pp-and-the-power-of-dive-and-leaf-blade) | 7 | Gen3 uses later values for all three moves. |
| [Bounce attacks on the first turn](#bounce-attacks-on-the-first-turn) | 3 | Gen3 deals damage during the turn that should only charge Bounce. |
| [Minimum roll at 67 damage](#minimum-roll-at-67-damage) | 2 | Two Gen3 attacks deal one more HP of damage at the lowest roll. |
| [Speed after a stat drop](#speed-after-a-stat-drop) | 6 | Gen3 uses rounded Core percentages for three negative stages. |
| [Two-stage moves in Gen3](#two-stage-moves-in-gen3) | 14 | Three moves leave the stat unchanged. Fake Tears applies one stage. |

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

## Link and Battle Tower opponent data

**Cause.** Both branches of [LoadEnemyMon](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L5878-L5900) enter [InitEnemyMon](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L3909-L3933) with an existing party record. The copy skips three bytes from Pokérus to the level. [Gen3 expanded the caught data](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/317863cc1d0f65b07f72554875d45fa71f7960d0), so this distance is four bytes. The first copied byte is the caught location. The level becomes the status byte and both HP words start one byte early.

**Possible correction.** Advance from `MON_POKERUS` to `MON_LEVEL` using the difference between those constants. The [player path](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L3816-L3837) already advances four bytes.

**Local check.** With one additional `inc hl` in a temporary Gen3 build, both failing opponent checks and both player controls passed. The table records the unmodified build.

The [party tests](../tests/battles/link/party.rs) compare copies of one party record with caught location 12 and happiness 70. The species and happiness survive on both sides. These checks begin after party selection or transfer. They do not exercise a serial connection.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Link battle. Opponent enters the field. | Level 43, healthy, 61 of 120 HP. | Level 12, status byte 43, 0 of 15,616 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::party::link_entry_keeps_level_status_and_hp::opponent --> <!-- observed (12, 43, 0, 15616), expected (43, 0, 61, 120) --> |
| Battle Tower. Opponent enters the field. | Level 43, healthy, 61 of 120 HP. | Level 12, status byte 43, 0 of 15,616 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::party::tower_entry_keeps_level_status_and_hp::opponent --> <!-- observed (12, 43, 0, 15616), expected (43, 0, 61, 120) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Load the same record on the player side in each mode. | Level 43, healthy, 61 of 120 HP. |
| Core. Repeat both modes on each side. | Level 43, healthy, 61 of 120 HP. |

## Stockpile PP and the power of Dive and Leaf Blade

**Cause.** The [Stockpile](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L292), [Dive](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L327) and [Leaf Blade](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L384) records supply the base PP or power to the move loader. The [initial import](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/32752d3d0e80a316698256bb04db9e31ecf1550a) already contains all three values. The wrong power also changes damage at both ends of the range.

**Rule to confirm.** Check whether Gen3 intends the later balance changes. The import describes animations but gives no exception for these values. Use Generation III until the maintainers specify one.

The [Stockpile](../tests/battles/moves/stockpile.rs), [Dive](../tests/battles/moves/dive.rs) and [Leaf Blade](../tests/battles/moves/leaf_blade.rs) checks use the [archived move articles](move-sources.md), revisions 720450, 720556 and 709629. The neutral damage checks use the same [attack helper](../tests/battles/support/attacks.rs) as their controls.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Stockpile. Initial PP. | 10 PP. | 20 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::stockpile::move_data --> <!-- observed 20, expected 10 --> |
| Dive. Move data. | Power 60. | Power 80. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::dive::move_data --> <!-- observed 80, expected 60 --> |
| Dive. Lowest damage roll. | 23 HP. | 30 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::dive::damage_at_the_lowest_roll --> <!-- observed 30, expected 23 --> |
| Dive. Highest damage roll. | 28 HP. | 36 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::dive::damage_at_the_highest_roll --> <!-- observed 36, expected 28 --> |
| Leaf Blade. Move data. | Power 70. | Power 90. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::leaf_blade::move_data --> <!-- observed 90, expected 70 --> |
| Leaf Blade. Lowest damage roll. | 21 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::leaf_blade::damage_at_the_lowest_roll --> <!-- observed 27, expected 21 --> |
| Leaf Blade. Highest damage roll. | 25 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::leaf_blade::damage_at_the_highest_roll --> <!-- observed 32, expected 25 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Swallow in place of Stockpile. | The record has 10 PP. |
| Use Water Gun in place of Dive, or Magical Leaf in place of Leaf Blade. | Power 40 and 60 respectively. Both neutral damage endpoints match. |
| Keep Dive or Leaf Blade and use Protect on the striking turn. | The target loses no HP. |

## Bounce attacks on the first turn

**Cause.** The [Bounce record](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L376) selects a normal hit. It never reaches the [charging command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5380-L5445).

**Possible correction.** Run a charging turn with the user airborne, then apply the strike and the paralysis check on the next turn.

All three [Bounce](../tests/battles/moves/bounce.rs) tests check the first turn before comparing damage or testing Protect. [とびはねる](https://wiki.pokemonwiki.com/wiki/とびはねる), revision 715317, requires two turns. The later assertions have not yet run.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Maximum roll. First turn. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::bounce::damage_at_the_highest_roll --> <!-- observed 1, expected 0 --> |
| Minimum roll. First turn. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::bounce::damage_at_the_lowest_roll --> <!-- observed 1, expected 0 --> |
| Protect on turn two. First turn. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::bounce::protect_prevents_damage --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Fly in place of Bounce with the same two battlers. | No hit on turn one. Both endpoints match on turn two and Protect blocks that strike. |

## Minimum roll at 67 damage

**Cause.** The [variation command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1516-L1565) retains the earlier 217 through 255 range. At 67 damage, rounding down 67 × 217 / 255 gives 57. Rounding down 67 × 85 / 100 gives 56.

**Possible correction.** Use a uniformly distributed integer from 85 through 100 and divide by 100 on Gen3.

The [Hydro Cannon](../tests/battles/moves/hydro_cannon.rs) and [Water Spout](../tests/battles/moves/water_spout.rs) tests use a full-health Typhlosion against Snorlax. [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ), revision 731294, distinguishes the two generation ranges. Both endpoints are checked on the same pair.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Hydro Cannon. Minimum roll. | 56 HP. | 57 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::hydro_cannon::damage_at_the_lowest_roll --> <!-- observed 57, expected 56 --> |
| Water Spout. Minimum roll. | 56 HP. | 57 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::water_spout::damage_at_the_lowest_roll --> <!-- observed 57, expected 56 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change only the roll to the maximum for each move. | Both attacks deal 67 HP. |

## Speed after a stat drop

**Cause.** The [stage routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L6664-L6759) uses [28, 33 and 66 percent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/battle/stat_multipliers.asm) at −5, −4 and −1. Core uses those multipliers. Gen3 uses 2/7, 2/6 and 2/3, discarding fractions only after multiplication.

**Possible correction.** Use the Generation III fractions in the stat multiplier table for Gen3. Check both sites that include it.

The [Speed tests](../tests/battles/stages/speed.rs) start with two identical Mew at 120 Speed. [ランク補正](https://wiki.pokemonwiki.com/wiki/ランク補正), revision 668708, lists the two generation columns.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Speed at −5. | Speed 34. | Speed 33. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::speed::minus_five::player --> <!-- observed 33, expected 34 --> |
| Opponent. Speed at −5. | Speed 34. | Speed 33. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::speed::minus_five::opponent --> <!-- observed 33, expected 34 --> |
| Player. Speed at −4. | Speed 40. | Speed 39. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::speed::minus_four::player --> <!-- observed 39, expected 40 --> |
| Opponent. Speed at −4. | Speed 40. | Speed 39. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::speed::minus_four::opponent --> <!-- observed 39, expected 40 --> |
| Player. Speed at −1. | Speed 80. | Speed 79. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::speed::minus_one::player --> <!-- observed 79, expected 80 --> |
| Opponent. Speed at −1. | Speed 80. | Speed 79. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::speed::minus_one::opponent --> <!-- observed 79, expected 80 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change only the stage to −6, −3, −2 or 0. | Speed is 30, 48, 60 or 120 on either side. |
| Use the same stage and battler on Core. | Speed is 33, 39 or 79 at −5, −4 or −1 respectively. |

## Two-stage moves in Gen3

**Cause.** The [Tail Glow and Feather Dance entries](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L330-L333) and [Metal Sound](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L355) select a normal hit with zero power. [Fake Tears](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L349) calls the one-stage effect despite the two-stage comment.

**Possible correction.** Use the two-stage effects for these four moves. Check the cap separately when the remaining change is only one stage.

The [move index](move-sources.md) cites Feather Dance (710147), Metal Sound (739318), Tail Glow (671525) and Fake Tears (735061). Tail Glow gained a third stage in Generation V. Gen3 expects two. The same [stage helper](../tests/battles/support/moves.rs) runs on either side.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Feather Dance. Attack starts at 0. | Stage -2. | Stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::featherdance::lowers_attack_two_stages::player --> <!-- observed 0, expected -2 --> |
| Player. Feather Dance. Attack starts at -5. | Stage -6. | Stage -5. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::featherdance::stops_at_the_stage_limit::player --> <!-- observed -5, expected -6 --> |
| Opponent. Feather Dance. Attack starts at 0. | Stage -2. | Stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::featherdance::lowers_attack_two_stages::opponent --> <!-- observed 0, expected -2 --> |
| Opponent. Feather Dance. Attack starts at -5. | Stage -6. | Stage -5. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::featherdance::stops_at_the_stage_limit::opponent --> <!-- observed -5, expected -6 --> |
| Player. Metal Sound. Special Defense starts at 0. | Stage -2. | Stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::metal_sound::lowers_special_defense_two_stages::player --> <!-- observed 0, expected -2 --> |
| Player. Metal Sound. Special Defense starts at -5. | Stage -6. | Stage -5. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::metal_sound::stops_at_the_stage_limit::player --> <!-- observed -5, expected -6 --> |
| Opponent. Metal Sound. Special Defense starts at 0. | Stage -2. | Stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::metal_sound::lowers_special_defense_two_stages::opponent --> <!-- observed 0, expected -2 --> |
| Opponent. Metal Sound. Special Defense starts at -5. | Stage -6. | Stage -5. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::metal_sound::stops_at_the_stage_limit::opponent --> <!-- observed -5, expected -6 --> |
| Player. Tail Glow. Special Attack starts at 0. | Stage 2. | Stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::tail_glow::raises_special_attack_two_stages::player --> <!-- observed 0, expected 2 --> |
| Player. Tail Glow. Special Attack starts at 5. | Stage 6. | Stage 5. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::tail_glow::stops_at_the_stage_limit::player --> <!-- observed 5, expected 6 --> |
| Opponent. Tail Glow. Special Attack starts at 0. | Stage 2. | Stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::tail_glow::raises_special_attack_two_stages::opponent --> <!-- observed 0, expected 2 --> |
| Opponent. Tail Glow. Special Attack starts at 5. | Stage 6. | Stage 5. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::tail_glow::stops_at_the_stage_limit::opponent --> <!-- observed 5, expected 6 --> |
| Player. Fake Tears. Special Defense starts at 0. | Stage -2. | Stage -1. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fake_tears::lowers_special_defense_two_stages::player --> <!-- observed -1, expected -2 --> |
| Opponent. Fake Tears. Special Defense starts at 0. | Stage -2. | Stage -1. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fake_tears::lowers_special_defense_two_stages::opponent --> <!-- observed -1, expected -2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Start each affected stat at its limit. | The stage remains +6 for Tail Glow or −6 for the drops. |
| Change only the initial Special Defense stage to −5 for Fake Tears. | The drop stops at −6. |
| Use Charm on the same target in place of Feather Dance. | Attack falls by two stages, or one from −5. |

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
