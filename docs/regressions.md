# Separate regression tests

**243 checks failed on [Core 5a45cbe7][game-5a45cbe7] and 1,647 checks failed on [Gen3 a7d64730][game-a7d64730].**

Core passed 11,687 of 11,930 checks. Gen3 passed 12,722 of 14,369 checks.
The tables below give the 1,890 failures in 153 groups.
A check is one Rust integration test on one game revision. Harness unit tests are counted separately.

The [previous report](https://github.com/vulcandth/cse-test-suite/blob/f7fd0ea/docs/regressions.md) recorded 238 failures on Core and 1634 on Gen3.
Those checks still fail on the same revisions. The other 18 failures come from new tests.

Each **Cause** explains the operation behind the result.
A **Possible correction** describes a change to test. A **Rule to confirm** identifies an open design decision.
The failure tables give results from unmodified CSE builds.
Each row shows one failed check. **Expected** gives the rule from the [source index](sources.md).
**Actual** gives the measured result. **Game commit** links to the exact source for that observation.
The control tables show only tests that passed.
Each Core group records a comparison with [original Crystal](sources.md#original-crystal-comparison), [PC16](sources.md#pc16-conversion-tables-and-save-data) or both.

| Test group | Failed checks | Difference on the reference game |
| --- | ---: | --- |
| [Flail and Reversal with more than 255 HP](#flail-and-reversal-with-more-than-255-hp) | 12 | Gen3 changes to a lower power one HP early at three limits. |
| [Link and Battle Tower opponent data](#link-and-battle-tower-opponent-data) | 26 | Gen3 reads the opponent's caught location as its level and shifts the following fields. |
| [Stockpile PP and the power of Dive and Leaf Blade](#stockpile-pp-and-the-power-of-dive-and-leaf-blade) | 7 | Gen3 uses later values for all three moves. |
| [Bounce attacks on the first turn](#bounce-attacks-on-the-first-turn) | 5 | Gen3 deals damage during the turn that should only charge Bounce. |
| [Minimum roll at 67 damage](#minimum-roll-at-67-damage) | 2 | Two Gen3 attacks deal one more HP of damage at the lowest roll. |
| [Speed after a stat drop](#speed-after-a-stat-drop) | 6 | Gen3 uses rounded Core percentages for three negative stages. |
| [Two-stage moves in Gen3](#two-stage-moves-in-gen3) | 14 | Three moves leave the stat unchanged. Fake Tears applies one stage. |
| [Spikes on a trainer switch](#spikes-on-a-trainer-switch) | 2 | A trainer can send in a grounded Pokémon without taking Spikes damage. |
| [Additional layers of Spikes](#additional-layers-of-spikes) | 6 | Gen3 still applies one eighth of maximum HP with two or three layers. |
| [Pursuit after Baton Pass](#pursuit-after-baton-pass) | 2 | The player gets the switch bonus against a trainer’s Baton Pass recipient. |
| [Pursuit against a voluntary switch](#pursuit-against-a-voluntary-switch) | 6 | Gen3 doubles final damage and can miss a switching target. |
| [Bad poison on return](#bad-poison-on-return) | 3 | A normal switch downgrades bad poison in Gen3. |
| [Temporary conditions after Baton Pass](#temporary-conditions-after-baton-pass) | 10 | Gen3 passes three additional Core conditions to the new member. |
| [Copying Baton Pass](#copying-baton-pass) | 4 | Mimic and Sketch cannot copy a successful Baton Pass in Gen3. |
| [Sand Tomb does not bind](#sand-tomb-does-not-bind) | 2 | Gen3 allows an ordinary switch immediately after Sand Tomb hits. |
| [PP restoration on the active Pokémon](#pp-restoration-on-the-active-pokémon) | 25 | Gen3 copies PP over the active Pokémon’s IV and personality bytes. |
| [Guard Spec. after switching and on turn six](#guard-spec-after-switching-and-on-turn-six) | 2 | Gen3 ties Guard Spec. to its user with no five-turn limit. |
| [X Accuracy in Gen3](#x-accuracy-in-gen3) | 2 | Gen3 bypasses accuracy checks instead of raising accuracy by one stage. |
| [Escape attempts against a faster opponent](#escape-attempts-against-a-faster-opponent) | 4 | Gen3 uses a lower threshold and resets the attempt count on Fight. |
| [Roaming Pokémon with sleep or freeze](#roaming-pokémon-with-sleep-or-freeze) | 2 | Sleep and freeze stop a roaming Raikou from fleeing on Gen3. |
| [Roar and Whirlwind against a higher level](#roar-and-whirlwind-against-a-higher-level) | 4 | Gen3 uses the Core draw for the level check. |
| [Player Teleport below the wild level](#player-teleport-below-the-wild-level) | 1 | A lower-level player can fail to Teleport on Gen3. |
| [Metal Powder and the damage calculation](#metal-powder-and-the-damage-calculation) | 22 | A Ditto holding Metal Powder takes just 2 HP from both attacks. |
| [Rounding a type item bonus](#rounding-a-type-item-bonus) | 14 | Gen3 applies a ten-percent boost at the Core step. |
| [Quick Claw activation](#quick-claw-activation) | 4 | Quick Claw moves a slow Gen3 holder first beyond the 20% range. |
| [Focus Band and King’s Rock activation](#focus-band-and-kings-rock-activation) | 8 | Both Gen3 item effects trigger above ten percent. |
| [BrightPowder against Water Gun](#brightpowder-against-water-gun) | 4 | Gen3 subtracts 20 accuracy units from Water Gun. |
| [Moves with an increased critical hit ratio](#moves-with-an-increased-critical-hit-ratio) | 50 | Neither branch recognizes the high-critical move list in the hit check. |
| [Critical hit ranks on Gen3](#critical-hit-ranks-on-gen3) | 12 | Gen3 retains the Core base chance, Focus Energy bonus and fixed species rank. |
| [Critical hit damage on Gen3](#critical-hit-damage-on-gen3) | 1 | A critical Tackle deals two less damage than twice the ordinary hit. |
| [Attainable damage rolls on Gen3](#attainable-damage-rolls-on-gen3) | 4 | Gen3 produces 21 distinct losses where the generation formula gives 16. |
| [Missing priority entries on Gen3](#missing-priority-entries-on-gen3) | 12 | Fake Out, Magic Coat, Revenge and Focus Punch return ordinary priority. |
| [Snatch against Protect on Gen3](#snatch-against-protect-on-gen3) | 2 | Snatch ties Protect instead of preceding it. |
| [Full paralysis on byte 63](#full-paralysis-on-byte-63) | 2 | Gen3 allows the user to move on byte 63. |
| [Combined accuracy and evasion stages on Gen3](#combined-accuracy-and-evasion-stages-on-gen3) | 44 | Gen3 multiplies the two ranks independently and misses at equal ranks. |
| [Foresight and lowered ranks on Gen3](#foresight-and-lowered-ranks-on-gen3) | 4 | Foresight cancels a user accuracy drop and retains a target evasion drop. |
| [Lock-On and hidden targets](#lock-on-and-hidden-targets) | 48 | Growl, String Shot and Foresight fail even after taking aim. |
| [Fly and Dig select opposite move lists](#fly-and-dig-select-opposite-move-lists) | 56 | Moves reach the wrong semi-invulnerable targets on both branches. |
| [Sky Uppercut against Fly](#sky-uppercut-against-fly) | 2 | Sky Uppercut misses an airborne target on Gen3. |
| [Dive and Bounce on Gen3](#dive-and-bounce-on-gen3) | 14 | Mew remains vulnerable to ordinary attacks on the first turn. |
| [Magnitude command dispatch on Gen3](#magnitude-command-dispatch-on-gen3) | 24 | Magnitude skips its power draw. Player and opponent attacks give different HP losses. |
| [Maximum sleep duration on Gen3](#maximum-sleep-duration-on-gen3) | 24 | All six moves can block five or six actions. |
| [Sleep turns spent using Snore or Sleep Talk](#sleep-turns-spent-using-snore-or-sleep-talk) | 4 | Gen3 keeps the reduced sleep count after a switch. |
| [Sleep Talk selection on Gen3](#sleep-talk-selection-on-gen3) | 8 | Bounce and Focus Punch can be called. Depleted moves and Rest succeed. |
| [Thaw timing on Gen3](#thaw-timing-on-gen3) | 6 | Natural thawing still uses the Core end-of-turn check. |
| [Fire moves against a frozen target](#fire-moves-against-a-frozen-target) | 6 | Fire Spin, Overheat and Eruption leave the Gen3 target frozen. |
| [Thawing on a miss or into Protect](#thawing-on-a-miss-or-into-protect) | 8 | Gen3 requires Flame Wheel and Sacred Fire to hit before the user thaws. |
| [Status damage before a slower attack](#status-damage-before-a-slower-attack) | 6 | Burn and poison already lowered Gen3 HP when the slower hit arrived. |
| [Will-O-Wisp inflicts poison](#will-o-wisp-inflicts-poison) | 6 | A healthy Gen3 target becomes poisoned. |
| [Fake Out on the first turn](#fake-out-on-the-first-turn) | 4 | The Gen3 target can act after a successful Fake Out. |
| [Move flinches during sleep on Gen3](#move-flinches-during-sleep-on-gen3) | 6 | Headbutt cannot interrupt waking, Snore or Sleep Talk. |
| [Gen3 confusion damage reads the wrong Attack](#gen3-confusion-damage-reads-the-wrong-attack) | 82 | Most self-hits deal 2 HP. A +6 boost gives different results on each side. |
| [Focus Band and confusion on Gen3](#focus-band-and-confusion-on-gen3) | 2 | A lethal self-hit bypasses Focus Band. |
| [Disable on a depleted move with PP Ups](#disable-on-a-depleted-move-with-pp-ups) | 12 | Disable succeeds at zero remaining PP if a move has one or more PP Ups. |
| [Disable duration on Gen3](#disable-duration-on-gen3) | 6 | Disable can persist for one, six or seven turns. |
| [Disable during Encore on Gen3](#disable-during-encore-on-gen3) | 2 | An encored and disabled Tackle stops the user from attacking. |
| [Bide duration on Gen3](#bide-duration-on-gen3) | 2 | One draw adds an extra turn before Bide releases. |
| [Protect during a Gen3 rampage](#protect-during-a-gen3-rampage) | 18 | The user remains locked or becomes confused after hitting Protect. |
| [Safeguard and Gen3 rampage confusion](#safeguard-and-gen3-rampage-confusion) | 6 | Safeguard prevents the user’s own confusion after a rampage. |
| [Rollout and Ice Ball damage on Gen3](#rollout-and-ice-ball-damage-on-gen3) | 24 | The multiplier also scales the two fixed damage points. |
| [Rage and Attack stages on Gen3](#rage-and-attack-stages-on-gen3) | 14 | Incoming hits leave the Attack stage unchanged. |
| [Fury Cutter damage on Gen3](#fury-cutter-damage-on-gen3) | 12 | Consecutive moves multiply damage and Splash resets the count. |
| [Triple Kick on Gen3](#triple-kick-on-gen3) | 14 | One accuracy roll sets up a random sequence with the Gen II damage multiplier. |
| [Focus Band during Double Kick on Gen3](#focus-band-during-double-kick-on-gen3) | 2 | A later hit can knock out a holder already saved by Focus Band. |
| [King’s Rock on Gen3 multi-hit moves](#kings-rock-on-gen3-multi-hit-moves) | 8 | Eligible moves have one chance to flinch and Twineedle still has a chance. |
| [Twineedle poisoning on Gen3](#twineedle-poisoning-on-gen3) | 4 | Steel can be poisoned and a broken substitute still blocks the second strike’s poison. |
| [Mirror Coat against Beat Up on Gen3](#mirror-coat-against-beat-up-on-gen3) | 2 | Mirror Coat returns the hit. The references disagree. |
| [Protection behind a substitute on Gen3](#protection-behind-a-substitute-on-gen3) | 6 | Protect, Detect and Endure fail behind the user’s own substitute. |
| [Trapping through protection on Gen3](#trapping-through-protection-on-gen3) | 12 | Mean Look, Spider Web and Block can trap a protected target. |
| [Knock Off and Trick against Endure on Gen3](#knock-off-and-trick-against-endure-on-gen3) | 4 | Knock Off leaves the item active and Trick leaves the user empty-handed. |
| [Recovery by time and weather on Gen3](#recovery-by-time-and-weather-on-gen3) | 66 | The time of day still affects recovery. Sunlight uses the old multiplier. |
| [Jump Kick and Hi Jump Kick crash damage on Gen3](#jump-kick-and-hi-jump-kick-crash-damage-on-gen3) | 12 | A miss or shield costs one eighth of the potential damage. |
| [Double-Edge recoil on Gen3](#double-edge-recoil-on-gen3) | 22 | Double-Edge still charges one quarter of damage. |
| [Volt Tackle recoil on Gen3](#volt-tackle-recoil-on-gen3) | 24 | Volt Tackle deals damage without recoil. |
| [Draining moves against a substitute on Gen3](#draining-moves-against-a-substitute-on-gen3) | 16 | Four absorption moves fail before reaching the substitute. |
| [Recoil against a substitute on Gen3](#recoil-against-a-substitute-on-gen3) | 16 | The user loses 1 HP regardless of damage to the substitute. |
| [Curse with both boosts capped on Gen3](#curse-with-both-boosts-capped-on-gen3) | 2 | Curse does not lower Speed when Attack and Defense are at +6. |
| [Destiny Bond duration on Gen3](#destiny-bond-duration-on-gen3) | 4 | The opponent taking a harmless action clears Destiny Bond early. |
| [Destiny Bond on the first Double Kick strike](#destiny-bond-on-the-first-double-kick-strike) | 4 | Gen3 takes the attacker down even when the attack stops after one strike. |
| [Mist after a switch or five turns on Gen3](#mist-after-a-switch-or-five-turns-on-gen3) | 14 | Mist leaves with the user, and it lasts too long if the user stays. |
| [Brick Break against screens on Gen3](#brick-break-against-screens-on-gen3) | 16 | The target keeps both screens and Reflect reduces Brick Break damage. |
| [Boosted critical hits against screens on Gen3](#boosted-critical-hits-against-screens-on-gen3) | 4 | Reflect and Light Screen still reduce critical hits when offense is higher. |
| [Damage after a Defense drop on Gen3](#damage-after-a-defense-drop-on-gen3) | 12 | Defense and Special Defense drops use Gen II integer percentages. |
| [Locked and recently allocated moves](#locked-and-recently-allocated-moves) | 26 | Both games free moves that are still locked or in the last 16 allocations. |
| [Old marks in the move collector](#old-marks-in-the-move-collector) | 4 | Both games keep unused moves when species or an earlier collection left a mark. |
| [Held items in the Day Care and PC buffer](#held-items-in-the-day-care-and-pc-buffer) | 12 | Leftovers becomes Thick Club on Core or Charcoal on Gen3 when an item ID is reused. |
| [Battle Tower rewards and unclaimed Mystery Gifts](#battle-tower-rewards-and-unclaimed-mystery-gifts) | 6 | After eight newer items the saved reward ID no longer identifies its item. |
| [Primary item table and Hall of Fame records](#primary-item-table-and-hall-of-fame-records) | 17 | The primary save overwrites 256 bytes in the Hall of Fame. Loading reads those same bytes. |
| [Save validation for the item table](#save-validation-for-the-item-table) | 4 | Changing the item count leaves both save copies marked valid. |
| [Battle Tower held item locks](#battle-tower-held-item-locks) | 8 | Only the third item survives through a lock. It occupies the first slot. |
| [Battle Tower duplicate species and held items](#battle-tower-duplicate-species-and-held-items) | 8 | The opponent can repeat the second species or a held item. A different item may be rejected. |
| [Repeating Sunny Day or Rain Dance](#repeating-sunny-day-or-rain-dance) | 8 | Gen3 resets active sun and rain to five turns. |
| [Weather damage before the two HP addition](#weather-damage-before-the-two-hp-addition) | 24 | Gen3 gains one extra HP of boosted damage and loses one extra HP on weakened hits. |
| [SolarBeam during a sandstorm](#solarbeam-during-a-sandstorm) | 4 | Gen3 omits the sandstorm penalty. |
| [Weather Ball type and damage](#weather-ball-type-and-damage) | 16 | Gen3 always uses Normal and deals 24 HP. |
| [Dive during weather and Future Sight](#dive-during-weather-and-future-sight) | 6 | Gen3 still takes storm damage and the delayed hit underwater. |
| [Sand Tomb binding damage](#sand-tomb-binding-damage) | 4 | Gen3 deals only the direct hit for Sand Tomb. |
| [Doom Desire attack turn](#doom-desire-attack-turn) | 4 | Gen3 applies all 54 HP immediately. |
| [Weather, Leftovers, Leech Seed and status damage](#weather-leftovers-leech-seed-and-status-damage) | 20 | Gen3 uses the Generation II order. The wrong effect can take the last HP. |
| [Future Sight relative to weather and Leftovers](#future-sight-relative-to-weather-and-leftovers) | 6 | Gen3 takes the delayed hit before the weather tick or item recovery. |
| [Opposing Thief and Covet in ordinary battles](#opposing-thief-and-covet-in-ordinary-battles) | 61 | Gen3 lets opponents steal the player’s items. |
| [Trick exchanges and received items](#trick-exchanges-and-received-items) | 41 | Trick spends PP without transferring either item. |
| [Recycle after a held item is consumed](#recycle-after-a-held-item-is-consumed) | 16 | Recycle leaves the position empty. |
| [Knock Off and held effects](#knock-off-and-held-effects) | 16 | Knock Off deals damage but leaves items usable. |
| [Thick Club and Light Ball below the stat cap](#thick-club-and-light-ball-below-the-stat-cap) | 68 | A doubled stat can jump to 999 while still below the limit. |
| [Thick Club and Light Ball after Transform](#thick-club-and-light-ball-after-transform) | 12 | Gen3 uses the original species for the damage bonus. |
| [Transform on the first turn of Dive](#transform-on-the-first-turn-of-dive) | 2 | Transform copies a target that is underwater. |
| [Charging moves write an invalid move ID on Gen3](#charging-moves-write-an-invalid-move-id-on-gen3) | 38 | Five charging moves save 198. Mimic and Sketch can stall while looking up its name. |
| [Sketch during a charge on Gen3](#sketch-during-a-charge-on-gen3) | 8 | Sketch copies Fly and Dig before their release. |
| [Copying a failed Mirror Move or Sleep Talk on Gen3](#copying-a-failed-mirror-move-or-sleep-talk-on-gen3) | 8 | Mimic and Sketch both lose the action. |
| [Mimic through Substitute and after Transform on Gen3](#mimic-through-substitute-and-after-transform-on-gen3) | 4 | Mimic succeeds despite a blocked target or transformed user. |
| [Mimic against a transformed target on Gen3](#mimic-against-a-transformed-target-on-gen3) | 2 | The target can supply Growl after Transform. The references disagree. |
| [Mimic and PP Ups on Gen3](#mimic-and-pp-ups-on-gen3) | 2 | The copied move loses the PP Up count on Mimic. |
| [Metronome selection on Gen3](#metronome-selection-on-gen3) | 16 | The game rerolls known moves and accepts four forbidden moves. |
| [Mirror Move on Gen3](#mirror-move-on-gen3) | 34 | The game copies the last opposing action and refuses known moves. |
| [Withdrawing a Pokémon with PP Ups on all four moves](#withdrawing-a-pokémon-with-pp-ups-on-all-four-moves) | 33 | The decoder overwrites friendship and can reach the level byte. Level 50 becomes 0. |
| [Pokérus and consecutive EV awards](#pokérus-and-consecutive-ev-awards) | 31 | Core loses the multiplier after HP. An odd award can double the next stat even without Pokérus. |
| [EV yields for individual species](#ev-yields-for-individual-species) | 13 | Five Johto species on both branches and three Hoenn species on Gen3 award different EVs. |
| [Base experience for seven Hoenn species](#base-experience-for-seven-hoenn-species) | 7 | Seven Gen3 species give a different base experience award. |
| [Effort for an active Exp. Share holder](#effort-for-an-active-exp-share-holder) | 2 | Both branches give the active holder two full EV yields. |
| [Effort at level 100](#effort-at-level-100) | 1 | Gen3 gives a level 100 Pokémon EVs after a knockout. |
| [Experience divided among participants](#experience-divided-among-participants) | 13 | Gen3 divides the base award early and can give every participant zero. |
| [The trainer bonus for an active Exp. Share holder](#the-trainer-bonus-for-an-active-exp-share-holder) | 3 | Gen3 rounds two parts of the same experience award separately. |
| [Friendship at the capture location and in a Luxury Ball](#friendship-at-the-capture-location-and-in-a-luxury-ball) | 15 | Gen3 doubles the gain at the capture location and omits the ball bonus. |
| [Eevee in the evening and at night](#eevee-in-the-evening-and-at-night) | 2 | Gen3 evolves Eevee into Espeon in both nighttime periods. |
| [Friendship evolution with an ordinary held item](#friendship-evolution-with-an-ordinary-held-item) | 6 | Any tested item above Everstone’s Gen3 index blocks friendship evolution. |
| [Wurmple with personality remainder four](#wurmple-with-personality-remainder-four) | 2 | Gen3 chooses Cascoon for the last Silcoon remainder. |
| [Shedinja arrives fainted](#shedinja-arrives-fainted) | 4 | Gen3 gives the new Shedinja zero HP. A wild opponent also supplies the maximum HP. |
| [Shedinja and the opposing stats](#shedinja-and-the-opposing-stats) | 4 | The defeated Pokémon can determine the new Shedinja’s stats on Gen3. |
| [Shedinja inherits the opponent’s held item](#shedinja-inherits-the-opponents-held-item) | 5 | A wild or trainer opponent can supply an extra item on Gen3. |
| [Shedinja inherits Ninjask’s status](#shedinja-inherits-ninjasks-status) | 4 | Shedinja copies a burn or poison on Gen3. |
| [Shedinja’s capture record](#shedinjas-capture-record) | 2 | Gen3 changes the level and location to gift values. |
| [Coins scattered by each side](#coins-scattered-by-each-side) | 30 | Gen3 counts twice the level for either side, including the opponent. |
| [Pay Day against a substitute](#pay-day-against-a-substitute) | 4 | Gen3 credits a hit absorbed by the substitute, even when it survives. |
| [Collecting Pay Day money](#collecting-pay-day-money) | 15 | Gen3 applies the Amulet Coin bonus and savings split to an incorrect starting amount. |
| [Pay Day in the Battle Tower](#pay-day-in-the-battle-tower) | 1 | Gen3 pays 60 coins for a Tower win. |
| [Pokérus reaches only one neighbor](#pokérus-reaches-only-one-neighbor) | 3 | Gen3 stops after a single direction from the first source. |
| [Pokérus days after transmission](#pokérus-days-after-transmission) | 12 | Gen3 restarts the duration on the newly infected party member. |
| [A four-day Pokérus infection between party members](#a-four-day-pokérus-infection-between-party-members) | 4 | Both games treat the second active infection as cured and leave slot 3 susceptible. |
| [Dive Ball while surfing on Pikachu](#dive-ball-while-surfing-on-pikachu) | 5 | Only the usual surfing sprite gets the water bonus. |
| [Heavy Ball and the weight adjustment](#heavy-ball-and-the-weight-adjustment) | 26 | The Gen3 rate stays at the ordinary Poké Ball value in all four nonzero weight bands. |
| [Moon Ball and other evolution items](#moon-ball-and-other-evolution-items) | 11 | A rejected evolution item can give the fourfold Moon Stone bonus. |
| [Nest Ball and fractional multipliers](#nest-ball-and-fractional-multipliers) | 12 | Discarding part of the multiplier early reduces the final rate by one. |
| [Timer Ball on the opening turns](#timer-ball-on-the-opening-turns) | 10 | The first throw gets a 1.3× multiplier and the maximum comes one turn early. |
| [Timer Ball in long battles](#timer-ball-in-long-battles) | 30 | The bonus drops below its maximum in three ranges, including after the turn counter stops increasing. |
| [One HP left with a large maximum](#one-hp-left-with-a-large-maximum) | 4 | The Gen3 rate can reach the full species rate and let a borderline roll catch. |
| [Catch rates for Raticate and the two Hoenn legends](#catch-rates-for-raticate-and-the-two-hoenn-legends) | 12 | Raticate uses its earlier rate, while Kyogre and Groudon use a later rate. |
| [Seeing opponents in the Tower and Colosseum](#seeing-opponents-in-the-tower-and-colosseum) | 20 | Both builds register opponents in battles excluded from the Pokédex. |
| [Pay Day after a capture](#pay-day-after-a-capture) | 20 | Gen3 collects scattered coins when the player catches the opponent. |
| [Capturing a transformed Pokémon](#capturing-a-transformed-pokémon) | 5 | Gen3 refills spent PP when a transformed target joins the party. |
| [Contest admission with full storage](#contest-admission-with-full-storage) | 4 | Both gates admit a full party when every box slot is occupied. |
| [Contest handoff into full Newbox storage](#contest-handoff-into-full-newbox-storage) | 6 | A failed allocation copies stale buffer moves into the lead Pokémon. |
| [The contest prize changes the caught ball](#the-contest-prize-changes-the-caught-ball) | 8 | Gen3 uses the last prize item when recording a Park Ball catch. |

## Flail and Reversal with more than 255 HP

**Cause.** The [Core calculation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L3302-L3356) and [Gen3 calculation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3206-L3260) shift the product and maximum HP right twice when maximum HP exceeds 255.
The divisor loses its low two bits. The effective maximum is 324 for 325 HP and 520 for 522 HP.
At 115 of 325 HP, the quotient changes from 16 to 17 because the division uses 1,380 divided by 81.

**Possible correction.** On Gen3 retain the full maximum HP as the divisor and discard the fraction after division.

Core matches [original Crystal](sources.md#original-crystal-comparison) at all three boundaries. Gen3 uses the Generation III full-precision rule.

The [Flail](../tests/battles/power/flail.rs) and [Reversal](../tests/battles/power/reversal.rs) tests read the power in register D at entry to `BattleCommand_DamageCalc`.
[きしかいせい](https://wiki.pokemonwiki.com/wiki/きしかいせい), revision 685835, gives the [power ranges](sources.md#flail-and-reversal).
Multiply current HP by 48 and divide by maximum HP. Discard the fraction.
[じたばた](https://wiki.pokemonwiki.com/wiki/じたばた), revision 715297, gives Flail the same calculation.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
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

The [room checks](../tests/battles/link/opening.rs) use the game’s sampler and `ReadBTTrainerParty` to build real teams, then run `DoBattle` to the start of the first turn. Each level is the room limit. Stats are Attack, Defense, Speed, Special Attack and Special Defense, in order. The shifted status can further penalize Attack or Speed. See the [level 50 lineup](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/battle_tower/parties.asm#L1950-L2018). The game loads Kingdra with 179 HP, then sends it out with zero. All 36 room checks and all four party checks passed with the symbolic skip in a temporary build.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Link battle. Opponent enters the field. | Level 43, healthy, 61 of 120 HP. | Level 12, status byte 43, 0 of 15,616 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::party::link_entry_keeps_level_status_and_hp::opponent --> <!-- observed (12, 43, 0, 15616), expected (43, 0, 61, 120) --> |
| Battle Tower. Opponent enters the field. | Level 43, healthy, 61 of 120 HP. | Level 12, status byte 43, 0 of 15,616 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::party::tower_entry_keeps_level_status_and_hp::opponent --> <!-- observed (12, 43, 0, 15616), expected (43, 0, 61, 120) --> |
| Room 10, lead Jolteon. | Level 10, healthy, 41 of 41 HP. | Level 0, status byte 10, 0 of 10,496 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_10_health --> <!-- observed (0, 10, 0, 10496), expected (10, 0, 41, 41) --> |
| Room 10, lead Jolteon. | Stats `[25, 24, 37, 34, 31]`. | Stats `[10496, 6400, 6144, 9472, 8704]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_10_stats --> <!-- observed [10496, 6400, 6144, 9472, 8704], expected [25, 24, 37, 34, 31] --> |
| Room 20, lead Umbreon. | Level 20, healthy, 81 of 81 HP. | Level 0, status byte 20, 0 of 20,736 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_20_health --> <!-- observed (0, 20, 0, 20736), expected (20, 0, 81, 81) --> |
| Room 20, lead Umbreon. | Stats `[46, 66, 46, 44, 72]`. | Stats `[10368, 11776, 16896, 11776, 11264]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_20_stats --> <!-- observed [10368, 11776, 16896, 11776, 11264], expected [46, 66, 46, 44, 72] --> |
| Room 30, lead Jolteon. | Level 30, healthy, 103 of 103 HP. | Level 0, status byte 30, 0 of 26,368 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_30_health --> <!-- observed (0, 30, 0, 26368), expected (30, 0, 103, 103) --> |
| Room 30, lead Jolteon. | Stats `[68, 64, 107, 96, 87]`. | Stats `[13184, 17408, 16384, 27392, 24576]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_30_stats --> <!-- observed [13184, 17408, 16384, 27392, 24576], expected [68, 64, 107, 96, 87] --> |
| Room 40, lead Tauros. | Level 40, healthy, 143 of 143 HP. | Level 0, status byte 40, 0 of 36,608 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_40_health --> <!-- observed (0, 40, 0, 36608), expected (40, 0, 143, 143) --> |
| Room 40, lead Tauros. | Stats `[119, 113, 127, 70, 94]`. | Stats `[36608, 30464, 28928, 32512, 17920]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_40_stats --> <!-- observed [36608, 30464, 28928, 32512, 17920], expected [119, 113, 127, 70, 94] --> |
| Room 50, lead Kingdra. | Level 50, healthy, 179 of 179 HP. | Level 0, status byte 50, 0 of 45,824 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_50_health --> <!-- observed (0, 50, 0, 45824), expected (50, 0, 179, 179) --> |
| Room 50, lead Kingdra. | Stats `[142, 143, 132, 144, 144]`. | Stats `[22912, 36352, 36608, 33792, 36864]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_50_stats --> <!-- observed [22912, 36352, 36608, 33792, 36864], expected [142, 143, 132, 144, 144] --> |
| Room 50, switch Houndoom. | Level 50, healthy, 178 of 178 HP. | Level 0, status byte 50, 0 of 45,568 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_50_slot_2_health --> <!-- observed (0, 50, 0, 45568), expected (50, 0, 178, 178) --> |
| Room 50, switch Houndoom. | Stats `[135, 98, 145, 157, 127]`. | Stats `[22784, 34560, 25088, 37120, 40192]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_50_slot_2_stats --> <!-- observed [22784, 34560, 25088, 37120, 40192], expected [135, 98, 145, 157, 127] --> |
| Room 50, replacement Shuckle. | Level 50, healthy, 123 of 123 HP. | Level 0, status byte 50, 0 of 31,488 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_50_slot_3_health --> <!-- observed (0, 50, 0, 31488), expected (50, 0, 123, 123) --> |
| Room 50, replacement Shuckle. | Stats `[60, 278, 52, 59, 279]`. | Stats `[15744, 15361, 5632, 13312, 15105]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_50_slot_3_stats --> <!-- observed [15744, 15361, 5632, 13312, 15105], expected [60, 278, 52, 59, 279] --> |
| Room 60, lead Kingdra. | Level 60, healthy, 211 of 211 HP. | Level 0, status byte 60, 0 of 54,016 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_60_health --> <!-- observed (0, 60, 0, 54016), expected (60, 0, 211, 211) --> |
| Room 60, lead Kingdra. | Stats `[169, 167, 161, 172, 172]`. | Stats `[27008, 43264, 42752, 41216, 44032]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_60_stats --> <!-- observed [27008, 43264, 42752, 41216, 44032], expected [169, 167, 161, 172, 172] --> |
| Room 70, lead Jolteon. | Level 70, healthy, 231 of 231 HP. | Level 0, status byte 70, 0 of 59,136 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_70_health --> <!-- observed (0, 70, 0, 59136), expected (70, 0, 231, 231) --> |
| Room 70, lead Jolteon. | Stats `[158, 145, 245, 222, 201]`. | Stats `[59136, 40448, 9280, 62720, 56832]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_70_stats --> <!-- observed [59136, 40448, 9280, 62720, 56832], expected [158, 145, 245, 222, 201] --> |
| Room 80, lead Jolteon. | Level 80, healthy, 263 of 263 HP. | Level 0, status byte 80, 1 of 1,793 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_80_health --> <!-- observed (0, 80, 1, 1793), expected (80, 0, 263, 263) --> |
| Room 80, lead Jolteon. | Stats `[179, 170, 281, 245, 221]`. | Stats `[896, 45824, 10880, 6400, 62720]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_80_stats --> <!-- observed [896, 45824, 10880, 6400, 62720], expected [179, 170, 281, 245, 221] --> |
| Room 90, lead Umbreon. | Level 90, healthy, 349 of 349 HP. | Level 0, status byte 90, 1 of 23,809 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_90_health --> <!-- observed (0, 90, 1, 23809), expected (90, 0, 349, 349) --> |
| Room 90, lead Umbreon. | Stats `[203, 278, 202, 188, 314]`. | Stats `[11904, 51969, 1408, 51712, 48129]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_90_stats --> <!-- observed [11904, 51969, 1408, 51712, 48129], expected [203, 278, 202, 188, 314] --> |
| Room 100, lead Houndoom. | Level 100, healthy, 347 of 347 HP. | Level 0, status byte 100, 1 of 23,297 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_100_health --> <!-- observed (0, 100, 1, 23297), expected (100, 0, 347, 347) --> |
| Room 100, lead Houndoom. | Stats `[276, 192, 284, 312, 252]`. | Stats `[23297, 5120, 12288, 7169, 14336]`. | [Gen3 a7d64730][game-a7d64730] <!-- test link::opening::room_100_stats --> <!-- observed [23297, 5120, 12288, 7169, 14336], expected [276, 192, 284, 312, 252] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Load the same record on the player side in each mode. | Level 43, healthy, 61 of 120 HP. |
| Core. Repeat both modes on each side. | Level 43, healthy, 61 of 120 HP. |
| All ten rooms and the two reserves in room 50. | The active species, item, moves and PP still match the selected record. Core preserves the health and all five stats too. |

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

The [move lock checks](../tests/battles/locks/charge.rs) give Eevee 3 PP and select Splash for Mew. The extra hit prevents the checks of the forced action, PP cost and release from running. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Maximum roll. First turn. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::bounce::damage_at_the_highest_roll --> <!-- observed 1, expected 0 --> |
| Minimum roll. First turn. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::bounce::damage_at_the_lowest_roll --> <!-- observed 1, expected 0 --> |
| Protect on turn two. First turn. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::bounce::protect_prevents_damage --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Bounce with 3 PP. Turn one. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::charge::bounce_pays_one_pp_on_charge::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Bounce with 3 PP. Turn one. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::charge::bounce_pays_one_pp_on_charge::opponent --> <!-- observed 1, expected 0 --> |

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

## Spikes on a trainer switch

**Cause.** The [Core trainer switch routines](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/ai/items.asm#L646-L688) and [Gen3 trainer switch routines](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/ai/items.asm#L646-L685) load the replacement and reset the participants. Neither calls SpikesDamage. The [Core replacement paths](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/core.asm#L2311-L2335) and [Gen3 replacement paths](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L2342-L2366) do call it after a faint.

**Crystal.** Inherited. The [original trainer switch](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/ai/items.asm#L649-L727) also leaves the grounded opponent at full HP. The matching player switch and a Baton Pass recipient both lose an eighth. Retain the symmetric entry rule. Neither game skips damage on every entry path. <!-- crystal matches -->

**Possible correction.** Check Spikes once after the voluntary trainer switch. Keep the separate checks for a faint and a link switch so a new member is never hit twice.

In [the entry tests](../tests/battles/hazards/grounded.rs), Forretress lays a single layer. The opponent recalls Mew and sends in Eevee. One eighth of 130 HP rounds down to 16. [Sources](sources.md#switches-and-entry-hazards).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Opponent. Opponent switches to Eevee. | Lose 16 HP. | Lost 0 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test hazards::grounded::grounded_member_loses_an_eighth::opponent --> <!-- observed 0, expected 16 --> |
| Gen3. Opponent. Opponent switches to Eevee. | Lose 16 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hazards::grounded::grounded_member_loses_an_eighth::opponent --> <!-- observed 0, expected 16 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Both. Player switches to Eevee. | Lost 16 HP. |
| Both. Opponent sends Eevee through Baton Pass. | Lost 16 HP. |
| Both. Opponent switches to Eevee with no Spikes. | Lost 0 HP. |

## Additional layers of Spikes

**Cause.** [Spikes](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/spikes.asm#L1-L22) fails after setting one screen bit. [The entry routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L4080-L4119) always uses the one-layer fraction.

**Possible correction.** Track the layer count for each side, cap it at three and use the corresponding fraction on entry. Clear the count with Rapid Spin.

Use [Baton Pass](../tests/battles/hazards/grounded.rs) to avoid the separate trainer switch problem. The target is a full-health Eevee with 130 HP. [Sources](sources.md#switches-and-entry-hazards).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Two uses. | Lose 21 HP. | Lost 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hazards::grounded::two_layers_cost_one_sixth::player --> <!-- observed 16, expected 21 --> |
| Gen3. Opponent. Two uses. | Lose 21 HP. | Lost 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hazards::grounded::two_layers_cost_one_sixth::opponent --> <!-- observed 16, expected 21 --> |
| Gen3. Player. Three uses. | Lose 32 HP. | Lost 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hazards::grounded::three_layers_cost_one_quarter::player --> <!-- observed 16, expected 32 --> |
| Gen3. Opponent. Three uses. | Lose 32 HP. | Lost 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hazards::grounded::three_layers_cost_one_quarter::opponent --> <!-- observed 16, expected 32 --> |
| Gen3. Player. Four uses. | Lose 32 HP. | Lost 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hazards::grounded::fourth_attempt_does_not_increase_damage::player --> <!-- observed 16, expected 32 --> |
| Gen3. Opponent. Four uses. | Lose 32 HP. | Lost 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hazards::grounded::fourth_attempt_does_not_increase_damage::opponent --> <!-- observed 16, expected 32 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. One use against either side. | Lost 16 HP. |
| Core. Two uses against either side. | Lost 16 HP. The second use cannot add another layer. |

## Pursuit after Baton Pass

**Cause.** The [Core send-out paths](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/core.asm#L3065-L3076) and [Gen3 send-out paths](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L3100-L3111) mark the enemy as switching, including on Baton Pass. The [Core damage routines](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/move_effects/pursuit.asm#L1-L23) and [Gen3 damage routines](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/pursuit.asm#L1-L23) double damage whenever this flag is set.

**Crystal.** Inherited. The [original trainer send-out](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/core.asm#L3150-L3174) also leaves the [switch flag](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/move_effects/pursuit.asm#L1-L23) set. The slower player dealt 48 HP to the incoming Eevee. Reverse the sides and the same attack dealt 24. Baton Pass is outside the voluntary switch bonus. <!-- crystal matches -->

**Possible correction.** Distinguish a retreat that Pursuit can interrupt from Baton Pass. The later attack on the incoming member should use normal power.

The slower Raichu hits a replacement Eevee in [pursuit](../tests/battles/switches/pursuit.rs). Both Eevee have the same defensive stats. [Sources](sources.md#switches-and-entry-hazards).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Player. Player moves after Baton Pass. | 24 HP. | 48 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test switches::pursuit::baton_pass_does_not_double_damage::player --> <!-- observed 48, expected 24 --> |
| Gen3. Player. Player moves after Baton Pass. | 24 HP. | 48 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::pursuit::baton_pass_does_not_double_damage::player --> <!-- observed 48, expected 24 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Both. Move second against Splash. | 24 HP. |
| Both. Move before the trainer passes. | 24 HP. |
| Both. Trainer moves after the player passes. | 24 HP. |

## Pursuit against a voluntary switch

**Cause.** [Pursuit](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/pursuit.asm#L1-L23) shifts the calculated damage. [The accuracy check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1566-L1846) still compares the random byte with reduced accuracy during interception.

**Possible correction.** Apply the switch modifier to base power before the damage calculation in Gen3. Bypass the accuracy roll only when Pursuit intercepts the outgoing member.

In [pursuit](../tests/battles/switches/pursuit.rs), level 50 Raichu has 110 Special Attack against 85 Special Defense. Power 80 gives 47 damage. Doubling the 24 from power 40 gives 48. The accuracy cases set the attacker to −6 and supply the maximum roll. [Sources](sources.md#switches-and-entry-hazards).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Faster attacker. | 47 HP. | 48 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::pursuit::switch_bonus_before_the_target_moves::player --> <!-- observed 48, expected 47 --> |
| Gen3. Opponent. Faster attacker. | 47 HP. | 48 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::pursuit::switch_bonus_before_the_target_moves::opponent --> <!-- observed 48, expected 47 --> |
| Gen3. Player. Slower attacker. | 47 HP. | 48 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::pursuit::switch_bonus_despite_lower_speed::player --> <!-- observed 48, expected 47 --> |
| Gen3. Opponent. Slower attacker. | 47 HP. | 48 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::pursuit::switch_bonus_despite_lower_speed::opponent --> <!-- observed 48, expected 47 --> |
| Gen3. Player. Reduced accuracy. | 1 hit. | 0 hits. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::pursuit::accuracy_when_the_target_switches::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Reduced accuracy. | 1 hit. | 0 hits. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::pursuit::accuracy_when_the_target_switches::opponent --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Target stays in at either Speed. | 24 HP. |
| Gen3. Target stays in against reduced accuracy. | No hit. |
| Core. Target switches. | 48 HP at normal accuracy. The reduced-accuracy case misses. |

## Bad poison on return

**Cause.** The [player](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L4045-L4072) and [trainer](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L3563-L3585) reset paths clear the toxic flag. Only the ordinary poison bit survives in the party. [Residual damage](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L992-L1126) then uses one eighth of maximum HP.

**Possible correction.** Preserve bad poison for each party slot in Gen3 and restart its counter on entry. Keep the Core conversion to ordinary poison.

The [recall](../tests/battles/switches/recall.rs) and [status](../tests/battles/switches/status.rs) scenarios return Mew after two turns of bad poison. At 175 HP, the first sixteenth is 10 and an eighth is 21. [Sources](sources.md#switches-and-entry-hazards).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player returns. | Bad poison. | Ordinary poison. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::recall::bad_poison_on_return_follows_the_generation --> <!-- observed Poison, expected Toxic --> |
| Gen3. Player. Mew returns. | Lose 10 HP. | Lost 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::status::poison_damage_on_return::player --> <!-- observed 21, expected 10 --> |
| Gen3. Opponent. Mew returns. | Lose 10 HP. | Lost 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::status::poison_damage_on_return::opponent --> <!-- observed 21, expected 10 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Return with ordinary poison. | Lost 21 HP. |
| Gen3. Stay in for the third tick. | Lost 30 HP. |
| Core. Return after two turns of bad poison. | Ordinary poison and 21 HP lost. |

## Temporary conditions after Baton Pass

**Cause.** [Baton Pass cleanup](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/baton_pass.asm#L105-L143) clears several flags but leaves identification, Minimize and the Defense Curl flag in place.

**Possible correction.** Clear those three flags on Gen3 entry. Keep the stat stages transferred by Minimize and Defense Curl.

The [temporary](../tests/battles/switches/temporary.rs) cases compare an ordinary switch with a pass. Each verifies the new slot and checks any transferred stat stage separately. [Sources](sources.md#switches-and-entry-hazards).

The [Rollout and Ice Ball checks](../tests/battles/locks/rollout.rs) separately confirm that the replacement receives +1 Defense. The unexpected flag is visible before the follow-up attack. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Foresight. | Flag clear. | Flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::temporary::identification_after_baton_pass::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Foresight. | Flag clear. | Flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::temporary::identification_after_baton_pass::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Minimize. | Flag clear. | Flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::temporary::minimize_after_baton_pass::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Minimize. | Flag clear. | Flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::temporary::minimize_after_baton_pass::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Defense Curl. | Flag clear. | Flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::temporary::defense_curl_after_baton_pass::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Defense Curl. | Flag clear. | Flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::temporary::defense_curl_after_baton_pass::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Ice Ball after Defense Curl and Baton Pass. | Curl flag clear. | Curl flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_after_curl_and_baton_pass::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Ice Ball after Defense Curl and Baton Pass. | Curl flag clear. | Curl flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_after_curl_and_baton_pass::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Rollout after Defense Curl and Baton Pass. | Curl flag clear. | Curl flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_after_curl_and_baton_pass::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Rollout after Defense Curl and Baton Pass. | Curl flag clear. | Curl flag set. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_after_curl_and_baton_pass::opponent --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Use an ordinary switch. | All three flags clear on both sides. |
| Core. Use Baton Pass. | All three flags remain on both sides. |

## Copying Baton Pass

**Cause.** [Player entry](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L3982-L4044) and [trainer entry](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L3146-L3162) clear both last counter moves. That leaves [Mimic](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mimic.asm#L1-L51) and [Sketch](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/sketch.asm#L1-L117) without a copy target.

**Possible correction.** Keep the move available to a same-turn copy attempt in Gen3. Test the history of the replacement separately for Encore and Disable.

In [history](../tests/battles/switches/history.rs), Mew moves before Smeargle. Inspect Smeargle’s first slot immediately after it acts. [Sources](sources.md#switches-and-entry-hazards).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. The player uses Baton Pass before Mimic. | Baton Pass. | Mimic. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::history::mimic_after_baton_pass::player --> <!-- observed MIMIC, expected BATON_PASS --> |
| Gen3. The opponent uses Baton Pass before Mimic. | Baton Pass. | Mimic. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::history::mimic_after_baton_pass::opponent --> <!-- observed MIMIC, expected BATON_PASS --> |
| Gen3. The player uses Baton Pass before Sketch. | Baton Pass. | Sketch. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::history::sketch_after_baton_pass::player --> <!-- observed SKETCH, expected BATON_PASS --> |
| Gen3. The opponent uses Baton Pass before Sketch. | Baton Pass. | Sketch. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::history::sketch_after_baton_pass::opponent --> <!-- observed SKETCH, expected BATON_PASS --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Remove the reserve. | Mimic and Sketch copy Baton Pass. |
| Gen3. Mew uses Splash. | Both moves copy Splash. |
| Core. Mew switches via Baton Pass. | Mimic and Sketch remain unchanged. |

## Sand Tomb does not bind

**Cause.** The [Sand Tomb record](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L364) selects an ordinary hit. It never reaches [the binding command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_2.asm#L151-L210).

**Possible correction.** Give Sand Tomb a binding effect and add it to the binding text table.

The [description](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/descriptions.asm#L1679-L1681) specifies two to five turns. The [traps](../tests/battles/switches/traps.rs) cases check both the live counter and the next switch choice. [Sources](sources.md#switches-and-entry-hazards).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. First turn after a hit. | Switch blocked. | Switch allowed. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::traps::sand_tomb_prevents_a_normal_switch::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. First turn after a hit. | Switch blocked. | Switch allowed. | [Gen3 a7d64730][game-a7d64730] <!-- test switches::traps::sand_tomb_prevents_a_normal_switch::opponent --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Use Wrap on the same target. | Switch blocked. |
| Gen3. Use Mud-Slap on the same target. | Switch allowed. |

## PP restoration on the active Pokémon

**Cause.** [BattleRestorePP](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/item_effects.asm#L2022-L2074) advances six bytes from each move slot, the Core offset. The Gen3 build has moves at `$c62e`, IVs at `$c632`, personality at `$c636` and PP at `$c638`. The four writes land at `$c634–$c637`. The party update uses the correct field.

**Possible correction.** Use the battle structure’s `wBattleMonPP - wBattleMonMoves` displacement for each matching move. Keep the existing guards for a reserve, a transformed user and a different move.

Start two identical Mew with Growl, Tackle, Splash and Leer at 2, 3, 4 and 5 PP. Use an item on slot one. The byte checks select Tackle for single-move items. The snapshots cover four IV bytes and two personality bytes in memory order. These observations concern the active copy. [Fixture](../tests/battles/support/bag.rs) and [item sources](sources.md#the-bag).

The [upgraded move checks](../tests/battles/locks/points.rs) start Leer at 32 of 36 PP and Tackle at the listed value out of 56 PP. Single-move items target Tackle. The control uses the same PP Up counts in Core. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Ether. Tackle. | 13 PP. | 3 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::ether::adds_ten_pp_to_tackle --> <!-- observed 3, expected 13 --> |
| Ether. Leer. | 15 PP. | 5 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::ether::restores_the_last_move_slot --> <!-- observed 5, expected 15 --> |
| Ether. IV and personality bytes. | `[127, 255, 127, 255, 0, 1]` | `[127, 255, 2, 13, 4, 5]` | [Gen3 a7d64730][game-a7d64730] <!-- test bag::ether::restoring_the_active_member_preserves_its_inherited_data --> <!-- observed [127, 255, 2, 13, 4, 5], expected [127, 255, 127, 255, 0, 1] --> |
| Max Ether. Tackle. | 35 PP. | 3 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::max_ether::restores_full_pp_to_tackle --> <!-- observed 3, expected 35 --> |
| Max Ether. Leer. | 30 PP. | 5 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::max_ether::restores_the_last_move_slot --> <!-- observed 5, expected 30 --> |
| Max Ether. IV and personality bytes. | `[127, 255, 127, 255, 0, 1]` | `[127, 255, 2, 35, 4, 5]` | [Gen3 a7d64730][game-a7d64730] <!-- test bag::max_ether::restoring_the_active_member_preserves_its_inherited_data --> <!-- observed [127, 255, 2, 35, 4, 5], expected [127, 255, 127, 255, 0, 1] --> |
| MysteryBerry. Tackle. | 8 PP. | 3 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::mysteryberry::adds_five_pp_to_tackle --> <!-- observed 3, expected 8 --> |
| MysteryBerry. Leer. | 10 PP. | 5 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::mysteryberry::restores_the_last_move_slot --> <!-- observed 5, expected 10 --> |
| MysteryBerry. IV and personality bytes. | `[127, 255, 127, 255, 0, 1]` | `[127, 255, 2, 8, 4, 5]` | [Gen3 a7d64730][game-a7d64730] <!-- test bag::mysteryberry::restoring_the_active_member_preserves_its_inherited_data --> <!-- observed [127, 255, 2, 8, 4, 5], expected [127, 255, 127, 255, 0, 1] --> |
| Elixir. Growl. | 12 PP. | 2 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::elixir::also_restores_growl --> <!-- observed 2, expected 12 --> |
| Elixir. Tackle. | 13 PP. | 3 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::elixir::adds_ten_pp_to_tackle --> <!-- observed 3, expected 13 --> |
| Elixir. Splash. | 14 PP. | 4 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::elixir::restores_the_third_move_slot --> <!-- observed 4, expected 14 --> |
| Elixir. Leer. | 15 PP. | 5 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::elixir::restores_the_last_move_slot --> <!-- observed 5, expected 15 --> |
| Elixir. IV and personality bytes. | `[127, 255, 127, 255, 0, 1]` | `[127, 255, 12, 13, 14, 15]` | [Gen3 a7d64730][game-a7d64730] <!-- test bag::elixir::restoring_the_active_member_preserves_its_inherited_data --> <!-- observed [127, 255, 12, 13, 14, 15], expected [127, 255, 127, 255, 0, 1] --> |
| Max Elixir. Growl. | 40 PP. | 2 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::max_elixir::also_restores_growl --> <!-- observed 2, expected 40 --> |
| Max Elixir. Tackle. | 35 PP. | 3 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::max_elixir::restores_full_pp_to_tackle --> <!-- observed 3, expected 35 --> |
| Max Elixir. Splash. | 40 PP. | 4 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::max_elixir::restores_the_third_move_slot --> <!-- observed 4, expected 40 --> |
| Max Elixir. Leer. | 30 PP. | 5 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::max_elixir::restores_the_last_move_slot --> <!-- observed 5, expected 30 --> |
| Max Elixir. IV and personality bytes. | `[127, 255, 127, 255, 0, 1]` | `[127, 255, 40, 35, 40, 30]` | [Gen3 a7d64730][game-a7d64730] <!-- test bag::max_elixir::restoring_the_active_member_preserves_its_inherited_data --> <!-- observed [127, 255, 40, 35, 40, 30], expected [127, 255, 127, 255, 0, 1] --> |
| Ether on Tackle at 42 PP. | 52 active PP. | 42 active PP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::points::ether_restores_ten_above_base_pp --> <!-- observed 42, expected 52 --> |
| Ether on Tackle at 52 PP. | 56 active PP. | 52 active PP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::points::ether_stops_at_56_pp --> <!-- observed 52, expected 56 --> |
| Max Ether on Tackle at 42 PP. | 56 active PP. | 42 active PP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::points::max_ether_restores_only_the_selected_move --> <!-- observed 42, expected 56 --> |
| Elixir on Tackle at 52 PP. | 56 active PP. | 52 active PP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::points::elixir_respects_both_upgraded_limits --> <!-- observed 52, expected 56 --> |
| Elixir on Tackle at 42 PP. | 52 active PP. | 42 active PP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::points::elixir_restores_ten_when_the_limit_permits --> <!-- observed 42, expected 52 --> |
| Max Elixir on Tackle at 0 PP. | 56 active PP. | 0 active PP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::points::max_elixir_restores_both_upgraded_moves --> <!-- observed 0, expected 56 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Select slot two instead. | Each item restored the reserve’s PP. The active PP and all six bytes stayed unchanged. |
| Gen3. Read Tackle from slot one in the party. | 13 with Ether or Elixir, 35 with either Max item and 8 with MysteryBerry. |
| Core. Use the same items on slot one. | All four moves had the expected PP. Neither DV byte changed. |

## Guard Spec. after switching and on turn six

**Cause.** [Guard Spec.](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/item_effects.asm#L1747-L1753) sets a personal Mist flag. [The stat drop routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L4260-L4380) tests that flag. Switching clears it and staying in leaves it set.

**Rule to confirm.** Confirm whether Gen3 should use five turns of Mist on the whole side. The CSE item text gives a battle-use label without specifying a switch rule or turn limit. Use the generation-specific rule until clarified.

In [the Guard Spec. tests](../tests/battles/bag/guard_spec.rs), Snorlax uses Growl against Mew or its replacement. [エフェクトガード](https://wiki.pokemonwiki.com/wiki/エフェクトガード) 682404 and [しろいきり (場の状態)](https://wiki.pokemonwiki.com/wiki/しろいきり_(場の状態)) 624146 distinguish the two generations.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Switch to Eevee on turn two. | Attack stage 0. | Attack stage -1. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::guard_spec::a_switch_keeps_the_guard_only_in_gen3 --> <!-- observed -1, expected 0 --> |
| Stay in until turn six. | Attack stage -1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::guard_spec::only_gen3_loses_the_guard_on_turn_six --> <!-- observed 0, expected -1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Stay in on turn two. | Attack stayed at stage 0. |
| Use Growl on turn five. | Attack stayed at stage 0. |
| Use Splash instead of Guard Spec. | Growl lowered Attack by one stage. |

## X Accuracy in Gen3

**Cause.** [X Accuracy](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/item_effects.asm#L1723-L1729) sets a flag in the user’s fourth substatus byte. [The hit test](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1566-L1846) recognizes that flag before the accuracy comparison.

**Possible correction.** Raise accuracy by one stage in Gen3. Keep the flag behavior in Core.

Use [X Accuracy](../tests/battles/bag/x_accuracy.rs) before Sing against Snorlax. [ヨクアタール](https://wiki.pokemonwiki.com/wiki/ヨクアタール) 682405 distinguishes the Generation II guarantee from a stage boost. Sing still needs an accuracy check at +1.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Use X Accuracy. | Accuracy stage 1. | Accuracy stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::x_accuracy::accuracy_stage_depends_on_generation --> <!-- observed 0, expected 1 --> |
| Use Sing on the next turn. | 1 accuracy check. | 0 accuracy checks. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::x_accuracy::sing_after_x_accuracy --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Splash first, then Sing. | One accuracy check. |
| Check Attack after X Accuracy. | Attack stayed at stage 0. |
| Core. Use X Accuracy before Sing. | Accuracy stayed at stage 0 and Sing skipped the check. |

## Escape attempts against a faster opponent

**Cause.** The escape loops in [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/core.asm#L3592-L3764) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L3643-L3815) increment the count but add 30 only for previous failures. They also accept equality. [Fight on Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L4820-L4826) clears the counter.

**Possible correction.** Use the Generation III Speed formula on Gen3, include the current attempt, reject equality and preserve previous failures after Fight. The original Crystal replay supports the existing Core behavior.

In [the Speed checks](../tests/battles/wild/speed.rs), Snorlax has 50 Speed and Jolteon has 150. Force each prior failure with 255. [Escape sources and conflicts](sources.md#escape-and-pursuit-in-wild-battles).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Attempt 1, roll 71. | Escape. | The battle continued. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::speed::the_first_attempt_succeeds_below_the_threshold --> <!-- observed InProgress, expected Escaped --> |
| Gen3. Attempt 2, roll 101. | Escape. | The battle continued. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::speed::one_failure_increases_the_threshold_by_thirty --> <!-- observed InProgress, expected Escaped --> |
| Gen3. Attempt 3, roll 131. | Escape. | The battle continued. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::speed::two_failures_increase_the_threshold_by_sixty --> <!-- observed InProgress, expected Escaped --> |
| Gen3. Use Splash between two attempts. | Attempt 2. | Attempt 1. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::speed::attack_between_attempts --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Increase each failing roll by one. | The battle continued. |
| Gen3. Keep each roll and add one prior failure. | Snorlax escaped. |
| Both. Roll 43 on attempt one. | Snorlax escaped. |
| Gen3. Try again without Splash. | The next attempt was number 2. |

## Roaming Pokémon with sleep or freeze

**Cause.** [TryEnemyFlee](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L757-L812) rejects a sleeping or frozen opponent before testing the list of species that always flee.

**Rule to confirm.** Confirm whether Gen3 should separate an escape attempt from a move as in Generation III. Keep the status restriction on Core.

In [the roaming encounter](../tests/battles/wild/roaming.rs), Mew uses Splash against a level 40 Raikou. [Escape sources and conflicts](sources.md#escape-and-pursuit-in-wild-battles).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Sleeping Raikou. | Raikou flees. | The battle continued. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::roaming::sleep_blocks_escape_only_on_core --> <!-- observed InProgress, expected Fled --> |
| Frozen Raikou. | Raikou flees. | The battle continued. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::roaming::freeze_blocks_escape_only_on_core --> <!-- observed InProgress, expected Fled --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Healthy Raikou. | Raikou fled. |
| Poisoned Raikou. | Raikou fled. |
| Healthy Raikou after Mean Look. | The battle continued. |

## Roar and Whirlwind against a higher level

**Cause.** [The wild battle paths](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L4881-L5082) reject bytes at or above the sum of the two levels plus one. Each compares the accepted value directly with one quarter of the target level.

**Rule to confirm.** Confirm which draw Gen3 intends. A bounded draw and a scaled byte give different sets of outcomes even when the probabilities are close.

Use a level 59 Arcanine against a level 60 Snorlax in [a wild battle](../tests/battles/wild/restrictions.rs). Generation III scales 32 to 15, which fails the check. The Core draw accepts 32 directly. [Escape sources and conflicts](sources.md#escape-and-pursuit-in-wild-battles).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses Roar. Roll 32. | The battle continues. | The wild Pokémon fled. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::restrictions::lower_level_player_roar_on_roll_32 --> <!-- observed Fled, expected InProgress --> |
| Player uses Whirlwind. Roll 32. | The battle continues. | The wild Pokémon fled. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::restrictions::lower_level_player_whirlwind_on_roll_32 --> <!-- observed Fled, expected InProgress --> |
| Opponent uses Roar. Roll 32. | The battle continues. | The player escaped. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::restrictions::lower_level_opponent_roar_on_roll_32 --> <!-- observed Escaped, expected InProgress --> |
| Opponent uses Whirlwind. Roll 32. | The battle continues. | The player escaped. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::restrictions::lower_level_opponent_whirlwind_on_roll_32 --> <!-- observed Escaped, expected InProgress --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use roll 14 in the same four cases. | The battle continued. |
| Use roll 33 in the same four cases. | The battle ended. |

## Player Teleport below the wild level

**Cause.** [Teleport](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/teleport.asm#L1-L90) makes a lower-level player pass an extra draw. CSE’s documented fix addresses the wild user.

**Rule to confirm.** Confirm whether Gen3 also intends a lower-level check for the player. Until then, expect the Generation III guarantee for the player and preserve CSE’s explicit change for the wild user.

Use [Teleport](../tests/battles/wild/restrictions.rs) at level 59 against a level 60 wild Snorlax. [Escape sources and conflicts](sources.md#escape-and-pursuit-in-wild-battles).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Roll 14. | Escape. | The battle continued. | [Gen3 a7d64730][game-a7d64730] <!-- test wild::restrictions::lower_level_player_teleport_on_roll_14 --> <!-- observed InProgress, expected Escaped --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Player. Roll 15. | The player escaped. |
| Wild user. Roll 14. | The battle continued. |

## Metal Powder and the damage calculation

**Cause.** The attack paths in [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L2593-L2674) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2499-L2580) pack offense into B and defense into C before calling Metal Powder. The [Core routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L2527-L2585) and [Gen3 routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2433-L2491) then treat BC as one 16-bit defense. Its cap of 999 becomes 3 Attack and 231 Defense. The Gen3 check also uses the original species and accepts special attacks.

**Crystal.** Introduced in CSE. The [original routine](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/effect_commands.asm#L2488-L2520) passes all ten checks. The [CSE overflow fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/d260b366d38c537397fa49e6e236d40b27259070) changed the arithmetic to a 16-bit operation while the callers still pass two separate operands. The fixtures are below the original overflow boundary. <!-- crystal passes -->

**Possible correction.** Apply the defense multiplier to the full defensive stat before packing the two operands. Use both defenses and a factor of 1.5 on Core. On Gen3 double only the physical Defense of an untransformed Ditto.

[The tests](../tests/battles/items/metal_powder.rs) use a level 41 Raichu, a level 50 Ditto and maximum damage. The transformed control copies Raichu’s stats. A comparison that only asks whether damage decreased misses the magnitude. The [previous overflow fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/d260b366d38c537397fa49e6e236d40b27259070) targeted high Defense. [Held item sources](sources.md#held-modifiers).

[Machop controls](../tests/battles/copying/defense_and_speed.rs) add both damage categories after Transform. The original species check on Core still applies the multiplier to the copied defenses. On Gen3 neither defense receives a bonus.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Player holds Metal Powder. Tackle. | Lose 13 HP. | Lost 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::metal_powder::tackle_with_metal_powder::player --> <!-- observed 2, expected 13 --> |
| Core. Opponent holds Metal Powder. Tackle. | Lose 13 HP. | Lost 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::metal_powder::tackle_with_metal_powder::opponent --> <!-- observed 2, expected 13 --> |
| Gen3. Player holds Metal Powder. Tackle. | Lose 10 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::metal_powder::tackle_with_metal_powder::player --> <!-- observed 2, expected 10 --> |
| Gen3. Opponent holds Metal Powder. Tackle. | Lose 10 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::metal_powder::tackle_with_metal_powder::opponent --> <!-- observed 2, expected 10 --> |
| Core. Player holds Metal Powder. Water Gun. | Lose 14 HP. | Lost 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::metal_powder::water_gun_with_metal_powder::player --> <!-- observed 2, expected 14 --> |
| Core. Opponent holds Metal Powder. Water Gun. | Lose 14 HP. | Lost 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::metal_powder::water_gun_with_metal_powder::opponent --> <!-- observed 2, expected 14 --> |
| Gen3. Player holds Metal Powder. Water Gun. | Lose 21 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::metal_powder::water_gun_with_metal_powder::player --> <!-- observed 2, expected 21 --> |
| Gen3. Opponent holds Metal Powder. Water Gun. | Lose 21 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::metal_powder::water_gun_with_metal_powder::opponent --> <!-- observed 2, expected 21 --> |
| Core. Player holds Metal Powder. Tackle after Transform. | Lose 14 HP. | Lost 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::metal_powder::transformed_defense_with_powder::player --> <!-- observed 2, expected 14 --> |
| Core. Opponent holds Metal Powder. Tackle after Transform. | Lose 14 HP. | Lost 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::metal_powder::transformed_defense_with_powder::opponent --> <!-- observed 2, expected 14 --> |
| Gen3. Player holds Metal Powder. Tackle after Transform. | Lose 20 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::metal_powder::transformed_defense_with_powder::player --> <!-- observed 2, expected 20 --> |
| Gen3. Opponent holds Metal Powder. Tackle after Transform. | Lose 20 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::metal_powder::transformed_defense_with_powder::opponent --> <!-- observed 2, expected 20 --> |
| Compare Water Gun with and without Metal Powder. | Both lose 21 HP. | 2 HP with the item and 21 without. | [Gen3 a7d64730][game-a7d64730] <!-- test items::metal_powder::special_damage_is_reduced_only_on_core --> <!-- observed Less, expected Equal --> |
| Compare Tackle after Transform. | Both lose 20 HP. | 2 HP with the item and 20 without. | [Gen3 a7d64730][game-a7d64730] <!-- test items::metal_powder::transformed_ditto_retains_the_boost_only_on_core --> <!-- observed Less, expected Equal --> |
| Core. Player. Ditto copies Machop. Pound. | 18 HP. | 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test copying::defense_and_speed::ditto_as_machop_against_pound_metal_powder::player --> <!-- observed 2, expected 18 --> |
| Core. Opponent. Ditto copies Machop. Pound. | 18 HP. | 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test copying::defense_and_speed::ditto_as_machop_against_pound_metal_powder::opponent --> <!-- observed 2, expected 18 --> |
| Gen3. Player. Ditto copies Machop. Pound. | 27 HP. | 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::defense_and_speed::ditto_as_machop_against_pound_metal_powder::player --> <!-- observed 2, expected 27 --> |
| Gen3. Opponent. Ditto copies Machop. Pound. | 27 HP. | 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::defense_and_speed::ditto_as_machop_against_pound_metal_powder::opponent --> <!-- observed 2, expected 27 --> |
| Core. Player. Ditto copies Machop. Water Gun. | 13 HP. | 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test copying::defense_and_speed::ditto_as_machop_against_water_gun_metal_powder::player --> <!-- observed 2, expected 13 --> |
| Core. Opponent. Ditto copies Machop. Water Gun. | 13 HP. | 2 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test copying::defense_and_speed::ditto_as_machop_against_water_gun_metal_powder::opponent --> <!-- observed 2, expected 13 --> |
| Gen3. Player. Ditto copies Machop. Water Gun. | 19 HP. | 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::defense_and_speed::ditto_as_machop_against_water_gun_metal_powder::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Ditto copies Machop. Water Gun. | 19 HP. | 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::defense_and_speed::ditto_as_machop_against_water_gun_metal_powder::opponent --> <!-- observed 2, expected 19 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Both. Remove the item before Tackle. | Ditto lost 18 HP. |
| Both. Remove it before Water Gun. | Ditto lost 21 HP. |
| Both. Remove it before Transform. | Tackle dealt 20 HP. |
| Both. Replace Ditto with Eevee. | Tackle damage was unchanged by the item. |
| Both. Remove the powder or use Mew to copy Machop. | Pound dealt 27 HP and Water Gun dealt 19 HP. |

## Rounding a type item bonus

**Cause.** [The damage calculation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2922-L3131) applies the held item multiplier after division by Defense and 50. Truncating there changes the result by one HP in these examples.

**Possible correction.** Apply the item to the relevant attacking stat before division on Gen3, with integer truncation at the stat step.

In [the item fixture](../tests/battles/support/items.rs), Feraligatr attacks Snorlax at level 50. The attack is neutral and gets no same-type bonus. For Bite, a Special Attack of 99 becomes 108. The Gen3 calculation gives `floor(22 × 60 × 108 / 130 / 50) + 2 = 23`. The Core calculation gives `floor(20 × 1.1) + 2 = 24`. [Type item sources](sources.md#type-boosting-items).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. BlackGlasses. Bite. | Deal 23 HP. | Dealt 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::blackglasses::boosts_dark_by_ten_percent::player --> <!-- observed 24, expected 23 --> |
| Gen3. Opponent. BlackGlasses. Bite. | Deal 23 HP. | Dealt 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::blackglasses::boosts_dark_by_ten_percent::opponent --> <!-- observed 24, expected 23 --> |
| Gen3. Player. Dragon Fang. DragonBreath. | Deal 23 HP. | Dealt 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::dragon_fang::boosts_dragon_by_ten_percent::player --> <!-- observed 24, expected 23 --> |
| Gen3. Opponent. Dragon Fang. DragonBreath. | Deal 23 HP. | Dealt 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::dragon_fang::boosts_dragon_by_ten_percent::opponent --> <!-- observed 24, expected 23 --> |
| Gen3. Player. Hard Stone. Rock Slide. | Deal 55 HP. | Dealt 54 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::hard_stone::boosts_rock_by_ten_percent::player --> <!-- observed 54, expected 55 --> |
| Gen3. Opponent. Hard Stone. Rock Slide. | Deal 55 HP. | Dealt 54 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::hard_stone::boosts_rock_by_ten_percent::opponent --> <!-- observed 54, expected 55 --> |
| Gen3. Player. Miracle Seed. Razor Leaf. | Deal 22 HP. | Dealt 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::miracle_seed::boosts_grass_by_ten_percent::player --> <!-- observed 21, expected 22 --> |
| Gen3. Opponent. Miracle Seed. Razor Leaf. | Deal 22 HP. | Dealt 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::miracle_seed::boosts_grass_by_ten_percent::opponent --> <!-- observed 21, expected 22 --> |
| Gen3. Player. Sharp Beak. Wing Attack. | Deal 44 HP. | Dealt 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::sharp_beak::boosts_flying_by_ten_percent::player --> <!-- observed 43, expected 44 --> |
| Gen3. Opponent. Sharp Beak. Wing Attack. | Deal 44 HP. | Dealt 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::sharp_beak::boosts_flying_by_ten_percent::opponent --> <!-- observed 43, expected 44 --> |
| Gen3. Player. SilverPowder. Megahorn. | Deal 87 HP. | Dealt 86 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::silverpowder::boosts_bug_by_ten_percent::player --> <!-- observed 86, expected 87 --> |
| Gen3. Opponent. SilverPowder. Megahorn. | Deal 87 HP. | Dealt 86 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::silverpowder::boosts_bug_by_ten_percent::opponent --> <!-- observed 86, expected 87 --> |
| Gen3. Player. TwistedSpoon. Psychic. | Deal 34 HP. | Dealt 35 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::twistedspoon::boosts_psychic_by_ten_percent::player --> <!-- observed 35, expected 34 --> |
| Gen3. Opponent. TwistedSpoon. Psychic. | Deal 34 HP. | Dealt 35 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::twistedspoon::boosts_psychic_by_ten_percent::opponent --> <!-- observed 35, expected 34 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use each attack without the item. | All seven unboosted results matched. Bite dealt 22 HP. |
| Keep each item and change the move to Tackle. | No type boost. |
| Use each item and move on Core. | The damage matched the Core calculation. |

## Quick Claw activation

**Cause.** [Move order](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L430-L548) compares a random byte against the [Quick Claw parameter](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/items/attributes.asm#L137-L138) of 60, as in Core.

**Possible correction.** Use a 20% activation rate within a priority tier on Gen3.

Give [Snorlax](../tests/battles/items/quick_claw.rs) Quick Claw against a faster Eevee. Use moves of equal priority. [Held item sources](sources.md#held-modifiers).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Roll 52. | Eevee acts first. | Snorlax acted first. | [Gen3 a7d64730][game-a7d64730] <!-- test items::quick_claw::roll_52_moves_first_only_on_core::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Roll 52. | Eevee acts first. | Snorlax acted first. | [Gen3 a7d64730][game-a7d64730] <!-- test items::quick_claw::roll_52_moves_first_only_on_core::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Roll 59. | Eevee acts first. | Snorlax acted first. | [Gen3 a7d64730][game-a7d64730] <!-- test items::quick_claw::roll_59_moves_first_only_on_core::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Roll 59. | Eevee acts first. | Snorlax acted first. | [Gen3 a7d64730][game-a7d64730] <!-- test items::quick_claw::roll_59_moves_first_only_on_core::opponent --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Roll 50. | Snorlax moved first. |
| Roll 60. | Eevee moved first. |
| Eevee uses Quick Attack. | Priority put Eevee first. |

## Focus Band and King’s Rock activation

**Cause.** [Damage application](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2116-L2205) and [Item flinching](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5297-L5324) both compare the byte with 30. See [Focus Band](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/items/attributes.asm#L197-L198) and [King’s Rock](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/items/attributes.asm#L147-L148).

**Possible correction.** Apply the Generation III ten-percent chance to both items on Gen3.

Hit a [2 HP Magikarp](../tests/battles/items/focus_band.rs) with Dragon Rage. Separately, let a [Raichu holding King’s Rock](../tests/battles/items/kings_rock.rs) use Tackle before Eevee uses Swords Dance. [Held item sources](sources.md#held-modifiers).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Focus Band. Roll 26. | 0 HP left. | 1 HP left. | [Gen3 a7d64730][game-a7d64730] <!-- test items::focus_band::roll_26_saves_only_on_core::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Focus Band. Roll 26. | 0 HP left. | 1 HP left. | [Gen3 a7d64730][game-a7d64730] <!-- test items::focus_band::roll_26_saves_only_on_core::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Focus Band. Roll 29. | 0 HP left. | 1 HP left. | [Gen3 a7d64730][game-a7d64730] <!-- test items::focus_band::roll_29_saves_only_on_core::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Focus Band. Roll 29. | 0 HP left. | 1 HP left. | [Gen3 a7d64730][game-a7d64730] <!-- test items::focus_band::roll_29_saves_only_on_core::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. King’s Rock. Roll 26. | Eevee’s Attack stage 2. | Eevee’s Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test items::kings_rock::roll_26_flinches_only_on_core::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. King’s Rock. Roll 26. | Eevee’s Attack stage 2. | Eevee’s Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test items::kings_rock::roll_26_flinches_only_on_core::opponent --> <!-- observed 0, expected 2 --> |
| Gen3. Player. King’s Rock. Roll 29. | Eevee’s Attack stage 2. | Eevee’s Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test items::kings_rock::roll_29_flinches_only_on_core::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. King’s Rock. Roll 29. | Eevee’s Attack stage 2. | Eevee’s Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test items::kings_rock::roll_29_flinches_only_on_core::opponent --> <!-- observed 0, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Focus Band. Roll 24. | Magikarp survived at 1 HP. |
| Focus Band. Roll 30. | Magikarp fainted. |
| King’s Rock. Roll 24. | Eevee flinched. |
| King’s Rock. Roll 30. | Swords Dance raised Attack by two stages. |

## BrightPowder against Water Gun

**Cause.** [The hit test](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1566-L1846) subtracts the [BrightPowder parameter](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/items/attributes.asm#L25-L26). The resulting threshold is 235.

**Possible correction.** Apply the 0.9 accuracy multiplier on Gen3. Preserve the Core subtraction on the older branch.

Raichu uses Water Gun against [an Eevee holding BrightPowder](../tests/battles/items/brightpowder.rs). Both rolls exceed 90% of 255. [Held item sources](sources.md#held-modifiers).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Roll 232. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::brightpowder::water_gun_on_roll_232::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Roll 232. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::brightpowder::water_gun_on_roll_232::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Roll 234. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::brightpowder::water_gun_on_roll_234::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Roll 234. | 0 hits. | 1 hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::brightpowder::water_gun_on_roll_234::opponent --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use roll 228. | Water Gun hit. |
| Use roll 235. | Water Gun missed. |
| Remove BrightPowder. | Water Gun skipped the check. |

## Moves with an increased critical hit ratio

**Cause.** After the move index lookup, [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L1140-L1268) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1112-L1238) replace HL with the address of CriticalHitMoves before copying HL to BC. The [word search](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/home/array.asm#L27-L40) receives the table address as the search key. See the [16-bit conversion](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/a562a77fb466510db1581554a581b5877218da74). The Gen3 list also omits four new moves.

**Crystal.** Introduced in CSE. All 22 Core checks pass in Crystal. The [original byte lookup](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/effect_commands.asm#L1171-L1185) searches for the move in A. The converted lookup loses the key. <!-- crystal passes -->

**Possible correction.** Save the move index in BC before loading the list address. Apply the appropriate generation’s rank increase and include Blaze Kick, Air Cutter, Poison Tail and Leaf Blade on Gen3.

In [the move checks](../tests/battles/damage/chance.rs), use the last byte in the boosted range and compare with a low roll and the next byte. The combined cases also test the cap. [Scope Lens](../tests/battles/items/scope_lens.rs) checks a second holder. [Damage and critical hit sources](sources.md#damage-distribution-and-critical-hits).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Player. Karate Chop. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::karate_chop_last_critical::player --> <!-- observed false, expected true --> |
| Core. Opponent. Karate Chop. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::karate_chop_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Karate Chop. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::karate_chop_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Karate Chop. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::karate_chop_last_critical::opponent --> <!-- observed false, expected true --> |
| Core. Player. Razor Leaf. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::razor_leaf_last_critical::player --> <!-- observed false, expected true --> |
| Core. Opponent. Razor Leaf. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::razor_leaf_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Razor Leaf. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::razor_leaf_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Razor Leaf. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::razor_leaf_last_critical::opponent --> <!-- observed false, expected true --> |
| Core. Player. Crabhammer. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::crabhammer_last_critical::player --> <!-- observed false, expected true --> |
| Core. Opponent. Crabhammer. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::crabhammer_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Crabhammer. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::crabhammer_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Crabhammer. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::crabhammer_last_critical::opponent --> <!-- observed false, expected true --> |
| Core. Player. Slash. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::slash_last_critical::player --> <!-- observed false, expected true --> |
| Core. Opponent. Slash. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::slash_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Slash. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::slash_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Slash. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::slash_last_critical::opponent --> <!-- observed false, expected true --> |
| Core. Player. Aeroblast. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::aeroblast_last_critical::player --> <!-- observed false, expected true --> |
| Core. Opponent. Aeroblast. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::aeroblast_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Aeroblast. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::aeroblast_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Aeroblast. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::aeroblast_last_critical::opponent --> <!-- observed false, expected true --> |
| Core. Player. Cross Chop. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::cross_chop_last_critical::player --> <!-- observed false, expected true --> |
| Core. Opponent. Cross Chop. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::cross_chop_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Cross Chop. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::cross_chop_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Cross Chop. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::cross_chop_last_critical::opponent --> <!-- observed false, expected true --> |
| Core. Player. Razor Wind. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::razor_wind_last_critical::player --> <!-- observed false, expected true --> |
| Core. Opponent. Razor Wind. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::razor_wind_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Sky Attack. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::sky_attack_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Sky Attack. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::sky_attack_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Blaze Kick. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::blaze_kick_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Blaze Kick. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::blaze_kick_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Air Cutter. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::air_cutter_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Air Cutter. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::air_cutter_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Poison Tail. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::poison_tail_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Poison Tail. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::poison_tail_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Leaf Blade. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::leaf_blade_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Leaf Blade. Roll 31. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::leaf_blade_last_critical::opponent --> <!-- observed false, expected true --> |
| Core. Player. Focus Energy and Slash. Roll 83. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::focus_and_slash_below_rank_three::player --> <!-- observed false, expected true --> |
| Core. Opponent. Focus Energy and Slash. Roll 83. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::focus_and_slash_below_rank_three::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Focus Energy and Slash. Roll 83. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::focus_and_slash_below_rank_three::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Focus Energy and Slash. Roll 83. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::focus_and_slash_below_rank_three::opponent --> <!-- observed false, expected true --> |
| Core. Player. Focus Energy, Scope Lens and Slash. Roll 127. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::focus_lens_and_slash_last_critical::player --> <!-- observed false, expected true --> |
| Core. Opponent. Focus Energy, Scope Lens and Slash. Roll 127. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test damage::chance::focus_lens_and_slash_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Focus Energy, Scope Lens and Slash. Roll 127. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::focus_lens_and_slash_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Focus Energy, Scope Lens and Slash. Roll 127. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::focus_lens_and_slash_last_critical::opponent --> <!-- observed false, expected true --> |
| Core. Player. Scope Lens and Slash. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::scope_lens::slash_also_raises_the_critical_rank::player --> <!-- observed false, expected true --> |
| Core. Opponent. Scope Lens and Slash. Roll 63. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::scope_lens::slash_also_raises_the_critical_rank::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Scope Lens and Slash. Roll 63. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::scope_lens::slash_also_raises_the_critical_rank::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Scope Lens and Slash. Roll 63. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::scope_lens::slash_also_raises_the_critical_rank::opponent --> <!-- observed false, expected true --> |
| Core. Player. Scope Lens and Slash. Roll 64. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::scope_lens::slash_and_lens_on_roll_64::player --> <!-- observed false, expected true --> |
| Core. Opponent. Scope Lens and Slash. Roll 64. | Critical hit. | Ordinary hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::scope_lens::slash_and_lens_on_roll_64::opponent --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Each move. Change only the roll to 0. | All were critical hits. |
| Each move. Raise the last boosted roll by one. | All were ordinary hits. |
| Focus Energy and Slash. Roll 31. | Critical hit. |
| Scope Lens and Slash. Roll 31. | Critical hit. |
| Focus Energy, Scope Lens and Slash. Roll 63. | Critical hit. |

## Critical hit ranks on Gen3

**Cause.** [The rank calculation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1112-L1238) adds one for Focus Energy and jumps straight to rank two for Lucky Punch and Stick. The [base threshold](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/battle/critical_hit_chances.asm#L1-L8) is 17.

**Possible correction.** Use 16/256 at rank zero, add two ranks for Focus Energy and allow the species items to stack with other bonuses on Gen3. The Slash cases also require the move lookup correction.

[The chance tests](../tests/battles/damage/chance.rs) vary one bonus at a time. [Stick](../tests/battles/items/stick.rs) and [Lucky Punch](../tests/battles/items/lucky_punch.rs) use their respective species. [Damage and critical hit sources](sources.md#damage-distribution-and-critical-hits).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Tackle. Roll 16. | Ordinary hit. | Critical hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::ordinary_first_ordinary::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Tackle. Roll 16. | Ordinary hit. | Critical hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::ordinary_first_ordinary::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Razor Wind. Roll 16. | Ordinary hit. | Critical hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::razor_wind_first_ordinary::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Razor Wind. Roll 16. | Ordinary hit. | Critical hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::razor_wind_first_ordinary::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Focus Energy. Roll 63. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::focus_energy_last_critical::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Focus Energy. Roll 63. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::focus_energy_last_critical::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Focus Energy and Scope Lens. Roll 83. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::focus_and_lens_below_rank_three::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Focus Energy and Scope Lens. Roll 83. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::chance::focus_and_lens_below_rank_three::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Farfetch’d with Stick. Slash on roll 64. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stick::slash_stacks_only_in_gen3::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Farfetch’d with Stick. Slash on roll 64. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stick::slash_stacks_only_in_gen3::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Chansey with Lucky Punch. Slash on roll 64. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::lucky_punch::slash_stacks_only_in_gen3::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Chansey with Lucky Punch. Slash on roll 64. | Critical hit. | Ordinary hit. | [Gen3 a7d64730][game-a7d64730] <!-- test items::lucky_punch::slash_stacks_only_in_gen3::opponent --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Tackle or Razor Wind on roll 15. | Critical hit. |
| Tackle on roll 17. | Ordinary hit. |
| Focus Energy on roll 31. | Critical hit. |
| Focus Energy and Scope Lens on roll 63. | Critical hit. |
| Same species and item. Slash on roll 63. | Critical hit. |
| Change Slash to Tackle on roll 64. | Ordinary hit. |

## Critical hit damage on Gen3

**Cause.** [The shared damage formula](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2922-L3131) doubles the quotient before adding two. This is the Core order of operations.

**Possible correction.** For Gen3 double the result after adding two. Keep the generation-specific placement of type, weather and random modifiers.

Level 50 Mew uses [Tackle](../tests/battles/damage/critical.rs) against Snorlax with a maximum damage roll. No screens, items or stage changes apply. [Damage and critical hit sources](sources.md#damage-distribution-and-critical-hits).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Critical Tackle. | Deal 46 HP. | Dealt 44 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::critical::a_critical_hit_doubles_the_generation_specific_base --> <!-- observed 44, expected 46 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Use an ordinary hit. | Tackle dealt 23 HP. |
| Core. Use a critical hit. | Tackle dealt 44 HP. |

## Attainable damage rolls on Gen3

**Cause.** [Damage variation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1516-L1565) accepts a byte from 217 through 255 after rotation and divides by 255. Several percentages that should be impossible are reachable, and the 85% minimum is missing in this fixture.

**Possible correction.** Use the 16 integers from 85 through 100 as the percentage multipliers on Gen3. Avoid rounding one byte to the nearest percentage.

Level 100 Mew attacks level 50 Mew with [Strength or Waterfall](../tests/battles/damage/rolls.rs). Maximum damage is 134. Each check sweeps the accepted input range and compares distinct HP losses. This checks the attainable values only. [Damage and critical hit sources](sources.md#damage-distribution-and-critical-hits).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Strength. | `{113, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 134}` | All integers from 114 to 134. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::rolls::physical_damage_values::player --> <!-- observed {114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134}, expected {113, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 134} --> |
| Gen3. Opponent. Strength. | `{113, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 134}` | All integers from 114 to 134. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::rolls::physical_damage_values::opponent --> <!-- observed {114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134}, expected {113, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 134} --> |
| Gen3. Player. Waterfall. | `{113, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 134}` | All integers from 114 to 134. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::rolls::special_damage_values::player --> <!-- observed {114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134}, expected {113, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 134} --> |
| Gen3. Opponent. Waterfall. | `{113, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 134}` | All integers from 114 to 134. | [Gen3 a7d64730][game-a7d64730] <!-- test damage::rolls::special_damage_values::opponent --> <!-- observed {114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134}, expected {113, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 134} --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Strength. Use the maximum roll. | 134 HP on Gen3. |
| Waterfall. Use the maximum roll. | 134 HP on Gen3. |
| Sweep the same inputs on Core. | All 39 multipliers matched the Core calculation for both attacks. |

## Missing priority entries on Gen3

**Cause.** [The comparison](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L827-L858) falls back to zero for moves outside [the priority table](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/effects_priorities.asm#L6-L20). All four moves are absent.

**Possible correction.** Use +1 for Fake Out, +4 for Magic Coat, −4 for Revenge and −3 for Focus Punch.

Use [Snorlax and Jolteon](../tests/battles/order/tiers.rs) in both positions. The checks read the signed priority before testing which side acted first. The named move is the one whose tier differs. [Priority and RNG sources](sources.md#move-order-and-random-choices).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Fake Out against Splash. | Priority 1. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_fake_out_against_splash::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Fake Out against Splash. | Priority 1. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_fake_out_against_splash::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Magic Coat against Endure. | Priority 4. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_magic_coat_against_endure::player --> <!-- observed 0, expected 4 --> |
| Gen3. Opponent. Magic Coat against Endure. | Priority 4. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_magic_coat_against_endure::opponent --> <!-- observed 0, expected 4 --> |
| Gen3. Player. Revenge against Counter. | Priority -4. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_revenge_against_counter::player --> <!-- observed 0, expected -4 --> |
| Gen3. Opponent. Revenge against Counter. | Priority -4. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_revenge_against_counter::opponent --> <!-- observed 0, expected -4 --> |
| Gen3. Player. Revenge against a slower Splash user. | Priority -4. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_splash_against_revenge::player --> <!-- observed 0, expected -4 --> |
| Gen3. Opponent. Revenge against a slower Splash user. | Priority -4. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_splash_against_revenge::opponent --> <!-- observed 0, expected -4 --> |
| Gen3. Player. Focus Punch against a slower Tackle user. | Priority -3. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_tackle_against_focus_punch::player --> <!-- observed 0, expected -3 --> |
| Gen3. Opponent. Focus Punch against a slower Tackle user. | Priority -3. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_tackle_against_focus_punch::opponent --> <!-- observed 0, expected -3 --> |
| Gen3. Player. Focus Punch against a slower Vital Throw user. | Priority -3. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_vital_throw_against_focus_punch::player --> <!-- observed 0, expected -3 --> |
| Gen3. Opponent. Focus Punch against a slower Vital Throw user. | Priority -3. | Priority 0. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_vital_throw_against_focus_punch::opponent --> <!-- observed 0, expected -3 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Fake Out with Quick Attack. | +1. Snorlax moved first. |
| Replace Magic Coat with Endure. | Both +3. Jolteon moved first. |
| Replace Revenge or Focus Punch with Counter. | Counter returned −5 in each matchup. |

## Snatch against Protect on Gen3

**Cause.** The [Gen3 table](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/effects_priorities.asm#L6-L10) assigns +3 to both moves.

**Rule to confirm.** CSE [set Snatch to +3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/f62fab72c16072d149d5b1aaf66090f92991cb58) in a table fix. The earlier [Gen3 target](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/0375d41c5035627494a513167b9e040a3fc92d91) is explicit. Without a documented exception use the Generation III tier of +4.

Choose [Snatch](../tests/battles/order/tiers.rs) with Snorlax against Jolteon’s Protect. [Priority and RNG sources](sources.md#move-order-and-random-choices).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Snatch against Protect. | Priority 4. | Priority 3. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_snatch_against_protect::player --> <!-- observed 3, expected 4 --> |
| Gen3. Opponent. Snatch against Protect. | Priority 4. | Priority 3. | [Gen3 a7d64730][game-a7d64730] <!-- test order::tiers::slower_snatch_against_protect::opponent --> <!-- observed 3, expected 4 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Protect on both sides. | Both +3. Jolteon moved first. |

## Full paralysis on byte 63

**Cause.** The status check in [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L111-L339) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L104-L325) compares against 25 percent, encoded as 63. The [Core opponent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L375-L601) and [Gen3 opponent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L361-L577) use the same strict comparison. Only bytes 0 through 62 block the move.

**Rule to confirm.** Original Crystal allows byte 63. Keep the Gen3 test at 64 blocked bytes, the exact quarter for a uniform byte. Confirm whether Gen3 intends to keep Crystal’s approximation.

Have [a paralyzed Eevee](../tests/battles/rng.rs) choose Swords Dance against Magikarp. [Priority and RNG sources](sources.md#move-order-and-random-choices).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Roll 63. | Attack stage 0. | Attack stage +2. | [Gen3 a7d64730][game-a7d64730] <!-- test rng::full_paralysis_on_roll_63::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Roll 63. | Attack stage 0. | Attack stage +2. | [Gen3 a7d64730][game-a7d64730] <!-- test rng::full_paralysis_on_roll_63::opponent --> <!-- observed 2, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Roll 62. | Eevee stayed at stage 0. |
| Roll 64. | Eevee reached stage +2. |

## Combined accuracy and evasion stages on Gen3

**Cause.** [The accuracy calculation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1566-L1846) uses the Core two-pass multiplier with truncation after each division. At −1 accuracy and +1 evasion this gives 143 out of 256.

**Possible correction.** Subtract target evasion from user accuracy, clamp to the range −6 through +6 and apply the resulting multiplier once. Equal ranks cancel.

Use [Water Gun](../tests/battles/accuracy/modifiers.rs) against Snorlax. A difference of −2 gives 60% and should include byte 148. With identical ranks Water Gun needs no random draw. [Accuracy sources](sources.md#accuracy-and-evasion).

In [stages/accuracy](../tests/battles/stages/accuracy.rs), start from Zap Cannon’s accuracy byte 127. A single accuracy change or the opposite evasion change gives the expected boundary at every rank. Each combined case hits at roll 0. See [stat stages](sources.md#stat-stages).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Accuracy −1, evasion +1. Roll 148. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::one_rank_each_way::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Accuracy −1, evasion +1. Roll 148. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::one_rank_each_way::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Accuracy −2, evasion +2. Roll 100. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::two_ranks_each_way::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Accuracy −2, evasion +2. Roll 100. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::two_ranks_each_way::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Accuracy −3, evasion +3. Roll 74. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::three_ranks_each_way::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Accuracy −3, evasion +3. Roll 74. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::three_ranks_each_way::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Accuracy −4, evasion +4. Roll 60. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::four_ranks_each_way::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Accuracy −4, evasion +4. Roll 60. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::four_ranks_each_way::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Accuracy −5, evasion +5. Roll 46. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::five_ranks_each_way::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Accuracy −5, evasion +5. Roll 46. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::five_ranks_each_way::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Accuracy −6, evasion +6. Roll 35. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::six_ranks_each_way::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Accuracy −6, evasion +6. Roll 35. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::six_ranks_each_way::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages +1. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_raised_by_1::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages +1. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_raised_by_1::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages +2. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_raised_by_2::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages +2. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_raised_by_2::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages +5. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_raised_by_5::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages +5. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_raised_by_5::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages +6. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_raised_by_6::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages +6. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_raised_by_6::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages −1. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_1::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages −1. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_1::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages −2. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_2::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages −2. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_2::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages −3. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_3::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages −3. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_3::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages −4. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_4::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages −4. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_4::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages −5. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_5::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages −5. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_5::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Both stages −6. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_6::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Both stages −6. Roll 255. | One hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::modifiers::both_lowered_by_6::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Zap Cannon, +6 and +6, roll 126. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::both_maximum_last_hit::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Zap Cannon, +6 and +6, roll 126. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::both_maximum_last_hit::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Zap Cannon, −6 and −6, roll 126. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::both_minimum_last_hit::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Zap Cannon, −6 and −6, roll 126. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::both_minimum_last_hit::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Zap Cannon, −6 and +6, roll 40. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::combined_lower_limit_last_hit::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Zap Cannon, −6 and +6, roll 40. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::combined_lower_limit_last_hit::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Zap Cannon, −3 and +3, roll 40. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::two_three_stage_changes_last_hit::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Zap Cannon, −3 and +3, roll 40. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::two_three_stage_changes_last_hit::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Zap Cannon, +5 and +4, roll 167. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::small_positive_difference_last_hit::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Zap Cannon, +5 and +4, roll 167. | Hit. | Missed. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::small_positive_difference_last_hit::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Zap Cannon, −5 and −4, roll 95. | Missed. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::small_negative_difference_first_miss::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Zap Cannon, −5 and −4, roll 95. | Missed. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::accuracy::small_negative_difference_first_miss::opponent --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Keep either the drop or the increase alone. | All six comparison rolls hit. |
| Keep each pair of stages and use byte 0. | All hit. |
| Both stages +3 or +4. Roll 255. | Both hit. |

## Foresight and lowered ranks on Gen3

**Cause.** [The identification check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1566-L1846) compares the two stages before returning early, as on Core.

**Possible correction.** Ignore the identified target’s evasion rank on Gen3, including reductions. Still apply the user’s accuracy.

Use [Foresight](../tests/battles/accuracy/evasion.rs) against Snorlax before Water Gun at −1 accuracy or Tackle at −1 evasion. [Accuracy sources](sources.md#accuracy-and-evasion).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Water Gun. Roll 200. | Miss. | One hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::evasion::accuracy_drop_on_an_identified_target::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Water Gun. Roll 200. | Miss. | One hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::evasion::accuracy_drop_on_an_identified_target::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Tackle. Roll 250. | Miss. | One hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::evasion::evasion_drop_on_an_identified_target::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Tackle. Roll 250. | Miss. | One hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::evasion::evasion_drop_on_an_identified_target::opponent --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Water Gun. Omit Foresight. | The accuracy drop caused a miss. |
| Tackle. Restore evasion to neutral. | Tackle missed. |
| Tackle. Omit Foresight. | The evasion drop let Tackle hit. |

## Lock-On and hidden targets

**Cause.** The hit check in [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L1596-L1883) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1566-L1846) clears the lock. Later the stat or identification command checks visibility again through [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L6611-L6622) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L6155-L6166). The second check sees an unmarked target.

**Crystal.** Incomplete CSE fix. Crystal also fails the 24 checks. [The original bug](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/docs/bugs_and_glitches.md#L620-L639) affects additional moves. CSE now handles the Mean Look, Spider Web and Transform controls. Keep the documented fix as the expectation for Foresight and stat reductions. <!-- crystal matches -->

**Possible correction.** Keep the successful bypass through the effect check and consume the lock once for the entire move.

The [CSE fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/3ba0c859f57b8aa3f817c198a731b280b728ed53) explicitly covers Foresight and stat reductions. In [the scenario](../tests/battles/accuracy/avoidance.rs), Snorlax takes aim while Mew uses Splash. Verify the lock immediately before Snorlax acts on turn two. [Accuracy sources](sources.md#accuracy-and-evasion).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Player. Lock-On then Growl during Fly. | Attack −1. | Attack unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_growl_during_fly::player --> <!-- observed false, expected true --> |
| Core. Opponent. Lock-On then Growl during Fly. | Attack −1. | Attack unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_growl_during_fly::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Lock-On then Growl during Fly. | Attack −1. | Attack unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_growl_during_fly::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Lock-On then Growl during Fly. | Attack −1. | Attack unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_growl_during_fly::opponent --> <!-- observed false, expected true --> |
| Core. Player. Lock-On then String Shot during Fly. | Speed −1. | Speed unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_string_shot_during_fly::player --> <!-- observed false, expected true --> |
| Core. Opponent. Lock-On then String Shot during Fly. | Speed −1. | Speed unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_string_shot_during_fly::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Lock-On then String Shot during Fly. | Speed −1. | Speed unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_string_shot_during_fly::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Lock-On then String Shot during Fly. | Speed −1. | Speed unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_string_shot_during_fly::opponent --> <!-- observed false, expected true --> |
| Core. Player. Lock-On then Foresight during Fly. | Target identified. | Target stayed unidentified. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_foresight_during_fly::player --> <!-- observed false, expected true --> |
| Core. Opponent. Lock-On then Foresight during Fly. | Target identified. | Target stayed unidentified. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_foresight_during_fly::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Lock-On then Foresight during Fly. | Target identified. | Target stayed unidentified. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_foresight_during_fly::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Lock-On then Foresight during Fly. | Target identified. | Target stayed unidentified. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_foresight_during_fly::opponent --> <!-- observed false, expected true --> |
| Core. Player. Mind Reader then Growl during Fly. | Attack −1. | Attack unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_growl_during_fly::player --> <!-- observed false, expected true --> |
| Core. Opponent. Mind Reader then Growl during Fly. | Attack −1. | Attack unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_growl_during_fly::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Mind Reader then Growl during Fly. | Attack −1. | Attack unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_growl_during_fly::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Mind Reader then Growl during Fly. | Attack −1. | Attack unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_growl_during_fly::opponent --> <!-- observed false, expected true --> |
| Core. Player. Mind Reader then String Shot during Fly. | Speed −1. | Speed unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_string_shot_during_fly::player --> <!-- observed false, expected true --> |
| Core. Opponent. Mind Reader then String Shot during Fly. | Speed −1. | Speed unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_string_shot_during_fly::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Mind Reader then String Shot during Fly. | Speed −1. | Speed unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_string_shot_during_fly::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Mind Reader then String Shot during Fly. | Speed −1. | Speed unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_string_shot_during_fly::opponent --> <!-- observed false, expected true --> |
| Core. Player. Mind Reader then Foresight during Fly. | Target identified. | Target stayed unidentified. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_foresight_during_fly::player --> <!-- observed false, expected true --> |
| Core. Opponent. Mind Reader then Foresight during Fly. | Target identified. | Target stayed unidentified. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_foresight_during_fly::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Mind Reader then Foresight during Fly. | Target identified. | Target stayed unidentified. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_foresight_during_fly::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Mind Reader then Foresight during Fly. | Target identified. | Target stayed unidentified. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_foresight_during_fly::opponent --> <!-- observed false, expected true --> |
| Core. Player. Lock-On then Growl during Dig. | Attack −1. | Attack unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_growl_during_dig::player --> <!-- observed false, expected true --> |
| Core. Opponent. Lock-On then Growl during Dig. | Attack −1. | Attack unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_growl_during_dig::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Lock-On then Growl during Dig. | Attack −1. | Attack unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_growl_during_dig::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Lock-On then Growl during Dig. | Attack −1. | Attack unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_growl_during_dig::opponent --> <!-- observed false, expected true --> |
| Core. Player. Lock-On then String Shot during Dig. | Speed −1. | Speed unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_string_shot_during_dig::player --> <!-- observed false, expected true --> |
| Core. Opponent. Lock-On then String Shot during Dig. | Speed −1. | Speed unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_string_shot_during_dig::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Lock-On then String Shot during Dig. | Speed −1. | Speed unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_string_shot_during_dig::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Lock-On then String Shot during Dig. | Speed −1. | Speed unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_string_shot_during_dig::opponent --> <!-- observed false, expected true --> |
| Core. Player. Lock-On then Foresight during Dig. | Target identified. | Target stayed unidentified. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_foresight_during_dig::player --> <!-- observed false, expected true --> |
| Core. Opponent. Lock-On then Foresight during Dig. | Target identified. | Target stayed unidentified. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::lock_on_allows_foresight_during_dig::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Lock-On then Foresight during Dig. | Target identified. | Target stayed unidentified. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_foresight_during_dig::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Lock-On then Foresight during Dig. | Target identified. | Target stayed unidentified. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::lock_on_allows_foresight_during_dig::opponent --> <!-- observed false, expected true --> |
| Core. Player. Mind Reader then Growl during Dig. | Attack −1. | Attack unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_growl_during_dig::player --> <!-- observed false, expected true --> |
| Core. Opponent. Mind Reader then Growl during Dig. | Attack −1. | Attack unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_growl_during_dig::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Mind Reader then Growl during Dig. | Attack −1. | Attack unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_growl_during_dig::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Mind Reader then Growl during Dig. | Attack −1. | Attack unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_growl_during_dig::opponent --> <!-- observed false, expected true --> |
| Core. Player. Mind Reader then String Shot during Dig. | Speed −1. | Speed unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_string_shot_during_dig::player --> <!-- observed false, expected true --> |
| Core. Opponent. Mind Reader then String Shot during Dig. | Speed −1. | Speed unchanged. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_string_shot_during_dig::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Mind Reader then String Shot during Dig. | Speed −1. | Speed unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_string_shot_during_dig::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Mind Reader then String Shot during Dig. | Speed −1. | Speed unchanged. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_string_shot_during_dig::opponent --> <!-- observed false, expected true --> |
| Core. Player. Mind Reader then Foresight during Dig. | Target identified. | Target stayed unidentified. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_foresight_during_dig::player --> <!-- observed false, expected true --> |
| Core. Opponent. Mind Reader then Foresight during Dig. | Target identified. | Target stayed unidentified. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::avoidance::mind_reader_allows_foresight_during_dig::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Mind Reader then Foresight during Dig. | Target identified. | Target stayed unidentified. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_foresight_during_dig::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Mind Reader then Foresight during Dig. | Target identified. | Target stayed unidentified. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::avoidance::mind_reader_allows_foresight_during_dig::opponent --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Fly or Dig with Harden. | All three moves succeeded after either setup. |
| Replace the setup with Splash. | All three moves failed against a hidden target. |
| Keep the lock. Use Mean Look, Spider Web or Transform. | Each succeeded during Fly and Dig. |

## Fly and Dig select opposite move lists

**Cause.** The [word-list conversion](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/8e21797f93d2661e21cfc427c918d68dad7c7f0f) selects the Fly list when the flying bit is clear. [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L1596-L1883) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1566-L1846) consequently select the Dig list when it is set.

**Crystal.** Introduced in CSE. All 32 Core cases pass with [Crystal’s original checks](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/effect_commands.asm#L1546-L1705), including attacks that should miss. The two mirrored matchups isolate the selection of the list. <!-- crystal passes -->

**Possible correction.** Use the flying list for Fly and the underground list for Dig. On Gen3 also remove Whirlwind from the flying list and Fissure from the underground list.

A faster Mew uses [Fly or Dig](../tests/battles/accuracy/hidden.rs) before Snorlax moves. Check the hidden flag before judging the hit. Whirlwind has a healthy reserve. Rain cases use byte 255. Gen3 Magnitude has a separate command failure below. [Accuracy sources](sources.md#accuracy-and-evasion).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Player. Gust during Fly. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_allows_gust::player --> <!-- observed 0, expected 1 --> |
| Core. Opponent. Gust during Fly. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_allows_gust::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Gust during Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_allows_gust::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Gust during Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_allows_gust::opponent --> <!-- observed 0, expected 1 --> |
| Core. Player. Twister during Fly. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_allows_twister::player --> <!-- observed 0, expected 1 --> |
| Core. Opponent. Twister during Fly. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_allows_twister::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Twister during Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_allows_twister::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Twister during Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_allows_twister::opponent --> <!-- observed 0, expected 1 --> |
| Core. Player. Thunder during Fly. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_allows_thunder::player --> <!-- observed 0, expected 1 --> |
| Core. Opponent. Thunder during Fly. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_allows_thunder::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Thunder during Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_allows_thunder::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Thunder during Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_allows_thunder::opponent --> <!-- observed 0, expected 1 --> |
| Core. Player. Earthquake during Fly. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_avoids_earthquake::player --> <!-- observed 1, expected 0 --> |
| Core. Opponent. Earthquake during Fly. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_avoids_earthquake::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Earthquake during Fly. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_avoids_earthquake::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Earthquake during Fly. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_avoids_earthquake::opponent --> <!-- observed 1, expected 0 --> |
| Core. Player. Fissure during Fly. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fissure_during_fly::player --> <!-- observed 1, expected 0 --> |
| Core. Opponent. Fissure during Fly. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fissure_during_fly::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Fissure during Fly. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fissure_during_fly::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Fissure during Fly. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fissure_during_fly::opponent --> <!-- observed 1, expected 0 --> |
| Core. Player. Magnitude during Fly. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_avoids_magnitude::player --> <!-- observed 1, expected 0 --> |
| Core. Opponent. Magnitude during Fly. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fly_avoids_magnitude::opponent --> <!-- observed 1, expected 0 --> |
| Core. Player. Gust during Dig. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_avoids_gust::player --> <!-- observed 1, expected 0 --> |
| Core. Opponent. Gust during Dig. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_avoids_gust::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Gust during Dig. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_avoids_gust::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Gust during Dig. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_avoids_gust::opponent --> <!-- observed 1, expected 0 --> |
| Core. Player. Twister during Dig. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_avoids_twister::player --> <!-- observed 1, expected 0 --> |
| Core. Opponent. Twister during Dig. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_avoids_twister::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Twister during Dig. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_avoids_twister::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Twister during Dig. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_avoids_twister::opponent --> <!-- observed 1, expected 0 --> |
| Core. Player. Thunder during Dig. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_avoids_thunder::player --> <!-- observed 1, expected 0 --> |
| Core. Opponent. Thunder during Dig. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_avoids_thunder::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Thunder during Dig. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_avoids_thunder::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Thunder during Dig. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_avoids_thunder::opponent --> <!-- observed 1, expected 0 --> |
| Core. Player. Earthquake during Dig. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_allows_earthquake::player --> <!-- observed 0, expected 1 --> |
| Core. Opponent. Earthquake during Dig. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_allows_earthquake::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Earthquake during Dig. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_allows_earthquake::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Earthquake during Dig. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_allows_earthquake::opponent --> <!-- observed 0, expected 1 --> |
| Core. Player. Fissure during Dig. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fissure_during_dig::player --> <!-- observed 0, expected 1 --> |
| Core. Opponent. Fissure during Dig. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::fissure_during_dig::opponent --> <!-- observed 0, expected 1 --> |
| Core. Player. Magnitude during Dig. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_allows_magnitude::player --> <!-- observed 0, expected 1 --> |
| Core. Opponent. Magnitude during Dig. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::dig_allows_magnitude::opponent --> <!-- observed 0, expected 1 --> |
| Core. Player. Thunder in rain during Fly. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::rain_lets_thunder_hit_during_fly::player --> <!-- observed 0, expected 1 --> |
| Core. Opponent. Thunder in rain during Fly. | Hit. | Miss. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::rain_lets_thunder_hit_during_fly::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Thunder in rain during Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::rain_lets_thunder_hit_during_fly::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Thunder in rain during Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::rain_lets_thunder_hit_during_fly::opponent --> <!-- observed 0, expected 1 --> |
| Core. Player. Thunder in rain during Dig. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::rain_does_not_reach_a_digging_target::player --> <!-- observed 1, expected 0 --> |
| Core. Opponent. Thunder in rain during Dig. | Miss. | Hit. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::rain_does_not_reach_a_digging_target::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Thunder in rain during Dig. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::rain_does_not_reach_a_digging_target::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Thunder in rain during Dig. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::rain_does_not_reach_a_digging_target::opponent --> <!-- observed 1, expected 0 --> |
| Core. Player. Whirlwind during Fly. | Target slot 2. | Target slot 1. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::whirlwind_can_reach_fly_only_on_core::player --> <!-- observed 1, expected 2 --> |
| Core. Opponent. Whirlwind during Fly. | Target slot 2. | Target slot 1. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::whirlwind_can_reach_fly_only_on_core::opponent --> <!-- observed 1, expected 2 --> |
| Core. Player. Whirlwind during Dig. | Target slot 1. | Target slot 2. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::whirlwind_misses_a_digging_target::player --> <!-- observed 2, expected 1 --> |
| Core. Opponent. Whirlwind during Dig. | Target slot 1. | Target slot 2. | [Core 5a45cbe7][game-5a45cbe7] <!-- test accuracy::hidden::whirlwind_misses_a_digging_target::opponent --> <!-- observed 2, expected 1 --> |
| Gen3. Player. Whirlwind during Dig. | Target slot 1. | Target slot 2. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::whirlwind_misses_a_digging_target::player --> <!-- observed 2, expected 1 --> |
| Gen3. Opponent. Whirlwind during Dig. | Target slot 1. | Target slot 2. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::whirlwind_misses_a_digging_target::opponent --> <!-- observed 2, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Fly or Dig with Splash. | Gust, Twister, Thunder, Earthquake and Fissure hit on both branches. Core Magnitude also hit. |
| Whirlwind against a visible target. | Slot 2 entered. |
| Use Tackle without a lock. | Neither hidden target took damage. |
| Keep the rain and use Harden. | Thunder hit. |

## Sky Uppercut against Fly

**Cause.** Neither move list in [the hit check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1566-L1846) includes Sky Uppercut.

**Possible correction.** Include Sky Uppercut in the Gen3 airborne list as well as correcting the list selection.

[Mew uses Fly](../tests/battles/accuracy/hidden.rs) before Snorlax uses Sky Uppercut on roll 0. [Accuracy sources](sources.md#accuracy-and-evasion).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_allows_sky_uppercut::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Fly. | Hit. | Miss. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_allows_sky_uppercut::opponent --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Splash. | Sky Uppercut hit. |
| Use Dig. | Sky Uppercut missed. |

## Dive and Bounce on Gen3

**Cause.** [Dive](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L327) uses the charging script. [Charging](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5380-L5517) hides only Fly and Dig. [Bounce](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L376) uses the ordinary one-turn hit script.

**Possible correction.** Give Dive a submerged state that allows Surf and Whirlpool. Make Bounce charge with the airborne state.

Start [Dive or Bounce](../tests/battles/accuracy/hidden.rs) before Snorlax attacks. Compare the same target using Fly. [Accuracy sources](sources.md#accuracy-and-evasion).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Tackle during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_tackle::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Tackle during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_tackle::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Swift during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_swift::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Swift during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_swift::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Earthquake during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_earthquake::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Earthquake during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_earthquake::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Gust during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_gust::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Gust during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_gust::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Thunder during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_thunder::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Thunder during Dive. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dive_avoids_thunder::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Tackle during Bounce. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::bounce_avoids_tackle::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Tackle during Bounce. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::bounce_avoids_tackle::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Swift during Bounce. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::bounce_avoids_swift::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Swift during Bounce. | Miss. | Hit. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::bounce_avoids_swift::opponent --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the setup to Fly. | Tackle and Swift missed. |
| Use Surf or Whirlpool against Dive. | Both hit. |
| Use Tackle and Swift on a visible target. | Both hit. |

## Magnitude command dispatch on Gen3

**Cause.** After the [section split](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/264433fdbcfcf5bb4927b407458bd34ed2cd2323) and [indirection change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/3fe3d8c7c59af07bc3d51888df01009fec827b41), [command 0x51](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/battle/effect_commands_1.asm#L85) is in table 1, bank `34`. The linked [routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/magnitude.asm#L1-L26) is in bank `1f`. The same address `788a` in bank `34` falls inside [Baton Pass](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/baton_pass.asm#L1-L64). Bank and address values are hexadecimal.

**Possible correction.** Place the handler in the same bank as its command table or use an explicit far call that preserves the power result.

Use two [level 50 Mew](../tests/battles/moves/magnitude.rs) and one byte in each band. The opponent case reports the player’s HP loss. The [reach checks](../tests/battles/accuracy/hidden.rs) also require the game to draw a strength before testing accuracy. [Accuracy sources](sources.md#accuracy-and-evasion).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Magnitude 4. Byte 5. | Deal 6 HP. | Dealt 175 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_4_has_power_10::player --> <!-- observed 175, expected 6 --> |
| Gen3. Opponent. Magnitude 4. Byte 5. | Deal 6 HP. | Dealt 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_4_has_power_10::opponent --> <!-- observed 0, expected 6 --> |
| Gen3. Player. Magnitude 5. Byte 25. | Deal 15 HP. | Dealt 175 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_5_has_power_30::player --> <!-- observed 175, expected 15 --> |
| Gen3. Opponent. Magnitude 5. Byte 25. | Deal 15 HP. | Dealt 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_5_has_power_30::opponent --> <!-- observed 0, expected 15 --> |
| Gen3. Player. Magnitude 6. Byte 64. | Deal 24 HP. | Dealt 175 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_6_has_power_50::player --> <!-- observed 175, expected 24 --> |
| Gen3. Opponent. Magnitude 6. Byte 64. | Deal 24 HP. | Dealt 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_6_has_power_50::opponent --> <!-- observed 0, expected 24 --> |
| Gen3. Player. Magnitude 7. Byte 128. | Deal 32 HP. | Dealt 175 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_7_has_power_70::player --> <!-- observed 175, expected 32 --> |
| Gen3. Opponent. Magnitude 7. Byte 128. | Deal 32 HP. | Dealt 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_7_has_power_70::opponent --> <!-- observed 0, expected 32 --> |
| Gen3. Player. Magnitude 8. Byte 192. | Deal 41 HP. | Dealt 175 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_8_has_power_90::player --> <!-- observed 175, expected 41 --> |
| Gen3. Opponent. Magnitude 8. Byte 192. | Deal 41 HP. | Dealt 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_8_has_power_90::opponent --> <!-- observed 0, expected 41 --> |
| Gen3. Player. Magnitude 9. Byte 230. | Deal 50 HP. | Dealt 175 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_9_has_power_110::player --> <!-- observed 175, expected 50 --> |
| Gen3. Opponent. Magnitude 9. Byte 230. | Deal 50 HP. | Dealt 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_9_has_power_110::opponent --> <!-- observed 0, expected 50 --> |
| Gen3. Player. Magnitude 10. Byte 251. | Deal 68 HP. | Dealt 175 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_10_has_power_150::player --> <!-- observed 175, expected 68 --> |
| Gen3. Opponent. Magnitude 10. Byte 251. | Deal 68 HP. | Dealt 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::magnitude::magnitude_10_has_power_150::opponent --> <!-- observed 0, expected 68 --> |
| Gen3. Player. Fly. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_avoids_magnitude::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Fly. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::fly_avoids_magnitude::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Dig. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_allows_magnitude::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Dig. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::dig_allows_magnitude::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Dig, accuracy −1. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::magnitude_can_miss_during_dig::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Dig, accuracy −1. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::magnitude_can_miss_during_dig::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Visible. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::visible_target_takes_magnitude::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Visible. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::visible_target_takes_magnitude::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Visible, accuracy −1. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::visible_target_avoids_inaccurate_magnitude::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Visible, accuracy −1. | One power draw. | No power draw. | [Gen3 a7d64730][game-a7d64730] <!-- test accuracy::hidden::visible_target_avoids_inaccurate_magnitude::opponent --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gen3. Change Magnitude to Earthquake. | Both sides dealt 46 HP. |
| Core. Same seven power selections. | Both sides dealt 6, 15, 24, 32, 41, 50 and 68 HP. |
| Core. Keep the same visibility inputs. | The command drew a magnitude once in each case. |

## Maximum sleep duration on Gen3

**Cause.** [Sleep induction](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3544-L3637) keeps the low three bits, rejects 0 and 7, then adds one. The resulting counter spans 2–7, the ordinary Core range.

**Possible correction.** Use counters from 2 through 5 in ordinary Gen3 battles. The last tick lets the sleeper act.

In [the duration checks](../tests/battles/status/sleep.rs), Dodrio moves before Machop, so sleep starts with its full counter. Check the range before advancing through the blocked actions and wake turn. The maximum shown is a bound, not a prescribed random mapping. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Sing. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::sing_on_duration_roll_5::player --> <!-- observed 6, expected 5 --> |
| Gen3. Opponent. Sing. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::sing_on_duration_roll_5::opponent --> <!-- observed 6, expected 5 --> |
| Gen3. Player. Sing. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::sing_on_duration_roll_6::player --> <!-- observed 7, expected 5 --> |
| Gen3. Opponent. Sing. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::sing_on_duration_roll_6::opponent --> <!-- observed 7, expected 5 --> |
| Gen3. Player. Hypnosis. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::hypnosis_on_duration_roll_5::player --> <!-- observed 6, expected 5 --> |
| Gen3. Opponent. Hypnosis. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::hypnosis_on_duration_roll_5::opponent --> <!-- observed 6, expected 5 --> |
| Gen3. Player. Hypnosis. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::hypnosis_on_duration_roll_6::player --> <!-- observed 7, expected 5 --> |
| Gen3. Opponent. Hypnosis. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::hypnosis_on_duration_roll_6::opponent --> <!-- observed 7, expected 5 --> |
| Gen3. Player. Lovely Kiss. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::lovely_kiss_on_duration_roll_5::player --> <!-- observed 6, expected 5 --> |
| Gen3. Opponent. Lovely Kiss. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::lovely_kiss_on_duration_roll_5::opponent --> <!-- observed 6, expected 5 --> |
| Gen3. Player. Lovely Kiss. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::lovely_kiss_on_duration_roll_6::player --> <!-- observed 7, expected 5 --> |
| Gen3. Opponent. Lovely Kiss. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::lovely_kiss_on_duration_roll_6::opponent --> <!-- observed 7, expected 5 --> |
| Gen3. Player. Sleep Powder. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::sleep_powder_on_duration_roll_5::player --> <!-- observed 6, expected 5 --> |
| Gen3. Opponent. Sleep Powder. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::sleep_powder_on_duration_roll_5::opponent --> <!-- observed 6, expected 5 --> |
| Gen3. Player. Sleep Powder. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::sleep_powder_on_duration_roll_6::player --> <!-- observed 7, expected 5 --> |
| Gen3. Opponent. Sleep Powder. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::sleep_powder_on_duration_roll_6::opponent --> <!-- observed 7, expected 5 --> |
| Gen3. Player. Spore. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::spore_on_duration_roll_5::player --> <!-- observed 6, expected 5 --> |
| Gen3. Opponent. Spore. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::spore_on_duration_roll_5::opponent --> <!-- observed 6, expected 5 --> |
| Gen3. Player. Spore. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::spore_on_duration_roll_6::player --> <!-- observed 7, expected 5 --> |
| Gen3. Opponent. Spore. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::spore_on_duration_roll_6::opponent --> <!-- observed 7, expected 5 --> |
| Gen3. Player. GrassWhistle. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::grasswhistle_on_duration_roll_5::player --> <!-- observed 6, expected 5 --> |
| Gen3. Opponent. GrassWhistle. Roll 5. | At most 5 ticks. | 6 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::grasswhistle_on_duration_roll_5::opponent --> <!-- observed 6, expected 5 --> |
| Gen3. Player. GrassWhistle. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::grasswhistle_on_duration_roll_6::player --> <!-- observed 7, expected 5 --> |
| Gen3. Opponent. GrassWhistle. Roll 6. | At most 5 ticks. | 7 ticks. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::grasswhistle_on_duration_roll_6::opponent --> <!-- observed 7, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use byte 4 for each move. | 5 ticks, four blocked turns, then Swords Dance. |
| Use byte 1. | 2 ticks, one blocked turn, then Swords Dance. |
| Use the Core moves with bytes 5 and 6 on Core. | Both longer durations are valid and the wake turn matched. |

## Sleep turns spent using Snore or Sleep Talk

**Cause.** The [player](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L104-L325) and [opponent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L361-L577) decrement sleep before checking the bypass list. [Switching out](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L5045-L5089) retains that reduced status with no adjustment for sleep-only moves.

**Possible correction.** On Gen3 restore the sleep ticks spent using Snore or Sleep Talk when switching. Preserve ticks spent on ordinary blocked attempts.

Give [Mew](../tests/battles/status/sleep.rs) four ticks of sleep. Spend one turn on the chosen move, switch to Eevee, then bring Mew back. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Snore before switching. | 4 ticks left. | 3 ticks left. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::switch_after_snore::player --> <!-- observed Sleep(3), expected Sleep(4) --> |
| Gen3. Opponent. Snore before switching. | 4 ticks left. | 3 ticks left. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::switch_after_snore::opponent --> <!-- observed Sleep(3), expected Sleep(4) --> |
| Gen3. Player. Sleep Talk before switching. | 4 ticks left. | 3 ticks left. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::switch_after_sleep_talk::player --> <!-- observed Sleep(3), expected Sleep(4) --> |
| Gen3. Opponent. Sleep Talk before switching. | 4 ticks left. | 3 ticks left. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep::switch_after_sleep_talk::opponent --> <!-- observed Sleep(3), expected Sleep(4) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Select Splash before switching. | 3 ticks left. |
| Switch out before trying a move with 3 ticks. | 3 ticks left. |
| Same two moves on Core. | 3 ticks left. |

## Sleep Talk selection on Gen3

**Cause.** [The selection filter](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/sleep_talk.asm#L1-L138) accepts [Bounce](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L376) and [Focus Punch](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L302) as ordinary hits. It never checks the selected slot’s PP. [Rest](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5753-L5831) allows a fresh sleep count when HP is missing.

**Possible correction.** Exclude Bounce and Focus Punch from the sample. Let the Gen3 selection fail on a zero-PP move or Rest while the caller is asleep.

Try slot 2 before Swords Dance in the [filter cases](../tests/battles/status/sleep_talk.rs). The depleted case offers only one other move. In the [Rest case](../tests/battles/status/rest.rs) Eevee starts at 1 HP with three sleep ticks. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Bounce. | Attack stage 2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep_talk::bounce_is_skipped::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Bounce. | Attack stage 2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep_talk::bounce_is_skipped::opponent --> <!-- observed 0, expected 2 --> |
| Gen3. Player. Focus Punch. | Attack stage 2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep_talk::focus_punch_is_skipped::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Focus Punch. | Attack stage 2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep_talk::focus_punch_is_skipped::opponent --> <!-- observed 0, expected 2 --> |
| Gen3. Player. Swords Dance at zero PP. | Attack stage 0. | Attack stage 2. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep_talk::zero_pp_depends_on_generation::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Swords Dance at zero PP. | Attack stage 0. | Attack stage 2. | [Gen3 a7d64730][game-a7d64730] <!-- test status::sleep_talk::zero_pp_depends_on_generation::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Sleep Talk selects Rest. | 1 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::rest::sleep_talk_resets_rest_only_on_core::player --> <!-- observed 130, expected 1 --> |
| Gen3. Opponent. Sleep Talk selects Rest. | 1 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::rest::sleep_talk_resets_rest_only_on_core::opponent --> <!-- observed 130, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Offer Dig or Dive in the same slot. | Swords Dance raised Attack by two stages. |
| Use Swords Dance at one PP. | Attack rose by two stages and one PP remained. |
| Choose Rest directly while asleep. | 1 HP. The sleep count fell by one. |
| Use zero PP or Rest on Core. | Both calls succeeded as expected. |

## Thaw timing on Gen3

**Cause.** [The action check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L104-L325) blocks Swords Dance before [the end-of-turn routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L1527-L1585) compares the random byte with 25.

**Possible correction.** On Gen3 check for a 20% thaw before the selected action. Allow that action and deduct PP if the user thaws.

Choose [Swords Dance with a frozen Mew](../tests/battles/freeze.rs) against Snorlax using Splash. Both 25 and 49 are inside the Gen3 thaw range. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Thaw roll 25. | Healthy. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test freeze::first_core_failure::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Thaw roll 25. | Healthy. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test freeze::first_core_failure::opponent --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Player. Thaw roll 49. | Healthy. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test freeze::inside_the_gen3_thaw_range::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Thaw roll 49. | Healthy. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test freeze::inside_the_gen3_thaw_range::opponent --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Player. Thaw roll 0. | Attack stage 2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test freeze::thaw_allows_an_immediate_action_only_in_gen3::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Thaw roll 0. | Attack stage 2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test freeze::thaw_allows_an_immediate_action_only_in_gen3::opponent --> <!-- observed 0, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Roll 24. | Healthy at the end of the turn. |
| Roll 52. | Frozen at the end of the turn. |
| Roll 255. | No action or PP loss. |
| Roll 0 on Core. | Thawed after losing the action. |

## Fire moves against a frozen target

**Cause.** Gen3 checks for thawing in [the burn command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3881-L3916). Fire Spin uses the trapping script. [Eruption](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L320) and [Overheat](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L351) use a plain hit.

**Possible correction.** Test the type and actual hit when thawing Gen3 targets. Keep the Generation III exception for Fire-type Hidden Power.

Use [a level 35 Mew](../tests/battles/status/thaw.rs) against frozen Snorlax. Inspect status immediately after the first action, before Snorlax’s turn. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Fire Spin. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::fire_spin_against_a_frozen_target::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Fire Spin. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::fire_spin_against_a_frozen_target::opponent --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Player. Overheat. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::overheat_against_a_frozen_target::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Overheat. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::overheat_against_a_frozen_target::opponent --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Player. Eruption. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::eruption_against_a_frozen_target::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Eruption. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::eruption_against_a_frozen_target::opponent --> <!-- observed Freeze, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Fire Blast, Ember or Flamethrower. | Snorlax thawed and used Splash. |
| Use Water Gun or Tackle. | Snorlax stayed frozen and kept its PP. |
| Use Fire Spin on Core. | Snorlax stayed frozen under the earlier rule. |

## Thawing on a miss or into Protect

**Cause.** The [Flame Wheel script](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/effects.asm#L1461-L1481) and [Sacred Fire script](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/effects.asm#L1672-L1692) reach [the user thaw](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5974-L6018) only after the hit and failure checks.

**Rule to confirm.** Check the Gen3 timing of the self-thaw. The Japanese Sacred Fire notes explicitly cover a missed or protected hit. Retain that expectation pending a matching cartridge test. Core uses the generation-specific GSC rule.

A frozen Mew uses [either move](../tests/battles/status/thaw.rs) against Protect or at −1 accuracy with roll 255. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Flame Wheel, miss. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::flame_wheel_miss_thaws_only_on_gen3::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Flame Wheel, miss. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::flame_wheel_miss_thaws_only_on_gen3::opponent --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Player. Flame Wheel, Protect. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::frozen_user_chooses_flame_wheel_against_protect::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Flame Wheel, Protect. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::frozen_user_chooses_flame_wheel_against_protect::opponent --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Player. Sacred Fire, miss. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::sacred_fire_miss_thaws_only_on_gen3::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Sacred Fire, miss. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::sacred_fire_miss_thaws_only_on_gen3::opponent --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Player. Sacred Fire, Protect. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::frozen_user_chooses_sacred_fire_against_protect::player --> <!-- observed Freeze, expected Healthy --> |
| Gen3. Opponent. Sacred Fire, Protect. | Thawed. | Frozen. | [Gen3 a7d64730][game-a7d64730] <!-- test status::thaw::frozen_user_chooses_sacred_fire_against_protect::opponent --> <!-- observed Freeze, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the accuracy roll to 0. | Mew thawed and hit. |
| Change Protect to Splash. | Mew thawed and hit. |
| Use Ember against Splash. | Mew stayed frozen. |

## Status damage before a slower attack

**Cause.** Gen3 processes [status damage](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L992-L1126) immediately after each action, as on Core.

**Possible correction.** On Gen3 schedule burn and poison damage after both actions. Keep the separate per-turn Toxic increase.

Let [Mew use Splash before Snorlax uses Tackle](../tests/battles/status/damage.rs). Record HP at the hit before damage is subtracted. Mew has 175 maximum HP. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Burn. | 175 HP before Tackle. | 154 HP before Tackle. | [Gen3 a7d64730][game-a7d64730] <!-- test status::damage::burn_and_a_slower_attack::player --> <!-- observed 154, expected 175 --> |
| Gen3. Opponent. Burn. | 175 HP before Tackle. | 154 HP before Tackle. | [Gen3 a7d64730][game-a7d64730] <!-- test status::damage::burn_and_a_slower_attack::opponent --> <!-- observed 154, expected 175 --> |
| Gen3. Player. Poison. | 175 HP before Tackle. | 154 HP before Tackle. | [Gen3 a7d64730][game-a7d64730] <!-- test status::damage::poison_and_a_slower_attack::player --> <!-- observed 154, expected 175 --> |
| Gen3. Opponent. Poison. | 175 HP before Tackle. | 154 HP before Tackle. | [Gen3 a7d64730][game-a7d64730] <!-- test status::damage::poison_and_a_slower_attack::opponent --> <!-- observed 154, expected 175 --> |
| Gen3. Player. Toxic. | 175 HP before Tackle. | 165 HP before Tackle. | [Gen3 a7d64730][game-a7d64730] <!-- test status::damage::toxic_and_a_slower_attack::player --> <!-- observed 165, expected 175 --> |
| Gen3. Opponent. Toxic. | 175 HP before Tackle. | 165 HP before Tackle. | [Gen3 a7d64730][game-a7d64730] <!-- test status::damage::toxic_and_a_slower_attack::opponent --> <!-- observed 165, expected 175 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove the condition. | 175 HP before Tackle. |
| Use Splash on both sides for four turns. | The losses were 21 each for burn and poison, and 10, 20, 30 and 40 for Toxic. |
| Keep the condition on Core. | 154 HP for burn and poison, 165 for Toxic. |

## Will-O-Wisp inflicts poison

**Cause.** The [move record](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L299) still selects [the poison script](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3671-L3771). Its comment names a burn effect.

**Possible correction.** Use a direct burn effect with the appropriate Fire immunity and existing-status checks.

Use [Will-O-Wisp](../tests/battles/status/existing.rs) after a level 80 Eevee uses Splash. The attacker is level 10. [Status sources](sources.md#status-conditions).

The [protection checks](../tests/battles/protection/direct.rs) repeat this interaction against Endure. Changing Endure to Protect or Detect keeps the same Mew healthy. See [protection](sources.md#protection).

The unprotected control in [screens/safeguard](../tests/battles/screens/safeguard.rs) repeats this result. Setting Safeguard before the same Will-O-Wisp keeps Mew healthy. See [screens](sources.md#screens).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Healthy Eevee. | Burn. | Poison. | [Gen3 a7d64730][game-a7d64730] <!-- test status::existing::will_o_wisp_on_a_healthy_target::player --> <!-- observed Poison, expected Burn --> |
| Gen3. Opponent. Healthy Eevee. | Burn. | Poison. | [Gen3 a7d64730][game-a7d64730] <!-- test status::existing::will_o_wisp_on_a_healthy_target::opponent --> <!-- observed Poison, expected Burn --> |
| Gen3. Player. Will-O-Wisp against Endure. | Burned. | Poisoned. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::direct::endure_against_will_o_wisp::player --> <!-- observed Poison, expected Burn --> |
| Gen3. Opponent. Will-O-Wisp against Endure. | Burned. | Poisoned. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::direct::endure_against_will_o_wisp::opponent --> <!-- observed Poison, expected Burn --> |
| Gen3. Player. No Safeguard. | Burned. | Poisoned. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::safeguard::will_o_wisp_works_without_safeguard::player --> <!-- observed Poison, expected Burn --> |
| Gen3. Opponent. No Safeguard. | Burned. | Poisoned. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::safeguard::will_o_wisp_works_without_safeguard::opponent --> <!-- observed Poison, expected Burn --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Ember with the secondary effect forced. | Eevee was burned. |
| Use PoisonPowder. | Eevee was poisoned. |
| Keep Will-O-Wisp but start burned. | The existing burn stayed. |

## Fake Out on the first turn

**Cause.** [Fake Out](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L290) has a 100% secondary chance but uses a normal hit with no flinch command.

**Possible correction.** Apply a first-turn flinch on a successful eligible hit. Check the priority entry separately.

Have [Mew attack Slowbro](../tests/battles/status/flinch.rs) before Swords Dance. This attacker is naturally faster, isolating flinching from the priority discrepancy. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Roll 0. | Attack stage 0. | Attack stage 2. | [Gen3 a7d64730][game-a7d64730] <!-- test status::flinch::fake_out_flinches_on_entry::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Roll 0. | Attack stage 0. | Attack stage 2. | [Gen3 a7d64730][game-a7d64730] <!-- test status::flinch::fake_out_flinches_on_entry::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Roll 255. | Attack stage 0. | Attack stage 2. | [Gen3 a7d64730][game-a7d64730] <!-- test status::flinch::fake_out_flinches_on_a_high_roll::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Roll 255. | Attack stage 0. | Attack stage 2. | [Gen3 a7d64730][game-a7d64730] <!-- test status::flinch::fake_out_flinches_on_a_high_roll::opponent --> <!-- observed 2, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Tackle on roll 0. | Slowbro acted and reached +2. |
| Use Headbutt below its flinch threshold. | Slowbro stayed at 0 and kept its PP. |

## Move flinches during sleep on Gen3

**Cause.** [The move flinch check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5262-L5279) rejects a sleeping target before it has a chance to wake or to use a sleep-only move. [King’s Rock](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5297-L5324) has no such restriction.

**Possible correction.** On Gen3 let a successful move flinch interrupt a legal action after the sleep countdown.

Use a faster Raichu against [a sleeping Eevee](../tests/battles/status/order.rs). Force the successful effect with byte 0 and check for a flinch message. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Waking into Swords Dance. | Flinched. | No flinch. | [Gen3 a7d64730][game-a7d64730] <!-- test status::order::headbutt_on_0_with_the_wake_turn::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Waking into Swords Dance. | Flinched. | No flinch. | [Gen3 a7d64730][game-a7d64730] <!-- test status::order::headbutt_on_0_with_the_wake_turn::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Snore. | Flinched. | No flinch. | [Gen3 a7d64730][game-a7d64730] <!-- test status::order::headbutt_against_snore_on_0::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Snore. | Flinched. | No flinch. | [Gen3 a7d64730][game-a7d64730] <!-- test status::order::headbutt_against_snore_on_0::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Sleep Talk. | Flinched. | No flinch. | [Gen3 a7d64730][game-a7d64730] <!-- test status::order::headbutt_against_sleep_talk_on_0::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Sleep Talk. | Flinched. | No flinch. | [Gen3 a7d64730][game-a7d64730] <!-- test status::order::headbutt_against_sleep_talk_on_0::opponent --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Headbutt on byte 255. | The action succeeded in each case. |
| Use a healthy target for Headbutt on byte 0. | The target flinched. |
| Use Tackle with King’s Rock on byte 0. | The target flinched in all three scenarios. |

## Gen3 confusion damage reads the wrong Attack

**Cause.** The [pointer change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/fd38888a9f26bce1bc3e5ca0d22542fb05f1b380) writes H before [the self-hit setup](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2851-L2888) has read the low byte through HL. For Attack below 256 the second read goes to `0045` or `0024`, both zero in this build. At Attack 480 it goes to `0145` or `0124`. The bytes 49 and 187 yield Attack 305 and 443, explaining the 46 and 66 HP results.

**Possible correction.** Read the low byte before replacing H. Then check Gen3 variation, Reflect and the species item separately. The bad address masks those distinctions.

Set up [Confuse Ray](../tests/battles/status/self_damage.rs) after Splash or a screen, then force a self-hit. At level 50, equal stats and maximum variation give `floor(22 × 40 / 50) + 2 = 19`. Check the first action before poison or burn residuals. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Neutral stages. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::neutral_stages::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Neutral stages. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::neutral_stages::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew with Attack +2. | Lose 37 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_2_attack::player --> <!-- observed 2, expected 37 --> |
| Gen3. Opponent. Mew with Attack +2. | Lose 37 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_2_attack::opponent --> <!-- observed 2, expected 37 --> |
| Gen3. Player. Mew with Attack −2. | Lose 10 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_2_attack::player --> <!-- observed 2, expected 10 --> |
| Gen3. Opponent. Mew with Attack −2. | Lose 10 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_2_attack::opponent --> <!-- observed 2, expected 10 --> |
| Gen3. Player. Mew with Attack +6. | Lose 72 HP. | Lost 46 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_6_attack::player --> <!-- observed 46, expected 72 --> |
| Gen3. Opponent. Mew with Attack +6. | Lose 72 HP. | Lost 66 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_6_attack::opponent --> <!-- observed 66, expected 72 --> |
| Gen3. Player. Mew with Attack −6. | Lose 6 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_6_attack::player --> <!-- observed 2, expected 6 --> |
| Gen3. Opponent. Mew with Attack −6. | Lose 6 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_6_attack::opponent --> <!-- observed 2, expected 6 --> |
| Gen3. Player. Mew with Defense +2. | Lose 10 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_2_defense::player --> <!-- observed 2, expected 10 --> |
| Gen3. Opponent. Mew with Defense +2. | Lose 10 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_2_defense::opponent --> <!-- observed 2, expected 10 --> |
| Gen3. Player. Mew with Defense −2. | Lose 37 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_2_defense::player --> <!-- observed 2, expected 37 --> |
| Gen3. Opponent. Mew with Defense −2. | Lose 37 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_2_defense::opponent --> <!-- observed 2, expected 37 --> |
| Gen3. Player. Mew with Defense +6. | Lose 6 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_6_defense::player --> <!-- observed 2, expected 6 --> |
| Gen3. Opponent. Mew with Defense +6. | Lose 6 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_6_defense::opponent --> <!-- observed 2, expected 6 --> |
| Gen3. Player. Mew with Defense −6. | Lose 72 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_6_defense::player --> <!-- observed 2, expected 72 --> |
| Gen3. Opponent. Mew with Defense −6. | Lose 72 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_6_defense::opponent --> <!-- observed 2, expected 72 --> |
| Gen3. Player. Mew with Special Attack +2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_2_special_attack::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew with Special Attack +2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_2_special_attack::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew with Special Attack −2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_2_special_attack::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew with Special Attack −2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_2_special_attack::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew with Special Attack +6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_6_special_attack::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew with Special Attack +6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_6_special_attack::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew with Special Attack −6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_6_special_attack::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew with Special Attack −6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_6_special_attack::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew with Special Defense +2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_2_special_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew with Special Defense +2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_2_special_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew with Special Defense −2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_2_special_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew with Special Defense −2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_2_special_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew with Special Defense +6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_6_special_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew with Special Defense +6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::plus_6_special_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew with Special Defense −6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_6_special_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew with Special Defense −6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::minus_6_special_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Snorlax with Attack +2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_plus_2_attack::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Snorlax with Attack +2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_plus_2_attack::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Snorlax with Attack −2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_minus_2_attack::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Snorlax with Attack −2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_minus_2_attack::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Snorlax with Attack +6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_plus_6_attack::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Snorlax with Attack +6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_plus_6_attack::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Snorlax with Attack −6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_minus_6_attack::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Snorlax with Attack −6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_minus_6_attack::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Snorlax with Defense +2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_plus_2_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Snorlax with Defense +2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_plus_2_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Snorlax with Defense −2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_minus_2_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Snorlax with Defense −2. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_minus_2_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Snorlax with Defense +6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_plus_6_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Snorlax with Defense +6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_plus_6_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Snorlax with Defense −6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_minus_6_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Snorlax with Defense −6. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::other_member_minus_6_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Burn. | Lose 10 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::burn_reduces_self_damage::player --> <!-- observed 2, expected 10 --> |
| Gen3. Opponent. Burn. | Lose 10 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::burn_reduces_self_damage::opponent --> <!-- observed 2, expected 10 --> |
| Gen3. Player. Poison. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::poison_damage_is_separate::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Poison. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::poison_damage_is_separate::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Mew chooses Psychic. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::no_psychic_type_bonus::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Mew chooses Psychic. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::no_psychic_type_bonus::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Tauros chooses Tackle. | Lose 20 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::no_normal_type_bonus::player --> <!-- observed 2, expected 20 --> |
| Gen3. Opponent. Tauros chooses Tackle. | Lose 20 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::no_normal_type_bonus::opponent --> <!-- observed 2, expected 20 --> |
| Gen3. Player. Low damage roll. | Lose 16 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::low_damage_roll_applies_only_on_gen3::player --> <!-- observed 2, expected 16 --> |
| Gen3. Opponent. Low damage roll. | Lose 16 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::low_damage_roll_applies_only_on_gen3::opponent --> <!-- observed 2, expected 16 --> |
| Gen3. Player. Maximum damage roll. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::maximum_damage_roll::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Maximum damage roll. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::maximum_damage_roll::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Explosion. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::explosion_preserves_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Explosion. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::explosion_preserves_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Selfdestruct. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::selfdestruct_preserves_defense::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Selfdestruct. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::selfdestruct_preserves_defense::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Tackle with Pink Bow. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::pink_bow_cannot_boost_a_normal_choice::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Tackle with Pink Bow. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::pink_bow_cannot_boost_a_normal_choice::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Tackle without Pink Bow. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::ordinary_normal_choice::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Tackle without Pink Bow. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::ordinary_normal_choice::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Water Gun with Mystic Water. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::mystic_water_cannot_boost_a_water_choice::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Water Gun with Mystic Water. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::mystic_water_cannot_boost_a_water_choice::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Water Gun without Mystic Water. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::ordinary_water_choice::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Water Gun without Mystic Water. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::ordinary_water_choice::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Cubone without Thick Club. | Lose 12 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::cubone_without_a_club::player --> <!-- observed 2, expected 12 --> |
| Gen3. Opponent. Cubone without Thick Club. | Lose 12 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::cubone_without_a_club::opponent --> <!-- observed 2, expected 12 --> |
| Gen3. Player. Cubone with Thick Club. | Lose 23 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::thick_club_boosts_cubones_attack::player --> <!-- observed 2, expected 23 --> |
| Gen3. Opponent. Cubone with Thick Club. | Lose 23 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::thick_club_boosts_cubones_attack::opponent --> <!-- observed 2, expected 23 --> |
| Gen3. Player. Reflect. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::reflect_reduces_self_damage_only_on_core::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Reflect. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::reflect_reduces_self_damage_only_on_core::opponent --> <!-- observed 2, expected 19 --> |
| Gen3. Player. Light Screen. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::light_screen_allows_self_damage::player --> <!-- observed 2, expected 19 --> |
| Gen3. Opponent. Light Screen. | Lose 19 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test status::self_damage::light_screen_allows_self_damage::opponent --> <!-- observed 2, expected 19 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change only the self-hit roll to 128. | No self-damage with neutral stages, ±2 Attack or Defense, Reflect or Light Screen. |
| Roll 128 on Cubone or Tauros. | Neither lost HP. |
| Same neutral hit on Core. | Mew lost 19 HP. |
| Same +6 Attack on Core. | Mew lost 72 HP on either side. |

## Focus Band and confusion on Gen3

**Cause.** The [player](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L597-L621) and [opponent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L361-L577) use direct HP subtraction, bypassing the Focus Band check in [ordinary damage](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2116-L2205).

**Possible correction.** Check Focus Band on lethal confusion damage in Gen3. Preserve the Generation II exclusion on Core.

Give [a 2 HP Mew](../tests/battles/status/survival.rs) Focus Band and force a self-hit. Even the current 2 HP self-hit is lethal. Supply byte 0 for survival. [Status sources](sources.md#status-conditions).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Roll 0. | 1 HP left. | 0 HP left. | [Gen3 a7d64730][game-a7d64730] <!-- test status::survival::band_stops_confusion_only_on_gen3::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Roll 0. | 1 HP left. | 0 HP left. | [Gen3 a7d64730][game-a7d64730] <!-- test status::survival::band_stops_confusion_only_on_gen3::opponent --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change to roll 255. | Mew fainted. |
| Remove Focus Band. | Mew fainted. |
| Replace the self-hit with Dragon Rage. | Mew survived on roll 0 with 1 HP. |

## Disable on a depleted move with PP Ups

**Cause.** The [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/move_effects/disable.asm#L1-L73) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/disable.asm#L1-L73) checks test the whole PP byte. The two high bits record upgrades and can remain set at zero PP.

**Possible correction.** Mask off the PP Up bits before checking whether the selected slot is empty.

**Crystal.** Inherited. The [original PP check](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/move_effects/disable.asm#L31-L46) allows the same six cases. [CSE’s Struggle fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/8b1c4429448b7441335d839fe2c0a02468b880ad) applies to choosing a move after Disable. It does not cover eligibility for Disable itself. <!-- crystal matches -->

In [the slot tests](../tests/battles/locks/slots.rs), Mew spends Tackle’s last point before Snorlax uses Disable. The high bits cannot pay for an attack. The same experiment with Encore rejects the empty move. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Player. Tackle has 1 PP Up. | No disabled move. | Tackle disabled. | [Core 5a45cbe7][game-5a45cbe7] <!-- test locks::slots::disable_at_0_pp_with_1_upgrades::player --> <!-- observed Some(TACKLE), expected None --> |
| Core. Opponent. Tackle has 1 PP Up. | No disabled move. | Tackle disabled. | [Core 5a45cbe7][game-5a45cbe7] <!-- test locks::slots::disable_at_0_pp_with_1_upgrades::opponent --> <!-- observed Some(TACKLE), expected None --> |
| Gen3. Player. Tackle has 1 PP Up. | No disabled move. | Tackle disabled. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::slots::disable_at_0_pp_with_1_upgrades::player --> <!-- observed Some(TACKLE), expected None --> |
| Gen3. Opponent. Tackle has 1 PP Up. | No disabled move. | Tackle disabled. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::slots::disable_at_0_pp_with_1_upgrades::opponent --> <!-- observed Some(TACKLE), expected None --> |
| Core. Player. Tackle has 2 PP Ups. | No disabled move. | Tackle disabled. | [Core 5a45cbe7][game-5a45cbe7] <!-- test locks::slots::disable_at_0_pp_with_2_upgrades::player --> <!-- observed Some(TACKLE), expected None --> |
| Core. Opponent. Tackle has 2 PP Ups. | No disabled move. | Tackle disabled. | [Core 5a45cbe7][game-5a45cbe7] <!-- test locks::slots::disable_at_0_pp_with_2_upgrades::opponent --> <!-- observed Some(TACKLE), expected None --> |
| Gen3. Player. Tackle has 2 PP Ups. | No disabled move. | Tackle disabled. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::slots::disable_at_0_pp_with_2_upgrades::player --> <!-- observed Some(TACKLE), expected None --> |
| Gen3. Opponent. Tackle has 2 PP Ups. | No disabled move. | Tackle disabled. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::slots::disable_at_0_pp_with_2_upgrades::opponent --> <!-- observed Some(TACKLE), expected None --> |
| Core. Player. Tackle has 3 PP Ups. | No disabled move. | Tackle disabled. | [Core 5a45cbe7][game-5a45cbe7] <!-- test locks::slots::disable_at_0_pp_with_3_upgrades::player --> <!-- observed Some(TACKLE), expected None --> |
| Core. Opponent. Tackle has 3 PP Ups. | No disabled move. | Tackle disabled. | [Core 5a45cbe7][game-5a45cbe7] <!-- test locks::slots::disable_at_0_pp_with_3_upgrades::opponent --> <!-- observed Some(TACKLE), expected None --> |
| Gen3. Player. Tackle has 3 PP Ups. | No disabled move. | Tackle disabled. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::slots::disable_at_0_pp_with_3_upgrades::player --> <!-- observed Some(TACKLE), expected None --> |
| Gen3. Opponent. Tackle has 3 PP Ups. | No disabled move. | Tackle disabled. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::slots::disable_at_0_pp_with_3_upgrades::opponent --> <!-- observed Some(TACKLE), expected None --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove the PP Ups. Keep Tackle at zero PP. | No disabled move. |
| Leave 1 PP after use at each upgrade count. | Tackle disabled. |
| Replace Disable with Encore. Tackle has no PP left. | No forced move. |

## Disable duration on Gen3

**Cause.** The [duration draw](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/disable.asm#L1-L73) masks the random byte to three bits and rejects zero. It uses the original one-to-seven range.

**Possible correction.** Choose a duration of two to five actions. Include the turn stopped by a faster Disable.

In [the duration tests](../tests/battles/locks/disable.rs), Mew uses Disable before Eevee can repeat Tackle. Read the count after Eevee loses its action. Check the permitted interval without choosing a specific mapping for the random byte. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Roll 1. | 2–5 turns. | 1 turn. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::disable::disable_duration_roll_1::player --> <!-- observed 1, expected 2 --> |
| Gen3. Opponent. Roll 1. | 2–5 turns. | 1 turn. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::disable::disable_duration_roll_1::opponent --> <!-- observed 1, expected 2 --> |
| Gen3. Player. Roll 6. | 2–5 turns. | 6 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::disable::disable_duration_roll_6::player --> <!-- observed 6, expected 5 --> |
| Gen3. Opponent. Roll 6. | 2–5 turns. | 6 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::disable::disable_duration_roll_6::opponent --> <!-- observed 6, expected 5 --> |
| Gen3. Player. Roll 7. | 2–5 turns. | 7 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::disable::disable_duration_roll_7::player --> <!-- observed 7, expected 5 --> |
| Gen3. Opponent. Roll 7. | 2–5 turns. | 7 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::disable::disable_duration_roll_7::opponent --> <!-- observed 7, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use rolls 2 through 5. | The restriction lasts 2 through 5 turns. Tackle becomes available on expiry. |
| Run all seven rolls on Core. | Each fits the 1–7 turn range. |

## Disable during Encore on Gen3

**Cause.** The [player](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L592-L701) and [opponent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L5617-L5766) Encore paths load the previous move before the ordinary Struggle check. The disabled move cannot execute.

**Possible correction.** When the only move permitted by Encore is disabled, allow Struggle on subsequent turns until either restriction ends.

In [the overlap tests](../tests/battles/locks/conflict.rs), Mew uses Tackle twice. Snorlax uses Encore, then Disable. Check both restrictions and the move that actually hits on turn three. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Both restrictions active. | Struggle hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::conflict::disable_during_encore_requires_struggle::player --> <!-- observed None, expected Some(STRUGGLE) --> |
| Gen3. Opponent. Both restrictions active. | Struggle hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::conflict::disable_during_encore_requires_struggle::opponent --> <!-- observed None, expected Some(STRUGGLE) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Disable with Splash. | Tackle hit. |
| Replace Encore with Splash. | Water Gun hit. |
| Keep both on Core. | No attack and no PP loss. |

## Bide duration on Gen3

**Cause.** The [initial timer](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/bide.asm#L72-L98) chooses two or three. The [release check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/bide.asm#L1-L71) waits for zero.

**Possible correction.** Set the Gen3 timer to two, independent of the random byte.

In [the Bide tests](../tests/battles/locks/bide.rs), Mew goes first while Snorlax uses Splash. Check the timer after setup, the release and the PP spent. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Initial duration roll 1. | 2 more turns. | 3 more turns. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::bide::long_wait_spends_one_pp::player --> <!-- observed 3, expected 2 --> |
| Gen3. Opponent. Initial duration roll 1. | 2 more turns. | 3 more turns. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::bide::long_wait_spends_one_pp::opponent --> <!-- observed 3, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the draw to zero. | Two more turns, then release. Only one PP spent. |
| Keep the original draw on Core. | Three more turns. |

## Protect during a Gen3 rampage

**Cause.** The [first turn](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L4847-L4873) starts the lock and the [following turns](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L4812-L4846) update it before the hit check. On the last turn they can apply confusion before the target blocks the hit.

**Possible correction.** Cancel a Gen3 rampage that hits Protect without applying fatigue. Resolve the final hit before deciding on confusion.

In [the rampage tests](../tests/battles/locks/rampage.rs), level 40 Mew attacks Snorlax. Move Protect between the first, middle and final turn and record the lock and confusion flags separately. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Thrash into Protect on the opening turn. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::thrash_blocked_on_entry::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Thrash into Protect on the opening turn. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::thrash_blocked_on_entry::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Thrash into Protect on the second of three turns. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::thrash_blocked_on_middle_turn::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Thrash into Protect on the second of three turns. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::thrash_blocked_on_middle_turn::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Thrash into Protect on the second of two turns. | No confusion. | Confused. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::thrash_blocked_on_last_turn::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Thrash into Protect on the second of two turns. | No confusion. | Confused. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::thrash_blocked_on_last_turn::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Outrage into Protect on the opening turn. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::outrage_blocked_on_entry::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Outrage into Protect on the opening turn. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::outrage_blocked_on_entry::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Outrage into Protect on the second of three turns. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::outrage_blocked_on_middle_turn::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Outrage into Protect on the second of three turns. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::outrage_blocked_on_middle_turn::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Outrage into Protect on the second of two turns. | No confusion. | Confused. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::outrage_blocked_on_last_turn::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Outrage into Protect on the second of two turns. | No confusion. | Confused. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::outrage_blocked_on_last_turn::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Petal Dance into Protect on the opening turn. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::petal_dance_blocked_on_entry::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Petal Dance into Protect on the opening turn. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::petal_dance_blocked_on_entry::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Petal Dance into Protect on the second of three turns. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::petal_dance_blocked_on_middle_turn::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Petal Dance into Protect on the second of three turns. | Free to choose. | Locked into another attack. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::petal_dance_blocked_on_middle_turn::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Petal Dance into Protect on the second of two turns. | No confusion. | Confused. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::petal_dance_blocked_on_last_turn::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Petal Dance into Protect on the second of two turns. | No confusion. | Confused. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::petal_dance_blocked_on_last_turn::opponent --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Protect with Splash on the opening turn. | The user was locked into the same move. |
| Continue without Protect for two or three turns. | Only the last turn caused confusion. PP fell by one in total. |
| Keep Protect and run Core. | The attack sequence continued or ended in confusion at the usual time. |

## Safeguard and Gen3 rampage confusion

**Cause.** The [fatigue check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L4812-L4846) tests Safeguard before setting confusion.

**Possible correction.** Let Safeguard block this effect on Core only.

Set Safeguard and complete a two-turn sequence with no held item in [the fatigue cases](../tests/battles/locks/rampage.rs). [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Thrash after Safeguard. | Confused. | No confusion. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::thrash_after_safeguard::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Thrash after Safeguard. | Confused. | No confusion. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::thrash_after_safeguard::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Outrage after Safeguard. | Confused. | No confusion. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::outrage_after_safeguard::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Outrage after Safeguard. | Confused. | No confusion. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::outrage_after_safeguard::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Petal Dance after Safeguard. | Confused. | No confusion. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::petal_dance_after_safeguard::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Petal Dance after Safeguard. | Confused. | No confusion. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rampage::petal_dance_after_safeguard::opponent --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Safeguard with Splash. | Confusion followed the last hit. |
| Keep Safeguard on Core. | No confusion. |

## Rollout and Ice Ball damage on Gen3

**Cause.** The [Rollout command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/rollout.asm#L23-L89) shifts the current damage for prior hits and the Defense Curl bonus.

**Possible correction.** Apply the multiplier to base power on Gen3. Count Defense Curl once, independently of its Defense stage.

The [sequence](../tests/battles/locks/rollout.rs) uses level 25 Mew against level 80 Mew with neutral stats. Both attacks start at power 30 and deal 4 HP on the first hit. Power 60 should deal 6 HP. Double the finished hit and the result is 8 HP. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Rollout. Hit 2. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_hit_2_damage::player --> <!-- observed 8, expected 6 --> |
| Gen3. Opponent. Rollout. Hit 2. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_hit_2_damage::opponent --> <!-- observed 8, expected 6 --> |
| Gen3. Player. Rollout. Hit 3. | 11 HP. | 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_hit_3_damage::player --> <!-- observed 16, expected 11 --> |
| Gen3. Opponent. Rollout. Hit 3. | 11 HP. | 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_hit_3_damage::opponent --> <!-- observed 16, expected 11 --> |
| Gen3. Player. Rollout. Hit 4. | 20 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_hit_4_damage::player --> <!-- observed 32, expected 20 --> |
| Gen3. Opponent. Rollout. Hit 4. | 20 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_hit_4_damage::opponent --> <!-- observed 32, expected 20 --> |
| Gen3. Player. Rollout. Hit 5. | 39 HP. | 64 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_hit_5_damage::player --> <!-- observed 64, expected 39 --> |
| Gen3. Opponent. Rollout. Hit 5. | 39 HP. | 64 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_hit_5_damage::opponent --> <!-- observed 64, expected 39 --> |
| Gen3. Player. Rollout. Defense Curl, then Splash. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_after_curl_and_splash::player --> <!-- observed 8, expected 6 --> |
| Gen3. Opponent. Rollout. Defense Curl, then Splash. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_after_curl_and_splash::opponent --> <!-- observed 8, expected 6 --> |
| Gen3. Player. Rollout. Defense Curl twice. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_after_two_curls::player --> <!-- observed 8, expected 6 --> |
| Gen3. Opponent. Rollout. Defense Curl twice. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::rollout_after_two_curls::opponent --> <!-- observed 8, expected 6 --> |
| Gen3. Player. Ice Ball. Hit 2. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_hit_2_damage::player --> <!-- observed 8, expected 6 --> |
| Gen3. Opponent. Ice Ball. Hit 2. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_hit_2_damage::opponent --> <!-- observed 8, expected 6 --> |
| Gen3. Player. Ice Ball. Hit 3. | 11 HP. | 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_hit_3_damage::player --> <!-- observed 16, expected 11 --> |
| Gen3. Opponent. Ice Ball. Hit 3. | 11 HP. | 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_hit_3_damage::opponent --> <!-- observed 16, expected 11 --> |
| Gen3. Player. Ice Ball. Hit 4. | 20 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_hit_4_damage::player --> <!-- observed 32, expected 20 --> |
| Gen3. Opponent. Ice Ball. Hit 4. | 20 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_hit_4_damage::opponent --> <!-- observed 32, expected 20 --> |
| Gen3. Player. Ice Ball. Hit 5. | 39 HP. | 64 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_hit_5_damage::player --> <!-- observed 64, expected 39 --> |
| Gen3. Opponent. Ice Ball. Hit 5. | 39 HP. | 64 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_hit_5_damage::opponent --> <!-- observed 64, expected 39 --> |
| Gen3. Player. Ice Ball. Defense Curl, then Splash. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_after_curl_and_splash::player --> <!-- observed 8, expected 6 --> |
| Gen3. Opponent. Ice Ball. Defense Curl, then Splash. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_after_curl_and_splash::opponent --> <!-- observed 8, expected 6 --> |
| Gen3. Player. Ice Ball. Defense Curl twice. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_after_two_curls::player --> <!-- observed 8, expected 6 --> |
| Gen3. Opponent. Ice Ball. Defense Curl twice. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rollout::ice_ball_after_two_curls::opponent --> <!-- observed 8, expected 6 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use either move without prior hits or Defense Curl. | 4 HP. |
| Use Defense Curl, then switch normally. | The replacement dealt 4 HP. |
| Use Rollout on Core. | 4, 8, 16, 32 and 64 HP. The next use started at 4. |

## Rage and Attack stages on Gen3

**Cause.** The [hit handler](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_2.asm#L217-L243) increments a counter for [Rage damage](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_2.asm#L244-L314). This implements the Generation II multiplier and does not change the Attack stage.

**Possible correction.** Raise Attack once per qualifying hit on Gen3 and use standard stage limits. Do not add a separate damage multiplier to Rage.

In [the Rage cases](../tests/battles/locks/rage.rs), Mew acts before Snorlax. For priority cases Eevee can use Quick Attack before Mew’s next action. Check the number of strikes before inspecting the Attack stage. [Move restrictions and PP](sources.md#move-restrictions-and-pp).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Tackle after Rage. | Attack +1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::tackle_after_rage::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Tackle after Rage. | Attack +1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::tackle_after_rage::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Two Double Kick hits. | Attack +2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::double_kick_after_rage::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Two Double Kick hits. | Attack +2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::double_kick_after_rage::opponent --> <!-- observed 0, expected 2 --> |
| Gen3. Player. Two Bonemerang hits. | Attack +2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::bonemerang_after_rage::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Two Bonemerang hits. | Attack +2. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::bonemerang_after_rage::opponent --> <!-- observed 0, expected 2 --> |
| Gen3. Player. Five Fury Swipes hits. | Attack +5. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::fury_swipes_after_rage::player --> <!-- observed 0, expected 5 --> |
| Gen3. Opponent. Five Fury Swipes hits. | Attack +5. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::fury_swipes_after_rage::opponent --> <!-- observed 0, expected 5 --> |
| Gen3. Player. Quick Attack after Rage, before Splash. | Attack +1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::quick_attack_before_splash::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Quick Attack after Rage, before Splash. | Attack +1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::quick_attack_before_splash::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Quick Attack before a second Rage. | Attack +1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::quick_attack_before_second_rage::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Quick Attack before a second Rage. | Attack +1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::quick_attack_before_second_rage::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Tackle after Splash, then Rage. | Attack +1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::tackle_after_first_rage::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Tackle after Splash, then Rage. | Attack +1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test locks::rage::tackle_after_first_rage::opponent --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Rage with Splash before the same hits. | Attack stage 0. |
| Move Quick Attack before the first Rage. | Attack stage 0. |
| Use Tackle after Mew has changed to Splash. | Attack stage 0. |
| Continue Rage on Core. | The next Rage scaled with hits taken. Attack stayed at stage 0. |

## Fury Cutter damage on Gen3

**Cause.** The [Fury Cutter loop](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/fury_cutter.asm#L1-L38) doubles the damage word. The [player](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L592-L701) and [opponent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L5617-L5766) clear their counters upon selecting another move.

**Possible correction.** Double Gen3 power before the damage calculation, up to 160. Retain the count across a different move until a miss or switch.

Use level 30 Mew against Snorlax in [the sequence checks](../tests/battles/moves/fury_cutter.rs). Attack without a critical hit and use the highest damage roll. The [source index](sources.md#move-restrictions-and-pp) records the conflict about switching moves.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Hit 2. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_2_damage::player --> <!-- observed 8, expected 6 --> |
| Gen3. Opponent. Hit 2. | 6 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_2_damage::opponent --> <!-- observed 8, expected 6 --> |
| Gen3. Player. Hit 3. | 11 HP. | 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_3_damage::player --> <!-- observed 16, expected 11 --> |
| Gen3. Opponent. Hit 3. | 11 HP. | 16 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_3_damage::opponent --> <!-- observed 16, expected 11 --> |
| Gen3. Player. Hit 4. | 21 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_4_damage::player --> <!-- observed 32, expected 21 --> |
| Gen3. Opponent. Hit 4. | 21 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_4_damage::opponent --> <!-- observed 32, expected 21 --> |
| Gen3. Player. Hit 5. | 41 HP. | 64 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_5_damage::player --> <!-- observed 64, expected 41 --> |
| Gen3. Opponent. Hit 5. | 41 HP. | 64 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_5_damage::opponent --> <!-- observed 64, expected 41 --> |
| Gen3. Player. Hit 6. | 41 HP. | 64 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_6_damage::player --> <!-- observed 64, expected 41 --> |
| Gen3. Opponent. Hit 6. | 41 HP. | 64 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::hit_6_damage::opponent --> <!-- observed 64, expected 41 --> |
| Gen3. Player. Second hit with Splash in between. | 6 HP. | 4 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::splash_between_strikes::player --> <!-- observed 4, expected 6 --> |
| Gen3. Opponent. Second hit with Splash in between. | 6 HP. | 4 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test moves::fury_cutter::sequence::splash_between_strikes::opponent --> <!-- observed 4, expected 6 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Fury Cutter once. | 4 HP. |
| Miss or hit Protect before the next use. | The next hit dealt 4 HP. |
| Repeat on Core. | The first five hits dealt 4, 8, 16, 32 and 64 HP. The sixth remained at 64. |

## Triple Kick on Gen3

**Cause.** The [move script](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/effects.asm#L1397-L1423) checks accuracy once. The [loop](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5112-L5240) samples a count after the first hit and returns to the critical check. The [damage command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/triple_kick.asm#L1-L26) multiplies the whole result, including the fixed two points.

**Possible correction.** Roll accuracy before each kick, stop at the first miss and use 10, 20 and 30 base power in the damage formula.

Use level 35 Mew against Lanturn in [hits/triple_kick](../tests/battles/hits/triple_kick.rs). For roll counts, hold the number of successful hits constant. For a later miss, leave the original count sample at three and change one accuracy byte. Check damage in separate turns with maximum variation and no critical. See [individual strikes](sources.md#individual-strikes).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. One kick then a miss. Accuracy checks. | 2 checks. | 1 check. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::one_kick::player --> <!-- observed 1, expected 2 --> |
| Gen3. Opponent. One kick then a miss. Accuracy checks. | 2 checks. | 1 check. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::one_kick::opponent --> <!-- observed 1, expected 2 --> |
| Gen3. Player. Two kicks then a miss. Accuracy checks. | 3 checks. | 1 check. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::two_kicks::player --> <!-- observed 1, expected 3 --> |
| Gen3. Opponent. Two kicks then a miss. Accuracy checks. | 3 checks. | 1 check. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::two_kicks::opponent --> <!-- observed 1, expected 3 --> |
| Gen3. Player. Three hits. Accuracy checks. | 3 checks. | 1 check. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::three_kicks::player --> <!-- observed 1, expected 3 --> |
| Gen3. Opponent. Three hits. Accuracy checks. | 3 checks. | 1 check. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::three_kicks::opponent --> <!-- observed 1, expected 3 --> |
| Gen3. Player. Second accuracy roll misses. | 1 hit. | 3 hits. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::second_miss_stops_sequence::player --> <!-- observed 3, expected 1 --> |
| Gen3. Opponent. Second accuracy roll misses. | 1 hit. | 3 hits. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::second_miss_stops_sequence::opponent --> <!-- observed 3, expected 1 --> |
| Gen3. Player. Second kick. | 8 HP. | 10 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::second_kick_damage::player --> <!-- observed 10, expected 8 --> |
| Gen3. Opponent. Second kick. | 8 HP. | 10 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::second_kick_damage::opponent --> <!-- observed 10, expected 8 --> |
| Gen3. Player. Third accuracy roll misses. | 2 hits. | 3 hits. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::third_miss_stops_sequence::player --> <!-- observed 3, expected 2 --> |
| Gen3. Opponent. Third accuracy roll misses. | 2 hits. | 3 hits. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::third_miss_stops_sequence::opponent --> <!-- observed 3, expected 2 --> |
| Gen3. Player. Third kick. | 12 HP. | 15 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::third_kick_damage::player --> <!-- observed 15, expected 12 --> |
| Gen3. Opponent. Third kick. | 12 HP. | 15 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::triple_kick::third_kick_damage::opponent --> <!-- observed 15, expected 12 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Miss the first roll. | One check and no hits. |
| Use three successful accuracy bytes. | Three hits. The first dealt 5 HP. |
| Run Core and original Crystal with count samples 1, 2 and 3. | One check each. The three-hit sequence dealt 5, 10 and 15 HP. |

## Focus Band during Double Kick on Gen3

**Cause.** Each call to the [damage command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2116-L2205) starts a new Focus Band check. A high sample loses the earlier protection.

**Possible correction.** Carry a successful Focus Band activation through the rest of this attack. Clear it before the next attack.

In [hits/survival](../tests/battles/hits/survival.rs), Eevee has 2 HP and each kick can knock it out. Force a success on the first kick and offer 255 on the second. See [individual strikes](sources.md#individual-strikes).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. HP after the second kick. | 1 HP. | 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::survival::focus_band_second_roll_high::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. HP after the second kick. | 1 HP. | 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::survival::focus_band_second_roll_high::opponent --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the second sample to 0. | Eevee survived both kicks at 1 HP. |
| Fail on the first kick. | The first kick knocked out Eevee. |
| Use Endure while holding the band. | Both kicks credited Endure. Neither needed a band roll. |
| Repeat the low then high pair on original Crystal and Core. | Eevee fainted on the second kick. |

## King’s Rock on Gen3 multi-hit moves

**Cause.** The [multi-hit scripts](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/effects.asm#L839-L891) reach [King’s Rock](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5297-L5324) once, after the loop. The poison variant uses the same check.

**Possible correction.** Check item eligibility for the current move, excluding Twineedle. Give each successful strike of an eligible move a separate chance.

In [hits/reaction](../tests/battles/hits/reaction.rs), level 35 Mew moves before Snorlax. Set all but the last sample to 255 and the last to 0 for two or five hits. Supply only zeroes for Twineedle. Read Snorlax’s Attack stage after Swords Dance. See [individual strikes](sources.md#individual-strikes).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Double Kick. Only the last roll succeeds. | Attack stayed at stage 0. | Swords Dance raised Attack to +2. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::reaction::double_kick_extra_chance_in_gen3::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Double Kick. Only the last roll succeeds. | Attack stayed at stage 0. | Swords Dance raised Attack to +2. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::reaction::double_kick_extra_chance_in_gen3::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Bonemerang. Only the last roll succeeds. | Attack stayed at stage 0. | Swords Dance raised Attack to +2. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::reaction::bonemerang_extra_chance_in_gen3::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Bonemerang. Only the last roll succeeds. | Attack stayed at stage 0. | Swords Dance raised Attack to +2. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::reaction::bonemerang_extra_chance_in_gen3::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Fury Swipes. Only the last roll succeeds. | Attack stayed at stage 0. | Swords Dance raised Attack to +2. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::reaction::fury_swipes_extra_chance_in_gen3::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Fury Swipes. Only the last roll succeeds. | Attack stayed at stage 0. | Swords Dance raised Attack to +2. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::reaction::fury_swipes_extra_chance_in_gen3::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Twineedle. All rolls low. | Swords Dance raised Attack to +2. | Attack stayed at stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::reaction::twineedle_flinch_only_on_core::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Twineedle. All rolls low. | Swords Dance raised Attack to +2. | Attack stayed at stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::reaction::twineedle_flinch_only_on_core::opponent --> <!-- observed 0, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use 0 on the first Double Kick, Bonemerang or Fury Swipes roll. | The target flinched. |
| Use 255 throughout on all four moves. | Swords Dance raised Attack to +2. |
| Repeat on Core. | Only one attempt, including Twineedle. |

## Twineedle poisoning on Gen3

**Cause.** The [poison command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3638-L3670) tests for Poison typing without checking Steel. The [Twineedle script](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/effects.asm#L865-L891) calls the [effect check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1847-L1874) before either strike, when the substitute still exists.

**Possible correction.** Respect Steel immunity and evaluate the single Gen III chance on the second strike, using the cover present at that strike.

Force a successful poison sample in [hits/ailments](../tests/battles/hits/ailments.rs). Use Steelix for the type check. Level 100 Mew breaks Snorlax’s substitute and hits Snorlax with the next strike. See [individual strikes](sources.md#individual-strikes).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Steelix without a substitute. | Healthy. | Poisoned. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::ailments::twineedle_poisons_steel_only_on_core::player --> <!-- observed Poison, expected Healthy --> |
| Gen3. Opponent. Steelix without a substitute. | Healthy. | Poisoned. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::ailments::twineedle_poisons_steel_only_on_core::opponent --> <!-- observed Poison, expected Healthy --> |
| Gen3. Player. Snorlax after the first strike breaks the substitute. | Poisoned. | Healthy. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::ailments::twineedle_after_a_broken_substitute::player --> <!-- observed Healthy, expected Poison --> |
| Gen3. Opponent. Snorlax after the first strike breaks the substitute. | Poisoned. | Healthy. | [Gen3 a7d64730][game-a7d64730] <!-- test hits::ailments::twineedle_after_a_broken_substitute::opponent --> <!-- observed Healthy, expected Poison --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove Snorlax’s substitute at the same levels. | Snorlax was poisoned. |
| Keep the substitute and lower Mew to level 50. | Both strikes hit the substitute. Snorlax stayed healthy. |
| Use Muk with the same successful sample. | Muk stayed healthy. |
| Use Core or original Crystal. | Steelix was poisoned and Snorlax stayed healthy behind the initial substitute. |

## Mirror Coat against Beat Up on Gen3

**Cause.** The [move check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mirror_coat.asm#L1-L62) looks up the base type. Beat Up is listed as [Dark](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L283) so the command doubles the last hit.

**Rule to confirm.** Confirm whether CSE intends to use the Gen III special damage record here. The Japanese move and reply articles agree on failure in Gen III. Preserve that assertion until direct evidence or a maintainer decision resolves the conflict.

In [counterattacks/categories](../tests/battles/counterattacks/categories.rs), a single level 35 Mew uses Beat Up on Lapras. Count return hits separately from the one incoming hit. [The evidence and disagreement](sources.md#which-reply-works-against-beat-up) include the Emerald code and a simulator cross-check.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Mirror Coat after Beat Up. | No return hit. | One return hit for twice the incoming damage. | [Gen3 a7d64730][game-a7d64730] <!-- test counterattacks::categories::mirror_coat_handles_beat_up::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Mirror Coat after Beat Up. | No return hit. | One return hit for twice the incoming damage. | [Gen3 a7d64730][game-a7d64730] <!-- test counterattacks::categories::mirror_coat_handles_beat_up::opponent --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Mirror Coat with Counter. | No return hit. |
| Replace Beat Up with Water Gun. | Mirror Coat returned twice the damage. |
| Repeat with Core and original Crystal. | Only Mirror Coat returned Beat Up, as expected for Gen II. |

## Protection behind a substitute on Gen3

**Cause.** The [shared protection check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/protect.asm#L12-L71) branches to failure when the user has a substitute, before sampling the success roll.

**Possible correction.** Allow the first attempt through this check on Gen3. Keep the restriction on Core.

In [protection/survival](../tests/battles/protection/survival.rs), Mew creates a 43 HP substitute, then uses a protection move against Dragon Rage. Read the success count at the end of the turn. See [protection](sources.md#protection).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Protect after Substitute. | Count 1. | Count 0. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::survival::protect_behind_a_substitute::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Protect after Substitute. | Count 1. | Count 0. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::survival::protect_behind_a_substitute::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Detect after Substitute. | Count 1. | Count 0. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::survival::detect_behind_a_substitute::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Detect after Substitute. | Count 1. | Count 0. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::survival::detect_behind_a_substitute::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Endure after Substitute. | Count 1. | Count 0. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::survival::endure_behind_a_substitute::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Endure after Substitute. | Count 1. | Count 0. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::survival::endure_behind_a_substitute::opponent --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Splash instead of Substitute. | Count 1 for all three moves. |
| Keep the substitute on Core and original Crystal. | Count 0. Dragon Rage reduced the substitute to 3 HP. |

## Trapping through protection on Gen3

**Cause.** The [trapping script](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/effects.asm#L1447-L1452) skips the hit check. The [trap command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5953-L5973) rejects hidden and already trapped opponents without testing protection.

**Possible correction.** Check Protect and Detect before applying the trap on Gen3.

In [protection/field](../tests/battles/protection/field.rs), Eevee has Mew in reserve. Check the Snorlax trap flag and whether Eevee can switch. See [protection](sources.md#protection).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Protect against Mean Look. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::protect_against_mean_look::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Protect against Mean Look. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::protect_against_mean_look::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Detect against Mean Look. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::detect_against_mean_look::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Detect against Mean Look. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::detect_against_mean_look::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Protect against Spider Web. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::protect_against_spider_web::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Protect against Spider Web. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::protect_against_spider_web::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Detect against Spider Web. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::detect_against_spider_web::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Detect against Spider Web. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::detect_against_spider_web::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Protect against Block. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::protect_against_block::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Protect against Block. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::protect_against_block::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Detect against Block. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::detect_against_block::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Detect against Block. | No trap. | Trap set. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::field::detect_against_block::opponent --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the shield to Endure. | All three moves trapped Eevee. |
| Use Splash in place of a trapping move. | No trap. |
| Repeat Mean Look and Spider Web in Core and original Crystal. | Both bypassed protection under Gen II rules. |

## Knock Off and Trick against Endure on Gen3

**Cause.** Both [Trick](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L307) and [Knock Off](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L318) select the ordinary damage effect. Neither has a step that changes the held item’s ownership or availability.

**Possible correction.** Give Trick a swap effect. Suppress the knocked-off item for the rest of the battle after a successful hit.

Level 35 Eevee faces a 100 HP Mew holding Leftovers in [protection/direct](../tests/battles/protection/direct.rs). Replace Protect or Detect with Endure. Record Eevee’s item after Trick and compare Mew’s HP before and after held healing for Knock Off. See [protection](sources.md#protection).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Trick into Endure. | Eevee holds Leftovers. | Eevee holds nothing. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::direct::endure_against_trick::player --> <!-- observed NO_ITEM, expected LEFTOVERS --> |
| Gen3. Opponent. Trick into Endure. | Eevee holds Leftovers. | Eevee holds nothing. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::direct::endure_against_trick::opponent --> <!-- observed NO_ITEM, expected LEFTOVERS --> |
| Gen3. Player. Knock Off into Endure. | No healing. | Healed 10 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::direct::endure_against_knock_off::player --> <!-- observed 10, expected 0 --> |
| Gen3. Opponent. Knock Off into Endure. | No healing. | Healed 10 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test protection::direct::endure_against_knock_off::opponent --> <!-- observed 10, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Protect or Detect. | Eevee held nothing and Mew recovered 10 HP. |
| Use Thief against Endure. | Eevee took the Leftovers. |

## Recovery by time and weather on Gen3

**Cause.** The [recovery command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L6061-L6154) still adjusts its table index for time of day outside link battles. Sun doubles the selected amount.

**Possible correction.** Ignore the clock on Gen3. Restore half of maximum HP in clear weather, two thirds in sun and one quarter in rain, sand or hail. Truncate before applying the HP limit.

Use a 175 HP Mew at 50 HP in [health/healing](../tests/battles/health/healing.rs). Snorlax sets weather or uses Splash on turn one. Measure the change on Mew’s next action before further weather damage. In matching sunlight the old full heal runs into the 125 HP limit. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Morning Sun, morning, sun. | Restored 116 HP. | Restored 125 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_morning_sun::player --> <!-- observed 125, expected 116 --> |
| Gen3. Opponent. Morning Sun, morning, sun. | Restored 116 HP. | Restored 125 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_morning_sun::opponent --> <!-- observed 125, expected 116 --> |
| Gen3. Player. Morning Sun, day, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_clear::player --> <!-- observed 43, expected 87 --> |
| Gen3. Opponent. Morning Sun, day, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_clear::opponent --> <!-- observed 43, expected 87 --> |
| Gen3. Player. Morning Sun, day, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_rain::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Morning Sun, day, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_rain::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Morning Sun, day, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_sand::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Morning Sun, day, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_sand::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Morning Sun, day, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_hail::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Morning Sun, day, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_hail::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Morning Sun, day, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_sun::player --> <!-- observed 87, expected 116 --> |
| Gen3. Opponent. Morning Sun, day, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_day_sun::opponent --> <!-- observed 87, expected 116 --> |
| Gen3. Player. Morning Sun, night, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_clear::player --> <!-- observed 43, expected 87 --> |
| Gen3. Opponent. Morning Sun, night, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_clear::opponent --> <!-- observed 43, expected 87 --> |
| Gen3. Player. Morning Sun, night, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_rain::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Morning Sun, night, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_rain::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Morning Sun, night, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_sand::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Morning Sun, night, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_sand::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Morning Sun, night, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_hail::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Morning Sun, night, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_hail::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Morning Sun, night, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_sun::player --> <!-- observed 87, expected 116 --> |
| Gen3. Opponent. Morning Sun, night, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::morning_sun_night_sun::opponent --> <!-- observed 87, expected 116 --> |
| Gen3. Player. Synthesis, morning, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_clear::player --> <!-- observed 43, expected 87 --> |
| Gen3. Opponent. Synthesis, morning, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_clear::opponent --> <!-- observed 43, expected 87 --> |
| Gen3. Player. Synthesis, morning, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_rain::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Synthesis, morning, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_rain::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Synthesis, morning, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_sand::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Synthesis, morning, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_sand::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Synthesis, morning, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_hail::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Synthesis, morning, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_hail::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Synthesis, morning, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_sun::player --> <!-- observed 87, expected 116 --> |
| Gen3. Opponent. Synthesis, morning, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_morning_sun::opponent --> <!-- observed 87, expected 116 --> |
| Gen3. Player. Synthesis, day, sun. | Restored 116 HP. | Restored 125 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_day_sun::player --> <!-- observed 125, expected 116 --> |
| Gen3. Opponent. Synthesis, day, sun. | Restored 116 HP. | Restored 125 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_day_sun::opponent --> <!-- observed 125, expected 116 --> |
| Gen3. Player. Synthesis, night, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_clear::player --> <!-- observed 43, expected 87 --> |
| Gen3. Opponent. Synthesis, night, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_clear::opponent --> <!-- observed 43, expected 87 --> |
| Gen3. Player. Synthesis, night, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_rain::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Synthesis, night, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_rain::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Synthesis, night, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_sand::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Synthesis, night, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_sand::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Synthesis, night, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_hail::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Synthesis, night, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_hail::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Synthesis, night, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_sun::player --> <!-- observed 87, expected 116 --> |
| Gen3. Opponent. Synthesis, night, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::synthesis_night_sun::opponent --> <!-- observed 87, expected 116 --> |
| Gen3. Player. Moonlight, morning, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_clear::player --> <!-- observed 43, expected 87 --> |
| Gen3. Opponent. Moonlight, morning, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_clear::opponent --> <!-- observed 43, expected 87 --> |
| Gen3. Player. Moonlight, morning, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_rain::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Moonlight, morning, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_rain::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Moonlight, morning, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_sand::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Moonlight, morning, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_sand::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Moonlight, morning, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_hail::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Moonlight, morning, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_hail::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Moonlight, morning, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_sun::player --> <!-- observed 87, expected 116 --> |
| Gen3. Opponent. Moonlight, morning, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_morning_sun::opponent --> <!-- observed 87, expected 116 --> |
| Gen3. Player. Moonlight, day, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_clear::player --> <!-- observed 43, expected 87 --> |
| Gen3. Opponent. Moonlight, day, clear. | Restored 87 HP. | Restored 43 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_clear::opponent --> <!-- observed 43, expected 87 --> |
| Gen3. Player. Moonlight, day, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_rain::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Moonlight, day, rain. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_rain::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Moonlight, day, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_sand::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Moonlight, day, sand. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_sand::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Moonlight, day, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_hail::player --> <!-- observed 21, expected 43 --> |
| Gen3. Opponent. Moonlight, day, hail. | Restored 43 HP. | Restored 21 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_hail::opponent --> <!-- observed 21, expected 43 --> |
| Gen3. Player. Moonlight, day, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_sun::player --> <!-- observed 87, expected 116 --> |
| Gen3. Opponent. Moonlight, day, sun. | Restored 116 HP. | Restored 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_day_sun::opponent --> <!-- observed 87, expected 116 --> |
| Gen3. Player. Moonlight, night, sun. | Restored 116 HP. | Restored 125 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_night_sun::player --> <!-- observed 125, expected 116 --> |
| Gen3. Opponent. Moonlight, night, sun. | Restored 116 HP. | Restored 125 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::healing::moonlight_night_sun::opponent --> <!-- observed 125, expected 116 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change only the clock to morning for Morning Sun, day for Synthesis or night for Moonlight. | Each restored 87 HP in clear weather and 43 in rain, sand and hail. |
| Change sun to clear at that preferred time. | All three restored 87 HP. |
| Start at 174 HP in sun. | All three restored exactly 1 HP. |
| Replay the time comparisons on Core and original Crystal, excluding hail. | The Gen II fractions matched at every time. |

## Jump Kick and Hi Jump Kick crash damage on Gen3

**Cause.** The [failure routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2206-L2262) performs three right shifts on the calculated damage and forces a minimum of one.

**Possible correction.** Shift once on Gen3. Keep the minimum and the type immunity check.

In [health/crash](../tests/battles/health/crash.rs), run a non-critical hit by level 35 Mew into Snorlax, then repeat with an accuracy miss or a shield. Record Mew’s HP loss. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Jump Kick, Miss. | Lost 24 HP. | Lost 6 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::jump_kick_into_miss::player --> <!-- observed 6, expected 24 --> |
| Gen3. Opponent. Jump Kick, Miss. | Lost 24 HP. | Lost 6 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::jump_kick_into_miss::opponent --> <!-- observed 6, expected 24 --> |
| Gen3. Player. Jump Kick, Protect. | Lost 24 HP. | Lost 6 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::jump_kick_into_protect::player --> <!-- observed 6, expected 24 --> |
| Gen3. Opponent. Jump Kick, Protect. | Lost 24 HP. | Lost 6 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::jump_kick_into_protect::opponent --> <!-- observed 6, expected 24 --> |
| Gen3. Player. Jump Kick, Detect. | Lost 24 HP. | Lost 6 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::jump_kick_into_detect::player --> <!-- observed 6, expected 24 --> |
| Gen3. Opponent. Jump Kick, Detect. | Lost 24 HP. | Lost 6 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::jump_kick_into_detect::opponent --> <!-- observed 6, expected 24 --> |
| Gen3. Player. Hi Jump Kick, Miss. | Lost 29 HP. | Lost 7 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::hi_jump_kick_into_miss::player --> <!-- observed 7, expected 29 --> |
| Gen3. Opponent. Hi Jump Kick, Miss. | Lost 29 HP. | Lost 7 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::hi_jump_kick_into_miss::opponent --> <!-- observed 7, expected 29 --> |
| Gen3. Player. Hi Jump Kick, Protect. | Lost 29 HP. | Lost 7 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::hi_jump_kick_into_protect::player --> <!-- observed 7, expected 29 --> |
| Gen3. Opponent. Hi Jump Kick, Protect. | Lost 29 HP. | Lost 7 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::hi_jump_kick_into_protect::opponent --> <!-- observed 7, expected 29 --> |
| Gen3. Player. Hi Jump Kick, Detect. | Lost 29 HP. | Lost 7 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::hi_jump_kick_into_detect::player --> <!-- observed 7, expected 29 --> |
| Gen3. Opponent. Hi Jump Kick, Detect. | Lost 29 HP. | Lost 7 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::crash::hi_jump_kick_into_detect::opponent --> <!-- observed 7, expected 29 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Hit Snorlax without protection. | Mew lost no HP and Snorlax took direct damage. |
| Repeat against Gastly. | No crash on type immunity. |
| Miss against Shuckle at level 1. | Lost 1 HP with either kick. |
| Repeat on Core and original Crystal. | The Gen II one-eighth cost matched on a miss and both shields. |

## Double-Edge recoil on Gen3

**Cause.** The [move data](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L64) select the [recoil command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_2.asm#L89-L150). It halves the damage twice without checking the move.

**Possible correction.** Use one third for Double-Edge on Gen3. Keep rounding down, a minimum of 1 HP and the existing rate for Take Down and Submission.

Check the last HP of a level 20 Eevee and a surviving Snorlax in [health/recoil](../tests/battles/health/recoil.rs). The uncovered Snorlax controls from [health/substitute](../tests/battles/health/substitute.rs) isolate this rate from the separate damage-record issue. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

[Metronome](../tests/battles/copying/metronome.rs) reproduces the same ratio. Calling Take Down instead costs the correct quarter. [Copying and calling moves](sources.md#copying-and-calling-moves).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Double-Edge, last 6 HP. | Lost 2 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_6_hp::player --> <!-- observed 1, expected 2 --> |
| Gen3. Opponent. Double-Edge, last 6 HP. | Lost 2 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_6_hp::opponent --> <!-- observed 1, expected 2 --> |
| Gen3. Player. Double-Edge, last 7 HP. | Lost 2 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_7_hp::player --> <!-- observed 1, expected 2 --> |
| Gen3. Opponent. Double-Edge, last 7 HP. | Lost 2 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_7_hp::opponent --> <!-- observed 1, expected 2 --> |
| Gen3. Player. Double-Edge, last 11 HP. | Lost 3 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_11_hp::player --> <!-- observed 2, expected 3 --> |
| Gen3. Opponent. Double-Edge, last 11 HP. | Lost 3 HP. | Lost 2 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_11_hp::opponent --> <!-- observed 2, expected 3 --> |
| Gen3. Player. Double-Edge, last 12 HP. | Lost 4 HP. | Lost 3 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_12_hp::player --> <!-- observed 3, expected 4 --> |
| Gen3. Opponent. Double-Edge, last 12 HP. | Lost 4 HP. | Lost 3 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_12_hp::opponent --> <!-- observed 3, expected 4 --> |
| Gen3. Player. Double-Edge, last 13 HP. | Lost 4 HP. | Lost 3 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_13_hp::player --> <!-- observed 3, expected 4 --> |
| Gen3. Opponent. Double-Edge, last 13 HP. | Lost 4 HP. | Lost 3 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_13_hp::opponent --> <!-- observed 3, expected 4 --> |
| Gen3. Player. Double-Edge, last 20 HP. | Lost 6 HP. | Lost 5 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_20_hp::player --> <!-- observed 5, expected 6 --> |
| Gen3. Opponent. Double-Edge, last 20 HP. | Lost 6 HP. | Lost 5 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_last_20_hp::opponent --> <!-- observed 5, expected 6 --> |
| Gen3. Player. Double-Edge, ordinary hit. | Lost 13 HP. | Lost 10 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_ordinary::player --> <!-- observed 10, expected 13 --> |
| Gen3. Opponent. Double-Edge, ordinary hit. | Lost 13 HP. | Lost 10 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_ordinary::opponent --> <!-- observed 10, expected 13 --> |
| Gen3. Player. Double-Edge, critical hit. | Lost 26 HP. | Lost 19 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_critical::player --> <!-- observed 19, expected 26 --> |
| Gen3. Opponent. Double-Edge, critical hit. | Lost 26 HP. | Lost 19 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::double_edge_critical::opponent --> <!-- observed 19, expected 26 --> |
| Gen3. Player. Level 25 against uncovered Snorlax. | Lost 7 HP. | Lost 5 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::double_edge_without_substitute_at_25::player --> <!-- observed 5, expected 7 --> |
| Gen3. Opponent. Level 25 against uncovered Snorlax. | Lost 7 HP. | Lost 5 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::double_edge_without_substitute_at_25::opponent --> <!-- observed 5, expected 7 --> |
| Gen3. Player. Level 100 against uncovered Snorlax. | Lost 78 HP. | Lost 58 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::double_edge_without_substitute_at_100::player --> <!-- observed 58, expected 78 --> |
| Gen3. Opponent. Level 100 against uncovered Snorlax. | Lost 78 HP. | Lost 58 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::double_edge_without_substitute_at_100::opponent --> <!-- observed 58, expected 78 --> |
| Gen3. Player. Call Double-Edge through Metronome. | 21 HP. | 15 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::called_double_edge_costs_recoil::player --> <!-- observed 15, expected 21 --> |
| Gen3. Opponent. Call Double-Edge through Metronome. | 21 HP. | 15 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::called_double_edge_costs_recoil::opponent --> <!-- observed 15, expected 21 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the last HP to 1, 3, 4 or 8. | The two rounded rates agree at 1, 1, 1 and 2 HP. |
| Use Take Down or Submission. | Lost one quarter of damage with a minimum of 1 HP. |
| Use Protect. | No recoil. |

## Volt Tackle recoil on Gen3

**Cause.** The [move entry](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L380) still selects a normal hit. No recoil command runs.

**Possible correction.** Apply the Gen III one-third recoil after a hit, with a minimum of 1 HP. Base it on the damage dealt.

Use Mew against the last HP of Eevee, then repeat against a surviving Snorlax with and without a critical hit in [health/recoil](../tests/battles/health/recoil.rs). Verify damage before checking the attacker. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Volt Tackle, last 1 HP. | Lost 1 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_1_hp::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Volt Tackle, last 1 HP. | Lost 1 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_1_hp::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Volt Tackle, last 3 HP. | Lost 1 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_3_hp::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Volt Tackle, last 3 HP. | Lost 1 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_3_hp::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Volt Tackle, last 4 HP. | Lost 1 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_4_hp::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Volt Tackle, last 4 HP. | Lost 1 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_4_hp::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Volt Tackle, last 6 HP. | Lost 2 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_6_hp::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Volt Tackle, last 6 HP. | Lost 2 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_6_hp::opponent --> <!-- observed 0, expected 2 --> |
| Gen3. Player. Volt Tackle, last 7 HP. | Lost 2 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_7_hp::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Volt Tackle, last 7 HP. | Lost 2 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_7_hp::opponent --> <!-- observed 0, expected 2 --> |
| Gen3. Player. Volt Tackle, last 8 HP. | Lost 2 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_8_hp::player --> <!-- observed 0, expected 2 --> |
| Gen3. Opponent. Volt Tackle, last 8 HP. | Lost 2 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_8_hp::opponent --> <!-- observed 0, expected 2 --> |
| Gen3. Player. Volt Tackle, last 11 HP. | Lost 3 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_11_hp::player --> <!-- observed 0, expected 3 --> |
| Gen3. Opponent. Volt Tackle, last 11 HP. | Lost 3 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_11_hp::opponent --> <!-- observed 0, expected 3 --> |
| Gen3. Player. Volt Tackle, last 12 HP. | Lost 4 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_12_hp::player --> <!-- observed 0, expected 4 --> |
| Gen3. Opponent. Volt Tackle, last 12 HP. | Lost 4 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_12_hp::opponent --> <!-- observed 0, expected 4 --> |
| Gen3. Player. Volt Tackle, last 13 HP. | Lost 4 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_13_hp::player --> <!-- observed 0, expected 4 --> |
| Gen3. Opponent. Volt Tackle, last 13 HP. | Lost 4 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_13_hp::opponent --> <!-- observed 0, expected 4 --> |
| Gen3. Player. Volt Tackle, last 20 HP. | Lost 6 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_20_hp::player --> <!-- observed 0, expected 6 --> |
| Gen3. Opponent. Volt Tackle, last 20 HP. | Lost 6 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_last_20_hp::opponent --> <!-- observed 0, expected 6 --> |
| Gen3. Player. Volt Tackle, ordinary hit. | Lost 9 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_ordinary::player --> <!-- observed 0, expected 9 --> |
| Gen3. Opponent. Volt Tackle, ordinary hit. | Lost 9 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_ordinary::opponent --> <!-- observed 0, expected 9 --> |
| Gen3. Player. Volt Tackle, critical hit. | Lost 17 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_critical::player --> <!-- observed 0, expected 17 --> |
| Gen3. Opponent. Volt Tackle, critical hit. | Lost 17 HP. | Lost 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::recoil::volt_tackle_critical::opponent --> <!-- observed 0, expected 17 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Protect or target Sandshrew. | No hit and no recoil. |
| Use Take Down for the last HP. | The user lost 1 HP. |

## Draining moves against a substitute on Gen3

**Cause.** The [drain check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1673-L1687) rejects both ordinary drains and Dream Eater. The [old drain removal](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/ba85a67b5f9dcd8833112ff022890769d914e614) changed animation code only.

**Possible correction.** Allow ordinary draining hits on Gen3. Heal from damage to the substitute. Keep the Dream Eater restriction.

In [health/substitute](../tests/battles/health/substitute.rs), Eevee builds a 32 HP substitute against Mew at 10 HP. Use level 25 and level 100 to cover partial damage and a break. Count hits before checking recovery. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Absorb, level 25. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::absorb_on_partial::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Absorb, level 25. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::absorb_on_partial::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Absorb, level 100. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::absorb_on_break::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Absorb, level 100. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::absorb_on_break::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Mega Drain, level 25. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::mega_drain_on_partial::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Mega Drain, level 25. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::mega_drain_on_partial::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Mega Drain, level 100. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::mega_drain_on_break::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Mega Drain, level 100. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::mega_drain_on_break::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Giga Drain, level 25. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::giga_drain_on_partial::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Giga Drain, level 25. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::giga_drain_on_partial::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Giga Drain, level 100. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::giga_drain_on_break::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Giga Drain, level 100. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::giga_drain_on_break::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Leech Life, level 25. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::leech_life_on_partial::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Leech Life, level 25. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::leech_life_on_partial::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Leech Life, level 100. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::leech_life_on_break::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Leech Life, level 100. | One hit. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::leech_life_on_break::opponent --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Have Eevee use Splash instead of Substitute. | Each move hit and restored HP at both levels. |
| Use Dream Eater after Rest. | It failed behind a substitute and worked without one. |
| Repeat on Core and original Crystal. | All four moves failed behind the substitute as expected in Gen II. |

## Recoil against a substitute on Gen3

**Cause.** The [substitute routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3472-L3528) clears damage before [recoil](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_2.asm#L89-L150) reads it. The minimum of 1 HP applies even to a break.

**Possible correction.** Retain the substitute HP actually lost for attacks with recoil. Apply the Gen III move fraction separately.

Use level 25 or level 100 Mew against Snorlax’s substitute in [health/substitute](../tests/battles/health/substitute.rs). For Struggle, use up the last PP on Splash. Check strike destination, break and attacker HP. Double-Edge without a substitute has its own rate discrepancy above. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Take Down, level 25. | Lost 4 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::take_down_on_partial::player --> <!-- observed 1, expected 4 --> |
| Gen3. Opponent. Take Down, level 25. | Lost 4 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::take_down_on_partial::opponent --> <!-- observed 1, expected 4 --> |
| Gen3. Player. Take Down, level 100. | Lost 14 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::take_down_on_break::player --> <!-- observed 1, expected 14 --> |
| Gen3. Opponent. Take Down, level 100. | Lost 14 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::take_down_on_break::opponent --> <!-- observed 1, expected 14 --> |
| Gen3. Player. Submission, level 25. | Lost 8 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::submission_on_partial::player --> <!-- observed 1, expected 8 --> |
| Gen3. Opponent. Submission, level 25. | Lost 8 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::submission_on_partial::opponent --> <!-- observed 1, expected 8 --> |
| Gen3. Player. Submission, level 100. | Lost 14 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::submission_on_break::player --> <!-- observed 1, expected 14 --> |
| Gen3. Opponent. Submission, level 100. | Lost 14 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::submission_on_break::opponent --> <!-- observed 1, expected 14 --> |
| Gen3. Player. Double-Edge, level 25. | Lost 7 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::double_edge_on_partial::player --> <!-- observed 1, expected 7 --> |
| Gen3. Opponent. Double-Edge, level 25. | Lost 7 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::double_edge_on_partial::opponent --> <!-- observed 1, expected 7 --> |
| Gen3. Player. Double-Edge, level 100. | Lost 19 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::double_edge_on_break::player --> <!-- observed 1, expected 19 --> |
| Gen3. Opponent. Double-Edge, level 100. | Lost 19 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::double_edge_on_break::opponent --> <!-- observed 1, expected 19 --> |
| Gen3. Player. Struggle, level 25. | Lost 2 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::struggle_on_partial::player --> <!-- observed 1, expected 2 --> |
| Gen3. Opponent. Struggle, level 25. | Lost 2 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::struggle_on_partial::opponent --> <!-- observed 1, expected 2 --> |
| Gen3. Player. Struggle, level 100. | Lost 14 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::struggle_on_break::player --> <!-- observed 1, expected 14 --> |
| Gen3. Opponent. Struggle, level 100. | Lost 14 HP. | Lost 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test health::substitute::struggle_on_break::opponent --> <!-- observed 1, expected 14 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Substitute with Splash. | Take Down, Submission and Struggle cost one quarter of damage at both levels. |
| Keep the substitute on Core and original Crystal. | Each move cost 1 HP on partial damage and on a break. |

## Curse with both boosts capped on Gen3

**Cause.** The [non-Ghost path](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/curse.asm#L1-L87) takes the failure branch on the Defense cap when Attack is already at +6. It never tests Speed.

**Possible correction.** Allow the Speed drop on Gen3 unless all three stages are at their respective limits.

Eevee uses Curse against Mew in [health/curse](../tests/battles/health/curse.rs). Read Attack, Defense and Speed in that order. No HP changes or Ghost curse should occur. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Start at +6, +6, 0. | Stages `[6, 6, -1]`. | Stages `[6, 6, 0]`. | [Gen3 a7d64730][game-a7d64730] <!-- test health::curse::speed_alone_changes_only_in_gen3::player --> <!-- observed [6, 6, 0], expected [6, 6, -1] --> |
| Gen3. Opponent. Start at +6, +6, 0. | Stages `[6, 6, -1]`. | Stages `[6, 6, 0]`. | [Gen3 a7d64730][game-a7d64730] <!-- test health::curse::speed_alone_changes_only_in_gen3::opponent --> <!-- observed [6, 6, 0], expected [6, 6, -1] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Lower Defense to 0. | Attack stayed at +6, Defense rose to +1 and Speed fell to −1. |
| Set Speed to −6 with both boosts capped. | All stages stayed at their limits. |
| Repeat on Core and original Crystal with neutral Speed. | All three stages stayed unchanged as in Gen II. |

## Destiny Bond duration on Gen3

**Cause.** The [end-of-action routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L960-L969) clears the opponent’s bond alongside Protect and Endure.

**Possible correction.** On Gen3, retain the bond after the opponent acts. Clear it when the user acts again or leaves the field.

Jolteon uses Destiny Bond before Mew uses Splash in [health/destiny_bond](../tests/battles/health/destiny_bond.rs). Check the flag, then let Quick Attack take the last HP before Jolteon moves again. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. After Splash. | Bond active. | Bond cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test health::destiny_bond::an_opponents_action_expires_a_faster_bond_only_on_core::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. After Splash. | Bond active. | Bond cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test health::destiny_bond::an_opponents_action_expires_a_faster_bond_only_on_core::opponent --> <!-- observed false, expected true --> |
| Gen3. Player. Quick Attack on the next turn. | Mew fainted. | Mew survived. | [Gen3 a7d64730][game-a7d64730] <!-- test health::destiny_bond::priority_attack_after_early_bond::player --> <!-- observed false, expected true --> |
| Gen3. Opponent. Quick Attack on the next turn. | Mew fainted. | Mew survived. | [Gen3 a7d64730][game-a7d64730] <!-- test health::destiny_bond::priority_attack_after_early_bond::opponent --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Splash in place of Destiny Bond. | Quick Attack left Mew alive. |
| Use Destiny Bond after Mew acts. | The next Quick Attack took Mew down too. |
| Let Jolteon act before Tackle on the next turn. | The previous bond no longer applied. |

## Destiny Bond on the first Double Kick strike

**Cause.** The [faint check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2340-L2421) takes down the attacker whenever the target has the bond. It makes no distinction between an interrupted and a completed Double Kick.

**Rule to confirm.** Confirm whether CSE wants the retail Gen III exception for an interrupted multistrike move. The expected result follows the narrower published description until a decision is available.

Jolteon uses Destiny Bond at 1 HP. Snorlax knocks it out with the first Double Kick strike in [health/destiny_bond](../tests/battles/health/destiny_bond.rs). Compare 32 HP with the same attack. See [HP costs and recovery](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Snorlax with no item. | Snorlax survived. | Snorlax fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test health::destiny_bond::destiny_bond_against_double_kick_no_item::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Snorlax with no item. | Snorlax survived. | Snorlax fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test health::destiny_bond::destiny_bond_against_double_kick_no_item::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Snorlax with Focus Band. | Snorlax survived. | Snorlax fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test health::destiny_bond::destiny_bond_against_double_kick_focus_band::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Snorlax with Focus Band. | Snorlax survived. | Snorlax fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test health::destiny_bond::destiny_bond_against_double_kick_focus_band::opponent --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Start Jolteon at 32 HP with no item on Snorlax. | The second strike knocked out Jolteon and Snorlax fainted. |
| Use Splash in place of Destiny Bond. | Snorlax survived both KO timings. |
| Repeat the first hit on Core and original Crystal. | The bond took Snorlax down as expected in Gen II. |

## Mist after a switch or five turns on Gen3

**Cause.** The [Mist command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mist.asm#L1-L8) sets a volatile flag on the active Pokémon. The [screen counters](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L1623-L1687) cover Reflect and Light Screen. Mist has no comparable countdown.

**Possible correction.** On Gen3, track Mist for five turns on the affected side. Count the setup turn and keep it when the user leaves.

Compare both switches in [screens/duration](../tests/battles/screens/duration.rs). In [screens/mist](../tests/battles/screens/mist.rs), Snorlax uses Growl against Mew or its replacement Eevee. Read the flag at the end of the specified turn and Attack after Growl. See [screens](sources.md#screens).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Switch on turn two. | Mist active. | Mist cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::duration::switch_user_during_mist::player --> <!-- observed 0, expected 1 --> |
| Gen3. Opponent. Switch on turn two. | Mist active. | Mist cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::duration::switch_user_during_mist::opponent --> <!-- observed 0, expected 1 --> |
| Gen3. Player. Growl against incoming Eevee. | Attack stage 0. | Attack stage −1. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::mist_against_growl_on_entry::player --> <!-- observed -1, expected 0 --> |
| Gen3. Opponent. Growl against incoming Eevee. | Attack stage 0. | Attack stage −1. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::mist_against_growl_on_entry::opponent --> <!-- observed -1, expected 0 --> |
| Gen3. Player. Growl on turn five. | Mist expired. | Mist active. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::growl_on_turn_five::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Growl on turn five. | Mist expired. | Mist active. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::growl_on_turn_five::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Mist then Safeguard, turn five. | Mist expired. | Mist active. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::safeguard_does_not_refresh_mist::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Mist then Safeguard, turn five. | Mist expired. | Mist active. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::safeguard_does_not_refresh_mist::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Safeguard then Mist, turn six. | Mist expired. | Mist active. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::the_second_mist_expires_a_turn_later::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Safeguard then Mist, turn six. | Mist expired. | Mist active. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::the_second_mist_expires_a_turn_later::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Mist then Safeguard, turn six. | Mist expired. | Mist active. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::the_second_safeguard_expires_a_turn_later::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Mist then Safeguard, turn six. | Mist expired. | Mist active. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::the_second_safeguard_expires_a_turn_later::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Growl on turn six. | Attack stage −1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::growl_on_turn_six::player --> <!-- observed 0, expected -1 --> |
| Gen3. Opponent. Growl on turn six. | Attack stage −1. | Attack stage 0. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::mist::growl_on_turn_six::opponent --> <!-- observed 0, expected -1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Keep Mew in for Growl on turn two. | Attack remained at 0. |
| Use Splash instead of Mist before switching. | Eevee’s Attack fell to −1. |
| Move Growl to turn four. | Mist stayed active and blocked the drop. |
| Repeat on Core and original Crystal. | Mist left with the user and blocked Growl on turn six if Mew stayed in. |

## Brick Break against screens on Gen3

**Cause.** The [Brick Break entry](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L316) selects an ordinary hit. It has no step to remove screens.

**Possible correction.** After the accuracy and protection checks, remove the target’s two damage screens before calculating damage on Gen3. Include Ghost immunity. Do not affect Safeguard.

In [screens/brick_break](../tests/battles/screens/brick_break.rs), use a level 30 Mew against Snorlax or Gengar. Check the turns remaining after the attack. When both sides have both screens, read Reflect first, then Light Screen. For damage, compare the same hit against Snorlax with Splash in place of the screen. See [screens](sources.md#screens).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Reflect, hit. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::reflect_against_hit::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Reflect, hit. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::reflect_against_hit::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Reflect, Ghost immunity. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::reflect_against_immune_ghost::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Reflect, Ghost immunity. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::reflect_against_immune_ghost::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Reflect, substitute. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::reflect_against_substitute::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Reflect, substitute. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::reflect_against_substitute::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Light Screen, hit. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::light_screen_against_hit::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Light Screen, hit. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::light_screen_against_hit::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Light Screen, Ghost immunity. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::light_screen_against_immune_ghost::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Light Screen, Ghost immunity. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::light_screen_against_immune_ghost::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Light Screen, substitute. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::light_screen_against_substitute::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Light Screen, substitute. | 0 turns. | 2 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::light_screen_against_substitute::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Both target screens. | 0 and 0 turns. | 2 and 3 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::brick_break_against_both_target_screens::player --> <!-- observed [2, 3], expected [0, 0] --> |
| Gen3. Opponent. Both target screens. | 0 and 0 turns. | 2 and 3 turns. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::brick_break_against_both_target_screens::opponent --> <!-- observed [2, 3], expected [0, 0] --> |
| Gen3. Player. Damage with Reflect. | 40 HP. | 22 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::damage_with_reflect::player --> <!-- observed 22, expected 40 --> |
| Gen3. Opponent. Damage with Reflect. | 40 HP. | 22 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::brick_break::damage_with_reflect::opponent --> <!-- observed 22, expected 40 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Make Brick Break miss or use Protect. | The screen had 2 turns left. |
| Check the attacker’s own screens. | Reflect had 2 turns and Light Screen had 3. |
| Change the move to Tackle. | Both target screens remained. |
| Use Light Screen or Safeguard for the damage comparison. | Damage matched the unprotected hit. |

## Boosted critical hits against screens on Gen3

**Cause.** The [player](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2499-L2580) and [opponent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2766-L2843) paths double the defense stat for the screen. The [critical check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2622-L2667) keeps this value if the offensive stage exceeds the defensive one.

**Possible correction.** On Gen3, ignore the screen on all critical hits while retaining beneficial offensive stages.

In [screens/damage](../tests/battles/screens/damage.rs), compare the critical hit of a level 40 Crobat against Kangaskhan after Splash or a matching screen. Set only the relevant offensive stage to +2. Use unscreened damage as the control to isolate this from [critical hit rounding](#critical-hit-damage-on-gen3). See [screens](sources.md#screens).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Tackle against Reflect. | 46 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::damage::reflect_critical_with_raised_offense::player --> <!-- observed 24, expected 46 --> |
| Gen3. Opponent. Tackle against Reflect. | 46 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::damage::reflect_critical_with_raised_offense::opponent --> <!-- observed 24, expected 46 --> |
| Gen3. Player. Water Gun against Light Screen. | 44 HP. | 22 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::damage::light_screen_critical_with_raised_offense::player --> <!-- observed 22, expected 44 --> |
| Gen3. Opponent. Water Gun against Light Screen. | 44 HP. | 22 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test screens::damage::light_screen_critical_with_raised_offense::opponent --> <!-- observed 22, expected 44 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the attacker’s stage to 0 or −2. | With or without a screen, each critical dealt the same damage. |
| Repeat with +2 on Core and original Crystal. | Both screens reduced the critical hit under the Gen II rule. |

## Damage after a Defense drop on Gen3

**Cause.** The [stat table](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/battle/stat_multipliers.asm#L8-L20) truncates each negative multiplier to a whole percentage, as in [Speed after a stat drop](#speed-after-a-stat-drop).

**Possible correction.** Use exact Gen III stage fractions, then round the adjusted stat down before dividing damage by it.

In [stages/damage](../tests/battles/stages/damage.rs), two level 50 Mew start at 120 in each stat. Use Strength for Defense, Waterfall for Special Defense and maximum damage rolls. The intended divisors at −5, −4 and −1 are 34, 40 and 80. Core uses 33, 39 and 79. See [stat stages](sources.md#stat-stages).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Strength, −5 Defense. | 126 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_five::defense::player --> <!-- observed 130, expected 126 --> |
| Gen3. Opponent. Strength, −5 Defense. | 126 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_five::defense::opponent --> <!-- observed 130, expected 126 --> |
| Gen3. Player. Waterfall, −5 Special Defense. | 126 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_five::special_defense::player --> <!-- observed 130, expected 126 --> |
| Gen3. Opponent. Waterfall, −5 Special Defense. | 126 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_five::special_defense::opponent --> <!-- observed 130, expected 126 --> |
| Gen3. Player. Strength, −4 Defense. | 107 HP. | 110 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_four::defense::player --> <!-- observed 110, expected 107 --> |
| Gen3. Opponent. Strength, −4 Defense. | 107 HP. | 110 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_four::defense::opponent --> <!-- observed 110, expected 107 --> |
| Gen3. Player. Waterfall, −4 Special Defense. | 107 HP. | 110 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_four::special_defense::player --> <!-- observed 110, expected 107 --> |
| Gen3. Opponent. Waterfall, −4 Special Defense. | 107 HP. | 110 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_four::special_defense::opponent --> <!-- observed 110, expected 107 --> |
| Gen3. Player. Strength, −1 Defense. | 54 HP. | 55 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_one::defense::player --> <!-- observed 55, expected 54 --> |
| Gen3. Opponent. Strength, −1 Defense. | 54 HP. | 55 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_one::defense::opponent --> <!-- observed 55, expected 54 --> |
| Gen3. Player. Waterfall, −1 Special Defense. | 54 HP. | 55 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_one::special_defense::player --> <!-- observed 55, expected 54 --> |
| Gen3. Opponent. Waterfall, −1 Special Defense. | 54 HP. | 55 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test stages::damage::minus_one::special_defense::opponent --> <!-- observed 55, expected 54 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Leave defense at neutral. | Both attacks took 37 HP. |
| Set either matching defense to −6, −3 or −2. | Damage was 142, 90 or 72 HP respectively. |
| Repeat on Core and original Crystal. | The two Gen II defense tables matched across all 13 stages. |

## Locked and recently allocated moves

**Cause.** The move collector on [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/16/table_functions.asm#L61-L95) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/16/table_functions.asm#L61-L95) begins scanning party moves without initializing the set of IDs to keep. This skips all 18 locks and all 16 recent entries. The Tower writes all twelve move locks correctly. The first lost move on this team is Roar. Species IDs 1–3 still mark the first three move slots.

**Possible correction.** Apply the [initialization rule](https://github.com/fellowship-of-the-roms/pokecrystal16/wiki/Garbage-collector#initialization) to moves before scanning live references. Check both a forced collection and a full table. Tackle and Iron Tail demonstrate the effect using only ordinary moves.

**PC16.** The [same omission](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/16/table_functions.asm#L61-L95) reproduces every result. It dates to the [move table addition](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/4b05f19afcf503ad623c2a65134a76a2419e0895). Original Crystal has no move collector. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Force collection. Check the first lock. | Move index 4353. | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::forced_first_lock --> <!-- observed 0, expected 4353 --> |
| Gen3. Force collection. Check the first lock. | Move index 4353. | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::forced_first_lock --> <!-- observed 0, expected 4353 --> |
| Core. Force collection. Check the last lock. | Move index 4353. | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::forced_last_lock --> <!-- observed 0, expected 4353 --> |
| Gen3. Force collection. Check the last lock. | Move index 4353. | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::forced_last_lock --> <!-- observed 0, expected 4353 --> |
| Core. Force collection. Check the newest of 16 recent moves. | Move index 4369. | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::forced_newest --> <!-- observed 0, expected 4369 --> |
| Gen3. Force collection. Check the newest of 16 recent moves. | Move index 4369. | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::forced_newest --> <!-- observed 0, expected 4369 --> |
| Core. Force collection. Check the oldest of 16 recent moves. | Move index 4354. | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::forced_oldest_recent --> <!-- observed 0, expected 4354 --> |
| Gen3. Force collection. Check the oldest of 16 recent moves. | Move index 4354. | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::forced_oldest_recent --> <!-- observed 0, expected 4354 --> |
| Core. Force collection. Count occupied slots. | 16 moves. | 0 moves. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::forced_recounts_occupied_slots --> <!-- observed 0, expected 16 --> |
| Gen3. Force collection. Count occupied slots. | 16 moves. | 0 moves. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::forced_recounts_occupied_slots --> <!-- observed 0, expected 16 --> |
| Core. Allocate one more move at capacity. Check the first lock. | Move index 4353. | Index 8705. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::full_first_lock --> <!-- observed 8705, expected 4353 --> |
| Gen3. Allocate one more move at capacity. Check the first lock. | Move index 4353. | Index 8705. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::full_first_lock --> <!-- observed 8705, expected 4353 --> |
| Core. Allocate one more move at capacity. Check the last lock. | Move index 4353. | Index 8705. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::full_last_lock --> <!-- observed 8705, expected 4353 --> |
| Gen3. Allocate one more move at capacity. Check the last lock. | Move index 4353. | Index 8705. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::full_last_lock --> <!-- observed 8705, expected 4353 --> |
| Core. Allocate one more move at capacity. Check the newest of 16 recent moves. | Move index 4582. | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::full_newest --> <!-- observed 0, expected 4582 --> |
| Gen3. Allocate one more move at capacity. Check the newest of 16 recent moves. | Move index 4582. | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::full_newest --> <!-- observed 0, expected 4582 --> |
| Core. Allocate one more move at capacity. Check the oldest of 16 recent moves. | Move index 4567. | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::full_oldest_recent --> <!-- observed 0, expected 4567 --> |
| Gen3. Allocate one more move at capacity. Check the oldest of 16 recent moves. | Move index 4567. | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::full_oldest_recent --> <!-- observed 0, expected 4567 --> |
| Core. Allocate one more move at capacity. Count occupied slots. | 17 moves. | 1 moves. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::full_recounts_occupied_slots --> <!-- observed 1, expected 17 --> |
| Gen3. Allocate one more move at capacity. Count occupied slots. | 17 moves. | 1 moves. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::full_recounts_occupied_slots --> <!-- observed 1, expected 17 --> |
| Core. Tackle is locked. Request Iron Tail as move 231. | Tackle (33). | Iron Tail (231). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::tackle_in_tower_lock --> <!-- observed 231, expected 33 --> |
| Gen3. Tackle is locked. Request Iron Tail as move 231. | Tackle (33). | Iron Tail (231). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::tackle_in_tower_lock --> <!-- observed 231, expected 33 --> |
| Core. Collect immediately after generating the level 10 team. | Jolteon keeps Roar (46). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::retain_moves_immediately --> <!-- observed 0, expected 46 --> |
| Gen3. Collect immediately after generating the level 10 team. | Jolteon keeps Roar (46). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::retain_moves_immediately --> <!-- observed 0, expected 46 --> |
| Core. Collect after 16 more allocations after generating the level 10 team. | Jolteon keeps Roar (46). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::retain_moves_after_aging --> <!-- observed 0, expected 46 --> |
| Gen3. Collect after 16 more allocations after generating the level 10 team. | Jolteon keeps Roar (46). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::retain_moves_after_aging --> <!-- observed 0, expected 46 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Put the locked Tackle in one party move slot. | The first slot still resolves to Tackle after allocating Iron Tail. |
| Copy the same Tower moves to the party. | All twelve IDs still identify their original moves. |
| Release the lock or advance one allocation past the recent list. | The old index is collectible. Species and item tables also keep locks and recent entries until released or displaced. |

## Old marks in the move collector

**Cause.** On [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/16/table_functions.asm#L1-L95) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/16/table_functions.asm#L1-L95) species and moves share a scratch bitmap. Without a fresh move bitmap, a live species can protect the same numeric move ID. The shorter species bitmap also leaves high move slots marked from previous sweeps.

**Possible correction.** Clear the entire move bitmap and seed it from the move locks and recent entries at the start of every pass.

**PC16.** Both cases reproduce in the [upstream collectors](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/16/table_functions.asm#L27-L95). The [initialization rule](https://github.com/fellowship-of-the-roms/pokecrystal16/wiki/Garbage-collector#initialization) requires a clean bitmap for each table. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Only the species using ID 1 is live. | Free move slot 1. | Kept move 4353. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::same_id_in_species_does_not_keep_an_entry --> <!-- observed 4353, expected 0 --> |
| Gen3. Only the species using ID 1 is live. | Free move slot 1. | Kept move 4353. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::same_id_in_species_does_not_keep_an_entry --> <!-- observed 4353, expected 0 --> |
| Core. Remove the last party reference to move ID 230 before collecting again. | Free slot 230. | Kept move 4582. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::collection::moves::release_the_last_slot_once_unused --> <!-- observed 4582, expected 0 --> |
| Gen3. Remove the last party reference to move ID 230 before collecting again. | Free slot 230. | Kept move 4582. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::collection::moves::release_the_last_slot_once_unused --> <!-- observed 4582, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Keep the party move through both passes. | The last move is retained. |
| Keep the same numeric ID in the item table instead of the species table. | The unused move is released. |

## Held items in the Day Care and PC buffer

**Cause.** The live item scan on [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/16/table_functions.asm#L118-L141) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/16/table_functions.asm#L118-L141) covers the party and temporary summary, but omits `wBreedMon1Item`, `wBreedMon2Item` and `wBufferMonItem`. The collector releases the old ID. The next allocation assigns it to index 100. The game then returns the wrong held item from either Day Care slot or writes the wrong index during PC encoding.

**Possible correction.** Mark all three fields before releasing unused entries. The [registered item fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/56998f32ae00eba82f82d4cf3d4a7a897fc77293) protects another reference in this way. The PC test holds the buffer live across collection. It does not establish how often the menu reaches that condition.

**PC16.** The [upstream scan](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/16/table_functions.asm#L118-L141) misses the same fields. The Core results reproduce, including the changed item on withdrawal. Original Crystal has no temporary item table. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Day Care man. Collect after eight newer items. | Leftovers (122). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::roots::items::day_care_man --> <!-- observed 0, expected 122 --> |
| Gen3. Day Care man. Collect after eight newer items. | Leftovers (108). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::roots::items::day_care_man --> <!-- observed 0, expected 108 --> |
| Core. Day Care man. Withdraw after the next allocation. | Leftovers (122). | Thick Club (100). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::deposits::day_care_man_when_full --> <!-- observed 100, expected 122 --> |
| Gen3. Day Care man. Withdraw after the next allocation. | Leftovers (108). | Charcoal (100). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::deposits::day_care_man_when_full --> <!-- observed 100, expected 108 --> |
| Core. Day Care lady. Collect after eight newer items. | Leftovers (122). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::roots::items::day_care_lady --> <!-- observed 0, expected 122 --> |
| Gen3. Day Care lady. Collect after eight newer items. | Leftovers (108). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::roots::items::day_care_lady --> <!-- observed 0, expected 108 --> |
| Core. Day Care lady. Withdraw after the next allocation. | Leftovers (122). | Thick Club (100). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::deposits::day_care_lady_when_full --> <!-- observed 100, expected 122 --> |
| Gen3. Day Care lady. Withdraw after the next allocation. | Leftovers (108). | Charcoal (100). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::deposits::day_care_lady_when_full --> <!-- observed 100, expected 108 --> |
| Core. Bill’s PC buffer. Collect after eight newer items. | Leftovers (122). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::roots::items::pc_buffer --> <!-- observed 0, expected 122 --> |
| Gen3. Bill’s PC buffer. Collect after eight newer items. | Leftovers (108). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::roots::items::pc_buffer --> <!-- observed 0, expected 108 --> |
| Core. Bill’s PC buffer. Encode after the next allocation. | Leftovers (122). | Thick Club (100). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::deposits::pc_buffer_when_full --> <!-- observed 100, expected 122 --> |
| Gen3. Bill’s PC buffer. Encode after the next allocation. | Leftovers (108). | Charcoal (100). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::deposits::pc_buffer_when_full --> <!-- observed 100, expected 108 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Stop at 100 allocated items without requesting the next one. | Both Day Care withdrawals and the PC record keep Leftovers. |
| Keep another copy of Leftovers on a party member. | All three still resolve to Leftovers when allocation triggers collection. |
| Repeat the isolated reference check with the species or move field. | The collector retains the referenced species and moves in all three locations. |

## Battle Tower rewards and unclaimed Mystery Gifts

**Cause.** The item collectors on [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/16/table_functions.asm#L137-L155) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/16/table_functions.asm#L137-L155) release unused IDs before reading the saved reward and gift. They also read the backup gift with the reward bank open. The reward is in bank 1 and both gift fields are in bank 0. The game keeps the one-byte ID while its table entry disappears.

**Possible correction.** Open the right bank for each pending item, mark the references before freeing entries and restore the original bank. Check the pending gift on both sides of the restore operation.

**PC16.** [The upstream order and bank selection](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/16/table_functions.asm#L137-L155) produce the same three losses. The [collector contract](https://github.com/fellowship-of-the-roms/pokecrystal16/wiki/Garbage-collector#marking-ids-in-use) covers references outside the party. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Choose a vitamin, collect and offer the prize. | Protein (22). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::rewards::tower_prize_after_aging --> <!-- observed 0, expected 22 --> |
| Gen3. Choose a vitamin, collect and offer the prize. | Protein (22). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::rewards::tower_prize_after_aging --> <!-- observed 0, expected 22 --> |
| Core. Collect before restoring the pending gift. | Berry (142). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::rewards::gift_before_restore_after_aging --> <!-- observed 0, expected 142 --> |
| Gen3. Collect before restoring the pending gift. | Berry (783). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::rewards::gift_before_restore_after_aging --> <!-- observed 0, expected 783 --> |
| Core. Restore the gift first, then collect. | Berry (142). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::rewards::gift_after_restore_after_aging --> <!-- observed 0, expected 142 --> |
| Gen3. Restore the gift first, then collect. | Berry (783). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::rewards::gift_after_restore_after_aging --> <!-- observed 0, expected 783 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Omit collection after eight more allocations. | The prize and both gift paths resolve correctly. |
| Collect before the recent ring expires or keep a party copy. | All three retain the original item. |

## Primary item table and Hall of Fame records

**Cause.** The [item extension](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/f54acb152cb0318a2412bf3fafcc9cb9d27e456e) copied the table without opening its bank. Both the [Core writer](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/menus/save.asm#L374-L399) and [Gen3 writer](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/menus/save.asm#L374-L399) keep the species bank open. The declared item table is at `00:b100–b1ff`. The copy goes to `01:b100–b1ff`. The readers on [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/menus/save.asm#L688-L711) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/menus/save.asm#L688-L711) make the same mistake. An ordinary save and load can therefore return correct items while losing unrelated records.

**Possible correction.** Use the declared SRAM bank for each transfer. Check migration against existing saves before changing the reader. A previous save may only have a usable item table in the alternate location or the backup. Test recovery on copies.

The Hall of Fame starts at `01:b09c` on Core and `01:b0f5` on Gen3. Records are 105 bytes. The overlap spans four records on Core and three on Gen3. Separate tests register Mew and then Pikachu through the game. After either save the team viewer reports the previous entry absent.

**PC16.** The [upstream writer](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/menus/save.asm#L421-L446) and [reader](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/menus/save.asm#L748-L771) also use bank 1. The untouched count reads 165 in the writer test and the independent reader sees 255. The Hall of Fame starts later at `01:b1d1`. Only the first 47 bytes of team 1 overlap. Teams 2–4 and the item after clearing the Hall of Fame pass upstream. Its latest team disappears instead of the previous one. The [comparison list](../scripts/pc16-controls.txt) checks both outcomes. Original Crystal has no item conversion table. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Save one live item into a prefilled destination. | Used count 1. | Prefill 165 remained. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::primary_writes_items_table --> <!-- observed 165, expected 1 --> |
| Gen3. Save one live item into a prefilled destination. | Used count 1. | Prefill 165 remained. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::save::primary_writes_items_table --> <!-- observed 165, expected 1 --> |
| Core. Read one item from the declared location. | Used count 1. | Count 0. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::primary_loads_items_table --> <!-- observed 0, expected 1 --> <!-- pc16 observed 255, expected 1 --> |
| Gen3. Read one item from the declared location. | Used count 1. | Count 0. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::save::primary_loads_items_table --> <!-- observed 0, expected 1 --> |
| Core. Clear only the Hall of Fame before loading. | Poké Ball (515). | Empty slot. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::primary_item_survives_a_cleared_hall_of_fame --> <!-- observed 0, expected 515 --> <!-- pc16 passes --> |
| Gen3. Clear only the Hall of Fame before loading. | Poké Ball (515). | Empty slot. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::save::primary_item_survives_a_cleared_hall_of_fame --> <!-- observed 0, expected 515 --> |
| Core. Save the tables. Check team 1. | No bytes changed. | 5 bytes changed. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::primary_preserves_hall_of_fame_team_1 --> <!-- observed 5, expected 0 --> <!-- pc16 observed 47, expected 0 --> |
| Gen3. Save the tables. Check team 1. | No bytes changed. | 94 bytes changed. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::save::primary_preserves_hall_of_fame_team_1 --> <!-- observed 94, expected 0 --> |
| Core. Save the tables. Check team 2. | No bytes changed. | 105 bytes changed. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::primary_preserves_hall_of_fame_team_2 --> <!-- observed 105, expected 0 --> <!-- pc16 passes --> |
| Gen3. Save the tables. Check team 2. | No bytes changed. | 105 bytes changed. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::save::primary_preserves_hall_of_fame_team_2 --> <!-- observed 105, expected 0 --> |
| Core. Save the tables. Check team 3. | No bytes changed. | 105 bytes changed. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::primary_preserves_hall_of_fame_team_3 --> <!-- observed 105, expected 0 --> <!-- pc16 passes --> |
| Gen3. Save the tables. Check team 3. | No bytes changed. | 57 bytes changed. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::save::primary_preserves_hall_of_fame_team_3 --> <!-- observed 57, expected 0 --> |
| Core. Save the tables. Check team 4. | No bytes changed. | 41 bytes changed. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::primary_preserves_hall_of_fame_team_4 --> <!-- observed 41, expected 0 --> <!-- pc16 passes --> |
| Core. Register two teams. Save game data. | Mew remains in team 2. | Team absent. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::hall_of_fame::previous_team_after_saving --> <!-- observed true, expected false --> <!-- pc16 passes --> |
| Gen3. Register two teams. Save game data. | Mew remains in team 2. | Team absent. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::hall_of_fame::previous_team_after_saving --> <!-- observed true, expected false --> |
| Core. Register two teams. Save after a link trade. | Mew remains in team 2. | Team absent. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::hall_of_fame::previous_team_after_a_link_save --> <!-- observed true, expected false --> <!-- pc16 passes --> |
| Gen3. Register two teams. Save after a link trade. | Mew remains in team 2. | Team absent. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::hall_of_fame::previous_team_after_a_link_save --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use the backup writer and reader. | Both tables use bank 0. The item survives and the Hall of Fame remains intact. |
| Read teams 5 and 30 after the primary write. | Neither changes. Team 4 is also intact on Gen3. |
| Read both teams without saving or after writing only the backup. | Team 1 holds Pikachu. Team 2 holds Mew. |
| Read only the latest team after either CSE save. | Pikachu still appears. |
| Read back the party without touching the Hall of Fame. | All three conversions survive, including Poké Ball. |

## Save validation for the item table

**Cause.** The species table falls in the main checked region. The extra check covers only the move table on [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/menus/save.asm#L401-L421) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/menus/save.asm#L401-L421). The [backup](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/menus/save.asm#L487-L506) uses the same ranges. The test installs intact data directly in each declared location so the primary transfer error cannot affect this result.

**Rule to confirm.** The [PC16 save contract](https://github.com/fellowship-of-the-roms/pokecrystal16/wiki/Pokemon-index-extension-branch#saving-and-reloading) explicitly includes critical species mappings. We apply the same principle to held item IDs because those IDs are meaningless without their mappings. The [item extension](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/f54acb152cb0318a2412bf3fafcc9cb9d27e456e) makes no explicit decision on coverage. Confirm whether both item tables should join the checked data and how to read existing saves.

**PC16.** Both copies also accept the changed count with the [upstream validation ranges](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/menus/save.asm#L448-L468). This is a design question about the extension. Retail Crystal uses permanent item numbers. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Primary. Change only the live item count from 1 to 0. | Reject this copy. | Accepted. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::primary_detects_changed_items_count --> <!-- observed true, expected false --> |
| Gen3. Primary. Change only the live item count from 1 to 0. | Reject this copy. | Accepted. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::save::primary_detects_changed_items_count --> <!-- observed true, expected false --> |
| Core. Backup. Change only the live item count from 1 to 0. | Reject this copy. | Accepted. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::save::backup_detects_changed_items_count --> <!-- observed true, expected false --> |
| Gen3. Backup. Change only the live item count from 1 to 0. | Reject this copy. | Accepted. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::save::backup_detects_changed_items_count --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Leave all three tables intact. | Both copies pass validation. |
| Change the species or move count from 1 to 0 instead. | Both copies fail validation. |

## Battle Tower held item locks

**Cause.** The [item extension](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/f54acb152cb0318a2412bf3fafcc9cb9d27e456e) assigns the first Tower item lock to register B. The loaders on [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/events/battle_tower/load_trainer.asm#L157-L200) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/battle_tower/load_trainer.asm#L157-L200) advance L for species and C for moves when choosing the second and third members. B stays at the first item slot. The third item overwrites the first two locks.

**Possible correction.** Select the item lock from the same party position as the species lock. Verify all three held items again after the recent list has advanced.

**PC16.** The [same slot selection](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/events/battle_tower/load_trainer.asm#L157-L200) reproduces the three lock values and the loss during collection. The [assigned slots](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/constants/16_bit_locking_constants.asm) and [Tower retention rule](https://github.com/fellowship-of-the-roms/pokecrystal16/wiki/Pokemon-index-extension-branch#battle-tower) establish the expected lifetime. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Jolteon with MiracleBerry. | Item ID 1. | Item ID 3. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::lock_items_1 --> <!-- observed 3, expected 1 --> |
| Gen3. Jolteon with MiracleBerry. | Item ID 1. | Item ID 3. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::lock_items_1 --> <!-- observed 3, expected 1 --> |
| Core. Espeon with Leftovers. | Item ID 2. | Empty. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::lock_items_2 --> <!-- observed 0, expected 2 --> |
| Gen3. Espeon with Leftovers. | Item ID 2. | Empty. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::lock_items_2 --> <!-- observed 0, expected 2 --> |
| Core. Umbreon with Gold Berry. | Item ID 3. | Empty. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::lock_items_3 --> <!-- observed 0, expected 3 --> |
| Gen3. Umbreon with Gold Berry. | Item ID 3. | Empty. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::lock_items_3 --> <!-- observed 0, expected 3 --> |
| Core. Request eight other items, then collect. | MiracleBerry (93). | Slot cleared. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::retain_items_after_aging --> <!-- observed 0, expected 93 --> |
| Gen3. Request eight other items, then collect. | MiracleBerry (781). | Slot cleared. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::retain_items_after_aging --> <!-- observed 0, expected 781 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Collect immediately, or keep the same held items on the party. | All three items survive. |
| Inspect the species and move locks for this team. | All three species and all twelve moves occupy the right slots. |

## Battle Tower duplicate species and held items

**Cause.** The level 10 sampler on [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/events/battle_tower/load_trainer.asm#L136-L155) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/battle_tower/load_trainer.asm#L136-L155) loads the second species without comparing it. It compares temporary item IDs 1 and 2 with the low byte of each candidate’s permanent index. BrightPowder has index 1. Jolteon is holding MiracleBerry, whose temporary ID happens to be 1. This is a false match.

**Possible correction.** Compare the candidate with each earlier species. Compare both held items using the same representation as the candidate. Keep the normal retry path.

The [Tower specification](https://github.com/fellowship-of-the-roms/pokecrystal16/wiki/Pokemon-index-extension-branch#battle-tower) requires distinct species. The [Crystal Tower rules](https://wiki.pokemonwiki.com/wiki/バトルタワー_(第二世代)) 719711 and original game support distinct held items. Start every team with Jolteon and Espeon. Change only the third candidate. Wobbuffet is the next legal choice.

**Crystal.** All six selections pass on the [original sampler](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/events/battle_tower/load_trainer.asm#L123-L154). It compares both species and both items in their native format. <!-- crystal passes -->

**PC16.** All four failures reproduce in the [PC16 sampler](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/events/battle_tower/load_trainer.asm#L136-L155). CSE’s [Tower restoration](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/b1a99cae1f2fbbd75caa3beef80dcd586bfa61f0) kept these comparisons. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Repeat the second species, Espeon. | Retry. Choose Wobbuffet. | Espeon again. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::reject_espeon_again --> <!-- observed ESPEON, expected WOBBUFFET --> |
| Gen3. Repeat the second species, Espeon. | Retry. Choose Wobbuffet. | Espeon again. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::reject_espeon_again --> <!-- observed ESPEON, expected WOBBUFFET --> |
| Core. Kangaskhan holds Jolteon’s item. | Retry. Choose Wobbuffet. | Kangaskhan. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::reject_kangaskhan_with_miracleberry --> <!-- observed KANGASKHAN, expected WOBBUFFET --> |
| Gen3. Kangaskhan holds Jolteon’s item. | Retry. Choose Wobbuffet. | Kangaskhan. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::reject_kangaskhan_with_miracleberry --> <!-- observed KANGASKHAN, expected WOBBUFFET --> |
| Core. Aerodactyl holds Espeon’s item. | Retry. Choose Wobbuffet. | Aerodactyl. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::reject_aerodactyl_with_leftovers --> <!-- observed AERODACTYL, expected WOBBUFFET --> |
| Gen3. Aerodactyl holds Espeon’s item. | Retry. Choose Wobbuffet. | Aerodactyl. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::reject_aerodactyl_with_leftovers --> <!-- observed AERODACTYL, expected WOBBUFFET --> |
| Core. Porygon2 holds BrightPowder. | Accept Porygon2. | Retried and chose Wobbuffet. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::tower::accept_porygon2_with_brightpowder --> <!-- observed WOBBUFFET, expected PORYGON2 --> |
| Gen3. Porygon2 holds BrightPowder. | Accept Porygon2. | Retried and chose Wobbuffet. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::tower::accept_porygon2_with_brightpowder --> <!-- observed WOBBUFFET, expected PORYGON2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Repeat the first species, Jolteon. | The game retries and chooses Wobbuffet. |
| Offer Umbreon with Gold Berry. | The game takes Umbreon without retrying. |

## Repeating Sunny Day or Rain Dance

**Cause.** [Sunny Day](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/sunny_day.asm#L1-L7) and [Rain Dance](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/rain_dance.asm#L1-L7) set a new count without testing for the same weather. The end of the turn then removes one.

**Possible correction.** Fail when the requested weather is already active. Keep the Gen II exception on Core.

[てんき](https://wiki.pokemonwiki.com/wiki/てんき) 694658 specifically permits this renewal in Generation II. The same four cases on both sides match original Crystal on Core. Gen3 should retain the original expiry.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Repeat Sunny Day on turn 2. | 3 turns left. | 4 turns left. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::duration::sun_again_on_turn_2::player --> <!-- observed 4, expected 3 --> |
| Gen3. Opponent. Repeat Sunny Day on turn 2. | 3 turns left. | 4 turns left. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::duration::sun_again_on_turn_2::opponent --> <!-- observed 4, expected 3 --> |
| Gen3. Player. Repeat Sunny Day on turn 5. | 0 turns left. | 4 turns left. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::duration::sun_again_on_turn_5::player --> <!-- observed 4, expected 0 --> |
| Gen3. Opponent. Repeat Sunny Day on turn 5. | 0 turns left. | 4 turns left. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::duration::sun_again_on_turn_5::opponent --> <!-- observed 4, expected 0 --> |
| Gen3. Player. Repeat Rain Dance on turn 2. | 3 turns left. | 4 turns left. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::duration::rain_again_on_turn_2::player --> <!-- observed 4, expected 3 --> |
| Gen3. Opponent. Repeat Rain Dance on turn 2. | 3 turns left. | 4 turns left. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::duration::rain_again_on_turn_2::opponent --> <!-- observed 4, expected 3 --> |
| Gen3. Player. Repeat Rain Dance on turn 5. | 0 turns left. | 4 turns left. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::duration::rain_again_on_turn_5::player --> <!-- observed 4, expected 0 --> |
| Gen3. Opponent. Repeat Rain Dance on turn 5. | 0 turns left. | 4 turns left. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::duration::rain_again_on_turn_5::opponent --> <!-- observed 4, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use either move on turn six. | A new five-turn period begins and four turns remain. |
| Repeat Sandstorm or Hail on turns two and five. | Three turns remain on turn two and none on turn five. |

## Weather damage before the two HP addition

**Cause.** The [damage routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3024-L3088) includes two HP before the [type command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1239-L1295) calls [DoWeatherModifiers](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/misc.asm#L52-L144). The level 50 Mew have equal offensive and defensive stats. Water Gun begins at 17. In rain the game computes floor(19 × 1.5) = 28. Applying rain first gives floor(17 × 1.5) + 2 = 27.

**Possible correction.** Apply the Generation III weather factor before adding two. Keep the current order on Core.

[ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 places weather after the constant in Generation II and before it in Generation III. The [Generation III formula](https://bulbapedia.bulbagarden.net/wiki/Damage#Generation_III) agrees. All cases use the highest roll with no critical hit, type advantage or same-type bonus.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Ember in sun. | 27 HP. | 28 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::ember_in_sun::player --> <!-- observed 28, expected 27 --> |
| Gen3. Opponent. Ember in sun. | 27 HP. | 28 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::ember_in_sun::opponent --> <!-- observed 28, expected 27 --> |
| Gen3. Player. Ember in rain. | 10 HP. | 9 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::ember_in_rain::player --> <!-- observed 9, expected 10 --> |
| Gen3. Opponent. Ember in rain. | 10 HP. | 9 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::ember_in_rain::opponent --> <!-- observed 9, expected 10 --> |
| Gen3. Player. Water Gun in sun. | 10 HP. | 9 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::water_gun_in_sun::player --> <!-- observed 9, expected 10 --> |
| Gen3. Opponent. Water Gun in sun. | 10 HP. | 9 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::water_gun_in_sun::opponent --> <!-- observed 9, expected 10 --> |
| Gen3. Player. Water Gun in rain. | 27 HP. | 28 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::water_gun_in_rain::player --> <!-- observed 28, expected 27 --> |
| Gen3. Opponent. Water Gun in rain. | 27 HP. | 28 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::water_gun_in_rain::opponent --> <!-- observed 28, expected 27 --> |
| Gen3. Player. Fire Punch in sun. | 51 HP. | 52 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::fire_punch_in_sun::player --> <!-- observed 52, expected 51 --> |
| Gen3. Opponent. Fire Punch in sun. | 51 HP. | 52 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::fire_punch_in_sun::opponent --> <!-- observed 52, expected 51 --> |
| Gen3. Player. Fire Punch in rain. | 18 HP. | 17 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::fire_punch_in_rain::player --> <!-- observed 17, expected 18 --> |
| Gen3. Opponent. Fire Punch in rain. | 18 HP. | 17 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::fire_punch_in_rain::opponent --> <!-- observed 17, expected 18 --> |
| Gen3. Player. Waterfall in sun. | 19 HP. | 18 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::waterfall_in_sun::player --> <!-- observed 18, expected 19 --> |
| Gen3. Opponent. Waterfall in sun. | 19 HP. | 18 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::waterfall_in_sun::opponent --> <!-- observed 18, expected 19 --> |
| Gen3. Player. Waterfall in rain. | 54 HP. | 55 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::waterfall_in_rain::player --> <!-- observed 55, expected 54 --> |
| Gen3. Opponent. Waterfall in rain. | 54 HP. | 55 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::power::waterfall_in_rain::opponent --> <!-- observed 55, expected 54 --> |
| Gen3. Player. SolarBeam in rain. | 28 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::solar_beam_in_rain::player --> <!-- observed 27, expected 28 --> |
| Gen3. Opponent. SolarBeam in rain. | 28 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::solar_beam_in_rain::opponent --> <!-- observed 27, expected 28 --> |
| Gen3. Player. Start rain during SolarBeam’s charge. | 28 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::clear_changes_to_rain_during_charge::player --> <!-- observed 27, expected 28 --> |
| Gen3. Opponent. Start rain during SolarBeam’s charge. | 28 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::clear_changes_to_rain_during_charge::opponent --> <!-- observed 27, expected 28 --> |
| Gen3. Player. SolarBeam in hail. | 28 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::solar_beam_in_hail::player --> <!-- observed 27, expected 28 --> |
| Gen3. Opponent. SolarBeam in hail. | 28 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::solar_beam_in_hail::opponent --> <!-- observed 27, expected 28 --> |
| Gen3. Player. Start hail during SolarBeam’s charge. | 28 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::clear_changes_to_hail_during_charge::player --> <!-- observed 27, expected 28 --> |
| Gen3. Opponent. Start hail during SolarBeam’s charge. | 28 HP. | 27 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::clear_changes_to_hail_during_charge::opponent --> <!-- observed 27, expected 28 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use the four attacks in clear weather. | Ember and Water Gun deal 19, Fire Punch 35 and Waterfall 37 HP. |
| Use Strength or Dragon Claw in rain or sun. | Each deals 37 HP. |
| Charge SolarBeam in rain or hail, then change to sun. | SolarBeam uses the new weather and deals 54 HP. |

## SolarBeam during a sandstorm

**Cause.** The [weather update](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/35ba925520912dbca0e1a4bf15381b9f35b9d501) lists rain and hail as SolarBeam [weather factors](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/battle/weather_modifiers.asm). Sand does not occur in that table.

**Possible correction.** Halve the Generation III damage before adding two HP. Leave the Generation II sand result unchanged.

[ソーラービーム](https://wiki.pokemonwiki.com/wiki/ソーラービーム) 709626 and [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 date this sand penalty to Generation III. The weather at release governs damage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Set sand before charging. | 28 HP. | 54 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::solar_beam_in_sand::player --> <!-- observed 54, expected 28 --> |
| Gen3. Opponent. Set sand before charging. | 28 HP. | 54 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::solar_beam_in_sand::opponent --> <!-- observed 54, expected 28 --> |
| Gen3. Player. Set sand during the charging turn. | 28 HP. | 54 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::clear_changes_to_sand_during_charge::player --> <!-- observed 54, expected 28 --> |
| Gen3. Opponent. Set sand during the charging turn. | 28 HP. | 54 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::solar_beam::clear_changes_to_sand_during_charge::opponent --> <!-- observed 54, expected 28 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Leave the weather clear. | SolarBeam deals 54 HP after charging. |
| Replace sand with sun during the charge. | The released move deals 54 HP. |
| Repeat on Core. | Both sand cases also deal 54 HP in original Crystal. |

## Weather Ball type and damage

**Cause.** The [Weather Ball entry](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L347) still calls the normal hit effect from the [initial Gen3 moves](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/32752d3d0e80a316698256bb04db9e31ecf1550a). It never selects the weather type or doubles damage.

**Possible correction.** Resolve type and category from current weather. Double the damage in weather and apply the corresponding type and field modifiers.

[ウェザーボール](https://wiki.pokemonwiki.com/wiki/ウェザーボール) 737055 summarizes the move as double power. Use the generation-specific [Generation III formula](https://bulbapedia.bulbagarden.net/wiki/Damage#Generation_III) for rounding. Emerald’s [type command](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L9787-L9805) sets a [damage multiplier](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L1291-L1297). With equal level 50 stats, 22 becomes 24 before doubling, or 35 before doubling in rain and sun. Both the general description and this calculation exclude unchanged Normal hits.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Type in rain. | WATER. | NORMAL. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::rain_type::player --> <!-- observed NORMAL, expected WATER --> |
| Gen3. Opponent. Type in rain. | WATER. | NORMAL. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::rain_type::opponent --> <!-- observed NORMAL, expected WATER --> |
| Gen3. Player. Damage in rain. | 70 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::rain_damage::player --> <!-- observed 24, expected 70 --> |
| Gen3. Opponent. Damage in rain. | 70 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::rain_damage::opponent --> <!-- observed 24, expected 70 --> |
| Gen3. Player. Type in sun. | FIRE. | NORMAL. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::sun_type::player --> <!-- observed NORMAL, expected FIRE --> |
| Gen3. Opponent. Type in sun. | FIRE. | NORMAL. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::sun_type::opponent --> <!-- observed NORMAL, expected FIRE --> |
| Gen3. Player. Damage in sun. | 70 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::sun_damage::player --> <!-- observed 24, expected 70 --> |
| Gen3. Opponent. Damage in sun. | 70 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::sun_damage::opponent --> <!-- observed 24, expected 70 --> |
| Gen3. Player. Type in sand. | ROCK. | NORMAL. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::sand_type::player --> <!-- observed NORMAL, expected ROCK --> |
| Gen3. Opponent. Type in sand. | ROCK. | NORMAL. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::sand_type::opponent --> <!-- observed NORMAL, expected ROCK --> |
| Gen3. Player. Damage in sand. | 48 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::sand_damage::player --> <!-- observed 24, expected 48 --> |
| Gen3. Opponent. Damage in sand. | 48 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::sand_damage::opponent --> <!-- observed 24, expected 48 --> |
| Gen3. Player. Type in hail. | ICE. | NORMAL. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::hail_type::player --> <!-- observed NORMAL, expected ICE --> |
| Gen3. Opponent. Type in hail. | ICE. | NORMAL. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::hail_type::opponent --> <!-- observed NORMAL, expected ICE --> |
| Gen3. Player. Damage in hail. | 48 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::hail_damage::player --> <!-- observed 24, expected 48 --> |
| Gen3. Opponent. Damage in hail. | 48 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::weather_ball::hail_damage::opponent --> <!-- observed 24, expected 48 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Weather Ball in clear weather. | Normal, 24 HP. |
| Use an ordinary neutral attack in weather. | Strength retains its 37 HP hit. |

## Dive during weather and Future Sight

**Cause.** [Dive](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L327) charges through the Fly script. The [state selection](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5404-L5431) sets a hidden state only for Fly or Dig. The [weather check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L1725-L1806) and [hit check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L1695-L1722) cannot distinguish an underwater target.

**Possible correction.** Give Dive its own underwater state and clear it on release or interruption. Apply its weather and targeting rules independently of flight.

[すなあらし (天気)](https://wiki.pokemonwiki.com/wiki/すなあらし_(天気)) 603536, [あられ (天気)](https://wiki.pokemonwiki.com/wiki/あられ_(天気)) 592519 and [みらいよち](https://wiki.pokemonwiki.com/wiki/みらいよち) 710139 exclude the hidden target in these situations. [Emerald’s storm checks](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L7602-L7653) also distinguish underground and underwater targets.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Sand on Dive’s first turn. | 0 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::damage::sand_while_diving::player --> <!-- observed 8, expected 0 --> |
| Gen3. Opponent. Sand on Dive’s first turn. | 0 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::damage::sand_while_diving::opponent --> <!-- observed 8, expected 0 --> |
| Gen3. Player. Hail on Dive’s first turn. | 0 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::damage::hail_while_diving::player --> <!-- observed 8, expected 0 --> |
| Gen3. Opponent. Hail on Dive’s first turn. | 0 HP. | 8 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test weather::damage::hail_while_diving::opponent --> <!-- observed 8, expected 0 --> |
| Gen3. Player. Dive as Future Sight arrives. | No hit. | One hit. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::future_sight::dive_on_impact::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Dive as Future Sight arrives. | No hit. | One hit. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::future_sight::dive_on_impact::opponent --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Dig instead. | Both storms and Future Sight miss. |
| Use Fly instead. | Both storms deal 8 HP to Eevee. Future Sight misses. |

## Sand Tomb binding damage

**Cause.** [Sand Tomb](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L364) selects a normal hit. It never enters [the binding command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_2.asm#L151-L210). The shortest and longest duration inputs have no effect.

**Possible correction.** Use the binding effect, supply the Sand Tomb message and verify the final release turn.

[すなじごく](https://wiki.pokemonwiki.com/wiki/すなじごく) 732383 and [バインド](https://wiki.pokemonwiki.com/wiki/バインド) 690285 specify two through five turns with damage of one sixteenth. The first missing tick is enough to fail both tests.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Request two ticks. First tick. | 10 HP. | 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::trap_damage::sand_tomb_shortest_duration::player --> <!-- observed 0, expected 10 --> |
| Gen3. Opponent. Request two ticks. First tick. | 10 HP. | 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::trap_damage::sand_tomb_shortest_duration::opponent --> <!-- observed 0, expected 10 --> |
| Gen3. Player. Request five ticks. First tick. | 10 HP. | 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::trap_damage::sand_tomb_longest_duration::player --> <!-- observed 0, expected 10 --> |
| Gen3. Opponent. Request five ticks. First tick. | 10 HP. | 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::trap_damage::sand_tomb_longest_duration::opponent --> <!-- observed 0, expected 10 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Wrap, Bind, Fire Spin, Clamp or Whirlpool. | Each lasts two through five damage turns. The release message occurs on the next turn without damage. |

## Doom Desire attack turn

**Cause.** [Doom Desire](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L389) uses the normal hit effect. The game never schedules a second event through [the forecast command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/future_sight.asm#L26-L73).

**Possible correction.** Schedule the delayed attack against its target position and apply the stored damage two turns later.

[はめつのねがい](https://wiki.pokemonwiki.com/wiki/はめつのねがい) 710159 and [みらいにこうげき](https://wiki.pokemonwiki.com/wiki/みらいにこうげき) 642708 give the turn and Generation III power. At level 50 equal Attack and Defense give floor(22 × 120 / 50) + 2 = 54.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Turn one. Set the attack. | 0 HP. | 54 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::delayed::doom_desire_turn_1::player --> <!-- observed 54, expected 0 --> |
| Gen3. Opponent. Turn one. Set the attack. | 0 HP. | 54 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::delayed::doom_desire_turn_1::opponent --> <!-- observed 54, expected 0 --> |
| Gen3. Player. Turn three. Resolve the attack. | 54 HP. | 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::delayed::doom_desire_turn_3::player --> <!-- observed 0, expected 54 --> |
| Gen3. Opponent. Turn three. Resolve the attack. | 54 HP. | 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::delayed::doom_desire_turn_3::opponent --> <!-- observed 0, expected 54 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Observe turn two. | No hit. |
| Use Future Sight with the same level 50 Mew. | No damage on turns one or two. The hit deals 37 HP on turn three. |

## Weather, Leftovers, Leech Seed and status damage

**Cause.** [Status, seed and Curse](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L992-L1126) run after the battler acts. [Weather and Leftovers](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L206-L253) wait until both actions finish. Poison therefore gets the last HP ahead of Leech Seed, and Leftovers cannot save a holder at the damage threshold.

**Possible correction.** On Gen3, process weather before Leftovers, then Leech Seed before poison or burn. Include Ghost Curse after recovery. Stop processing a fainted member at the correct step.

[たべのこし](https://wiki.pokemonwiki.com/wiki/たべのこし) 707207, [やどりぎのタネ (状態変化)](https://wiki.pokemonwiki.com/wiki/やどりぎのタネ_(状態変化)) 644541 and [のろい (状態変化)](https://wiki.pokemonwiki.com/wiki/のろい_(状態変化)) 614451 distinguish the two generations. The 1 HP cases check the damage message as either order would leave zero HP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Poison at 16 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::poison_with_leftovers::player --> <!-- observed 0, expected 8 --> |
| Gen3. Opponent. Poison at 16 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::poison_with_leftovers::opponent --> <!-- observed 0, expected 8 --> |
| Gen3. Player. Burn at 16 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::burn_with_leftovers::player --> <!-- observed 0, expected 8 --> |
| Gen3. Opponent. Burn at 16 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::burn_with_leftovers::opponent --> <!-- observed 0, expected 8 --> |
| Gen3. Player. Bad poison at 8 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::first_toxic_tick_with_leftovers::player --> <!-- observed 0, expected 8 --> |
| Gen3. Opponent. Bad poison at 8 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::first_toxic_tick_with_leftovers::opponent --> <!-- observed 0, expected 8 --> |
| Gen3. Player. Leech Seed at 16 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::leftovers_and_leech_seed::player --> <!-- observed 0, expected 8 --> |
| Gen3. Opponent. Leech Seed at 16 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::leftovers_and_leech_seed::opponent --> <!-- observed 0, expected 8 --> |
| Gen3. Player. Curse at 32 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::leftovers_and_curse::player --> <!-- observed 0, expected 8 --> |
| Gen3. Opponent. Curse at 32 HP with Leftovers. | 8 HP left. | Fainted. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::leftovers_and_curse::opponent --> <!-- observed 0, expected 8 --> |
| Gen3. Player. Poisoned Eevee at 16 HP is seeded. | Mew recovers 16 HP. | Mew recovers 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::poison_and_leech_seed::player --> <!-- observed 0, expected 16 --> |
| Gen3. Opponent. Poisoned Eevee at 16 HP is seeded. | Mew recovers 16 HP. | Mew recovers 0 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::poison_and_leech_seed::opponent --> <!-- observed 0, expected 16 --> |
| Gen3. Player. Burn and hail at 1 HP. | Storm causes the knockout. | Status causes the knockout. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::burn_and_hail_at_one_hp::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Burn and hail at 1 HP. | Storm causes the knockout. | Status causes the knockout. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::burn_and_hail_at_one_hp::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Burn and sand at 1 HP. | Storm causes the knockout. | Status causes the knockout. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::burn_and_sand_at_one_hp::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Burn and sand at 1 HP. | Storm causes the knockout. | Status causes the knockout. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::burn_and_sand_at_one_hp::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Poison and hail at 1 HP. | Storm causes the knockout. | Status causes the knockout. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::poison_and_hail_at_one_hp::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Poison and hail at 1 HP. | Storm causes the knockout. | Status causes the knockout. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::poison_and_hail_at_one_hp::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Poison and sand at 1 HP. | Storm causes the knockout. | Status causes the knockout. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::poison_and_sand_at_one_hp::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Poison and sand at 1 HP. | Storm causes the knockout. | Status causes the knockout. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::poison_and_sand_at_one_hp::opponent --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove Leftovers. | Each status, seed and Curse can take the last HP. |
| Miss with Leech Seed. | Leftovers restores 8 HP. A poisoned target without it still faints. |
| Remove poison from the seeded target. | Mew recovers 16 HP. |
| Use clear weather at 1 HP. | The poison or burn message identifies the knockout. |
| Repeat the shared cases on Core. | Both Core and original Crystal apply personal residual damage before the later weather and item phase. |

## Future Sight relative to weather and Leftovers

**Cause.** [The Gen3 turn handler](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L206-L253) runs [HandleFutureSight](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L1468-L1526) before weather and Leftovers. The tests read HP at impact, before subtracting the 37 HP hit.

**Possible correction.** Resolve the delayed attack after weather and normal residual effects, but before Perish Song on Gen3.

[みらいにこうげき](https://wiki.pokemonwiki.com/wiki/みらいにこうげき) 642708 distinguishes the order on these generations. At 175 maximum HP the third sand or hail tick should bring Mew to 145 HP. From 100 HP, three Leftovers activations should give 130.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Start sand on the forecast turn. | 145 HP. | 155 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::future_sight_and_sand::player --> <!-- observed 155, expected 145 --> |
| Gen3. Opponent. Start sand on the forecast turn. | 145 HP. | 155 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::future_sight_and_sand::opponent --> <!-- observed 155, expected 145 --> |
| Gen3. Player. Start hail on the forecast turn. | 145 HP. | 155 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::future_sight_and_hail::player --> <!-- observed 155, expected 145 --> |
| Gen3. Opponent. Start hail on the forecast turn. | 145 HP. | 155 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::future_sight_and_hail::opponent --> <!-- observed 155, expected 145 --> |
| Gen3. Player. Start at 100 HP with Leftovers. | 130 HP. | 120 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::future_sight_and_leftovers::player --> <!-- observed 120, expected 130 --> |
| Gen3. Opponent. Start at 100 HP with Leftovers. | 130 HP. | 120 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test end_turn::order::future_sight_and_leftovers::opponent --> <!-- observed 120, expected 130 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove the weather. | The hit encounters 175 HP. |
| Remove Leftovers. | The hit encounters 100 HP. |
| Use sand on Core. | The 37 HP hit follows two 21 HP ticks and precedes the third on both Core and original Crystal. |

## Opposing Thief and Covet in ordinary battles

**Cause.** [Thief](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L200) and [Covet](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L379) both call the [Gen II theft handler](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/thief.asm#L51-L90). Its enemy path checks the slots, Mail and effect failure. It clears the player’s item in the party as well as in battle without testing the encounter type.

**Possible correction.** Permit damage while skipping the item transfer when an ordinary trainer or wild opponent uses these moves on Gen3. Preserve Core’s two-way transfer and handle link and facility battles separately.

[どろぼう](https://wiki.pokemonwiki.com/wiki/どろぼう) 739286 gives the change for wild opponents. The [Emerald opponent check](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L2738-L2780) also covers ordinary trainers. The [source notes](sources.md#held-item-ownership) distinguish these from link battles. All 104 shared ownership checks passed on Core and on original Crystal. A failed attack and an occupied slot have separate controls.

The [capture tests](../tests/battles/ownership/capture.rs) follow both items through battle exit. “Player” means the original lead. “Catch” means the captured Snorlax, read from the party or decoded from storage. Neither stack in the Bag changes. The same Thief transfer is expected in Generation II and passes on Core, PC16 and original Crystal for direct party additions.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Opponent. Opponent uses Thief. Metal Coat and an empty slot. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::an_empty_slot_permits_theft::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Pink Bow and an empty slot. | Opponent holds NO_ITEM. | Opponent holds PINK_BOW. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_pink_bow_is_removable::opponent --> <!-- observed PINK_BOW, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Metal Coat holder faints. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::metal_coat_on_a_knockout::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Metal Coat holder survives. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::metal_coat_on_a_survivor::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. User at 70 HP takes aim at Metal Coat. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_metal_coat_does_not_heal::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. BrightPowder does not cause a miss. | Opponent holds NO_ITEM. | Opponent holds BRIGHTPOWDER. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::brightpowder_on_a_hit::opponent --> <!-- observed BRIGHTPOWDER, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Berry holder hit. | Opponent ends at 70 HP. | Opponent ends at 80 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_berry_heals_the_new_holder::opponent --> <!-- observed 80, expected 70 --> |
| Gen3. Opponent. Opponent uses Thief. Leftovers holder hit. | Opponent ends at 70 HP. | Opponent ends at 80 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::leftovers_heal_the_new_holder::opponent --> <!-- observed 80, expected 70 --> |
| Gen3. Opponent. Opponent uses Thief. Hit brings the player into Berry range. | Player heals to 51 HP. | Player stays at 41 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::an_empty_slot_intercepts_the_berry::opponent --> <!-- observed 41, expected 51 --> |
| Gen3. Opponent. Opponent uses Thief. Attacks first at 87 of 175 HP. | 87 HP. | 97 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_berry_at_half_moving_first::opponent --> <!-- observed 97, expected 87 --> |
| Gen3. Opponent. Opponent uses Thief. Attacks first at 88 of 175 HP. | Opponent holds NO_ITEM. | Opponent holds BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_berry_above_half_moving_first::opponent --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Attacks last at 87 of 175 HP. | 87 HP. | 97 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_berry_at_half_moving_last::opponent --> <!-- observed 97, expected 87 --> |
| Gen3. Opponent. Opponent uses Thief. Attacks last at 88 of 175 HP. | Opponent holds NO_ITEM. | Opponent holds BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_berry_above_half_moving_last::opponent --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Berry holder replies with Seismic Toss against 50 HP. | Opponent holds NO_ITEM. | Opponent holds BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_berry_before_seismic_toss_at_50::opponent --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Berry holder replies with Seismic Toss against 51 HP. | 1 HP. | 11 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_berry_before_seismic_toss_at_51::opponent --> <!-- observed 11, expected 1 --> |
| Gen3. Opponent. Opponent uses Thief. Metal Coat holder replies with Seismic Toss against 50 HP. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_metal_coat_before_seismic_toss_at_50::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Metal Coat holder replies with Seismic Toss against 51 HP. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::thief::a_metal_coat_before_seismic_toss_at_51::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Trainer and Metal Coat. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::wild::thief_empty_trainer_slot::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Wild attacker and Metal Coat. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::wild::thief_empty_wild_slot::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Wild attacker and Berry. | Opponent holds NO_ITEM. | Opponent holds BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::wild::thief_wild_berry::opponent --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Direct hit at level 25. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::substitute::thief_hits_directly_at_level_25::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. Direct hit at level 100. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::substitute::thief_hits_directly_at_level_100::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. User has a substitute. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::substitute::thief_can_steal_behind_its_own_substitute::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. The attacker switches out. | Attacker’s party record has NO_ITEM. | Attacker’s party record has METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::retention::thief_user_returns_after_an_open_slot_attempt::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Thief. The target switches out. | Attacker’s party record has NO_ITEM. | Attacker’s party record has METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::retention::thief_target_returns_after_an_open_slot_attempt::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Run after a wild opponent uses Thief. | Player’s party keeps METAL_COAT. | Player’s party has NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::retention::escape_after_facing_thief_with_an_open_slot --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Gen3. Opponent. Opponent uses Covet. Metal Coat and an empty slot. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::an_empty_slot_permits_theft::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Pink Bow and an empty slot. | Opponent holds NO_ITEM. | Opponent holds PINK_BOW. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_pink_bow_is_removable::opponent --> <!-- observed PINK_BOW, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Metal Coat holder faints. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::metal_coat_on_a_knockout::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Metal Coat holder survives. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::metal_coat_on_a_survivor::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. User at 70 HP takes aim at Metal Coat. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_metal_coat_does_not_heal::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. BrightPowder does not cause a miss. | Opponent holds NO_ITEM. | Opponent holds BRIGHTPOWDER. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::brightpowder_on_a_hit::opponent --> <!-- observed BRIGHTPOWDER, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Normal target, no type immunity. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::normal_types_can_be_hit::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Berry holder hit. | Opponent ends at 70 HP. | Opponent ends at 80 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_berry_heals_the_new_holder::opponent --> <!-- observed 80, expected 70 --> |
| Gen3. Opponent. Opponent uses Covet. Leftovers holder hit. | Opponent ends at 70 HP. | Opponent ends at 80 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::leftovers_heal_the_new_holder::opponent --> <!-- observed 80, expected 70 --> |
| Gen3. Opponent. Opponent uses Covet. Hit brings the player into Berry range. | Player heals to 45 HP. | Player stays at 35 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::an_empty_slot_intercepts_the_berry::opponent --> <!-- observed 35, expected 45 --> |
| Gen3. Opponent. Opponent uses Covet. Attacks first at 87 of 175 HP. | 87 HP. | 97 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_berry_at_half_moving_first::opponent --> <!-- observed 97, expected 87 --> |
| Gen3. Opponent. Opponent uses Covet. Attacks first at 88 of 175 HP. | Opponent holds NO_ITEM. | Opponent holds BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_berry_above_half_moving_first::opponent --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Attacks last at 87 of 175 HP. | 87 HP. | 97 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_berry_at_half_moving_last::opponent --> <!-- observed 97, expected 87 --> |
| Gen3. Opponent. Opponent uses Covet. Attacks last at 88 of 175 HP. | Opponent holds NO_ITEM. | Opponent holds BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_berry_above_half_moving_last::opponent --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Berry holder replies with Seismic Toss against 50 HP. | Opponent holds NO_ITEM. | Opponent holds BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_berry_before_seismic_toss_at_50::opponent --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Berry holder replies with Seismic Toss against 51 HP. | 1 HP. | 11 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_berry_before_seismic_toss_at_51::opponent --> <!-- observed 11, expected 1 --> |
| Gen3. Opponent. Opponent uses Covet. Metal Coat holder replies with Seismic Toss against 50 HP. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_metal_coat_before_seismic_toss_at_50::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Metal Coat holder replies with Seismic Toss against 51 HP. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::covet::a_metal_coat_before_seismic_toss_at_51::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Trainer and Metal Coat. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::wild::covet_empty_trainer_slot::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Wild attacker and Metal Coat. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::wild::covet_empty_wild_slot::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Wild attacker and Berry. | Opponent holds NO_ITEM. | Opponent holds BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::wild::covet_wild_berry::opponent --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Direct hit at level 25. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::substitute::covet_hits_directly_at_level_25::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. Direct hit at level 100. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::substitute::covet_hits_directly_at_level_100::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. User has a substitute. | Opponent holds NO_ITEM. | Opponent holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::substitute::covet_can_steal_behind_its_own_substitute::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. The attacker switches out. | Attacker’s party record has NO_ITEM. | Attacker’s party record has METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::retention::covet_user_returns_after_an_open_slot_attempt::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Opponent. Opponent uses Covet. The target switches out. | Attacker’s party record has NO_ITEM. | Attacker’s party record has METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::retention::covet_target_returns_after_an_open_slot_attempt::opponent --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Run after a wild opponent uses Covet. | Player’s party keeps METAL_COAT. | Player’s party has NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::retention::escape_after_facing_covet_with_an_open_slot --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Box 1, slot 1. Empty-handed wild Covet user against Berry. | Player Berry, catch empty. | Player empty, catch Berry. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_wild_covet_with_an_empty_slot_and_berry --> <!-- observed (NO_ITEM, BERRY), expected (BERRY, NO_ITEM) --> |
| Box 1, slot 1. Empty-handed wild Covet user against Metal Coat. | Player Metal Coat, catch empty. | Player empty, catch Metal Coat. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_wild_covet_with_an_empty_slot_and_metal_coat --> <!-- observed (NO_ITEM, METAL_COAT), expected (METAL_COAT, NO_ITEM) --> |
| Box 1, slot 1. Empty-handed wild Thief user against Berry. | Player Berry, catch empty. | Player empty, catch Berry. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_wild_thief_with_an_empty_slot_and_berry --> <!-- observed (NO_ITEM, BERRY), expected (BERRY, NO_ITEM) --> |
| Box 1, slot 1. Empty-handed wild Thief user against Metal Coat. | Player Metal Coat, catch empty. | Player empty, catch Metal Coat. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_wild_thief_with_an_empty_slot_and_metal_coat --> <!-- observed (NO_ITEM, METAL_COAT), expected (METAL_COAT, NO_ITEM) --> |
| Party slot 6. Empty-handed wild Covet user against Berry. | Player Berry, catch empty. | Player empty, catch Berry. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_wild_covet_with_an_empty_slot_and_berry --> <!-- observed (NO_ITEM, BERRY), expected (BERRY, NO_ITEM) --> |
| Party slot 6. Empty-handed wild Covet user against Metal Coat. | Player Metal Coat, catch empty. | Player empty, catch Metal Coat. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_wild_covet_with_an_empty_slot_and_metal_coat --> <!-- observed (NO_ITEM, METAL_COAT), expected (METAL_COAT, NO_ITEM) --> |
| Party slot 6. Empty-handed wild Thief user against Berry. | Player Berry, catch empty. | Player empty, catch Berry. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_wild_thief_with_an_empty_slot_and_berry --> <!-- observed (NO_ITEM, BERRY), expected (BERRY, NO_ITEM) --> |
| Party slot 6. Empty-handed wild Thief user against Metal Coat. | Player Metal Coat, catch empty. | Player empty, catch Metal Coat. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_wild_thief_with_an_empty_slot_and_metal_coat --> <!-- observed (NO_ITEM, METAL_COAT), expected (METAL_COAT, NO_ITEM) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Give the same wild opponent an Everstone before running. | The player still has Metal Coat after escape. |
| Give the trainer’s attacker an Everstone. | The item stays with the target, even after recall. A damaged Berry holder can heal. |
| Change only the BrightPowder roll from 0 to 255. | The move misses and the target keeps BrightPowder. |
| Put up Substitute before the same hit at level 25 or 100. | The target keeps Metal Coat whether the substitute survives or breaks. |
| Use Thief or Covet from the player’s side with an empty slot. | The player can take the wild or trainer item. |
| Give the wild Thief or Covet user a Pink Bow before it attacks. | Neither item changes owner, including after capture. |

## Trick exchanges and received items

**Cause.** The [Trick row](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L307) still uses the zero-power normal hit from the [initial Gen3 moves](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/32752d3d0e80a316698256bb04db9e31ecf1550a). Neither party receives the other item.

**Possible correction.** Exchange the eligible items in battle and in the party. Report success even for identical items. Check immediate status cures and turn-end HP recovery at their respective times.

CSE’s [Trick description](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/descriptions.asm#L1451-L1453) specifies an exchange. See [トリック](https://wiki.pokemonwiki.com/wiki/トリック) 739283 and the [Gen III eligibility checks](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L9189-L9243). The tests check PP and both holders, then use a second action or escape to distinguish immediate effects from persistence. The unchanged inventory on a blocked attempt establishes a control only.

The [capture tests](../tests/battles/ownership/capture.rs) check both holders after the wild encounter ends. [Trick](https://wiki.pokemonwiki.com/wiki/トリック) 739283 specifically describes getting a transferred item back by catching the recipient. The Bag counts do not change.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Trade Metal Coat for Pink Bow. | User holds PINK_BOW. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::exchanges_metal_coat_for_pink_bow::player --> <!-- observed METAL_COAT, expected PINK_BOW --> |
| Gen3. Player. Take Pink Bow. | User holds PINK_BOW. | User holds NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::takes_the_only_item::player --> <!-- observed NO_ITEM, expected PINK_BOW --> |
| Gen3. Player. Give Metal Coat. | User holds NO_ITEM. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::gives_the_only_item::player --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Player. Trade Metal Coat for a wild Pink Bow. | User holds PINK_BOW. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::wild_exchange::player --> <!-- observed METAL_COAT, expected PINK_BOW --> |
| Gen3. Player. Take a wild Pink Bow. | User holds PINK_BOW. | User holds NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::wild_take::player --> <!-- observed NO_ITEM, expected PINK_BOW --> |
| Gen3. Player. Give Metal Coat to the wild target. | User holds NO_ITEM. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::wild_give::player --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Player. Exchange after both use Splash. | User holds PINK_BOW. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::without_a_substitute::player --> <!-- observed METAL_COAT, expected PINK_BOW --> |
| Gen3. Player. Exchange from behind a substitute. | User holds PINK_BOW. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::from_behind_a_substitute::player --> <!-- observed METAL_COAT, expected PINK_BOW --> |
| Gen3. Player. Give Everstone for Metal Coat at half HP. | User holds METAL_COAT. | User holds EVERSTONE. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::a_received_everstone_cannot_heal::player --> <!-- observed EVERSTONE, expected METAL_COAT --> |
| Gen3. Player. Give Ice Berry to a poisoned target. | User holds NO_ITEM. | User holds ICE_BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::ice_berry_cannot_cure_poison::player --> <!-- observed ICE_BERRY, expected NO_ITEM --> |
| Gen3. Player. Give Ice Berry to a sleeping target. | User holds NO_ITEM. | User holds ICE_BERRY. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::ice_berry_cannot_wake_the_recipient::player --> <!-- observed ICE_BERRY, expected NO_ITEM --> |
| Gen3. Player. Exchange identical Metal Coats. | Feedback distinct from two empty slots is `true`. | Feedback distinct from two empty slots is `false`. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::matching_coats_can_be_swapped::player --> <!-- observed false, expected true --> |
| Gen3. Player. Give Berry at 65 of 130 HP. | Target ends at 75 HP. | Target ends at 65 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::a_received_berry_heals_at_half::player --> <!-- observed 65, expected 75 --> |
| Gen3. Player. Give Mint Berry before Curse. | Recipient before Curse is `Healthy`. | Recipient before Curse is `Sleep(3)`. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::mint_wakes_the_recipient_for_curse::player --> <!-- observed Sleep(3), expected Healthy --> |
| Gen3. Player. Give Ice Berry before Curse. | Recipient before Curse is `Healthy`. | Recipient before Curse is `Burn`. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::ice_berry_cures_a_burn::player --> <!-- observed Burn, expected Healthy --> |
| Gen3. Player. Take Berry at 87 HP, moving first. | User ends at 97 HP. | User ends at 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::taking_a_berry_at_half_moving_first::player --> <!-- observed 87, expected 97 --> |
| Gen3. Player. Take Berry at 88 HP, moving first. | User holds BERRY. | User holds NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::taking_a_berry_above_half_moving_first::player --> <!-- observed NO_ITEM, expected BERRY --> |
| Gen3. Player. Take Berry at 87 HP, moving last. | User ends at 97 HP. | User ends at 87 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::taking_a_berry_at_half_moving_last::player --> <!-- observed 87, expected 97 --> |
| Gen3. Player. Take Berry at 88 HP, moving last. | User holds BERRY. | User holds NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::taking_a_berry_above_half_moving_last::player --> <!-- observed NO_ITEM, expected BERRY --> |
| Gen3. Player. Give Berry before Belly Drum at 117 HP. | Snorlax ends at 127 HP. | Snorlax ends at 117 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::berry_before_belly_drum_at_117::player --> <!-- observed 117, expected 127 --> |
| Gen3. Player. Give Berry before Belly Drum at 118 HP. | Snorlax ends at 11 HP. | Snorlax ends at 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::berry_before_belly_drum_at_118::player --> <!-- observed 1, expected 11 --> |
| Gen3. Player. Give Gold Berry before Belly Drum at 117 HP. | Snorlax ends at 147 HP. | Snorlax ends at 117 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::gold_berry_before_belly_drum_at_117::player --> <!-- observed 117, expected 147 --> |
| Gen3. Player. Give Gold Berry before Belly Drum at 118 HP. | Snorlax ends at 31 HP. | Snorlax ends at 1 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::gold_berry_before_belly_drum_at_118::player --> <!-- observed 1, expected 31 --> |
| Gen3. Player. Give Metal Coat before Belly Drum at 117 HP. | User holds NO_ITEM. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::metal_coat_before_belly_drum_at_117::player --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Player. Give Metal Coat before Belly Drum at 118 HP. | User holds NO_ITEM. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::metal_coat_before_belly_drum_at_118::player --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Escape after a wild exchange, user active. | Party record has PINK_BOW. | Party record has METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::escape_active_after_swap --> <!-- observed METAL_COAT, expected PINK_BOW --> |
| Gen3. Escape after a wild gift, user active. | Party record has NO_ITEM. | Party record has METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::escape_active_after_gift --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Escape after a wild exchange, user benched. | Party record has PINK_BOW. | Party record has METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::escape_benched_after_swap --> <!-- observed METAL_COAT, expected PINK_BOW --> |
| Gen3. Escape after a wild gift, user benched. | Party record has NO_ITEM. | Party record has METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::trick::escape_benched_after_gift --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Box 1, slot 1. Player uses Trick to exchange Pink Bow for Berry. | Player and catch hold Berry, Pink Bow. | Player and catch hold Pink Bow, Berry. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_trick_exchanges_items_with_berry --> <!-- observed (PINK_BOW, BERRY), expected (BERRY, PINK_BOW) --> |
| Box 1, slot 1. Player uses Trick to exchange Pink Bow for Metal Coat. | Player and catch hold Metal Coat, Pink Bow. | Player and catch hold Pink Bow, Metal Coat. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_trick_exchanges_items_with_metal_coat --> <!-- observed (PINK_BOW, METAL_COAT), expected (METAL_COAT, PINK_BOW) --> |
| Box 1, slot 1. Player uses Trick to give Berry. | Player empty, catch Berry. | Player Berry, catch empty. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_trick_gives_the_berry --> <!-- observed (BERRY, NO_ITEM), expected (NO_ITEM, BERRY) --> |
| Box 1, slot 1. Player uses Trick to give Metal Coat. | Player empty, catch Metal Coat. | Player Metal Coat, catch empty. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_trick_gives_the_metal_coat --> <!-- observed (METAL_COAT, NO_ITEM), expected (NO_ITEM, METAL_COAT) --> |
| Box 1, slot 1. Player uses Trick to take Berry. | Player Berry, catch empty. | Player empty, catch Berry. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_trick_takes_the_berry --> <!-- observed (NO_ITEM, BERRY), expected (BERRY, NO_ITEM) --> |
| Box 1, slot 1. Player uses Trick to take Metal Coat. | Player Metal Coat, catch empty. | Player empty, catch Metal Coat. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_trick_takes_the_metal_coat --> <!-- observed (NO_ITEM, METAL_COAT), expected (METAL_COAT, NO_ITEM) --> |
| Party slot 6. Player uses Trick to exchange Pink Bow for Berry. | Player and catch hold Berry, Pink Bow. | Player and catch hold Pink Bow, Berry. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_trick_exchanges_items_with_berry --> <!-- observed (PINK_BOW, BERRY), expected (BERRY, PINK_BOW) --> |
| Party slot 6. Player uses Trick to exchange Pink Bow for Metal Coat. | Player and catch hold Metal Coat, Pink Bow. | Player and catch hold Pink Bow, Metal Coat. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_trick_exchanges_items_with_metal_coat --> <!-- observed (PINK_BOW, METAL_COAT), expected (METAL_COAT, PINK_BOW) --> |
| Party slot 6. Player uses Trick to give Berry. | Player empty, catch Berry. | Player Berry, catch empty. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_trick_gives_the_berry --> <!-- observed (BERRY, NO_ITEM), expected (NO_ITEM, BERRY) --> |
| Party slot 6. Player uses Trick to give Metal Coat. | Player empty, catch Metal Coat. | Player Metal Coat, catch empty. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_trick_gives_the_metal_coat --> <!-- observed (METAL_COAT, NO_ITEM), expected (NO_ITEM, METAL_COAT) --> |
| Party slot 6. Player uses Trick to take Berry. | Player Berry, catch empty. | Player empty, catch Berry. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_trick_takes_the_berry --> <!-- observed (NO_ITEM, BERRY), expected (BERRY, NO_ITEM) --> |
| Party slot 6. Player uses Trick to take Metal Coat. | Player Metal Coat, catch empty. | Player empty, catch Metal Coat. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_trick_takes_the_metal_coat --> <!-- observed (NO_ITEM, METAL_COAT), expected (METAL_COAT, NO_ITEM) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Give Mail to either side of the exchange. | The original holders keep their items. |
| Use the same turn after the target makes a substitute. | No exchange takes place and the substitute is intact. |
| Have the wild opponent attempt the same trade, gift or theft. | Neither item changes hands. |
| Compare two copies of Flower Mail with two empty slots. | Both attempts give the same feedback. |
| Run after an attempt to trade for wild Mail. | The active or benched user retains Metal Coat. |
| Make the wild Pokémon use Trick in the same encounter. | The player and wild Pokémon keep their items. |

## Recycle after a held item is consumed

**Cause.** The [Recycle row](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L314) uses the zero-power normal hit from the [initial Gen3 moves](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/32752d3d0e80a316698256bb04db9e31ecf1550a). Consuming the item clears its slot and Recycle never restores it.

**Possible correction.** Remember the last item consumed at each battle position. Restore it only into a free slot, clear the stored use and let normal item checks run again.

CSE’s [Recycle description](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/descriptions.asm#L1479-L1481) promises another use. [リサイクル](https://wiki.pokemonwiki.com/wiki/リサイクル) 691377 specifies battle position in Generations III and IV. [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L9808-L9825) indexes the saved item by battler. The fixture verifies consumption before Recycle and checks both holders after it.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Use Berry at 65 of 130 HP, then Recycle. | BERRY. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::a_used_berry_returns::player --> <!-- observed NO_ITEM, expected BERRY --> |
| Gen3. Opponent. Use Berry at 65 of 130 HP, then Recycle. | BERRY. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::a_used_berry_returns::opponent --> <!-- observed NO_ITEM, expected BERRY --> |
| Gen3. Player. Use Berry Juice at 65 of 130 HP, then Recycle. | BERRY_JUICE. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::used_berry_juice_returns::player --> <!-- observed NO_ITEM, expected BERRY_JUICE --> |
| Gen3. Opponent. Use Berry Juice at 65 of 130 HP, then Recycle. | BERRY_JUICE. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::used_berry_juice_returns::opponent --> <!-- observed NO_ITEM, expected BERRY_JUICE --> |
| Gen3. Player. Use Gold Berry at 65 of 130 HP, then Recycle. | GOLD_BERRY. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::a_used_gold_berry_returns::player --> <!-- observed NO_ITEM, expected GOLD_BERRY --> |
| Gen3. Opponent. Use Gold Berry at 65 of 130 HP, then Recycle. | GOLD_BERRY. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::a_used_gold_berry_returns::opponent --> <!-- observed NO_ITEM, expected GOLD_BERRY --> |
| Gen3. Player. Berry brings the user to exactly half HP. Recycle it. | 75 HP. | 65 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::a_returned_berry_can_be_eaten_again::player --> <!-- observed 65, expected 75 --> |
| Gen3. Opponent. Berry brings the user to exactly half HP. Recycle it. | 75 HP. | 65 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::a_returned_berry_can_be_eaten_again::opponent --> <!-- observed 65, expected 75 --> |
| Gen3. Player. Berry Juice brings the user to exactly half HP. Recycle it. | 85 HP. | 65 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::returned_berry_juice_can_be_consumed_again::player --> <!-- observed 65, expected 85 --> |
| Gen3. Opponent. Berry Juice brings the user to exactly half HP. Recycle it. | 85 HP. | 65 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::returned_berry_juice_can_be_consumed_again::opponent --> <!-- observed 65, expected 85 --> |
| Gen3. Player. Gold Berry brings the user to exactly half HP. Recycle it. | 95 HP. | 65 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::a_returned_gold_berry_can_be_eaten_again::player --> <!-- observed 65, expected 95 --> |
| Gen3. Opponent. Gold Berry brings the user to exactly half HP. Recycle it. | 95 HP. | 65 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::a_returned_gold_berry_can_be_eaten_again::opponent --> <!-- observed 65, expected 95 --> |
| Gen3. Player. Switch after consuming Berry. Recycle from the same position. | BERRY. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::the_next_occupant_recovers_the_berry::player --> <!-- observed NO_ITEM, expected BERRY --> |
| Gen3. Opponent. Switch after consuming Berry. Recycle from the same position. | BERRY. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::the_next_occupant_recovers_the_berry::opponent --> <!-- observed NO_ITEM, expected BERRY --> |
| Gen3. Player. Switch after consuming Gold Berry. Recycle from the same position. | GOLD_BERRY. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::the_next_occupant_recovers_the_gold_berry::player --> <!-- observed NO_ITEM, expected GOLD_BERRY --> |
| Gen3. Opponent. Switch after consuming Gold Berry. Recycle from the same position. | GOLD_BERRY. | NO_ITEM. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::recycle::the_next_occupant_recovers_the_gold_berry::opponent --> <!-- observed NO_ITEM, expected GOLD_BERRY --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove the initial Berry. | The user has nothing to reclaim. |
| Leave the position to a member already holding Everstone. | The incoming member keeps Everstone. |
| Only the other side eats a Berry. | The user cannot recover that Berry. |

## Knock Off and held effects

**Cause.** The [Knock Off row](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L318) is a regular 20-power hit. A comment in the [initial Gen3 moves](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/32752d3d0e80a316698256bb04db9e31ecf1550a) names the missing effect. Berry and Leftovers still activate, and Metal Coat is still available to steal.

**Possible correction.** Disable the item for that party member until battle exit, including after recall. Preserve the party record and prevent a suppressed item from being stolen.

The [CSE description](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/descriptions.asm#L1495-L1497) specifies preventing use. [はたきおとす](https://wiki.pokemonwiki.com/wiki/はたきおとす) 739284 and [はたきおとす (状態変化)](https://wiki.pokemonwiki.com/wiki/はたきおとす_(状態変化)) 614513 distinguish suppression in Generations III and IV from later item removal. The tests check actual healing and transfers so a flag can implement the effect.

The [capture tests](../tests/battles/ownership/capture.rs) distinguish temporary suppression from permanent loss. The section of [Knock Off](https://wiki.pokemonwiki.com/wiki/はたきおとす) 739284 about losing an item on capture starts with Generation V. In Generation III [the item remains in the party record](https://bulbapedia.bulbagarden.net/wiki/Knock_Off#Generations_III_and_IV). Compare [Emerald’s battle-only suppression](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L2878-L2886) and [handoff of the party record](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L10055-L10058). A Snorlax at 80 HP survives the hit below the Berry threshold. Only an unsuppressed Berry can be consumed.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Berry holder starts at 66 HP. | 52 HP. | 62 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::stops_the_berry_before_recovery::player --> <!-- observed 62, expected 52 --> |
| Gen3. Opponent. Berry holder starts at 66 HP. | 52 HP. | 62 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::stops_the_berry_before_recovery::opponent --> <!-- observed 62, expected 52 --> |
| Gen3. Player. Leftovers holder starts at 110 HP. | 96 HP. | 104 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::stops_leftovers_on_the_hit_turn::player --> <!-- observed 104, expected 96 --> |
| Gen3. Opponent. Leftovers holder starts at 110 HP. | 96 HP. | 104 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::stops_leftovers_on_the_hit_turn::opponent --> <!-- observed 104, expected 96 --> |
| Gen3. Player. Level 30 hits the Leftovers holder directly. | 124 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::a_direct_hit_at_level_30::player --> <!-- observed 130, expected 124 --> |
| Gen3. Opponent. Level 30 hits the Leftovers holder directly. | 124 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::a_direct_hit_at_level_30::opponent --> <!-- observed 130, expected 124 --> |
| Gen3. Player. Level 100 hits the Leftovers holder directly. | 82 HP. | 90 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::a_direct_hit_at_level_100::player --> <!-- observed 90, expected 82 --> |
| Gen3. Opponent. Level 100 hits the Leftovers holder directly. | 82 HP. | 90 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::a_direct_hit_at_level_100::opponent --> <!-- observed 90, expected 82 --> |
| Gen3. Player. Wait a turn after the hit. | 89 HP. | 97 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::suppression_survives_an_idle_turn::player --> <!-- observed 97, expected 89 --> |
| Gen3. Opponent. Wait a turn after the hit. | 89 HP. | 97 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::suppression_survives_an_idle_turn::opponent --> <!-- observed 97, expected 89 --> |
| Gen3. Player. Recall and return the holder, then wait a turn. | 97 HP. | 105 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::suppression_survives_a_switch::player --> <!-- observed 105, expected 97 --> |
| Gen3. Opponent. Recall and return the holder, then wait a turn. | 97 HP. | 105 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::suppression_survives_a_switch::opponent --> <!-- observed 105, expected 97 --> |
| Gen3. Follow Knock Off with Thief. | User holds NO_ITEM. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::suppression_blocks_thief --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Gen3. Follow Knock Off with Covet. | User holds NO_ITEM. | User holds METAL_COAT. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::knock_off::suppression_blocks_covet --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Box 1, slot 1. Knock Off hits a low-HP Snorlax before capture. | Snorlax still holds the Berry. | Snorlax has no held item. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::box_low_hp_after_knock_off --> <!-- observed NO_ITEM, expected BERRY --> |
| Party slot 6. Knock Off hits a low-HP Snorlax before capture. | Snorlax still holds the Berry. | Snorlax has no held item. | [Gen3 a7d64730][game-a7d64730] <!-- test ownership::capture::party_low_hp_after_knock_off --> <!-- observed NO_ITEM, expected BERRY --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Put up Substitute before the level 30 or 100 hit. | Leftovers restores 8 HP after either hit. |
| Use Pound with the same held item. | Berry restores 10 HP or Leftovers restores 8 HP, including after return for Leftovers. |
| Use Pound before Thief or Covet. | The player can take Metal Coat. |
| Change only the target’s item to Mail. | Thief and Covet leave it in place. |
| Use Pound at 80 HP or keep the target above half after Knock Off. | Pound allows the Berry to heal and consumes it. Above half HP both the party and the box retain the Berry. |

## Thick Club and Light Ball below the stat cap

**Cause.** [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L2815-L2859) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2721-L2765) compare the high byte of the doubled stat with 3, then check its low byte against 231 even when the high byte was smaller. The [overflow correction](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/4266c4f81b4a84b2b085fda0e74d358ca3c01da5) introduced this comparison. For example, 116 doubled is `$00e8`. The low byte exceeds `$e7` and triggers the cap at `$03e7`. The same mistake affects stats of 116–127, 244–255 and 372–383 before doubling.

**Possible correction.** Return the doubled stat if its high byte is less than 3. Check the low byte only on equality. Keep the 999 limit when the full value exceeds it.

**Crystal.** Introduced in CSE. The [original multiplier](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/effect_commands.asm#L2736-L2774) passes all 34 Core failures here. Original Crystal [could overflow at high stats](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/docs/bugs_and_glitches.md#L174-L193). Keep the CSE cap in the 500 and 512 controls. Original Crystal deals 136 and 148 HP in those controls against CSE’s intended 135 and 139. The comparison records all eight original-only differences. <!-- crystal passes -->

[Stat cap tests](../tests/battles/items/stat_cap.rs) use maximum noncritical damage against a level 100 Mew. Change only the held item at each input. [Item and stage sources](sources.md#transform-and-species-specific-items) explain the expected calculation.

**Local experiment.** In separate builds of the two pinned games, insert `ret nz` immediately after `jr c, .cap` in `DoubleStatIfSpeciesHoldingItem`. The same executables passed 114 of 148 checks per original build and all 148 per experimental build. The report and CI use the unmodified games.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Player. Pikachu at 116 before Light Ball. Water Gun. | 30 HP. | 125 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_116_light_ball::player --> <!-- observed 125, expected 30 --> |
| Core. Opponent. Pikachu at 116 before Light Ball. Water Gun. | 30 HP. | 125 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_116_light_ball::opponent --> <!-- observed 125, expected 30 --> |
| Gen3. Player. Pikachu at 116 before Light Ball. Water Gun. | 30 HP. | 123 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_116_light_ball::player --> <!-- observed 123, expected 30 --> |
| Gen3. Opponent. Pikachu at 116 before Light Ball. Water Gun. | 30 HP. | 123 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_116_light_ball::opponent --> <!-- observed 123, expected 30 --> |
| Core. Player. Pikachu at 120 before Light Ball. Water Gun. | 32 HP. | 129 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_120_light_ball::player --> <!-- observed 129, expected 32 --> |
| Core. Opponent. Pikachu at 120 before Light Ball. Water Gun. | 32 HP. | 129 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_120_light_ball::opponent --> <!-- observed 129, expected 32 --> |
| Gen3. Player. Pikachu at 120 before Light Ball. Water Gun. | 32 HP. | 126 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_120_light_ball::player --> <!-- observed 126, expected 32 --> |
| Gen3. Opponent. Pikachu at 120 before Light Ball. Water Gun. | 32 HP. | 126 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_120_light_ball::opponent --> <!-- observed 126, expected 32 --> |
| Core. Player. Pikachu at 127 before Light Ball. Water Gun. | 35 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_127_light_ball::player --> <!-- observed 135, expected 35 --> |
| Core. Opponent. Pikachu at 127 before Light Ball. Water Gun. | 35 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_127_light_ball::opponent --> <!-- observed 135, expected 35 --> |
| Gen3. Player. Pikachu at 127 before Light Ball. Water Gun. | 35 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_127_light_ball::player --> <!-- observed 133, expected 35 --> |
| Gen3. Opponent. Pikachu at 127 before Light Ball. Water Gun. | 35 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_127_light_ball::opponent --> <!-- observed 133, expected 35 --> |
| Core. Player. Pikachu at 244 before Light Ball. Water Gun. | 65 HP. | 132 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_244_light_ball::player --> <!-- observed 132, expected 65 --> |
| Core. Opponent. Pikachu at 244 before Light Ball. Water Gun. | 65 HP. | 132 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_244_light_ball::opponent --> <!-- observed 132, expected 65 --> |
| Gen3. Player. Pikachu at 244 before Light Ball. Water Gun. | 64 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_244_light_ball::player --> <!-- observed 130, expected 64 --> |
| Gen3. Opponent. Pikachu at 244 before Light Ball. Water Gun. | 64 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_244_light_ball::opponent --> <!-- observed 130, expected 64 --> |
| Core. Player. Pikachu at 254 before Light Ball. Water Gun. | 70 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_254_light_ball::player --> <!-- observed 135, expected 70 --> |
| Core. Opponent. Pikachu at 254 before Light Ball. Water Gun. | 70 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_254_light_ball::opponent --> <!-- observed 135, expected 70 --> |
| Gen3. Player. Pikachu at 254 before Light Ball. Water Gun. | 69 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_254_light_ball::player --> <!-- observed 133, expected 69 --> |
| Gen3. Opponent. Pikachu at 254 before Light Ball. Water Gun. | 69 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_254_light_ball::opponent --> <!-- observed 133, expected 69 --> |
| Core. Player. Pikachu at 372 before Light Ball. Water Gun. | 99 HP. | 132 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_372_light_ball::player --> <!-- observed 132, expected 99 --> |
| Core. Opponent. Pikachu at 372 before Light Ball. Water Gun. | 99 HP. | 132 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_372_light_ball::opponent --> <!-- observed 132, expected 99 --> |
| Gen3. Player. Pikachu at 372 before Light Ball. Water Gun. | 97 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_372_light_ball::player --> <!-- observed 130, expected 97 --> |
| Gen3. Opponent. Pikachu at 372 before Light Ball. Water Gun. | 97 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_372_light_ball::opponent --> <!-- observed 130, expected 97 --> |
| Core. Player. Pikachu at 381 before Light Ball. Water Gun. | 104 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_381_light_ball::player --> <!-- observed 135, expected 104 --> |
| Core. Opponent. Pikachu at 381 before Light Ball. Water Gun. | 104 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::pikachu_at_381_light_ball::opponent --> <!-- observed 135, expected 104 --> |
| Gen3. Player. Pikachu at 381 before Light Ball. Water Gun. | 102 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_381_light_ball::player --> <!-- observed 133, expected 102 --> |
| Gen3. Opponent. Pikachu at 381 before Light Ball. Water Gun. | 102 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::pikachu_at_381_light_ball::opponent --> <!-- observed 133, expected 102 --> |
| Core. Player. Cubone at 116 before Thick Club. Pound. | 30 HP. | 125 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_116_thick_club::player --> <!-- observed 125, expected 30 --> |
| Core. Opponent. Cubone at 116 before Thick Club. Pound. | 30 HP. | 125 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_116_thick_club::opponent --> <!-- observed 125, expected 30 --> |
| Gen3. Player. Cubone at 116 before Thick Club. Pound. | 30 HP. | 123 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_116_thick_club::player --> <!-- observed 123, expected 30 --> |
| Gen3. Opponent. Cubone at 116 before Thick Club. Pound. | 30 HP. | 123 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_116_thick_club::opponent --> <!-- observed 123, expected 30 --> |
| Core. Player. Cubone at 120 before Thick Club. Pound. | 32 HP. | 129 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_120_thick_club::player --> <!-- observed 129, expected 32 --> |
| Core. Opponent. Cubone at 120 before Thick Club. Pound. | 32 HP. | 129 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_120_thick_club::opponent --> <!-- observed 129, expected 32 --> |
| Gen3. Player. Cubone at 120 before Thick Club. Pound. | 32 HP. | 126 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_120_thick_club::player --> <!-- observed 126, expected 32 --> |
| Gen3. Opponent. Cubone at 120 before Thick Club. Pound. | 32 HP. | 126 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_120_thick_club::opponent --> <!-- observed 126, expected 32 --> |
| Core. Player. Cubone at 127 before Thick Club. Pound. | 35 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_127_thick_club::player --> <!-- observed 135, expected 35 --> |
| Core. Opponent. Cubone at 127 before Thick Club. Pound. | 35 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_127_thick_club::opponent --> <!-- observed 135, expected 35 --> |
| Gen3. Player. Cubone at 127 before Thick Club. Pound. | 35 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_127_thick_club::player --> <!-- observed 133, expected 35 --> |
| Gen3. Opponent. Cubone at 127 before Thick Club. Pound. | 35 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_127_thick_club::opponent --> <!-- observed 133, expected 35 --> |
| Core. Player. Cubone at 244 before Thick Club. Pound. | 65 HP. | 132 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_244_thick_club::player --> <!-- observed 132, expected 65 --> |
| Core. Opponent. Cubone at 244 before Thick Club. Pound. | 65 HP. | 132 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_244_thick_club::opponent --> <!-- observed 132, expected 65 --> |
| Gen3. Player. Cubone at 244 before Thick Club. Pound. | 64 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_244_thick_club::player --> <!-- observed 130, expected 64 --> |
| Gen3. Opponent. Cubone at 244 before Thick Club. Pound. | 64 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_244_thick_club::opponent --> <!-- observed 130, expected 64 --> |
| Core. Player. Cubone at 254 before Thick Club. Pound. | 70 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_254_thick_club::player --> <!-- observed 135, expected 70 --> |
| Core. Opponent. Cubone at 254 before Thick Club. Pound. | 70 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_254_thick_club::opponent --> <!-- observed 135, expected 70 --> |
| Gen3. Player. Cubone at 254 before Thick Club. Pound. | 69 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_254_thick_club::player --> <!-- observed 133, expected 69 --> |
| Gen3. Opponent. Cubone at 254 before Thick Club. Pound. | 69 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_254_thick_club::opponent --> <!-- observed 133, expected 69 --> |
| Core. Player. Cubone at 372 before Thick Club. Pound. | 99 HP. | 132 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_372_thick_club::player --> <!-- observed 132, expected 99 --> |
| Core. Opponent. Cubone at 372 before Thick Club. Pound. | 99 HP. | 132 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_372_thick_club::opponent --> <!-- observed 132, expected 99 --> |
| Gen3. Player. Cubone at 372 before Thick Club. Pound. | 97 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_372_thick_club::player --> <!-- observed 130, expected 97 --> |
| Gen3. Opponent. Cubone at 372 before Thick Club. Pound. | 97 HP. | 130 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_372_thick_club::opponent --> <!-- observed 130, expected 97 --> |
| Core. Player. Cubone at 381 before Thick Club. Pound. | 104 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_381_thick_club::player --> <!-- observed 135, expected 104 --> |
| Core. Opponent. Cubone at 381 before Thick Club. Pound. | 104 HP. | 135 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::cubone_at_381_thick_club::opponent --> <!-- observed 135, expected 104 --> |
| Gen3. Player. Cubone at 381 before Thick Club. Pound. | 102 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_381_thick_club::player --> <!-- observed 133, expected 102 --> |
| Gen3. Opponent. Cubone at 381 before Thick Club. Pound. | 102 HP. | 133 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::cubone_at_381_thick_club::opponent --> <!-- observed 133, expected 102 --> |
| Core. Player. Marowak at 117 before Thick Club. Pound. | 21 HP. | 87 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::marowak_at_117_thick_club::player --> <!-- observed 87, expected 21 --> |
| Core. Opponent. Marowak at 117 before Thick Club. Pound. | 21 HP. | 87 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::marowak_at_117_thick_club::opponent --> <!-- observed 87, expected 21 --> |
| Gen3. Player. Marowak at 117 before Thick Club. Pound. | 21 HP. | 86 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::marowak_at_117_thick_club::player --> <!-- observed 86, expected 21 --> |
| Gen3. Opponent. Marowak at 117 before Thick Club. Pound. | 21 HP. | 86 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::marowak_at_117_thick_club::opponent --> <!-- observed 86, expected 21 --> |
| Core. Player. Marowak at 120 before Thick Club. Pound. | 23 HP. | 91 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::marowak_at_120_thick_club::player --> <!-- observed 91, expected 23 --> |
| Core. Opponent. Marowak at 120 before Thick Club. Pound. | 23 HP. | 91 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::marowak_at_120_thick_club::opponent --> <!-- observed 91, expected 23 --> |
| Gen3. Player. Marowak at 120 before Thick Club. Pound. | 23 HP. | 89 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::marowak_at_120_thick_club::player --> <!-- observed 89, expected 23 --> |
| Gen3. Opponent. Marowak at 120 before Thick Club. Pound. | 23 HP. | 89 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::marowak_at_120_thick_club::opponent --> <!-- observed 89, expected 23 --> |
| Core. Player. Marowak at 126 before Thick Club. Pound. | 25 HP. | 94 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::marowak_at_126_thick_club::player --> <!-- observed 94, expected 25 --> |
| Core. Opponent. Marowak at 126 before Thick Club. Pound. | 25 HP. | 94 HP. | [Core 5a45cbe7][game-5a45cbe7] <!-- test items::stat_cap::marowak_at_126_thick_club::opponent --> <!-- observed 94, expected 25 --> |
| Gen3. Player. Marowak at 126 before Thick Club. Pound. | 25 HP. | 93 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::marowak_at_126_thick_club::player --> <!-- observed 93, expected 25 --> |
| Gen3. Opponent. Marowak at 126 before Thick Club. Pound. | 25 HP. | 93 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test items::stat_cap::marowak_at_126_thick_club::opponent --> <!-- observed 93, expected 25 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove Light Ball or Thick Club at each affected stat. | All 34 corresponding checks per branch give the ordinary damage. |
| Keep the item at 115 and 128. | Doubling to 230 or 256 uses the ordinary calculation. |
| Keep the item at 240, 256, 369 or 384. | Neither side caps the result early. |
| Raise the stat to 496, 500 and 512 before doubling. | The effective values are 992, 999 and 999. |

## Thick Club and Light Ball after Transform

**Cause.** [The Gen3 item check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2721-L2765) looks at the player’s party species or the temporary enemy species. Both are the original holder. The [copy](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/transform.asm#L1-L149) changes the active species.

**Possible correction.** Use the active species for Gen3’s Thick Club and Light Ball damage checks. Retain the original species rules on Core.

[でんきだま](https://wiki.pokemonwiki.com/wiki/でんきだま) 671080 and [ふといホネ](https://wiki.pokemonwiki.com/wiki/ふといホネ) 667479 specify the change in Generation III. The [attacker](../tests/battles/copying/offense.rs) uses the same defender every time. Mew’s relevant stat is 115 before any item, just below the first bad cap interval. This isolates eligibility from the cap defect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Mew as Pikachu. Water Gun. | 46 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::mew_as_pikachu_using_water_gun::player --> <!-- observed 24, expected 46 --> |
| Gen3. Opponent. Mew as Pikachu. Water Gun. | 46 HP. | 24 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::mew_as_pikachu_using_water_gun::opponent --> <!-- observed 24, expected 46 --> |
| Gen3. Player. Pikachu as Mew. Water Gun. | 38 HP. | 75 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::pikachu_as_mew_using_water_gun::player --> <!-- observed 75, expected 38 --> |
| Gen3. Opponent. Pikachu as Mew. Water Gun. | 38 HP. | 75 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::pikachu_as_mew_using_water_gun::opponent --> <!-- observed 75, expected 38 --> |
| Gen3. Player. Mew as Cubone. Headbutt. | 63 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::mew_as_cubone_using_headbutt::player --> <!-- observed 32, expected 63 --> |
| Gen3. Opponent. Mew as Cubone. Headbutt. | 63 HP. | 32 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::mew_as_cubone_using_headbutt::opponent --> <!-- observed 32, expected 63 --> |
| Gen3. Player. Cubone as Mew. Headbutt. | 52 HP. | 103 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::cubone_as_mew_using_headbutt::player --> <!-- observed 103, expected 52 --> |
| Gen3. Opponent. Cubone as Mew. Headbutt. | 52 HP. | 103 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::cubone_as_mew_using_headbutt::opponent --> <!-- observed 103, expected 52 --> |
| Gen3. Player. Mew as Marowak. Headbutt. | 90 HP. | 46 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::mew_as_marowak_using_headbutt::player --> <!-- observed 46, expected 90 --> |
| Gen3. Opponent. Mew as Marowak. Headbutt. | 90 HP. | 46 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::mew_as_marowak_using_headbutt::opponent --> <!-- observed 46, expected 90 --> |
| Gen3. Player. Marowak as Mew. Headbutt. | 52 HP. | 103 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::marowak_as_mew_using_headbutt::player --> <!-- observed 103, expected 52 --> |
| Gen3. Opponent. Marowak as Mew. Headbutt. | 52 HP. | 103 HP. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::offense::marowak_as_mew_using_headbutt::opponent --> <!-- observed 103, expected 52 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove the item after choosing the same pair of species. | The held-item multiplier disappears in both directions. |
| Use Headbutt with Light Ball or Water Gun with Thick Club. | No bonus applies to the other damage category. |
| Use the matching species without Transform. | Pikachu gets the special bonus. Cubone and Marowak get the physical bonus. |

## Transform on the first turn of Dive

**Cause.** [Transform](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/transform.asm#L1-L149) calls [the hidden-target check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L6155-L6166) for Fly and Dig. [Charging](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5380-L5517) sets no equivalent flag for [Dive](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/moves.asm#L327).

**Possible correction.** Include the underwater state in the hidden-target check and keep the separate rules for moves that can hit it.

[へんしん](https://wiki.pokemonwiki.com/wiki/へんしん) 711340 and [ダイビング (状態変化)](https://wiki.pokemonwiki.com/wiki/ダイビング_(状態変化)) 614565 cover this turn. The [test](../tests/battles/copying/transform.rs) checks move order, PP payment and the target’s charge flag before observing the copy.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Transform after the faster target starts Dive. | The user stays unchanged. | The user copies the diving target. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::transform::cannot_copy_a_diving_target::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Transform after the faster target starts Dive. | The user stays unchanged. | The user copies the diving target. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::transform::cannot_copy_a_diving_target::opponent --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change Dive to Fly or Dig. | The user stays unchanged. |
| Change Dive to Splash. | The user transforms. |

## Charging moves write an invalid move ID on Gen3

**Cause.** [Charge](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5380-L5517) keeps the move ID in H. Except for Fly and Dig it calls [RaiseSub](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L2048-L2067). The [Baton Pass change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/0fa5e48f3790cf2f866fd86975b427870a6b47e9) looks up the move effect with [GetBattleVarAddr](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/home/battle_vars.asm#L1-L47). That replaces HL with `$c609` or `$c610`. Charge then stores H, now `$c6` (198), in the two last-move fields. [Sketch](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/sketch.asm#L1-L117) and [Mimic](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mimic.asm#L1-L51) copy the unallocated ID into the learner’s moveset. [GetMoveName](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/home/names.asm#L315-L338) cannot resolve its name.

**Possible correction.** Preserve HL through the Baton Pass check. Use `GetBattleVar` for a value-only read. Check the two history fields before the copy and test which moves are eligible separately.

[History](../tests/battles/copying/history.rs) compares the two fields with the dynamic ID allocated to the actual move. [Copying](../tests/battles/copying.rs) reports `Err(198)` only when the slot and the name request agree and that ID fails to resolve. The timeout occurs inside `GetNthString`. The game does not return a completed turn in these cases. [Copying and calling moves](sources.md#copying-and-calling-moves) gives the expected slots.

**Local experiment.** Replace only that read in a separate build of Gen3. All 18 incorrect history pairs then match and all 20 stalled lookups complete. Mimic copies SolarBeam. It still copies Dive while the target should be hidden. Sketch learns the charging move too early, as in the [Fly and Dig checks](#sketch-during-a-charge-on-gen3). CI and the table use the original revision.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. SolarBeam on turn one. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::solarbeam_on_the_first_turn::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. SolarBeam on turn one. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::solarbeam_on_the_first_turn::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. Razor Wind on turn one. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::razor_wind_on_the_first_turn::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. Razor Wind on turn one. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::razor_wind_on_the_first_turn::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. Sky Attack on turn one. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::sky_attack_on_the_first_turn::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. Sky Attack on turn one. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::sky_attack_on_the_first_turn::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. Skull Bash on turn one. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::skull_bash_on_the_first_turn::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. Skull Bash on turn one. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::skull_bash_on_the_first_turn::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. Dive on turn one. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::dive_on_the_first_turn::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. Dive on turn one. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::dive_on_the_first_turn::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. SolarBeam after Substitute. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::solarbeam_after_substitute::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. SolarBeam after Substitute. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::solarbeam_after_substitute::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. SolarBeam after Splash. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::solarbeam_after_splash::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. SolarBeam after Splash. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::solarbeam_after_splash::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. Sky Attack after Substitute. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::sky_attack_after_substitute::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. Sky Attack after Substitute. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::sky_attack_after_substitute::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. Sky Attack after Splash. Last and counter IDs. | `[1, 1]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::sky_attack_after_splash::player --> <!-- observed [198, 198], expected [1, 1] --> |
| Gen3. Opponent. Sky Attack after Splash. Last and counter IDs. | `[2, 2]`. | `[198, 198]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::history::sky_attack_after_splash::opponent --> <!-- observed [198, 198], expected [2, 2] --> |
| Gen3. Player. Sketch during SolarBeam on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::solarbeam_as_the_first_action::player --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Opponent. Sketch during SolarBeam on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::solarbeam_as_the_first_action::opponent --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Player. Sketch during SolarBeam after Growl. | Slot resolves to `Ok(GROWL)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::solarbeam_after_growl::player --> <!-- observed Err(198), expected Ok(GROWL) --> |
| Gen3. Opponent. Sketch during SolarBeam after Growl. | Slot resolves to `Ok(GROWL)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::solarbeam_after_growl::opponent --> <!-- observed Err(198), expected Ok(GROWL) --> |
| Gen3. Player. Sketch during SolarBeam after Harden. | Slot resolves to `Ok(HARDEN)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::solarbeam_after_harden::player --> <!-- observed Err(198), expected Ok(HARDEN) --> |
| Gen3. Opponent. Sketch during SolarBeam after Harden. | Slot resolves to `Ok(HARDEN)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::solarbeam_after_harden::opponent --> <!-- observed Err(198), expected Ok(HARDEN) --> |
| Gen3. Player. Sketch during Razor Wind on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::razor_wind_as_the_first_action::player --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Opponent. Sketch during Razor Wind on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::razor_wind_as_the_first_action::opponent --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Player. Sketch during Sky Attack on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::sky_attack_as_the_first_action::player --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Opponent. Sketch during Sky Attack on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::sky_attack_as_the_first_action::opponent --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Player. Sketch during Skull Bash on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::skull_bash_as_the_first_action::player --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Opponent. Sketch during Skull Bash on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::skull_bash_as_the_first_action::opponent --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Player. Sketch during Dive on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::cannot_copy_a_diving_target::player --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Opponent. Sketch during Dive on turn one. | Slot resolves to `Ok(SKETCH)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::cannot_copy_a_diving_target::opponent --> <!-- observed Err(198), expected Ok(SKETCH) --> |
| Gen3. Player. Sketch during Dive after Growl. | Slot resolves to `Ok(GROWL)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::dive_after_growl::player --> <!-- observed Err(198), expected Ok(GROWL) --> |
| Gen3. Opponent. Sketch during Dive after Growl. | Slot resolves to `Ok(GROWL)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::dive_after_growl::opponent --> <!-- observed Err(198), expected Ok(GROWL) --> |
| Gen3. Player. Mimic during SolarBeam. | Slot resolves to `Ok(SOLARBEAM)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::can_copy_a_visible_charge::player --> <!-- observed Err(198), expected Ok(SOLARBEAM) --> |
| Gen3. Opponent. Mimic during SolarBeam. | Slot resolves to `Ok(SOLARBEAM)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::can_copy_a_visible_charge::opponent --> <!-- observed Err(198), expected Ok(SOLARBEAM) --> |
| Gen3. Player. Mimic during Dive. | Slot resolves to `Ok(MIMIC)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::cannot_copy_a_diving_target::player --> <!-- observed Err(198), expected Ok(MIMIC) --> |
| Gen3. Opponent. Mimic during Dive. | Slot resolves to `Ok(MIMIC)`. | `Err(198)`. Name lookup timed out. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::cannot_copy_a_diving_target::opponent --> <!-- observed Err(198), expected Ok(MIMIC) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Charge Fly or Dig, including after Splash or Substitute. | Both fields equal the move’s actual ID. |
| Use Growl, Pound, Defense Curl or Water Pulse. | Both fields hold the correct ID, including the extended move. |
| Wait one turn and use Sketch as the attack resolves. | All seven two-turn attacks are learned in the correct slot on release. |

## Sketch during a charge on Gen3

**Cause.** [Sketch](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/sketch.asm#L1-L117) uses the last counter move. [Charge](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5380-L5517) updates that field on the first turn. Fly and Dig keep valid IDs and isolate this behavior from the [name lookup failure](#charging-moves-write-an-invalid-move-id-on-gen3).

**Possible correction.** Track the last announced move separately. Sketch should keep its slot if no move has been announced. Otherwise learn the previous announcement until the charging move is released.

[Copying and calling moves](sources.md#copying-and-calling-moves) explains the generation split. Core and original Crystal both learn the charging move.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Sketch on turn one of Fly. | SKETCH. | FLY. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::fly_as_the_first_action::player --> <!-- observed FLY, expected SKETCH --> |
| Gen3. Opponent. Sketch on turn one of Fly. | SKETCH. | FLY. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::fly_as_the_first_action::opponent --> <!-- observed FLY, expected SKETCH --> |
| Gen3. Player. Sketch on turn one of Dig. | SKETCH. | DIG. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::dig_as_the_first_action::player --> <!-- observed DIG, expected SKETCH --> |
| Gen3. Opponent. Sketch on turn one of Dig. | SKETCH. | DIG. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::dig_as_the_first_action::opponent --> <!-- observed DIG, expected SKETCH --> |
| Gen3. Player. Sketch on turn one of Fly after Growl. | GROWL. | FLY. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::fly_after_growl::player --> <!-- observed FLY, expected GROWL --> |
| Gen3. Opponent. Sketch on turn one of Fly after Growl. | GROWL. | FLY. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::fly_after_growl::opponent --> <!-- observed FLY, expected GROWL --> |
| Gen3. Player. Sketch on turn one of Fly after Harden. | HARDEN. | FLY. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::fly_after_harden::player --> <!-- observed FLY, expected HARDEN --> |
| Gen3. Opponent. Sketch on turn one of Fly after Harden. | HARDEN. | FLY. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::fly_after_harden::opponent --> <!-- observed FLY, expected HARDEN --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Sketch before any opposing action. | The slot stays Sketch. |
| Choose Growl directly. | The party and active slot learn Growl. |
| Use Sketch when Fly or Dig lands. | Sketch learns the released move. |

## Copying a failed Mirror Move or Sleep Talk on Gen3

**Cause.** [MirrorMove](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mirror_move.asm#L1-L46) and [SleepTalk](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/sleep_talk.asm#L1-L138) call [ClearLastMove](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5836-L5847) before they can fail. [Sketch](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/sketch.asm#L1-L117) and [Mimic](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mimic.asm#L1-L51) see empty history.

**Possible correction.** Keep the selected and printed actions for these readers even if the move calls no other move. Apply their exclusion lists separately.

[Copying and calling moves](sources.md#copying-and-calling-moves). The target used PP and announced the move. The two moves are eligible in Generation III.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Sketch after a failed Mirror Move. | MIRROR_MOVE. | SKETCH. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::mirror_move_depends_on_generation::player --> <!-- observed SKETCH, expected MIRROR_MOVE --> |
| Gen3. Opponent. Sketch after a failed Mirror Move. | MIRROR_MOVE. | SKETCH. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::mirror_move_depends_on_generation::opponent --> <!-- observed SKETCH, expected MIRROR_MOVE --> |
| Gen3. Player. Mimic after a failed Mirror Move. | MIRROR_MOVE. | MIMIC. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::copying_mirror_move::player --> <!-- observed MIMIC, expected MIRROR_MOVE --> |
| Gen3. Opponent. Mimic after a failed Mirror Move. | MIRROR_MOVE. | MIMIC. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::copying_mirror_move::opponent --> <!-- observed MIMIC, expected MIRROR_MOVE --> |
| Gen3. Player. Sketch after a failed Sleep Talk. | SLEEP_TALK. | SKETCH. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::sleep_talk_depends_on_generation::player --> <!-- observed SKETCH, expected SLEEP_TALK --> |
| Gen3. Opponent. Sketch after a failed Sleep Talk. | SLEEP_TALK. | SKETCH. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::sketch::sleep_talk_depends_on_generation::opponent --> <!-- observed SKETCH, expected SLEEP_TALK --> |
| Gen3. Player. Mimic after a failed Sleep Talk. | SLEEP_TALK. | MIMIC. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::copying_sleep_talk::player --> <!-- observed MIMIC, expected SLEEP_TALK --> |
| Gen3. Opponent. Mimic after a failed Sleep Talk. | SLEEP_TALK. | MIMIC. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::copying_sleep_talk::opponent --> <!-- observed MIMIC, expected SLEEP_TALK --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Swords Dance directly. | Sketch learns Swords Dance. |
| Use Recover at full HP. | Mimic replaces itself with Recover even though healing failed. |
| Choose Metronome and call Swords Dance. | Neither copy move learns the called attack. |

## Mimic through Substitute and after Transform on Gen3

**Cause.** [Mimic](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mimic.asm#L1-L51) checks hidden and protected opponents. It does not check the substitute or the transformed state of the user.

**Possible correction.** Reject these two cases before replacing the move. Continue to charge the attempt and leave the party intact.

[Copying and calling moves](sources.md#copying-and-calling-moves). These conditions differ from Core and the original Crystal controls.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Target uses Growl behind Substitute. | MIMIC. | GROWL. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::a_target_behind_a_substitute::player --> <!-- observed GROWL, expected MIMIC --> |
| Gen3. Opponent. Target uses Growl behind Substitute. | MIMIC. | GROWL. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::a_target_behind_a_substitute::opponent --> <!-- observed GROWL, expected MIMIC --> |
| Gen3. Player. Transformed user tries to copy Growl. | MIMIC. | GROWL. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::a_transformed_user::player --> <!-- observed GROWL, expected MIMIC --> |
| Gen3. Opponent. Transformed user tries to copy Growl. | MIMIC. | GROWL. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::a_transformed_user::opponent --> <!-- observed GROWL, expected MIMIC --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace Substitute with Splash. | Mimic copies Growl. |
| Use the same model without Transform. | Mimic copies Growl and the party retains Mimic. |

## Mimic against a transformed target on Gen3

**Cause.** [Mimic](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mimic.asm#L1-L51) reads the last action without checking whether its source has transformed.

**Rule to confirm.** Confirm whether a target that used Transform, then Splash and Growl, can supply Growl. The Japanese article rules it out. The Emerald routine tests only the user. Keep the article’s assertion until the exact interaction is confirmed.

[Copying and calling moves](sources.md#copying-and-calling-moves). The target copied a different Pokémon before the learner came in. The learner does not already know Growl. This check does not ask Mimic to copy Transform itself.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Target transforms, then uses Splash and Growl. | MIMIC. | GROWL. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::a_transformed_target_using_growl::player --> <!-- observed GROWL, expected MIMIC --> |
| Gen3. Opponent. Target transforms, then uses Splash and Growl. | MIMIC. | GROWL. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::a_transformed_target_using_growl::opponent --> <!-- observed GROWL, expected MIMIC --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Splash on turn one in place of Transform. | The same learner copies Growl. |

## Mimic and PP Ups on Gen3

**Cause.** [Mimic](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mimic.asm#L1-L51) stores the byte 5 in the temporary slot. The upper two bits that held the PP Up count are cleared.

**Possible correction.** Retain the user’s two PP Up bits while setting remaining PP to five. Do not take the target’s PP Ups.

[Copying and calling moves](sources.md#copying-and-calling-moves). This rule concerns maximum PP. Both checks start with five usable PP on the copied move.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Copy Growl with three PP Ups on Mimic. | 3 PP Ups. | 0 PP Ups. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::mimic_with_three_pp_ups::player --> <!-- observed 0, expected 3 --> |
| Gen3. Opponent. Copy Growl with three PP Ups on Mimic. | 3 PP Ups. | 0 PP Ups. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mimic::mimic_with_three_pp_ups::opponent --> <!-- observed 0, expected 3 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove all PP Ups from Mimic. | Growl has five remaining PP and no PP Ups. |
| Put three PP Ups on the target’s Growl instead. | The user gets five PP and no PP Ups in each of the four slots. |

## Metronome selection on Gen3

**Cause.** [Metronome](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/metronome.asm#L1-L37) checks the [exclusions](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/moves/metronome_exception_moves.asm#L1-L16) and calls [CheckUserMove](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5915-L5938). Both filters still use the Generation II rules.

**Possible correction.** On Gen3 allow a known move. Add Focus Punch, Trick, Snatch and Covet to the exceptions using full move indexes.

[Copying and calling moves](sources.md#copying-and-calling-moves). [Metronome tests](../tests/battles/copying/metronome.rs) supply candidate indexes through the game’s RNG calls. Each recorded draw comes from the running selection loop.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Swords Dance already in slot 1. Attack and Defense stages. | `(2, 0)` from Swords Dance. | `(0, 1)` from Defense Curl. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::swords_dance_is_known_in_slot_1::player --> <!-- observed (0, 1), expected (2, 0) --> |
| Gen3. Opponent. Swords Dance already in slot 1. Attack and Defense stages. | `(2, 0)` from Swords Dance. | `(0, 1)` from Defense Curl. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::swords_dance_is_known_in_slot_1::opponent --> <!-- observed (0, 1), expected (2, 0) --> |
| Gen3. Player. Swords Dance already in slot 2. Attack and Defense stages. | `(2, 0)` from Swords Dance. | `(0, 1)` from Defense Curl. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::swords_dance_is_known_in_slot_2::player --> <!-- observed (0, 1), expected (2, 0) --> |
| Gen3. Opponent. Swords Dance already in slot 2. Attack and Defense stages. | `(2, 0)` from Swords Dance. | `(0, 1)` from Defense Curl. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::swords_dance_is_known_in_slot_2::opponent --> <!-- observed (0, 1), expected (2, 0) --> |
| Gen3. Player. Swords Dance already in slot 3. Attack and Defense stages. | `(2, 0)` from Swords Dance. | `(0, 1)` from Defense Curl. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::swords_dance_is_known_in_slot_3::player --> <!-- observed (0, 1), expected (2, 0) --> |
| Gen3. Opponent. Swords Dance already in slot 3. Attack and Defense stages. | `(2, 0)` from Swords Dance. | `(0, 1)` from Defense Curl. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::swords_dance_is_known_in_slot_3::opponent --> <!-- observed (0, 1), expected (2, 0) --> |
| Gen3. Player. Swords Dance already in slot 4. Attack and Defense stages. | `(2, 0)` from Swords Dance. | `(0, 1)` from Defense Curl. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::swords_dance_is_known_in_slot_4::player --> <!-- observed (0, 1), expected (2, 0) --> |
| Gen3. Opponent. Swords Dance already in slot 4. Attack and Defense stages. | `(2, 0)` from Swords Dance. | `(0, 1)` from Defense Curl. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::swords_dance_is_known_in_slot_4::opponent --> <!-- observed (0, 1), expected (2, 0) --> |
| Gen3. Player. Offer Focus Punch, then Swords Dance. | Draw indexes `[264, 14]`. | Draw indexes `[264]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::rejects_focus_punch_and_tries_again::player --> <!-- observed [264], expected [264, 14] --> |
| Gen3. Opponent. Offer Focus Punch, then Swords Dance. | Draw indexes `[264, 14]`. | Draw indexes `[264]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::rejects_focus_punch_and_tries_again::opponent --> <!-- observed [264], expected [264, 14] --> |
| Gen3. Player. Offer Trick, then Swords Dance. | Draw indexes `[269, 14]`. | Draw indexes `[269]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::rejects_trick_and_tries_again::player --> <!-- observed [269], expected [269, 14] --> |
| Gen3. Opponent. Offer Trick, then Swords Dance. | Draw indexes `[269, 14]`. | Draw indexes `[269]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::rejects_trick_and_tries_again::opponent --> <!-- observed [269], expected [269, 14] --> |
| Gen3. Player. Offer Snatch, then Swords Dance. | Draw indexes `[287, 14]`. | Draw indexes `[287]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::rejects_snatch_and_tries_again::player --> <!-- observed [287], expected [287, 14] --> |
| Gen3. Opponent. Offer Snatch, then Swords Dance. | Draw indexes `[287, 14]`. | Draw indexes `[287]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::rejects_snatch_and_tries_again::opponent --> <!-- observed [287], expected [287, 14] --> |
| Gen3. Player. Offer Covet, then Swords Dance. | Draw indexes `[341, 14]`. | Draw indexes `[341]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::rejects_covet_and_tries_again::player --> <!-- observed [341], expected [341, 14] --> |
| Gen3. Opponent. Offer Covet, then Swords Dance. | Draw indexes `[341, 14]`. | Draw indexes `[341]`. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::metronome::rejects_covet_and_tries_again::opponent --> <!-- observed [341], expected [341, 14] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace the known Swords Dance in each slot with Tackle. | The first draw raises Attack by two stages. |
| Offer Thief, Detect or Counter before Swords Dance. | The game rejects the first candidate and uses Swords Dance. |
| Offer Assist, Magic Coat, Swallow or Nature Power. | The game accepts the first candidate. |
| Offer two exclusions before Defense Curl. | The turn costs one PP. |

## Mirror Move on Gen3

**Cause.** [MirrorMove](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/mirror_move.asm#L1-L46) reads the opponent’s last counter move and rejects a match in [CheckUserMove](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L5915-L5938). Misses and self-targeting moves can replace a valid hit. Switching out the attacker removes the history.

**Possible correction.** Keep the last eligible move received by the user. Leave that value alone on a miss, self-targeting action or change of attacker. Let the user call a move it knows without spending that slot’s PP.

[Copying and calling moves](sources.md#copying-and-calling-moves). The Generation II rule still applies to Core. [Mirror Move tests](../tests/battles/copying/mirror_move.rs) compare the actual returned hit or change in stages.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Receive a known Pound. | Return Pound. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::pound_when_the_user_knows_pound::player --> <!-- observed None, expected Some(POUND) --> |
| Gen3. Opponent. Receive a known Pound. | Return Pound. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::pound_when_the_user_knows_pound::opponent --> <!-- observed None, expected Some(POUND) --> |
| Gen3. Player. Receive a known Tackle. | Return Tackle. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::tackle_when_the_user_knows_tackle::player --> <!-- observed None, expected Some(TACKLE) --> |
| Gen3. Opponent. Receive a known Tackle. | Return Tackle. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::tackle_when_the_user_knows_tackle::opponent --> <!-- observed None, expected Some(TACKLE) --> |
| Gen3. Player. Receive a known Quick Attack. | Return Quick Attack. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::quick_attack_when_the_user_knows_quick_attack::player --> <!-- observed None, expected Some(QUICK_ATTACK) --> |
| Gen3. Opponent. Receive a known Quick Attack. | Return Quick Attack. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::quick_attack_when_the_user_knows_quick_attack::opponent --> <!-- observed None, expected Some(QUICK_ATTACK) --> |
| Gen3. Player. Receive a known Water Gun. | Return Water Gun. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::water_gun_when_the_user_knows_water_gun::player --> <!-- observed None, expected Some(WATER_GUN) --> |
| Gen3. Opponent. Receive a known Water Gun. | Return Water Gun. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::water_gun_when_the_user_knows_water_gun::opponent --> <!-- observed None, expected Some(WATER_GUN) --> |
| Gen3. Player. Receive a known Water Pulse. | Return Water Pulse. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::water_pulse_when_the_user_knows_water_pulse::player --> <!-- observed None, expected Some(WATER_PULSE) --> |
| Gen3. Opponent. Receive a known Water Pulse. | Return Water Pulse. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::water_pulse_when_the_user_knows_water_pulse::opponent --> <!-- observed None, expected Some(WATER_PULSE) --> |
| Gen3. Player. Use Mirror Move after Swords Dance. Attack stage. | 0. | 2. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_swords_dance::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Use Mirror Move after Swords Dance. Attack stage. | 0. | 2. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_swords_dance::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Use Mirror Move after Agility. Speed stage. | 0. | 2. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_agility::player --> <!-- observed 2, expected 0 --> |
| Gen3. Opponent. Use Mirror Move after Agility. Speed stage. | 0. | 2. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_agility::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. Use Mirror Move after Growth. Special Attack stage. | 0. | 1. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_growth::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Use Mirror Move after Growth. Special Attack stage. | 0. | 1. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_growth::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Use Mirror Move after Harden. Defense stage. | 0. | 1. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_harden::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Use Mirror Move after Harden. Defense stage. | 0. | 1. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_harden::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Use Mirror Move after Defense Curl. Defense stage. | 0. | 1. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_defense_curl::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Use Mirror Move after Defense Curl. Defense stage. | 0. | 1. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_defense_curl::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Tackle misses the user. | 0 hits returned. | 1 hit returned. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_a_missed_tackle::player --> <!-- observed 1, expected 0 --> |
| Gen3. Opponent. Tackle misses the user. | 0 hits returned. | 1 hit returned. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::after_a_missed_tackle::opponent --> <!-- observed 1, expected 0 --> |
| Gen3. Player. Receive Pound before harden. | Return Pound. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::pound_then_harden::player --> <!-- observed None, expected Some(POUND) --> |
| Gen3. Opponent. Receive Pound before harden. | Return Pound. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::pound_then_harden::opponent --> <!-- observed None, expected Some(POUND) --> |
| Gen3. Player. Receive Pound before splash. | Return Pound. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::pound_then_splash::player --> <!-- observed None, expected Some(POUND) --> |
| Gen3. Opponent. Receive Pound before splash. | Return Pound. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::pound_then_splash::opponent --> <!-- observed None, expected Some(POUND) --> |
| Gen3. Player. Receive Pound before a switch. | Return Pound. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::pound_then_a_switch::player --> <!-- observed None, expected Some(POUND) --> |
| Gen3. Opponent. Receive Pound before a switch. | Return Pound. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::pound_then_a_switch::opponent --> <!-- observed None, expected Some(POUND) --> |
| Gen3. Player. Receive Tackle before harden. | Return Tackle. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::tackle_then_harden::player --> <!-- observed None, expected Some(TACKLE) --> |
| Gen3. Opponent. Receive Tackle before harden. | Return Tackle. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::tackle_then_harden::opponent --> <!-- observed None, expected Some(TACKLE) --> |
| Gen3. Player. Receive Tackle before splash. | Return Tackle. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::tackle_then_splash::player --> <!-- observed None, expected Some(TACKLE) --> |
| Gen3. Opponent. Receive Tackle before splash. | Return Tackle. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::tackle_then_splash::opponent --> <!-- observed None, expected Some(TACKLE) --> |
| Gen3. Player. Receive Tackle before a switch. | Return Tackle. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::tackle_then_a_switch::player --> <!-- observed None, expected Some(TACKLE) --> |
| Gen3. Opponent. Receive Tackle before a switch. | Return Tackle. | No hit. | [Gen3 a7d64730][game-a7d64730] <!-- test copying::mirror_move::tackle_then_a_switch::opponent --> <!-- observed None, expected Some(TACKLE) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Replace the known move with Scratch. | All five attacks are returned, including Water Pulse. |
| Change only the accuracy roll so Tackle lands. | The user returns one hit. |
| Follow Pound with Tackle or Tackle with Pound. | The second attack determines the reply. |
| Use Mirror Move before any action. | The attempt spends one PP without returning an attack. |

## Withdrawing a Pokémon with PP Ups on all four moves

**Cause.** In [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/pc/bills_pc.asm#L1049-L1068) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pc/bills_pc.asm#L1049-L1068), `DecodeBufferMon` loads B with four but never decrements it. The loop branches on the result of masking each byte with `$c0`. When all four PP Up counts are nonzero, it continues into friendship. If the original friendship is at least 64, it also masks Pokérus. Each further byte with either high bit set carries the loop one byte farther, through the caught data and potentially the current level.

**Possible correction.** Insert `dec b` after `ld [hli], a` and before `jr nz, .pp_up_loop` in the decoder. The matching encoder already counts four slots. Keep both PP Up bits and leave the fields that follow untouched.

**PC16.** Inherited. The [upstream decoder](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/pc/bills_pc.asm#L1049-L1068) reproduces all 16 Core failures exactly. The loop dates to the [save record redesign](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/7281b80577ca48889e9a2d25fe771ff69e9995dd). Original Crystal predates these records. <!-- pc16 matches -->

**Reproduction.** Use a Spearow caught on Route 10 at level 15 in the morning by a female trainer. Teach Fly, Steel Wing, Return and Protect. Apply one PP Up to each move. Use friendship 220 and strain 4 with one day left (`$41`). Deposit in box 1, slot 1, then withdraw. The [withdrawal tests](../tests/pc16/withdrawal.rs) check the intact SRAM byte first. Level 50 comes back as 0, 65 as 64 and 100 as 64. [Buffer tests](../tests/pc16/buffer.rs) isolate the decoder. [Storage evidence](sources.md#pc16-box-storage) gives the two layouts and conditions.

**Local experiment.** In separate builds of the same revisions the one-instruction change took Core from 189 of 205 passing storage checks to 205 of 205, and Gen3 from 214 of 231 to 231 of 231. The table and CI use unmodified builds.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Decode friendship 1. | 1 friendship. | 0 friendship. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::buffer::friendship_1_with_four_boosted_moves --> <!-- observed 0, expected 1 --> |
| Gen3. Decode friendship 1. | 1 friendship. | 0 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::buffer::friendship_1_with_four_boosted_moves --> <!-- observed 0, expected 1 --> |
| Core. Decode friendship 63. | 63 friendship. | 0 friendship. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::buffer::friendship_63_with_four_boosted_moves --> <!-- observed 0, expected 63 --> |
| Gen3. Decode friendship 63. | 63 friendship. | 0 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::buffer::friendship_63_with_four_boosted_moves --> <!-- observed 0, expected 63 --> |
| Core. Decode friendship 70. | 70 friendship. | 64 friendship. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::buffer::friendship_70_with_four_boosted_moves --> <!-- observed 64, expected 70 --> |
| Gen3. Decode friendship 70. | 70 friendship. | 64 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::buffer::friendship_70_with_four_boosted_moves --> <!-- observed 64, expected 70 --> |
| Core. Decode friendship 173. | 173 friendship. | 128 friendship. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::buffer::friendship_173_with_four_boosted_moves --> <!-- observed 128, expected 173 --> |
| Gen3. Decode friendship 173. | 173 friendship. | 128 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::buffer::friendship_173_with_four_boosted_moves --> <!-- observed 128, expected 173 --> |
| Core. Decode friendship 255. | 255 friendship. | 192 friendship. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::buffer::friendship_255_with_four_boosted_moves --> <!-- observed 192, expected 255 --> |
| Gen3. Decode friendship 255. | 255 friendship. | 192 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::buffer::friendship_255_with_four_boosted_moves --> <!-- observed 192, expected 255 --> |
| Core. Decode Pokérus after friendship 64. | Strain 1, two days (18). | Cleared (0). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::buffer::pokerus_after_friendship_64_with_four_boosted_moves --> <!-- observed 0, expected 18 --> |
| Gen3. Decode Pokérus after friendship 64. | Strain 1, two days (18). | Cleared (0). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::buffer::pokerus_after_friendship_64_with_four_boosted_moves --> <!-- observed 0, expected 18 --> |
| Core. Decode Pokérus after friendship 70. | Strain 1, two days (18). | Cleared (0). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::buffer::pokerus_after_friendship_70_with_four_boosted_moves --> <!-- observed 0, expected 18 --> |
| Gen3. Decode Pokérus after friendship 70. | Strain 1, two days (18). | Cleared (0). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::buffer::pokerus_after_friendship_70_with_four_boosted_moves --> <!-- observed 0, expected 18 --> |
| Core. Decode Pokérus after friendship 255. | Strain 1, two days (18). | Cleared (0). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::buffer::pokerus_after_friendship_255_with_four_boosted_moves --> <!-- observed 0, expected 18 --> |
| Gen3. Decode Pokérus after friendship 255. | Strain 1, two days (18). | Cleared (0). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::buffer::pokerus_after_friendship_255_with_four_boosted_moves --> <!-- observed 0, expected 18 --> |
| Core. Withdraw with friendship 220. | 220 friendship. | 192 friendship. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::withdrawal::friendship_with_four_boosted_moves --> <!-- observed 192, expected 220 --> |
| Gen3. Withdraw with friendship 220. | 220 friendship. | 192 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::friendship_with_four_boosted_moves --> <!-- observed 192, expected 220 --> |
| Core. Withdraw with Pokérus `$12`. | Strain 1, two days (18). | Cleared (0). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::withdrawal::pokerus_with_four_boosted_moves --> <!-- observed 0, expected 18 --> |
| Gen3. Withdraw with Pokérus `$12`. | Strain 1, two days (18). | Cleared (0). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::pokerus_with_four_boosted_moves --> <!-- observed 0, expected 18 --> |
| Core. Withdraw with Pokérus `$41`. | Strain 4, one day (65). | Strain 4, zero days (64). | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::withdrawal::infection_with_four_boosted_moves --> <!-- observed 64, expected 65 --> |
| Gen3. Withdraw with Pokérus `$41`. | Strain 4, one day (65). | Strain 4, zero days (64). | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::infection_with_four_boosted_moves --> <!-- observed 64, expected 65 --> |
| Core. Withdraw with a morning catch. | Time and caught level byte 79. | Time and caught level byte 64. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::withdrawal::time_with_four_boosted_moves --> <!-- observed 64, expected 79 --> |
| Gen3. Withdraw with a morning catch. | Time and Ball byte 68. | Time and Ball byte 64. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::time_with_four_boosted_moves --> <!-- observed 64, expected 68 --> |
| Gen3. Withdraw a level 15 catch. | Gender and caught level byte 143. | Gender and caught level byte 128. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::caught_level_with_four_boosted_moves --> <!-- observed 128, expected 143 --> |
| Core. Withdraw a Route 10 catch. | Gender and location byte 195. | Gender and location byte 192. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::withdrawal::location_with_four_boosted_moves --> <!-- observed 192, expected 195 --> |
| Gen3. Withdraw a Route 10 catch. | Location byte 67. | Location byte 64. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::location_with_four_boosted_moves --> <!-- observed 64, expected 67 --> |
| Core. Withdraw at level 50. | Level 50. | Level 0. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::withdrawal::level_50_with_four_boosted_moves --> <!-- observed 0, expected 50 --> |
| Gen3. Withdraw at level 50. | Level 50. | Level 0. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::level_50_with_four_boosted_moves --> <!-- observed 0, expected 50 --> |
| Core. Withdraw at level 65. | Level 65. | Level 64. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::withdrawal::level_with_four_boosted_moves --> <!-- observed 64, expected 65 --> |
| Gen3. Withdraw at level 65. | Level 65. | Level 64. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::level_with_four_boosted_moves --> <!-- observed 64, expected 65 --> |
| Core. Withdraw at level 100. | Level 100. | Level 64. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::withdrawal::level_100_with_four_boosted_moves --> <!-- observed 64, expected 100 --> |
| Gen3. Withdraw at level 100. | Level 100. | Level 64. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::withdrawal::level_100_with_four_boosted_moves --> <!-- observed 64, expected 100 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove only the PP Up on Protect, or on the fourth move of each buffer fixture. | All 33 matched controls preserve the tested byte. |
| Keep all four PP Ups with friendship 63. | Masking friendship yields zero. The original Pokérus byte survives. |
| Keep all four PP Ups with friendship 64 or 192. | Friendship stays unchanged because both values are multiples of 64. |
| Use Pokérus `$12` instead of `$41` or lower friendship to 63. | Level 65 survives because the loop stops earlier. |
| Use the same catch data at level 64. | Level 64 reads back unchanged. |

## Pokérus and consecutive EV awards

**Cause.** [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/core.asm#L6908-L6997) tests bit 0 of E for each stat. The 510-point cap calculation uses E as a counter and then leaves the current award there. One Attack EV from Croconaw makes the next Defense EV count twice. Zero HP EVs from Bellsprout clear the flag before Attack.

**Possible correction.** Keep the original flag across the whole loop. [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L6995-L7087) already [reloads it for each stat](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/04cda0e377ca538ffc1c5d2282a41be107b469b8). In a separate Core build, saving DE before the cap check and restoring it after the store cleared all 31 failures.

**Evidence.** [Pokérus](https://wiki.pokemonwiki.com/wiki/ポケルス) 652049 includes the cured state. Compare each infected recipient with the same uninfected recipient. The remaining cases compare healthy results with [Generation III awards](https://wiki.pokemonwiki.com/wiki/獲得努力値一覧_(第三世代)) 526306. The order is HP, Attack, Defense, Speed, Special Attack and Special Defense. [CSE issue 39](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues/39) prompted a check of the flag.

**Crystal.** The [original loop](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/core.asm#L6983-L7071) passed all 24 multiplier comparisons and all 251 native stat experience checks. The [EV conversion](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5e2da5d9afb3c969ffe4b4c4575e19630605fa37) introduced the register conflict. Gen3 passes the same 31 scenarios with EVs. <!-- crystal passes -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Croconaw, no Pokérus. | `[0, 1, 1, 0, 0, 0]` | `[0, 1, 2, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::croconaw::effort_points --> <!-- observed [0, 1, 2, 0, 0, 0], expected [0, 1, 1, 0, 0, 0] --> |
| Core. Donphan, no Pokérus. | `[0, 1, 1, 0, 0, 0]` | `[0, 1, 2, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::donphan::effort_points --> <!-- observed [0, 1, 2, 0, 0, 0], expected [0, 1, 1, 0, 0, 0] --> |
| Core. Entei, no Pokérus. | `[1, 2, 0, 0, 0, 0]` | `[1, 4, 0, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::entei::effort_points --> <!-- observed [1, 4, 0, 0, 0, 0], expected [1, 2, 0, 0, 0, 0] --> |
| Core. Kingdra, no Pokérus. | `[0, 1, 0, 0, 1, 1]` | `[0, 1, 0, 0, 1, 2]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::kingdra::effort_points --> <!-- observed [0, 1, 0, 0, 1, 2], expected [0, 1, 0, 0, 1, 1] --> |
| Core. Piloswine, no Pokérus. | `[1, 1, 0, 0, 0, 0]` | `[1, 2, 0, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::piloswine::effort_points --> <!-- observed [1, 2, 0, 0, 0, 0], expected [1, 1, 0, 0, 0, 0] --> |
| Core. Quilava, no Pokérus. | `[0, 0, 0, 1, 1, 0]` | `[0, 0, 0, 1, 2, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::quilava::effort_points --> <!-- observed [0, 0, 0, 1, 2, 0], expected [0, 0, 0, 1, 1, 0] --> |
| Core. Xatu, no Pokérus. | `[0, 0, 0, 1, 1, 0]` | `[0, 0, 0, 1, 2, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::xatu::effort_points --> <!-- observed [0, 0, 0, 1, 2, 0], expected [0, 0, 0, 1, 1, 0] --> |
| Core. Charmeleon, no Pokérus. | `[0, 0, 0, 1, 1, 0]` | `[0, 0, 0, 1, 2, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::kanto::charmeleon::effort_points --> <!-- observed [0, 0, 0, 1, 2, 0], expected [0, 0, 0, 1, 1, 0] --> |
| Core. Ivysaur, no Pokérus. | `[0, 0, 0, 0, 1, 1]` | `[0, 0, 0, 0, 1, 2]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::kanto::ivysaur::effort_points --> <!-- observed [0, 0, 0, 0, 1, 2], expected [0, 0, 0, 0, 1, 1] --> |
| Core. Muk, no Pokérus. | `[1, 1, 0, 0, 0, 0]` | `[1, 2, 0, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::kanto::muk::effort_points --> <!-- observed [1, 2, 0, 0, 0, 0], expected [1, 1, 0, 0, 0, 0] --> |
| Core. Venomoth, no Pokérus. | `[0, 0, 0, 1, 1, 0]` | `[0, 0, 0, 1, 2, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::kanto::venomoth::effort_points --> <!-- observed [0, 0, 0, 1, 2, 0], expected [0, 0, 0, 1, 1, 0] --> |
| Core. Bellsprout, Pokérus `0x12`. | `[0, 2, 0, 0, 0, 0]` | `[0, 1, 0, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::active_strain_doubles_attack --> <!-- observed [0, 1, 0, 0, 0, 0], expected [0, 2, 0, 0, 0, 0] --> |
| Core. Cubone, Pokérus `0x12`. | `[0, 0, 2, 0, 0, 0]` | `[0, 0, 1, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::active_strain_doubles_defense --> <!-- observed [0, 0, 1, 0, 0, 0], expected [0, 0, 2, 0, 0, 0] --> |
| Core. Abra, Pokérus `0x12`. | `[0, 0, 0, 0, 2, 0]` | `[0, 0, 0, 0, 1, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::active_strain_doubles_special_attack --> <!-- observed [0, 0, 0, 0, 1, 0], expected [0, 0, 0, 0, 2, 0] --> |
| Core. Chikorita, Pokérus `0x12`. | `[0, 0, 0, 0, 0, 2]` | `[0, 0, 0, 0, 0, 1]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::active_strain_doubles_special_defense --> <!-- observed [0, 0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0, 2] --> |
| Core. Magikarp, Pokérus `0x12`. | `[0, 0, 0, 2, 0, 0]` | `[0, 0, 0, 1, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::active_strain_doubles_speed --> <!-- observed [0, 0, 0, 1, 0, 0], expected [0, 0, 0, 2, 0, 0] --> |
| Core. Bellsprout, Pokérus `0x10`. | `[0, 2, 0, 0, 0, 0]` | `[0, 1, 0, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::cured_strain_doubles_attack --> <!-- observed [0, 1, 0, 0, 0, 0], expected [0, 2, 0, 0, 0, 0] --> |
| Core. Cubone, Pokérus `0x10`. | `[0, 0, 2, 0, 0, 0]` | `[0, 0, 1, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::cured_strain_doubles_defense --> <!-- observed [0, 0, 1, 0, 0, 0], expected [0, 0, 2, 0, 0, 0] --> |
| Core. Abra, Pokérus `0x10`. | `[0, 0, 0, 0, 2, 0]` | `[0, 0, 0, 0, 1, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::cured_strain_doubles_special_attack --> <!-- observed [0, 0, 0, 0, 1, 0], expected [0, 0, 0, 0, 2, 0] --> |
| Core. Chikorita, Pokérus `0x10`. | `[0, 0, 0, 0, 0, 2]` | `[0, 0, 0, 0, 0, 1]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::cured_strain_doubles_special_defense --> <!-- observed [0, 0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0, 2] --> |
| Core. Magikarp, Pokérus `0x10`. | `[0, 0, 0, 2, 0, 0]` | `[0, 0, 0, 1, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::cured_strain_doubles_speed --> <!-- observed [0, 0, 0, 1, 0, 0], expected [0, 0, 0, 2, 0, 0] --> |
| Core. Dragonite, Pokérus `0x12`. | `[0, 6, 0, 0, 0, 0]` | `[0, 3, 0, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::three_points_of_attack --> <!-- observed [0, 3, 0, 0, 0, 0], expected [0, 6, 0, 0, 0, 0] --> |
| Core. Golem, Pokérus `0x12`. | `[0, 0, 6, 0, 0, 0]` | `[0, 0, 3, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::three_points_of_defense --> <!-- observed [0, 0, 3, 0, 0, 0], expected [0, 0, 6, 0, 0, 0] --> |
| Core. Alakazam, Pokérus `0x12`. | `[0, 0, 0, 0, 6, 0]` | `[0, 0, 0, 0, 3, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::three_points_of_special_attack --> <!-- observed [0, 0, 0, 0, 3, 0], expected [0, 0, 0, 0, 6, 0] --> |
| Core. Blastoise, Pokérus `0x12`. | `[0, 0, 0, 0, 0, 6]` | `[0, 0, 0, 0, 0, 3]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::three_points_of_special_defense --> <!-- observed [0, 0, 0, 0, 0, 3], expected [0, 0, 0, 0, 0, 6] --> |
| Core. Crobat, Pokérus `0x12`. | `[0, 0, 0, 6, 0, 0]` | `[0, 0, 0, 3, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::three_points_of_speed --> <!-- observed [0, 0, 0, 3, 0, 0], expected [0, 0, 0, 6, 0, 0] --> |
| Core. Arbok, Pokérus `0x41`. | `[0, 4, 0, 0, 0, 0]` | `[0, 2, 0, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::two_points_of_attack --> <!-- observed [0, 2, 0, 0, 0, 0], expected [0, 4, 0, 0, 0, 0] --> |
| Core. Cloyster, Pokérus `0x41`. | `[0, 0, 4, 0, 0, 0]` | `[0, 0, 2, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::two_points_of_defense --> <!-- observed [0, 0, 2, 0, 0, 0], expected [0, 0, 4, 0, 0, 0] --> |
| Core. Espeon, Pokérus `0x41`. | `[0, 0, 0, 0, 4, 0]` | `[0, 0, 0, 0, 2, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::two_points_of_special_attack --> <!-- observed [0, 0, 0, 0, 2, 0], expected [0, 0, 0, 0, 4, 0] --> |
| Core. Dewgong, Pokérus `0x41`. | `[0, 0, 0, 0, 0, 4]` | `[0, 0, 0, 0, 0, 2]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::two_points_of_special_defense --> <!-- observed [0, 0, 0, 0, 0, 2], expected [0, 0, 0, 0, 0, 4] --> |
| Core. Aerodactyl, Pokérus `0x41`. | `[0, 0, 0, 4, 0, 0]` | `[0, 0, 0, 2, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::pokerus::two_points_of_speed --> <!-- observed [0, 0, 0, 2, 0, 0], expected [0, 0, 0, 4, 0, 0] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Core. Repeat each infection case with zero Pokérus. | Each species gives its base yield, including one Attack for Bellsprout, two for Arbok and three for Dragonite. |
| Core. Change the opponent to Caterpie, Chansey or Mew. | HP gains 2, 4 or 6 EVs. Cured Pokérus also gives 2 for Caterpie. |
| Core. Replace Croconaw with Cubone. | Zero Attack and one Defense. The preceding award is even. |

## EV yields for individual species

**Cause.** The [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/data/pokemon/base_stats/meganium.asm#L3-L11) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/johto/meganium.asm#L3-L11) data already contain these amounts. For example, Meganium awards two points in Special Attack instead of Special Defense. The differences persist with the Pokérus flag preserved.

**Rule to confirm.** Use the Generation III yields unless a different table is intended. [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/README.md#L28) specifies EVs but gives no species exceptions. The first games with this system are the baseline. The vectors list HP, Attack, Defense, Speed, Special Attack and Special Defense.

**Evidence.** [Generation III awards](https://wiki.pokemonwiki.com/wiki/獲得努力値一覧_(第三世代)) 526306 agrees with [Emerald’s species data](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/data/pokemon/species_info.h) for all 386 species. Each check defeats one wild opponent with a healthy, untrained Mew.

**Crystal.** [Crystal](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/core.asm#L6983-L7071) awarded the five expected stat experience values in every shared case. It has no six-stat yield table. These five differences concern the data added with [CSE’s EV system](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5e2da5d9afb3c969ffe4b4c4575e19630605fa37). <!-- crystal passes -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. [Blissey](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/data/pokemon/base_stats/blissey.asm#L3-L11) at level 7. | `[2, 0, 0, 0, 0, 0]` | `[3, 0, 0, 0, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::blissey::effort_points --> <!-- observed [3, 0, 0, 0, 0, 0], expected [2, 0, 0, 0, 0, 0] --> |
| Core. [Meganium](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/data/pokemon/base_stats/meganium.asm#L3-L11) at level 7. | `[0, 0, 1, 0, 0, 2]` | `[0, 0, 1, 0, 2, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::meganium::effort_points --> <!-- observed [0, 0, 1, 0, 2, 0], expected [0, 0, 1, 0, 0, 2] --> |
| Core. [Misdreavus](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/data/pokemon/base_stats/misdreavus.asm#L3-L11) at level 7. | `[0, 0, 0, 0, 1, 1]` | `[0, 0, 0, 0, 0, 1]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::misdreavus::effort_points --> <!-- observed [0, 0, 0, 0, 0, 1], expected [0, 0, 0, 0, 1, 1] --> |
| Core. [Slowking](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/data/pokemon/base_stats/slowking.asm#L3-L11) at level 7. | `[0, 0, 0, 0, 0, 3]` | `[0, 0, 0, 0, 0, 2]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::slowking::effort_points --> <!-- observed [0, 0, 0, 0, 0, 2], expected [0, 0, 0, 0, 0, 3] --> |
| Core. [Yanma](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/data/pokemon/base_stats/yanma.asm#L3-L11) at level 7. | `[0, 0, 0, 2, 0, 0]` | `[0, 0, 0, 1, 0, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::awards::johto::yanma::effort_points --> <!-- observed [0, 0, 0, 1, 0, 0], expected [0, 0, 0, 2, 0, 0] --> |
| Gen3. [Dusclops](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/dusclops.asm#L3-L11) at level 7. | `[0, 0, 1, 0, 0, 2]` | `[0, 0, 1, 0, 0, 1]` | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::dusclops::effort_points --> <!-- observed [0, 0, 1, 0, 0, 1], expected [0, 0, 1, 0, 0, 2] --> |
| Gen3. [Duskull](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/duskull.asm#L3-L11) at level 7. | `[0, 0, 1, 0, 0, 1]` | `[0, 0, 0, 0, 0, 1]` | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::duskull::effort_points --> <!-- observed [0, 0, 0, 0, 0, 1], expected [0, 0, 1, 0, 0, 1] --> |
| Gen3. [Roselia](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/roselia.asm#L3-L11) at level 7. | `[0, 0, 0, 0, 1, 0]` | `[0, 0, 0, 0, 2, 0]` | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::roselia::effort_points --> <!-- observed [0, 0, 0, 0, 2, 0], expected [0, 0, 0, 0, 1, 0] --> |
| Gen3. [Blissey](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/johto/blissey.asm#L3-L11) at level 7. | `[2, 0, 0, 0, 0, 0]` | `[3, 0, 0, 0, 0, 0]` | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::johto::blissey::effort_points --> <!-- observed [3, 0, 0, 0, 0, 0], expected [2, 0, 0, 0, 0, 0] --> |
| Gen3. [Meganium](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/johto/meganium.asm#L3-L11) at level 7. | `[0, 0, 1, 0, 0, 2]` | `[0, 0, 1, 0, 2, 0]` | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::johto::meganium::effort_points --> <!-- observed [0, 0, 1, 0, 2, 0], expected [0, 0, 1, 0, 0, 2] --> |
| Gen3. [Misdreavus](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/johto/misdreavus.asm#L3-L11) at level 7. | `[0, 0, 0, 0, 1, 1]` | `[0, 0, 0, 0, 0, 1]` | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::johto::misdreavus::effort_points --> <!-- observed [0, 0, 0, 0, 0, 1], expected [0, 0, 0, 0, 1, 1] --> |
| Gen3. [Slowking](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/johto/slowking.asm#L3-L11) at level 7. | `[0, 0, 0, 0, 0, 3]` | `[0, 0, 0, 0, 0, 2]` | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::johto::slowking::effort_points --> <!-- observed [0, 0, 0, 0, 0, 2], expected [0, 0, 0, 0, 0, 3] --> |
| Gen3. [Yanma](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/johto/yanma.asm#L3-L11) at level 7. | `[0, 0, 0, 2, 0, 0]` | `[0, 0, 0, 1, 0, 0]` | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::johto::yanma::effort_points --> <!-- observed [0, 0, 0, 1, 0, 0], expected [0, 0, 0, 2, 0, 0] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Same knockouts, read the experience gain. | All eight species give their reference base experience. |
| Replace Meganium with Blastoise. | Three Special Defense EVs. |
| Replace Yanma with Aerodactyl. | Two Speed EVs. |

## Base experience for seven Hoenn species

**Cause.** [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/bagon.asm#L3-L11) reads the experience byte of each species record. The [Hoenn data](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/d0ff6db2b6be8455add10d77e38b311fa152e2b3) give Bagon 110, for example. A solo wild knockout at level 7 exposes the byte directly.

**Possible correction.** Check these entries against the Generation III values below. No experience split, traded bonus or held item is involved.

**Evidence.** [Generation III awards](https://wiki.pokemonwiki.com/wiki/獲得努力値一覧_(第三世代)) 526306 and [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/data/pokemon/species_info.h) agree on each entry. A 1 HP target falls to Dragon Rage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. [Anorith](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/anorith.asm#L3-L11) at level 7. | 119 Exp. | 99 Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::anorith::base_experience --> <!-- observed 99, expected 119 --> |
| Gen3. [Armaldo](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/armaldo.asm#L3-L11) at level 7. | 200 Exp. | 199 Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::armaldo::base_experience --> <!-- observed 199, expected 200 --> |
| Gen3. [Bagon](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/bagon.asm#L3-L11) at level 7. | 89 Exp. | 110 Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::bagon::base_experience --> <!-- observed 110, expected 89 --> |
| Gen3. [Cradily](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/cradily.asm#L3-L11) at level 7. | 201 Exp. | 199 Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::cradily::base_experience --> <!-- observed 199, expected 201 --> |
| Gen3. [Dustox](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/dustox.asm#L3-L11) at level 7. | 160 Exp. | 161 Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::dustox::base_experience --> <!-- observed 161, expected 160 --> |
| Gen3. [Lileep](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/lileep.asm#L3-L11) at level 7. | 121 Exp. | 99 Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::lileep::base_experience --> <!-- observed 99, expected 121 --> |
| Gen3. [Silcoon](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/silcoon.asm#L3-L11) at level 7. | 71 Exp. | 72 Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::awards::hoenn::silcoon::base_experience --> <!-- observed 72, expected 71 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Same seven targets, read the EVs. | Each gives its reference EV yield. |
| Replace Silcoon with Cascoon. | 72 Exp. |
| Replace Dustox with Beautifly. | 161 Exp. |

## Effort for an active Exp. Share holder

**Cause.** [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/core.asm#L2090-L2175) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L2121-L2206) halve the experience data and pay participants and holders separately. Both passes fetch fresh, full EV yields. A participant holding Exp. Share receives both.

**Possible correction.** Give EVs once to each eligible member, including a holder that also fought. Keep both experience portions.

**Evidence.** [Exp. Share](https://wiki.pokemonwiki.com/wiki/がくしゅうそうち) 687566, [effort](https://wiki.pokemonwiki.com/wiki/努力値) 668744 and [Emerald’s single EV call per recipient](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L3337-L3421). The opponent is a level 5 trainer Magikarp.

**Crystal.** [Crystal](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/core.asm#L2104-L2193) splits the underlying stat experience too. The same holder gains 40 + 40 = 80 Speed, just like a nonholder. The [EV conversion](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5e2da5d9afb3c969ffe4b4c4575e19630605fa37) replaced the award inside both passes. <!-- crystal passes -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. The finisher holds Exp. Share. | Speed EVs gained = 1. | Speed EVs gained = 2. | [Core 5a45cbe7][game-5a45cbe7] <!-- test level::effort::active_with_exp_share --> <!-- observed 2, expected 1 --> |
| Gen3. The finisher holds Exp. Share. | Speed EVs gained = 1. | Speed EVs gained = 2. | [Gen3 a7d64730][game-a7d64730] <!-- test level::effort::active_with_exp_share --> <!-- observed 2, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove Exp. Share from the finisher. | One Speed EV. |
| Move Exp. Share to an unused reserve. | The reserve gets one Speed EV. |
| Leave the reserve empty-handed. | Zero EVs for the reserve. |

## Effort at level 100

**Cause.** [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L6995-L7109) applies the EVs before limiting the level and experience. The recipient already has level 100.

**Possible correction.** For Generation III, skip the battle EV award when the recipient is already at the level cap. Core retains the Generation II ability to train there.

**Evidence.** [Effort](https://wiki.pokemonwiki.com/wiki/努力値) 668744 distinguishes training at maximum level by generation. [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L3337-L3421) skips the recipient before the EV award. This check covers battle training only.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Level 100 Mew defeats Magikarp. | `[0, 0, 0, 0, 0, 0]` EVs. | `[0, 0, 0, 1, 0, 0]` EVs. | [Gen3 a7d64730][game-a7d64730] <!-- test level::effort::level_100_effort_depends_on_generation --> <!-- observed [0, 0, 0, 1, 0, 0], expected [0, 0, 0, 0, 0, 0] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use level 99 Mew. | One Speed EV. |
| Use Splash at level 100 and leave Magikarp standing. | Zero EVs. |

## Experience divided among participants

**Cause.** [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L7376-L7405) divides the species byte by the number of participants. For two participants against a level 14 Caterpie the division reduces 53 to 26 before multiplication by 14 and division by 7. The result is 52 each. Core follows this Generation II order deliberately in the tests.

**Possible correction.** For Gen3, find the whole award first, then divide it among eligible recipients with a minimum of one each. Apply the trainer bonus afterward.

**Evidence.** [Experience](https://wiki.pokemonwiki.com/wiki/経験値) 721914 and [Emerald’s division order](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L3292-L3328). Each member switches in once. The numbers are experience gains in party order.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Wild level 2 Magikarp, six participants. | `[1, 1, 1, 1, 1, 1]` Exp. | `[0, 0, 0, 0, 0, 0]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::six_participants_against_level_2 --> <!-- observed [0, 0, 0, 0, 0, 0], expected [1, 1, 1, 1, 1, 1] --> |
| Gen3. Trainer level 14 Caterpie, 2 participants. | `[79, 79]` Exp. | `[78, 78]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::trainer_caterpie_with_2_participants --> <!-- observed [78, 78], expected [79, 79] --> |
| Gen3. Trainer level 14 Caterpie, 3 participants. | `[52, 52, 52]` Exp. | `[51, 51, 51]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::trainer_caterpie_with_3_participants --> <!-- observed [51, 51, 51], expected [52, 52, 52] --> |
| Gen3. Trainer level 14 Caterpie, 5 participants. | `[31, 31, 31, 31, 31]` Exp. | `[30, 30, 30, 30, 30]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::trainer_caterpie_with_5_participants --> <!-- observed [30, 30, 30, 30, 30], expected [31, 31, 31, 31, 31] --> |
| Gen3. Trainer level 14 Caterpie, 6 participants. | `[25, 25, 25, 25, 25, 25]` Exp. | `[24, 24, 24, 24, 24, 24]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::trainer_caterpie_with_6_participants --> <!-- observed [24, 24, 24, 24, 24, 24], expected [25, 25, 25, 25, 25, 25] --> |
| Gen3. Trainer level 21 Magikarp, 3 participants. | `[30, 30, 30]` Exp. | `[27, 27, 27]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::trainer_magikarp_with_3_participants --> <!-- observed [27, 27, 27], expected [30, 30, 30] --> |
| Gen3. Trainer level 21 Magikarp, 6 participants. | `[15, 15, 15, 15, 15, 15]` Exp. | `[13, 13, 13, 13, 13, 13]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::trainer_magikarp_with_6_participants --> <!-- observed [13, 13, 13, 13, 13, 13], expected [15, 15, 15, 15, 15, 15] --> |
| Gen3. Wild level 14 Caterpie, 2 participants. | `[53, 53]` Exp. | `[52, 52]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::wild_caterpie_with_2_participants --> <!-- observed [52, 52], expected [53, 53] --> |
| Gen3. Wild level 14 Caterpie, 3 participants. | `[35, 35, 35]` Exp. | `[34, 34, 34]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::wild_caterpie_with_3_participants --> <!-- observed [34, 34, 34], expected [35, 35, 35] --> |
| Gen3. Wild level 14 Caterpie, 5 participants. | `[21, 21, 21, 21, 21]` Exp. | `[20, 20, 20, 20, 20]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::wild_caterpie_with_5_participants --> <!-- observed [20, 20, 20, 20, 20], expected [21, 21, 21, 21, 21] --> |
| Gen3. Wild level 14 Caterpie, 6 participants. | `[17, 17, 17, 17, 17, 17]` Exp. | `[16, 16, 16, 16, 16, 16]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::wild_caterpie_with_6_participants --> <!-- observed [16, 16, 16, 16, 16, 16], expected [17, 17, 17, 17, 17, 17] --> |
| Gen3. Wild level 21 Magikarp, 3 participants. | `[20, 20, 20]` Exp. | `[18, 18, 18]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::wild_magikarp_with_3_participants --> <!-- observed [18, 18, 18], expected [20, 20, 20] --> |
| Gen3. Wild level 21 Magikarp, 6 participants. | `[10, 10, 10, 10, 10, 10]` Exp. | `[9, 9, 9, 9, 9, 9]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::wild_magikarp_with_6_participants --> <!-- observed [9, 9, 9, 9, 9, 9], expected [10, 10, 10, 10, 10, 10] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Four participants against level 14 Caterpie. | Each gets 26 wild or 39 trainer. |
| Five participants against level 21 Magikarp. | Each gets 12 wild or 18 trainer. |
| Raise the level 2 wild Magikarp to level 3. | All six receive one point. |

## The trainer bonus for an active Exp. Share holder

**Cause.** [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L2121-L2206) pays participants and holders in separate passes. Each pass boosts 7 to 10 against a level 5 trainer Magikarp. That adds up to 20. The Gen3 result for one active holder is 14 × 1.5 = 21.

**Possible correction.** Combine participation and held shares before applying the trainer bonus to the total. Keep Core’s two separately rounded payments.

**Evidence.** [Exp. Share](https://wiki.pokemonwiki.com/wiki/がくしゅうそうち) 687566 and [Emerald’s trainer bonus](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L3366-L3391). Slot 1 is the sole participant.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Solo holder. | `21` Exp. | `20` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::experience::an_active_holder_also_earns_the_share --> <!-- observed 20, expected 21 --> |
| Gen3. Only slot 1 holds Exp. Share. | `[21, 0, 0]` Exp. | `[20, 0, 0]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::trainer_holders_1 --> <!-- observed [20, 0, 0], expected [21, 0, 0] --> |
| Gen3. Slots 1 and 2 hold Exp. Share. | `[15, 4, 0]` Exp. | `[14, 4, 0]` Exp. | [Gen3 a7d64730][game-a7d64730] <!-- test level::sharing::trainer_holders_1_2 --> <!-- observed [14, 4, 0], expected [15, 4, 0] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove the active holder’s item. | 21 Exp. with no holders. With one reserve holder, each receives 10. |
| Make the same Magikarp wild. | The active holder gets 14 alone. With one reserve holder, they get 10 and 3. |

## Friendship at the capture location and in a Luxury Ball

**Cause.** [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/level_up_happiness.asm#L1-L18) chooses the [doubled home gain](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/events/happiness_changes.asm#L5-L23) used in Crystal. No Luxury Ball bonus reaches the party record.

**Possible correction.** On Gen3, start with 5 below 100 friendship, 3 below 200 and 2 otherwise. Add one at the capture location and one for a Luxury Ball. Cap at 255. Keep the doubled home gain on Core.

**Evidence.** [Friendship](https://wiki.pokemonwiki.com/wiki/なつき度) 736873 and [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/pokemon.c#L5965-L5984). Mew reaches level 51 in New Bark Town. Only the recorded capture location, ball and starting friendship vary.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. No ball recorded, at home. Start at 0. | 6 friendship. | 10 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::at_home_starting_at_0 --> <!-- observed 10, expected 6 --> |
| Gen3. No ball recorded, at home. Start at 100. | 104 friendship. | 106 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::at_home_starting_at_100 --> <!-- observed 106, expected 104 --> |
| Gen3. No ball recorded, at home. Start at 199. | 203 friendship. | 205 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::at_home_starting_at_199 --> <!-- observed 205, expected 203 --> |
| Gen3. No ball recorded, at home. Start at 200. | 203 friendship. | 204 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::at_home_starting_at_200 --> <!-- observed 204, expected 203 --> |
| Gen3. No ball recorded, at home. Start at 218. | 221 friendship. | 222 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::at_home_starting_at_218 --> <!-- observed 222, expected 221 --> |
| Gen3. No ball recorded, at home. Start at 70. | 76 friendship. | 80 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::at_home_starting_at_70 --> <!-- observed 80, expected 76 --> |
| Gen3. No ball recorded, at home. Start at 99. | 105 friendship. | 109 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::at_home_starting_at_99 --> <!-- observed 109, expected 105 --> |
| Gen3. Luxury Ball at home. Start at 100. | 105 friendship. | 106 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::luxury_ball_at_home_starting_at_100 --> <!-- observed 106, expected 105 --> |
| Gen3. Luxury Ball at home. Start at 70. | 77 friendship. | 80 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::luxury_ball_at_home_starting_at_70 --> <!-- observed 80, expected 77 --> |
| Gen3. Luxury Ball away. Start at 100. | 104 friendship. | 103 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::luxury_ball_away_starting_at_100 --> <!-- observed 103, expected 104 --> |
| Gen3. Luxury Ball away. Start at 200. | 203 friendship. | 202 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::luxury_ball_away_starting_at_200 --> <!-- observed 202, expected 203 --> |
| Gen3. Luxury Ball away. Start at 70. | 76 friendship. | 75 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::luxury_ball_away_starting_at_70 --> <!-- observed 75, expected 76 --> |
| Gen3. Poké Ball at home. Start at 100. | 104 friendship. | 106 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::poke_ball_at_home_starting_at_100 --> <!-- observed 106, expected 104 --> |
| Gen3. Poké Ball at home. Start at 200. | 203 friendship. | 204 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::poke_ball_at_home_starting_at_200 --> <!-- observed 204, expected 203 --> |
| Gen3. Poké Ball at home. Start at 70. | 76 friendship. | 80 friendship. | [Gen3 a7d64730][game-a7d64730] <!-- test level::friendship::poke_ball_at_home_starting_at_70 --> <!-- observed 80, expected 76 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Set the capture location elsewhere. Use a Poké Ball. | 70 becomes 75, 100 becomes 103 and 200 becomes 202. |
| Level up at home from 200 in a Luxury Ball. | 204. The two bonuses happen to equal the doubled gain here. |
| Leave Mew one point short of the next level. | Friendship stays unchanged. |

## Eevee in the evening and at night

**Cause.** [GetEvoTime](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L807-L819) compares the current period with the requirement. The [caller](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L94-L105) skips only when the current value is lower. Evening and night have the higher value, so the first entry, Espeon, wins.

**Possible correction.** Skip an entry whenever the periods differ. A different test handles the Everstone comparison below.

**Evidence.** CSE [explicitly grouped evening with night](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/84aa3700588da4f091ce1f75c8aa24b0f86c1e41) and retained [that pairing on Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/evos_attacks_kanto.asm#L2059-L2065). This overrides the Ruby, Sapphire and Emerald split at noon described in [Eevee](https://wiki.pokemonwiki.com/wiki/イーブイ) 737829. All four checks raise friendship from 218 to 220 away from the capture location.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Eevee levels up in the evening. | `UMBREON` | `ESPEON` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::friendship::eevee_at_220_evening --> <!-- observed ESPEON, expected UMBREON --> |
| Gen3. Eevee levels up at night. | `UMBREON` | `ESPEON` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::friendship::eevee_at_220_night --> <!-- observed ESPEON, expected UMBREON --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change only the period to morning or day. | Espeon. |
| Reach 219 in the evening or at night. | Eevee remains unevolved. |
| Core. Repeat the same two cases at 220. | Umbreon. |

## Friendship evolution with an ordinary held item

**Cause.** [IsMonHoldingEverstone](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L430-L437) compares the full item index with 82. The [friendship branch](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L98-L105) checks carry instead of equality. Spell Tag (83), Leftovers (108) and Berry (783) all take the same path as Everstone.

**Possible correction.** Skip evolution only on an equal index. The standard level and Tyrogue checks already use equality.

**Evidence.** [Everstone](https://wiki.pokemonwiki.com/wiki/かわらずのいし) 739236, [evolution](https://wiki.pokemonwiki.com/wiki/進化) 736226 and the [CSE friendship fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/e40be0a244074f10223b36192912e81a69126561). The holder levels up to 31 in daytime and reaches 220 friendship.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Pichu holds Spell Tag. | `PIKACHU` | `PICHU` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::everstone::pichu_with_spell_tag --> <!-- observed PICHU, expected PIKACHU --> |
| Gen3. Pichu holds Leftovers. | `PIKACHU` | `PICHU` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::everstone::pichu_with_leftovers --> <!-- observed PICHU, expected PIKACHU --> |
| Gen3. Pichu holds Berry. | `PIKACHU` | `PICHU` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::everstone::pichu_with_berry --> <!-- observed PICHU, expected PIKACHU --> |
| Gen3. Eevee holds Spell Tag. | `ESPEON` | `EEVEE` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::everstone::eevee_with_spell_tag --> <!-- observed EEVEE, expected ESPEON --> |
| Gen3. Eevee holds Leftovers. | `ESPEON` | `EEVEE` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::everstone::eevee_with_leftovers --> <!-- observed EEVEE, expected ESPEON --> |
| Gen3. Eevee holds Berry. | `ESPEON` | `EEVEE` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::everstone::eevee_with_berry --> <!-- observed EEVEE, expected ESPEON --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the item to Big Pearl (81) or leave the slot empty. | Pichu becomes Pikachu. Eevee becomes Espeon. |
| Give either one Everstone (82). | Neither evolves. |
| Give the same items to Bulbasaur at 16 or Tyrogue with tied stats at 20. | Only Everstone blocks evolution. |

## Wurmple with personality remainder four

**Cause.** [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L144-L169) reads the [two personality bytes](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/constants/pokemon_data_constants.asm#L93-L100) as a word and takes its remainder modulo 10. The comparison with 4 sends every value from 4 upward to Cascoon.

**Possible correction.** Keep remainders 0 through 4 for Silcoon. Choose Cascoon starting at 5.

**Evidence.** [Wurmple](https://wiki.pokemonwiki.com/wiki/ケムッソ) 739150, [personality values](https://bulbapedia.bulbagarden.net/wiki/Personality_value#Wurmple%27s_Evolution) and [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/pokemon.c#L5568-L5575) agree on the boundary. CSE [introduced a two-byte value](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/4d689747cc2abaa3379a1e003b86fe273277c3b9) in place of the upper half of the retail personality. The input `04 00` is 1,024, with remainder 4.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Wurmple reaches level 7 with remainder 4. | `SILCOON` | `CASCOON` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::wurmple::remainder_4_at_7 --> <!-- observed CASCOON, expected SILCOON --> |
| Gen3. Wurmple reaches level 8 with remainder 4. | `SILCOON` | `CASCOON` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::wurmple::remainder_4_at_8 --> <!-- observed CASCOON, expected SILCOON --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Set the low bit of the same word, giving `04 01`. | Remainder 5 gives Cascoon at both levels. |
| Use remainders 0 through 3. | Silcoon at both levels. |
| Keep remainder 4, but stop at level 6 or give Everstone. | Wurmple remains unevolved. |

## Shedinja arrives fainted

**Cause.** [GiveShedinja](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L736-L788) calls the party addition routine while battle mode is still set. [Both battle modes](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/move_mon.asm#L188-L202) reach the [copy of the opponent’s current HP](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/move_mon.asm#L348-L387). The opponent just fainted. Wild mode copies its maximum too. Trainer mode calculates a maximum of one.

**Possible correction.** Initialize the new member’s current HP to one and calculate its maximum with the [Shedinja rule](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/move_mon.asm#L1198-L1224) after copying Ninjask’s inherited fields.

**Evidence.** [CSE’s Gen3 variant](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/ccafc12b91f91edcbb6d7d54c3b5a9b294d7fa72), [Shedinja](https://wiki.pokemonwiki.com/wiki/ヌケニン) 723016 and [Emerald’s creation routine](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/evolution_scene.c#L548-L587). Nincada reaches 20 with space in the party. [Issue 38](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues/38) concerned a missing Shedinja. Its [fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/6c11926ac98857fa014985eae3b3d9be0b6476ea) passes all eight combinations of accepting and declining Ninjask’s three moves.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Wild Magikarp at level 5. | `(1, 1)` current and maximum HP. | `(0, 18)` current and maximum HP. | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::hp_after_wild_level_5 --> <!-- observed (0, 18), expected (1, 1) --> |
| Gen3. Wild Magikarp at level 6. | `(1, 1)` current and maximum HP. | `(0, 20)` current and maximum HP. | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::hp_after_wild_level_6 --> <!-- observed (0, 20), expected (1, 1) --> |
| Gen3. Trainer Magikarp at level 5. | `(1, 1)` current and maximum HP. | `(0, 1)` current and maximum HP. | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::hp_after_trainer_level_5 --> <!-- observed (0, 1), expected (1, 1) --> |
| Gen3. Trainer Magikarp at level 6. | `(1, 1)` current and maximum HP. | `(0, 1)` current and maximum HP. | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::hp_after_trainer_level_6 --> <!-- observed (0, 1), expected (1, 1) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Start the same level 20 Shedinja directly in the party. | 1 HP out of 1. |
| Start a level 20 Ninjask under the same conditions. | 60 HP out of 60. |
| Cancel the evolution or fill the party first. | No extra member appears. |

## Shedinja and the opposing stats

**Cause.** [Wild mode](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/move_mon.asm#L371-L386) copies the opposing stats. Trainer mode calculates stats using the [opponent’s IVs and personality](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/move_mon.asm#L297-L318). [The copy from Ninjask](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L764-L788) then replaces the IVs and personality in the record without recalculating the stats.

**Possible correction.** Calculate stats after copying the inherited fields. The five entries are Attack, Defense, Speed, Special Attack and Special Defense.

**Evidence.** [CSE’s Gen3 variant](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/ccafc12b91f91edcbb6d7d54c3b5a9b294d7fa72), [Shedinja](https://wiki.pokemonwiki.com/wiki/ヌケニン) 723016 and [Emerald’s creation routine](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/evolution_scene.c#L548-L587). Nincada reaches 20 with space in the party. [Issue 38](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues/38) concerned a missing Shedinja. Its [fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/6c11926ac98857fa014985eae3b3d9be0b6476ea) passes all eight combinations of accepting and declining Ninjask’s three moves. The level 20 Hardy Shedinja has at most one EV in each stat. With 31 IVs, Attack is floor((2 × 90 + 31) × 20 / 100) + 5 = 47.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Wild Magikarp at level 5, all IVs 31. | `[47, 29, 27, 23, 23]` | `[7, 12, 14, 8, 8]` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::stats_after_wild_level_5 --> <!-- observed [7, 12, 14, 8, 8], expected [47, 29, 27, 23, 23] --> |
| Gen3. Wild Magikarp at level 6, all IVs 31. | `[47, 29, 27, 23, 23]` | `[8, 13, 16, 8, 9]` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::stats_after_wild_level_6 --> <!-- observed [8, 13, 16, 8, 9], expected [47, 29, 27, 23, 23] --> |
| Gen3. Trainer. Only Magikarp has zero IVs. | `[47, 29, 27, 23, 23]` | `[41, 23, 21, 17, 17]` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::magikarp_with_low_ivs --> <!-- observed [41, 23, 21, 17, 17], expected [47, 29, 27, 23, 23] --> |
| Gen3. Trainer. Only Nincada has zero IVs. | `[41, 23, 21, 17, 17]` | `[47, 29, 27, 23, 23]` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::nincada_with_low_ivs --> <!-- observed [47, 29, 27, 23, 23], expected [41, 23, 21, 17, 17] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Trainer. Both have 31 IVs. | `[47, 29, 27, 23, 23]` at both opposing levels. |
| Trainer. Both have zero IVs. | `[41, 23, 21, 17, 17]`. |
| Read the newly stored IVs in the two mixed cases. | They match Ninjask in both. |

## Shedinja inherits the opponent’s held item

**Cause.** [Party addition](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/move_mon.asm#L96-L104) copies the enemy item whenever battle mode is nonzero. [Shedinja’s inheritance loop](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L764-L788) starts at the moves, leaving that item in place.

**Possible correction.** Clear the new member’s item. Ninjask keeps Nincada’s item.

**Evidence.** [CSE’s Gen3 variant](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/ccafc12b91f91edcbb6d7d54c3b5a9b294d7fa72), [Shedinja](https://wiki.pokemonwiki.com/wiki/ヌケニン) 723016 and [Emerald’s creation routine](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/evolution_scene.c#L548-L587). Nincada reaches 20 with space in the party. [Issue 38](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues/38) concerned a missing Shedinja. Its [fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/6c11926ac98857fa014985eae3b3d9be0b6476ea) passes all eight combinations of accepting and declining Ninjask’s three moves. For the Sentret check, use a [level 2 Route 29 encounter](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/wild/johto_grass.asm#L1237-L1252) with its [possible Berry](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/johto/sentret.asm#L10). A level 19 Nincada with Scratch, Harden, Leech Life and Sand Attack needs one point of experience. Use Scratch, replace Harden with Double Team and decline the other two moves.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Wild Sentret holds a Berry. | `NO_ITEM` | `BERRY` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::wild_sentret_carrying_berry --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Trainer Magikarp holds Spell Tag. | `NO_ITEM` | `SPELL_TAG` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::trainer_target_with_spell_tag --> <!-- observed SPELL_TAG, expected NO_ITEM --> |
| Gen3. Trainer Magikarp holds Berry. | `NO_ITEM` | `BERRY` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::trainer_target_with_berry --> <!-- observed BERRY, expected NO_ITEM --> |
| Gen3. Wild Magikarp holds Spell Tag. | `NO_ITEM` | `SPELL_TAG` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::wild_target_with_spell_tag --> <!-- observed SPELL_TAG, expected NO_ITEM --> |
| Gen3. Wild Magikarp holds Berry. | `NO_ITEM` | `BERRY` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::wild_target_with_berry --> <!-- observed BERRY, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove Sentret’s Berry. | Shedinja holds nothing. |
| Leave either Magikarp empty-handed. | Shedinja holds nothing. |
| Check Ninjask after replacing or keeping its moves. | Ninjask keeps its Big Pearl. |

## Shedinja inherits Ninjask’s status

**Cause.** [The copy](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L764-L788) starts at the moves but copies as many bytes as the offset of the level from the start of the record. The extra byte after the level is [the status](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/constants/pokemon_data_constants.asm#L80-L117).

**Possible correction.** Copy through the level and clear the new member’s status. Leave the original status on Ninjask.

**Evidence.** [CSE’s Gen3 variant](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/ccafc12b91f91edcbb6d7d54c3b5a9b294d7fa72), [Shedinja](https://wiki.pokemonwiki.com/wiki/ヌケニン) 723016 and [Emerald’s creation routine](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/evolution_scene.c#L548-L587). Nincada reaches 20 with space in the party. [Issue 38](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues/38) concerned a missing Shedinja. Its [fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/6c11926ac98857fa014985eae3b3d9be0b6476ea) passes all eight combinations of accepting and declining Ninjask’s three moves.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Trainer battle. Nincada has poison. | `Healthy` | `Poison` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::trainer_nincada_with_poison --> <!-- observed Poison, expected Healthy --> |
| Gen3. Trainer battle. Nincada has burn. | `Healthy` | `Burn` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::trainer_nincada_with_burn --> <!-- observed Burn, expected Healthy --> |
| Gen3. Wild battle. Nincada has poison. | `Healthy` | `Poison` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::wild_nincada_with_poison --> <!-- observed Poison, expected Healthy --> |
| Gen3. Wild battle. Nincada has burn. | `Healthy` | `Burn` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::wild_nincada_with_burn --> <!-- observed Burn, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Remove Nincada’s status in either battle. | Shedinja is healthy. |
| Read Ninjask’s status instead. | Ninjask retains the burn or poison. |

## Shedinja’s capture record

**Cause.** [Shedinja’s data copy](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L764-L788) ends with a call to the [gift routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/caught_data.asm#L205-L219). It writes level zero and landmark 126. The Great Ball code survives.

**Rule to confirm.** Confirm whether CSE intends the gift marker. The code comment mentions setting caught data. The Gen3 design specifies no custom met location, so the check keeps the recorded ball, level and location from Nincada.

**Evidence.** [CSE’s Gen3 variant](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/ccafc12b91f91edcbb6d7d54c3b5a9b294d7fa72), [Shedinja](https://wiki.pokemonwiki.com/wiki/ヌケニン) 723016 and [Emerald’s creation routine](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/evolution_scene.c#L548-L587). Nincada reaches 20 with space in the party. [Issue 38](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues/38) concerned a missing Shedinja. Its [fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/6c11926ac98857fa014985eae3b3d9be0b6476ea) passes all eight combinations of accepting and declining Ninjask’s three moves. The input is a Great Ball, level 7 and landmark 2. The three bytes below are in CSE order.

**Local experiment.** A separate Gen3 build skipped the gift rewrite, cleared the new member’s item and status, initialized its HP and recalculated stats after copying through the level. It also used equality for the period and Everstone comparisons and split Wurmple at 5. All 836 evolution checks passed. The report uses the unmodified build.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Trainer battle. Read Shedinja’s capture bytes. | `[3, 7, 2]` | `[3, 0, 126]` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::origin_after_trainer --> <!-- observed [3, 0, 126], expected [3, 7, 2] --> |
| Gen3. Wild battle. Read Shedinja’s capture bytes. | `[3, 7, 2]` | `[3, 0, 126]` | [Gen3 a7d64730][game-a7d64730] <!-- test evolution::shedinja::origin_after_wild --> <!-- observed [3, 0, 126], expected [3, 7, 2] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use the gift values in Nincada’s record. | The recorded values stay `[3, 0, 126]`. |
| Read Ninjask in both original cases. | The original values stay `[3, 7, 2]`. |

## Coins scattered by each side

**Cause.** [Pay Day](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/pay_day.asm#L1-L24) reads the user’s level from either battler and doubles it. Both results go into the same three-byte total.

**Possible correction.** On Gen3 add five times the level for a player hit. Keep the carry into the next byte and let the opponent show the message without adding to the total.

**Evidence.** [Pay Day](https://wiki.pokemonwiki.com/wiki/ネコにこばん) 695179 gives the multiplier by generation. [The Generation III effect](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L2583-L2593) checks the attacking side before adding the award. [Crystal](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/move_effects/pay_day.asm) gives both users credit. The tests inspect the counter before either side can collect it.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. One hit at level 1. | 5 coins. | 2 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_1::player --> <!-- observed 2, expected 5 --> |
| Gen3. Opponent. One hit at level 1. | 0 coins. | 2 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_1::opponent --> <!-- observed 2, expected 0 --> |
| Gen3. Player. One hit at level 30. | 150 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_30::player --> <!-- observed 60, expected 150 --> |
| Gen3. Opponent. One hit at level 30. | 0 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_30::opponent --> <!-- observed 60, expected 0 --> |
| Gen3. Player. One hit at level 51. | 255 coins. | 102 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_51::player --> <!-- observed 102, expected 255 --> |
| Gen3. Opponent. One hit at level 51. | 0 coins. | 102 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_51::opponent --> <!-- observed 102, expected 0 --> |
| Gen3. Player. One hit at level 52. | 260 coins. | 104 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_52::player --> <!-- observed 104, expected 260 --> |
| Gen3. Opponent. One hit at level 52. | 0 coins. | 104 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_52::opponent --> <!-- observed 104, expected 0 --> |
| Gen3. Player. One hit at level 63. | 315 coins. | 126 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_63::player --> <!-- observed 126, expected 315 --> |
| Gen3. Opponent. One hit at level 63. | 0 coins. | 126 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_63::opponent --> <!-- observed 126, expected 0 --> |
| Gen3. Player. One hit at level 64. | 320 coins. | 128 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_64::player --> <!-- observed 128, expected 320 --> |
| Gen3. Opponent. One hit at level 64. | 0 coins. | 128 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_64::opponent --> <!-- observed 128, expected 0 --> |
| Gen3. Player. One hit at level 100. | 500 coins. | 200 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_100::player --> <!-- observed 200, expected 500 --> |
| Gen3. Opponent. One hit at level 100. | 0 coins. | 200 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::level_100::opponent --> <!-- observed 200, expected 0 --> |
| Gen3. Player. Two hits at level 30. | 300 coins. | 120 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::two_hits_add_two_amounts::player --> <!-- observed 120, expected 300 --> |
| Gen3. Opponent. Two hits at level 30. | 0 coins. | 120 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::two_hits_add_two_amounts::opponent --> <!-- observed 120, expected 0 --> |
| Gen3. Player. Pay Day then Tackle at level 30. | 150 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::tackle_keeps_the_first_amount::player --> <!-- observed 60, expected 150 --> |
| Gen3. Opponent. Pay Day then Tackle at level 30. | 0 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::tackle_keeps_the_first_amount::opponent --> <!-- observed 60, expected 0 --> |
| Gen3. Player. Two hits at level 63. | 630 coins. | 252 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::before_the_second_byte::player --> <!-- observed 252, expected 630 --> |
| Gen3. Opponent. Two hits at level 63. | 0 coins. | 252 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::before_the_second_byte::opponent --> <!-- observed 252, expected 0 --> |
| Gen3. Player. Two hits at level 64. | 640 coins. | 256 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_carry_on_the_second_hit::player --> <!-- observed 256, expected 640 --> |
| Gen3. Opponent. Two hits at level 64. | 0 coins. | 256 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_carry_on_the_second_hit::opponent --> <!-- observed 256, expected 0 --> |
| Gen3. Player. Level 30 against Splash at level 40. | 150 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::only_one_side_uses_pay_day::player --> <!-- observed 60, expected 150 --> |
| Gen3. Opponent. Level 30 against Splash at level 40. | 0 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::only_one_side_uses_pay_day::opponent --> <!-- observed 60, expected 0 --> |
| Gen3. Player. Level 30 against Pay Day at level 40. | 150 coins. | 140 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::both_sides_use_pay_day::player --> <!-- observed 140, expected 150 --> |
| Gen3. Opponent. Level 30 against Pay Day at level 40. | 200 coins. | 140 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::both_sides_use_pay_day::opponent --> <!-- observed 140, expected 200 --> |
| Gen3. Player. Level 30 against Eevee. | 150 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_normal_hit_scatter_value::player --> <!-- observed 60, expected 150 --> |
| Gen3. Opponent. Level 30 against Eevee. | 0 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_normal_hit_scatter_value::opponent --> <!-- observed 60, expected 0 --> |
| Gen3. Player. Level 30 at −1 accuracy, roll 0. | 150 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_hit_with_reduced_accuracy::player --> <!-- observed 60, expected 150 --> |
| Gen3. Opponent. Level 30 at −1 accuracy, roll 0. | 0 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_hit_with_reduced_accuracy::opponent --> <!-- observed 60, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change only Pay Day to Tackle at the seven levels on either side. | 0 coins. |
| Change the target from Eevee to Gastly, or change the accuracy roll to 255. | 0 coins. |
| Core. Both sides hit at levels 30 and 40. | 140 coins. |

## Pay Day against a substitute

**Cause.** [Pay Day](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/pay_day.asm#L1-L24) adds coins without checking which HP pool lost the damage.

**Possible correction.** On Gen3 skip the effect when the hit landed on a substitute. Preserve the hit target through the turn even if the substitute has just broken.

**Evidence.** [Pay Day by generation](https://bulbapedia.bulbagarden.net/wiki/Pay_Day_(move)#Generation_III) and the [Generation III effect check](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L2261-L2268). Emerald clears the [substitute flag at move end](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L4381-L4387), after checking the effect. The tests verify both the hit target and whether the substitute remains.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. Level 30. The substitute survives. | 0 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_surviving_substitute::player --> <!-- observed 60, expected 0 --> |
| Gen3. Opponent. Level 30. The substitute survives. | 0 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_surviving_substitute::opponent --> <!-- observed 60, expected 0 --> |
| Gen3. Player. Level 100. The substitute breaks. | 0 coins. | 200 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_broken_substitute::player --> <!-- observed 200, expected 0 --> |
| Gen3. Opponent. Level 100. The substitute breaks. | 0 coins. | 200 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::coins::a_broken_substitute::opponent --> <!-- observed 200, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Protect against Pay Day. | No coin message or credit. |
| Core. Leave the substitute intact or break it. | 60 or 200 coins respectively. |
| Hit at level 30 without a substitute. | The coin message appears on either side. |

## Collecting Pay Day money

**Cause.** [CheckPayDay](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L8265-L8298) correctly doubles the accumulated amount once when a holder took part. The discrepancy starts in [Pay Day](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/pay_day.asm#L1-L24). The trainer prize and Mom’s share are separate.

**Possible correction.** Correct the amount when the attack lands. Use the level on that turn, before any experience gain. Keep the existing prize split and Amulet Coin handling.

**Evidence.** [Pay Day](https://wiki.pokemonwiki.com/wiki/ネコにこばん) 695179, [Amulet Coin](https://wiki.pokemonwiki.com/wiki/おまもりこばん) 688904, [savings](https://wiki.pokemonwiki.com/wiki/ちょきん) 712836 and [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L7450-L7462). The paired level-up cases start one point short of level 31. Trainer prizes are 112 for the two level 7 Magikarp, 480 for the three level 30 opponents and 800 for the single level 25 opponent.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Wild battle. No Amulet Coin. | Gain 150. | Gain 60. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::a_wild_victory_pays_the_recorded_amount --> <!-- observed 60, expected 150 --> |
| Gen3. Wild battle. Lead holds Amulet Coin. | Gain 300. | Gain 120. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::an_active_amulet_coin_doubles_the_amount --> <!-- observed 120, expected 300 --> |
| Gen3. Wild battle. Reserve holds Amulet Coin and stays out. | Gain 150. | Gain 60. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::an_unused_amulet_coin_gives_no_bonus --> <!-- observed 60, expected 150 --> |
| Gen3. Wild battle. Amulet Coin enters after Pay Day. | Gain 300. | Gain 120. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::sending_in_an_amulet_coin_after_pay_day_doubles_the_amount --> <!-- observed 120, expected 300 --> |
| Gen3. Wild battle. Amulet Coin leaves after Pay Day. | Gain 300. | Gain 120. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::withdrawing_an_amulet_coin_holder_keeps_the_bonus --> <!-- observed 120, expected 300 --> |
| Gen3. Wild battle. Both holders participate. | Gain 300. | Gain 120. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::a_second_amulet_coin_cannot_double_the_bonus_again --> <!-- observed 120, expected 300 --> |
| Gen3. Wild opponent alone uses Pay Day. | Balance 0. | Balance 60. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::a_wild_opponent_uses_pay_day --> <!-- observed 60, expected 0 --> |
| Gen3. One knockout plus the trainer prize. | Balance 950. | Balance 860. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::a_trainer_knockout_adds_coins_to_the_prize --> <!-- observed 860, expected 950 --> |
| Gen3. Same win with Amulet Coin. | Balance 1900. | Balance 1720. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::amulet_coin_doubles_both_coins_and_prize --> <!-- observed 1720, expected 1900 --> |
| Gen3. Persian scores three knockouts from a starting balance of 100. | Balance 1030. | Balance 760. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::three_trainer_opponents_and_pay_day --> <!-- observed 760, expected 1030 --> |
| Gen3. Pay Day at level 30, then 31. | Balance 417. | Balance 234. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::pay_day_before_level_31_and_pay_day_after --> <!-- observed 234, expected 417 --> |
| Gen3. Pay Day at level 30, Tackle at 31. | Balance 262. | Balance 172. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::pay_day_before_level_31_and_tackle_after --> <!-- observed 172, expected 262 --> |
| Gen3. Tackle at level 30, Pay Day at 31. | Balance 267. | Balance 174. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::tackle_before_level_31_and_pay_day_after --> <!-- observed 174, expected 267 --> |
| Gen3. Mom takes one quarter of the trainer prize. Without Amulet Coin. | Balance 950. | Balance 800. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::reward::save_only_from_the_prize_with_no_item --> <!-- observed 800, expected 950 --> |
| Gen3. Mom takes one quarter of the trainer prize. With Amulet Coin. | Balance 1800. | Balance 1500. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::reward::save_only_from_the_prize_with_amulet_coin --> <!-- observed 1500, expected 1800 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change Pay Day to Tackle in each wild battle. | No money gained. |
| Use Tackle before and after leveling up. | 112. |
| Use Slash for all three trainer knockouts. | 580 including the starting 100. |
| Use Tackle and send one quarter home. Start at 100 with 500 saved. | 700 in the wallet and 700 saved. With Amulet Coin, 1,300 and 900. |
| Win with at most 59 spaces left in the wallet. | The wallet stops at 999,999. |

## Pay Day in the Battle Tower

**Cause.** [CheckPayDay](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L8265-L8298) checks the Tower flag after depositing the coins and displaying the message. The flag only changes the display cleanup.

**Possible correction.** Skip collection before crediting a Gen3 Tower win. Core keeps the Crystal behavior.

**Evidence.** [Pay Day](https://wiki.pokemonwiki.com/wiki/ネコにこばん) 695179 excludes battle facilities. In Generation III the [Tower win script](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/data/battle_scripts_1.s#L3027-L3049) omits the payment from a [regular win](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/data/battle_scripts_1.s#L2936-L2942). This case uses one opposing member to isolate payment from the [Gen3 reserve loader](../tests/battles/link/party.rs).

**Crystal.** The general facility rule conflicts with Crystal. Its [Tower path](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/core.asm#L2400-L2417) still reaches [payment](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/core.asm#L8326-L8360). Restoring [the saved party](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/menus/save.asm#L756-L764) leaves the [wallet](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/ram/wram.asm#L3093) outside [the restored region](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/ram/wram.asm#L3411). A three-opponent replay on original Crystal and Core pays 180. The Core expectation follows that specific interaction.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Level 30 Pay Day in the Tower. | 0 coins. | 60 coins. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::wallet::tower_coins_follow_the_generation --> <!-- observed 60, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change only the attack to Tackle. | 0 coins. |
| Core and Crystal. Three level 30 enemies, starting at 100. | 280 with Pay Day and 100 with Slash. No experience either way. |

## Pokérus reaches only one neighbor

**Cause.** The [party scan](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/pokerus/pokerus.asm#L7-L17) branches at the first active infection. The [spread routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/pokerus/pokerus.asm#L62-L122) chooses a direction and returns after one infection or a cured neighbor.

**Possible correction.** On Gen3 use one successful spread decision for the party. Check both neighbors of each original source and keep new infections from spreading immediately.

**Evidence.** [Pokérus](https://wiki.pokemonwiki.com/wiki/ポケルス) 652049, [Generation III spread](https://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9rus#Generation_III) and [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/pokemon.c#L6194-L6220). The [Generation II rule](https://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9rus#Generation_II) sends the infection one way. A successful roll is followed by a forward choice if the engine asks for one. The tables show decimal bytes in party order. 0 means susceptible, 16 cured and 18 active with two days left.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. One active member in the middle. | `[18, 18, 18]` | `[0, 18, 18]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::between_two_susceptible_neighbors --> <!-- observed [0, 18, 18], expected [18, 18, 18] --> |
| Gen3. Cured member on the right. | `[18, 18, 16]` | `[0, 18, 16]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::cured_neighbor_to_the_right --> <!-- observed [0, 18, 16], expected [18, 18, 16] --> |
| Gen3. Two sources in slots 1 and 5. | `[18, 18, 0, 18, 18, 18]` | `[18, 18, 0, 0, 18, 0]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::nonadjacent_sources --> <!-- observed [18, 18, 0, 0, 18, 0], expected [18, 18, 0, 18, 18, 18] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change just the left neighbor to cured. | `[16, 18, 18]`. |
| Change just the right neighbor of that party to cured. | `[16, 18, 16]`. |
| Remove the source in slot 5. | `[18, 18, 0, 0, 0, 0]`. |

## Pokérus days after transmission

**Cause.** The [infection step](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/pokerus/pokerus.asm#L112-L122) copies the high nibble and calculates a fresh duration from the strain. That matches Crystal.

**Possible correction.** On Gen3 copy the whole byte from the active source. Reserve the duration calculation for a spontaneous infection.

**Evidence.** [Pokérus](https://wiki.pokemonwiki.com/wiki/ポケルス) 652049 distinguishes copying from resetting. [Generation II](https://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9rus#Generation_II) resets the days and [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/pokemon.c#L6194-L6220) copies them. The high four bits store the strain and the low four bits store the days. The pair gives the source and recipient bytes in decimal.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Strain 1 with 1 day left. | `[17, 17]` | `[17, 18]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_1_with_1_day --> <!-- observed [17, 18], expected [17, 17] --> |
| Gen3. Strain 2 with 1 day left. | `[33, 33]` | `[33, 35]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_2_with_1_day --> <!-- observed [33, 35], expected [33, 33] --> |
| Gen3. Strain 2 with 2 days left. | `[34, 34]` | `[34, 35]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_2_with_2_days --> <!-- observed [34, 35], expected [34, 34] --> |
| Gen3. Strain 3 with 1 day left. | `[49, 49]` | `[49, 52]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_3_with_1_day --> <!-- observed [49, 52], expected [49, 49] --> |
| Gen3. Strain 3 with 2 days left. | `[50, 50]` | `[50, 52]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_3_with_2_days --> <!-- observed [50, 52], expected [50, 50] --> |
| Gen3. Strain 3 with 3 days left. | `[51, 51]` | `[51, 52]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_3_with_3_days --> <!-- observed [51, 52], expected [51, 51] --> |
| Gen3. Strain 5 with 1 day left. | `[81, 81]` | `[81, 82]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_5_with_1_day --> <!-- observed [81, 82], expected [81, 81] --> |
| Gen3. Strain 6 with 1 day left. | `[97, 97]` | `[97, 99]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_6_with_1_day --> <!-- observed [97, 99], expected [97, 97] --> |
| Gen3. Strain 6 with 2 days left. | `[98, 98]` | `[98, 99]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_6_with_2_days --> <!-- observed [98, 99], expected [98, 98] --> |
| Gen3. Strain 7 with 1 day left. | `[113, 113]` | `[113, 116]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_7_with_1_day --> <!-- observed [113, 116], expected [113, 113] --> |
| Gen3. Strain 7 with 2 days left. | `[114, 114]` | `[114, 116]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_7_with_2_days --> <!-- observed [114, 116], expected [114, 114] --> |
| Gen3. Strain 7 with 3 days left. | `[115, 115]` | `[115, 116]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::strain_7_with_3_days --> <!-- observed [115, 116], expected [115, 115] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change only the duration to the full two, three or four days for each strain. | Both members have the original byte. |
| Change the source to a cured member. | No transmission. |
| Core. Start strain 3 with one day left. | `[49, 52]`. The recipient starts with four days. |

## A four-day Pokérus infection between party members

**Cause.** The [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/events/pokerus/pokerus.asm#L79-L111) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/pokerus/pokerus.asm#L79-L111) scans mask the next member’s day count with 3. Four days become zero, even though the [initial check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/events/pokerus/pokerus.asm#L1-L17) recognizes all four bits. This happens before the routine can pass the second infection to the third member.

**Possible correction.** Check all four bits when looking for a cured member in either direction. Changing just those masks from `$03` to `$0f` in separate local builds passed the eight cases per branch. Gen3 also needs the spread rule above.

**Evidence.** [Pokérus](https://wiki.pokemonwiki.com/wiki/ポケルス) 652049 defines four days as active. In the [Generation II procedure](https://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9rus#Generation_II) a second active member becomes the spreader. The first member has strain 1 with two days left. Choose forward so the second can pass its own strain to the third. [Generation III](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/pokemon.c#L6194-L6220) also infects that neighbor, irrespective of direction.

**Crystal.** The exact [two-bit test](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/events/pokerus/pokerus.asm#L79-L111) is present in original Crystal. The same six controls pass there and the two active pairs give the same unexpected bytes. This is an inherited edge case. Keep the four-day member infectious because the documented rule distinguishes active from cured and changing only the lead to cured restores transmission. <!-- crystal matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Strain 3 in slot 2, four days left. | `[18, 52, 52]` | `[18, 52, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test post_battle::pokerus::active_lead_followed_by_strain_3_with_4_days --> <!-- observed [18, 52, 0], expected [18, 52, 52] --> |
| Core. Strain 7 in slot 2, four days left. | `[18, 116, 116]` | `[18, 116, 0]` | [Core 5a45cbe7][game-5a45cbe7] <!-- test post_battle::pokerus::active_lead_followed_by_strain_7_with_4_days --> <!-- observed [18, 116, 0], expected [18, 116, 116] --> |
| Gen3. Strain 3 in slot 2, four days left. | `[18, 52, 52]` | `[18, 52, 0]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::active_lead_followed_by_strain_3_with_4_days --> <!-- observed [18, 52, 0], expected [18, 52, 52] --> |
| Gen3. Strain 7 in slot 2, four days left. | `[18, 116, 116]` | `[18, 116, 0]` | [Gen3 a7d64730][game-a7d64730] <!-- test post_battle::pokerus::active_lead_followed_by_strain_7_with_4_days --> <!-- observed [18, 116, 0], expected [18, 116, 116] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change the first member’s remaining days from 2 to 0. | Slot 3 receives 52 or 116, the second member’s full byte. |
| Keep the lead active and set the second member’s remaining days to zero. | Slot 3 stays clear. |
| Cure both. | No spread or random draw. |

## Dive Ball while surfing on Pikachu

**Cause.** Gen3’s [Dive Ball](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L220-L233) checks `PLAYER_SURF` and fishing. [GetSurfType](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/overworld.asm#L432-L447) assigns a separate state to Pikachu for its sprite. The [Surf command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/overworld.asm#L353-L357) recognizes both.

**Possible correction.** Accept both surfing states before checking for fishing.

**Evidence.** [CSE’s surfing and fishing rule](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/8397a9d65d884115b71b53406d4d341bac597593) calls for 3.5× when surfing. [ダイブボール](https://wiki.pokemonwiki.com/wiki/ダイブボール) 707627 describes the different underwater condition in retail Generation III. Use the explicit CSE rule. The [Tentacool pair](../tests/battles/bag/dive_ball.rs) keeps both party members and the level 20 wild target fixed. Only the mount changes. This tests an alternate field state. The [ordinary HM list](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/kanto/pikachu.asm) does not give Pikachu Surf, so ordinary access to this state is unconfirmed.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Surf on Pikachu against Eevee. | Modified rate 52. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::dive_ball::pikachu_eevee --> <!-- observed 15, expected 52 --> |
| Gen3. Surf on Pikachu against Gyarados. | Modified rate 52. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::dive_ball::pikachu_gyarados --> <!-- observed 15, expected 52 --> |
| Gen3. Surf on Pikachu against Magikarp. | Modified rate 255. | Modified rate 85. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::dive_ball::pikachu_magikarp --> <!-- observed 85, expected 255 --> |
| Gen3. Surf on Pikachu against Squirtle. | Modified rate 52. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::dive_ball::pikachu_squirtle --> <!-- observed 15, expected 52 --> |
| Gen3. Surf on Pikachu against Tentacool. | Modified rate 221. | Modified rate 63. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::dive_ball::pikachu_surf_tentacool --> <!-- observed 63, expected 221 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Surf on Lapras instead. | 52 on Eevee, Squirtle and Gyarados, 255 on Magikarp and 221 on Tentacool. |
| Stand on land with the first four targets. | 15 on the first three and 85 on Magikarp. |
| Fish from land. | The surfing rates apply. |

## Heavy Ball and the weight adjustment

**Cause.** The [weight routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L336-L417) adds or subtracts in B. The [caller](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L77-L94) reads the unmodified `wEnemyMonCatchRate` instead. B also needs to start with the actual species rate.

**Possible correction.** Apply the weight adjustment to a local copy of the base rate, clamp it to 1 through 255 and use it in the multiplication. Leave the species rate alone for later throws.

**Evidence.** [CSE’s capture formula](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/1b6c691030cabe58b239a2cc96655a0be978ebef) and the [five bands](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L336-L341) specify an addition before the HP factor. [ヘビーボール](https://wiki.pokemonwiki.com/wiki/ヘビーボール) 669510 gives the same Generation II boundaries. At full HP Eevee starts at 45, loses 20 and should give 8. Snorlax starts at 25, gains 40 and should give 21. Use the [capture rates by species](capture-sources.md) and change just the ball for each [throw](../tests/battles/bag/heavy_ball.rs).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Heavy Ball against Aggron. | Modified rate 25. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_aggron --> <!-- observed 15, expected 25 --> |
| Gen3. Heavy Ball against Blaziken. | Modified rate 8. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_blaziken --> <!-- observed 15, expected 8 --> |
| Gen3. Heavy Ball against Camerupt. | Modified rate 56. | Modified rate 50. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_camerupt --> <!-- observed 50, expected 56 --> |
| Gen3. Heavy Ball against Combusken. | Modified rate 8. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_combusken --> <!-- observed 15, expected 8 --> |
| Gen3. Heavy Ball against Dragonite. | Modified rate 21. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_dragonite --> <!-- observed 15, expected 21 --> |
| Gen3. Heavy Ball against Eevee. | Modified rate 8. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_eevee --> <!-- observed 15, expected 8 --> |
| Gen3. Heavy Ball against Gastly. | Modified rate 56. | Modified rate 63. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_gastly --> <!-- observed 63, expected 56 --> |
| Gen3. Heavy Ball against Golem. | Modified rate 21. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_golem --> <!-- observed 15, expected 21 --> |
| Gen3. Heavy Ball against Gyarados. | Modified rate 21. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_gyarados --> <!-- observed 15, expected 21 --> |
| Gen3. Heavy Ball against Hariyama. | Modified rate 73. | Modified rate 66. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_hariyama --> <!-- observed 66, expected 73 --> |
| Gen3. Heavy Ball against Lapras. | Modified rate 21. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_lapras --> <!-- observed 15, expected 21 --> |
| Gen3. Heavy Ball against Lugia. | Modified rate 7. | Modified rate 1. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_lugia --> <!-- observed 1, expected 7 --> |
| Gen3. Heavy Ball against Magnemite. | Modified rate 56. | Modified rate 63. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_magnemite --> <!-- observed 63, expected 56 --> |
| Gen3. Heavy Ball against Mantine. | Modified rate 15. | Modified rate 8. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_mantine --> <!-- observed 8, expected 15 --> |
| Gen3. Heavy Ball against Metagross. | Modified rate 14. | Modified rate 1. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_metagross --> <!-- observed 1, expected 14 --> |
| Gen3. Heavy Ball against Mew. | Modified rate 8. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_mew --> <!-- observed 15, expected 8 --> |
| Gen3. Heavy Ball against Onix. | Modified rate 21. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_onix --> <!-- observed 15, expected 21 --> |
| Gen3. Heavy Ball against Pikachu. | Modified rate 56. | Modified rate 63. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_pikachu --> <!-- observed 63, expected 56 --> |
| Gen3. Heavy Ball against Rayquaza. | Modified rate 7. | Modified rate 1. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_rayquaza --> <!-- observed 1, expected 7 --> |
| Gen3. Heavy Ball against Regirock. | Modified rate 7. | Modified rate 1. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_regirock --> <!-- observed 1, expected 7 --> |
| Gen3. Heavy Ball against Snorlax. | Modified rate 21. | Modified rate 8. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_snorlax --> <!-- observed 8, expected 21 --> |
| Gen3. Heavy Ball against Squirtle. | Modified rate 8. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_squirtle --> <!-- observed 15, expected 8 --> |
| Gen3. Heavy Ball against Steelix. | Modified rate 18. | Modified rate 8. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_steelix --> <!-- observed 8, expected 18 --> |
| Gen3. Heavy Ball against Tauros. | Modified rate 8. | Modified rate 15. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_tauros --> <!-- observed 15, expected 8 --> |
| Gen3. Heavy Ball against Voltorb. | Modified rate 56. | Modified rate 63. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_voltorb --> <!-- observed 63, expected 56 --> |
| Gen3. Heavy Ball against Wailord. | Modified rate 30. | Modified rate 20. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::heavy_ball::against_wailord --> <!-- observed 20, expected 30 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Throw a Poké Ball at each of the same targets. | All 26 give the unadjusted value in the Actual column. |
| Keep the Heavy Ball and use Mewtwo or Rhydon in the neutral band. | 1 for Mewtwo and 20 for Rhydon. |
| After the first failure, try a Poké Ball. | The original species rate is intact. |

## Moon Ball and other evolution items

**Cause.** [Moon Ball](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L434-L465) tests whether the result in DE is nonzero. [DetermineEvolutionItemResults](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L684-L722) starts with zero. [GetEvoItem](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/evolve.asm#L789-L799) reads an item into DE. After rejecting it the search skips the species and can return that item number as a species.

**Possible correction.** Clear the result at the start of each search iteration or return zero explicitly on reaching the terminator.

**Evidence.** [ムーンボール](https://wiki.pokemonwiki.com/wiki/ムーンボール) 669514 describes the original Burn Heal error. [CSE fixed it](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/7239b7d8cece354025e96d10e14c60704187d741) and [adapted it to 16-bit items](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/f54acb152cb0318a2412bf3fafcc9cb9d27e456e). Use a direct Moon Stone evolution as the condition. [Compare](../tests/battles/bag/moon_ball.rs) a real match, a nonmatching stone and no item evolution. See the [capture rules](sources.md#catching-pokémon).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Moon Ball against Eevee. | Modified rate 15. | Modified rate 60. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_eevee --> <!-- observed 60, expected 15 --> |
| Gen3. Moon Ball against Exeggcute. | Modified rate 30. | Modified rate 120. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_exeggcute --> <!-- observed 120, expected 30 --> |
| Gen3. Moon Ball against Gloom. | Modified rate 40. | Modified rate 160. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_gloom --> <!-- observed 160, expected 40 --> |
| Gen3. Moon Ball against Growlithe. | Modified rate 63. | Modified rate 253. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_growlithe --> <!-- observed 253, expected 63 --> |
| Gen3. Moon Ball against Pikachu. | Modified rate 63. | Modified rate 253. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_pikachu --> <!-- observed 253, expected 63 --> |
| Gen3. Moon Ball against Poliwhirl. | Modified rate 40. | Modified rate 160. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_poliwhirl --> <!-- observed 160, expected 40 --> |
| Gen3. Moon Ball against Shellder. | Modified rate 63. | Modified rate 253. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_shellder --> <!-- observed 253, expected 63 --> |
| Gen3. Moon Ball against Staryu. | Modified rate 75. | Modified rate 255. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_staryu --> <!-- observed 255, expected 75 --> |
| Gen3. Moon Ball against Sunkern. | Modified rate 78. | Modified rate 255. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_sunkern --> <!-- observed 255, expected 78 --> |
| Gen3. Moon Ball against Vulpix. | Modified rate 63. | Modified rate 253. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_vulpix --> <!-- observed 253, expected 63 --> |
| Gen3. Moon Ball against Weepinbell. | Modified rate 40. | Modified rate 160. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::moon_ball::against_weepinbell --> <!-- observed 160, expected 40 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use a Poké Ball against the same eleven targets. | Each gives the unboosted rate. |
| Use a Moon Ball against Clefairy or Jigglypuff. | 200 and 226 with the intended bonus. |
| Use a Moon Ball against Squirtle. | 15 with no bonus. |

## Nest Ball and fractional multipliers

**Cause.** [Nest Ball](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L234-L245) divides by five before [multiplying by the species rate](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L77-L94). At level 10 and full HP, Eevee has 34 HP. Taking the integer part of 34 × 31 / 5 gives 210, then 210 × 45 / 102 gives 92. Keeping the fraction until the final division gives 93.

**Rule to confirm.** The tests keep the full product through division. Confirm whether the intermediate truncation is intentional. Delaying division by five until after the multiplication restores the expected rates.

**Evidence.** Use [the Nest Ball rule](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/49ce106a094f97cc0bf42a40a4585d49f8779785) with [CSE’s capture formula](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/1b6c691030cabe58b239a2cc96655a0be978ebef). For a full-health Eevee, 45 × (41 − level) / 15 is an integer. The game’s documented expression gives no intermediate rounding step. [ネストボール](https://wiki.pokemonwiki.com/wiki/ネストボール) 733171 gives a different retail multiplier. Use CSE’s expression and record the rounding choice here.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Full HP Eevee at level 2. | Modified rate 117. | Modified rate 116. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_2 --> <!-- observed 116, expected 117 --> |
| Gen3. Full HP Eevee at level 5. | Modified rate 108. | Modified rate 107. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_5 --> <!-- observed 107, expected 108 --> |
| Gen3. Full HP Eevee at level 10. | Modified rate 93. | Modified rate 92. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_10 --> <!-- observed 92, expected 93 --> |
| Gen3. Full HP Eevee at level 13. | Modified rate 84. | Modified rate 83. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_13 --> <!-- observed 83, expected 84 --> |
| Gen3. Full HP Eevee at level 15. | Modified rate 78. | Modified rate 77. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_15 --> <!-- observed 77, expected 78 --> |
| Gen3. Full HP Eevee at level 20. | Modified rate 63. | Modified rate 62. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_20 --> <!-- observed 62, expected 63 --> |
| Gen3. Full HP Eevee at level 29. | Modified rate 36. | Modified rate 35. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_29 --> <!-- observed 35, expected 36 --> |
| Gen3. Full HP Eevee at level 30. | Modified rate 33. | Modified rate 32. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_30 --> <!-- observed 32, expected 33 --> |
| Gen3. Full HP Eevee at level 32. | Modified rate 27. | Modified rate 26. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_32 --> <!-- observed 26, expected 27 --> |
| Gen3. Full HP Eevee at level 33. | Modified rate 24. | Modified rate 23. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_33 --> <!-- observed 23, expected 24 --> |
| Gen3. Full HP Eevee at level 34. | Modified rate 21. | Modified rate 20. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_34 --> <!-- observed 20, expected 21 --> |
| Gen3. Full HP Eevee at level 35. | Modified rate 18. | Modified rate 17. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::nest_ball::level_35 --> <!-- observed 17, expected 18 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Keep the same level and make the intermediate result divisible by five by changing only the HP IV. | All ten applicable cases give the exact rate. |
| Use a Poké Ball at levels 2 and 10. | 15 for both levels. |
| Use a Nest Ball at levels 36 and 37. | 15 on both sides of the minimum multiplier. |

## Timer Ball on the opening turns

**Cause.** [BattleTurn](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L141-L149) increments the count before the player acts. [TimerBallMultiplier](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L257-L272) uses this value directly, counting the current turn as completed.

**Possible correction.** Subtract the current turn before computing the multiplier. Check for the ten-turn cap before multiplying.

**Evidence.** [タイマーボール](https://wiki.pokemonwiki.com/wiki/タイマーボール) 669505 counts the first turn as zero. Use [the Timer Ball rule](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/9713e579a97622686a0144f4092236121162f132) for the increase of 0.3 per completed turn and a maximum of 4. The [tests](../tests/battles/bag/timer_ball.rs) play the turns before the throw. A full-health Eevee starts at 15.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Throw after 0 turns. | Modified rate 15. | Modified rate 19. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_0_turns --> <!-- observed 19, expected 15 --> |
| Gen3. Throw after 1 turn. | Modified rate 19. | Modified rate 24. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_1_turn --> <!-- observed 24, expected 19 --> |
| Gen3. Throw after 2 turns. | Modified rate 24. | Modified rate 28. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_2_turns --> <!-- observed 28, expected 24 --> |
| Gen3. Throw after 3 turns. | Modified rate 28. | Modified rate 33. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_3_turns --> <!-- observed 33, expected 28 --> |
| Gen3. Throw after 4 turns. | Modified rate 33. | Modified rate 37. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_4_turns --> <!-- observed 37, expected 33 --> |
| Gen3. Throw after 5 turns. | Modified rate 37. | Modified rate 42. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_5_turns --> <!-- observed 42, expected 37 --> |
| Gen3. Throw after 6 turns. | Modified rate 42. | Modified rate 46. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_6_turns --> <!-- observed 46, expected 42 --> |
| Gen3. Throw after 7 turns. | Modified rate 46. | Modified rate 51. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_7_turns --> <!-- observed 51, expected 46 --> |
| Gen3. Throw after 8 turns. | Modified rate 51. | Modified rate 55. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_8_turns --> <!-- observed 55, expected 51 --> |
| Gen3. Throw after 9 turns. | Modified rate 55. | Modified rate 60. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::after_9_turns --> <!-- observed 60, expected 55 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Play ten turns before throwing. | The multiplier reaches 4 and the rate is 60. |
| Play one additional turn. | The rate stays 60. |
| Throw a Poké Ball on the first turn. | 15. |

## Timer Ball in long battles

**Cause.** The [multiplier](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L257-L272) calculates three times the turn count plus ten in a byte, then caps it. On turn 82 this gives 256, which wraps to zero. [The minimum rate](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L138-L151) lifts it to 1. The [turn counter](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L141-L149) saturates at 255, where the wrapped multiplier stays at 7/10.

**Possible correction.** Cap at ten completed turns before multiplying. Subtracting the active turn alone would only move the wrap points.

**Evidence.** [the Timer Ball rule](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/9713e579a97622686a0144f4092236121162f132) and [タイマーボール](https://wiki.pokemonwiki.com/wiki/タイマーボール) 669505 both keep the cap at 4. Throw against the same full-health Eevee throughout. [The long battles](../tests/battles/bag/timer_ball.rs) play through the first boundary with three moves and no damage. The other checks initialize the number of turns already played.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Set the clock to 81 turns, then throw. | Modified rate 60. | Modified rate 1. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_81_turns --> <!-- observed 1, expected 60 --> |
| Gen3. Set the clock to 82 turns, then throw. | Modified rate 60. | Modified rate 4. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_82_turns --> <!-- observed 4, expected 60 --> |
| Gen3. Set the clock to 83 turns, then throw. | Modified rate 60. | Modified rate 9. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_83_turns --> <!-- observed 9, expected 60 --> |
| Gen3. Set the clock to 84 turns, then throw. | Modified rate 60. | Modified rate 13. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_84_turns --> <!-- observed 13, expected 60 --> |
| Gen3. Set the clock to 85 turns, then throw. | Modified rate 60. | Modified rate 18. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_85_turns --> <!-- observed 18, expected 60 --> |
| Gen3. Set the clock to 86 turns, then throw. | Modified rate 60. | Modified rate 22. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_86_turns --> <!-- observed 22, expected 60 --> |
| Gen3. Set the clock to 90 turns, then throw. | Modified rate 60. | Modified rate 40. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_90_turns --> <!-- observed 40, expected 60 --> |
| Gen3. Set the clock to 91 turns, then throw. | Modified rate 60. | Modified rate 45. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_91_turns --> <!-- observed 45, expected 60 --> |
| Gen3. Set the clock to 92 turns, then throw. | Modified rate 60. | Modified rate 49. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_92_turns --> <!-- observed 49, expected 60 --> |
| Gen3. Set the clock to 93 turns, then throw. | Modified rate 60. | Modified rate 54. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_93_turns --> <!-- observed 54, expected 60 --> |
| Gen3. Set the clock to 94 turns, then throw. | Modified rate 60. | Modified rate 58. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_94_turns --> <!-- observed 58, expected 60 --> |
| Gen3. Set the clock to 167 turns, then throw. | Modified rate 60. | Modified rate 3. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_167_turns --> <!-- observed 3, expected 60 --> |
| Gen3. Set the clock to 168 turns, then throw. | Modified rate 60. | Modified rate 7. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_168_turns --> <!-- observed 7, expected 60 --> |
| Gen3. Set the clock to 169 turns, then throw. | Modified rate 60. | Modified rate 12. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_169_turns --> <!-- observed 12, expected 60 --> |
| Gen3. Set the clock to 170 turns, then throw. | Modified rate 60. | Modified rate 16. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_170_turns --> <!-- observed 16, expected 60 --> |
| Gen3. Set the clock to 171 turns, then throw. | Modified rate 60. | Modified rate 21. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_171_turns --> <!-- observed 21, expected 60 --> |
| Gen3. Set the clock to 172 turns, then throw. | Modified rate 60. | Modified rate 25. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_172_turns --> <!-- observed 25, expected 60 --> |
| Gen3. Set the clock to 173 turns, then throw. | Modified rate 60. | Modified rate 30. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_173_turns --> <!-- observed 30, expected 60 --> |
| Gen3. Set the clock to 174 turns, then throw. | Modified rate 60. | Modified rate 34. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_174_turns --> <!-- observed 34, expected 60 --> |
| Gen3. Set the clock to 175 turns, then throw. | Modified rate 60. | Modified rate 39. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_175_turns --> <!-- observed 39, expected 60 --> |
| Gen3. Set the clock to 176 turns, then throw. | Modified rate 60. | Modified rate 43. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_176_turns --> <!-- observed 43, expected 60 --> |
| Gen3. Set the clock to 177 turns, then throw. | Modified rate 60. | Modified rate 48. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_177_turns --> <!-- observed 48, expected 60 --> |
| Gen3. Set the clock to 178 turns, then throw. | Modified rate 60. | Modified rate 52. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_178_turns --> <!-- observed 52, expected 60 --> |
| Gen3. Set the clock to 179 turns, then throw. | Modified rate 60. | Modified rate 57. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_179_turns --> <!-- observed 57, expected 60 --> |
| Gen3. Set the clock to 252 turns, then throw. | Modified rate 60. | Modified rate 1. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_252_turns --> <!-- observed 1, expected 60 --> |
| Gen3. Set the clock to 253 turns, then throw. | Modified rate 60. | Modified rate 6. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_253_turns --> <!-- observed 6, expected 60 --> |
| Gen3. Set the clock to 254 turns, then throw. | Modified rate 60. | Modified rate 10. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_254_turns --> <!-- observed 10, expected 60 --> |
| Gen3. Set the clock to 255 turns, then throw. | Modified rate 60. | Modified rate 10. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::clock_after_255_turns --> <!-- observed 10, expected 60 --> |
| Gen3. Play through 81 turns, then throw. | Modified rate 60. | Modified rate 1. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::full_battle_after_81_turns --> <!-- observed 1, expected 60 --> |
| Gen3. Play through 82 turns, then throw. | Modified rate 60. | Modified rate 4. | [Gen3 a7d64730][game-a7d64730] <!-- test bag::timer_ball::full_battle_after_82_turns --> <!-- observed 4, expected 60 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Play 80 turns, then throw. | The rate is still 60. |
| Set the clock to 80, 95, 166, 180 or 251. | 60 at each neighboring boundary. |

## One HP left with a large maximum

**Cause.** [The division by maximum HP](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/poke_balls.asm#L115-L150) halves the divisor to fit in a byte, discarding the low bit of 461 or 651. The reduced divisor makes the quotient large enough to gain a point. That also raises the threshold for the [fourth check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle_anims/pokeball_wobble.asm#L17-L46).

**Possible correction.** Divide by the full maximum HP. A separate build using the full divisor restored the rates and the outcome on the final byte.

**Evidence.** At 1 HP, [CSE’s capture formula](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/1b6c691030cabe58b239a2cc96655a0be978ebef) and [捕獲処理](https://wiki.pokemonwiki.com/wiki/捕獲処理) 723649 give floor((3M − 2) × r / (3M)), just below r for both species. [Use a Poké Ball](../tests/battles/capture/rate.rs) with no status, and three initial rolls of zero for the outcome tests.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Blissey at 1 of 651 HP. | Modified rate 29. | Modified rate 30. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::rate::blissey_at_one_hp_level_100 --> <!-- observed 30, expected 29 --> |
| Gen3. Blissey at 1 of 651 HP, final roll 148. | Broke free. | Caught. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::rate::blissey_at_one_of_651_last_roll_148 --> <!-- observed Caught, expected InProgress --> |
| Gen3. Snorlax at 1 of 461 HP. | Modified rate 24. | Modified rate 25. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::rate::snorlax_at_one_hp_level_100 --> <!-- observed 25, expected 24 --> |
| Gen3. Snorlax at 1 of 461 HP, final roll 141. | Broke free. | Caught. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::rate::snorlax_at_one_of_461_last_roll_141 --> <!-- observed Caught, expected InProgress --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Add four HP EVs, raising maximum HP by one. | Snorlax at 1/462 gives 24 and Blissey at 1/652 gives 29. The same last rolls fail. |
| Keep the original maxima and change only the last roll. | 140 and 147 catch. 142 and 149 fail. |

## Catch rates for Raticate and the two Hoenn legends

**Cause.** [Raticate](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/kanto/raticate.asm#L8), [Kyogre](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/kyogre.asm#L8) and [Groudon](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/pokemon/base_stats/hoenn/groudon.asm#L8) start with 90, 3 and 3. The [species data update](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/d0ff6db2b6be8455add10d77e38b311fa152e2b3) does not establish a deliberate exception to Generation III. At full HP, both 3 and 5 reduce to 1. [One HP](../tests/battles/capture/low_hp.rs) separates them.

**Rule to confirm.** Use 127, 5 and 5 for Generation III unless CSE intends to keep these exceptions. Core retains 90 for Raticate.

**Evidence.** [ラッタ](https://wiki.pokemonwiki.com/wiki/ラッタ) 737339, [カイオーガ](https://wiki.pokemonwiki.com/wiki/カイオーガ) 728188 and [グラードン](https://wiki.pokemonwiki.com/wiki/グラードン) 728186 with the [generation notes](https://bulbapedia.bulbagarden.net/wiki/List_of_Pok%C3%A9mon_by_catch_rate) and [capture rates by species](capture-sources.md). Use the historical values over the current 3 for the two legends. The first three rolls are zero.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Groudon at full HP, level 5. | Base and modified rates (5, 1). | Base and modified rates (3, 1). | [Gen3 a7d64730][game-a7d64730] <!-- test capture::species::hoenn::groudon --> <!-- observed (3, 1), expected (5, 1) --> |
| Gen3. Kyogre at full HP, level 5. | Base and modified rates (5, 1). | Base and modified rates (3, 1). | [Gen3 a7d64730][game-a7d64730] <!-- test capture::species::hoenn::kyogre --> <!-- observed (3, 1), expected (5, 1) --> |
| Gen3. Raticate at full HP, level 5. | Base and modified rates (127, 42). | Base and modified rates (90, 30). | [Gen3 a7d64730][game-a7d64730] <!-- test capture::species::kanto::raticate --> <!-- observed (90, 30), expected (127, 42) --> |
| Gen3. Groudon at 1 HP. | Modified rate 4. | Modified rate 2. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::groudon_at_one_hp --> <!-- observed 2, expected 4 --> |
| Gen3. Groudon at 1 HP, last roll 75. | Caught. | Broke free. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::groudon_with_last_roll_75 --> <!-- observed InProgress, expected Caught --> |
| Gen3. Groudon at 1 HP, last roll 89. | Caught. | Broke free. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::groudon_with_last_roll_89 --> <!-- observed InProgress, expected Caught --> |
| Gen3. Kyogre at 1 HP. | Modified rate 4. | Modified rate 2. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::kyogre_at_one_hp --> <!-- observed 2, expected 4 --> |
| Gen3. Kyogre at 1 HP, last roll 75. | Caught. | Broke free. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::kyogre_with_last_roll_75 --> <!-- observed InProgress, expected Caught --> |
| Gen3. Kyogre at 1 HP, last roll 89. | Caught. | Broke free. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::kyogre_with_last_roll_89 --> <!-- observed InProgress, expected Caught --> |
| Gen3. Raticate at 1 HP. | Modified rate 126. | Modified rate 89. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::raticate_at_one_hp --> <!-- observed 89, expected 126 --> |
| Gen3. Raticate at 1 HP, last roll 195. | Caught. | Broke free. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::raticate_with_last_roll_195 --> <!-- observed InProgress, expected Caught --> |
| Gen3. Raticate at 1 HP, last roll 212. | Caught. | Broke free. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::low_hp::raticate_with_last_roll_212 --> <!-- observed InProgress, expected Caught --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Change Raticate’s last roll to 194 or 213. | 194 catches and 213 fails. |
| Change either legend’s last roll to 74 or 90. | 74 catches and 90 fails. |
| Keep Raticate at level 5 and run Core. | The Generation II pair is (90, 30). |

## Seeing opponents in the Tower and Colosseum

**Cause.** [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/core.asm#L3461-L3467) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L3496-L3502) set the seen bit when they draw the opponent. The [16-bit Pokédex change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/761319eb30a909fe4ef48470d5f000f58180f20d) put this second write after the [exemption for link and Tower battles](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/core.asm#L5854-L5876). [Ordinary opponents](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/core.asm#L6316-L6330) already set the flag when loaded.

**Possible correction.** Leave registration to the encounter loader. Remove the extra `SetSeenMon` call from `ShowSetEnemyMonAndSendOutAnimation`.

**Evidence.** [Pokédex](https://wiki.pokemonwiki.com/wiki/ポケモンずかん) 722172 excludes opponents in link battles and battle facilities. In the [entry checks](../tests/battles/capture/tower.rs), Eevee is new, Vulpix occupies the other slot and Marill stays in reserve. The link tests start with the two rosters in memory. External and internal clocks reverse which trainer sends out first.

**Crystal.** All 28 checks passed. [Crystal’s loader](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/core.asm#L5963-L5986) bypasses registration and the [send-out](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/battle/core.asm#L3549-L3557) leaves the flag alone. <!-- crystal passes -->

**PC16.** The [same change](https://github.com/fellowship-of-the-roms/pokecrystal16/commit/94a807937b5d4dfca73d8e6ea961bdd07ed6c840) predates both CSE branches. PC16 sets all ten flags and passes the same 18 controls. <!-- pc16 matches -->

**Local check.** Removing the extra call in isolated builds left all 28 checks passing on each branch. Gen3 also had the [party offset adjustment](#link-and-battle-tower-opponent-data). The table records the unmodified builds.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Colosseum, external clock, lead. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::link_external_lead_unseen --> <!-- observed true, expected false --> |
| Core. Colosseum, external clock, replacement. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::link_external_replacement_unseen --> <!-- observed true, expected false --> |
| Core. Colosseum, external clock, switch. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::link_external_switch_unseen --> <!-- observed true, expected false --> |
| Core. Colosseum, internal clock, lead. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::link_internal_lead_unseen --> <!-- observed true, expected false --> |
| Core. Colosseum, internal clock, replacement. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::link_internal_replacement_unseen --> <!-- observed true, expected false --> |
| Core. Colosseum, internal clock, switch. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::link_internal_switch_unseen --> <!-- observed true, expected false --> |
| Core. Battle Tower, forced switch. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::tower_forced_unseen --> <!-- observed true, expected false --> |
| Core. Battle Tower, lead. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::tower_lead_unseen --> <!-- observed true, expected false --> |
| Core. Battle Tower, replacement. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::tower_replacement_unseen --> <!-- observed true, expected false --> |
| Core. Battle Tower, switch. | Eevee remains unseen. | Eevee is marked seen. | [Core 5a45cbe7][game-5a45cbe7] <!-- test capture::tower::tower_switch_unseen --> <!-- observed true, expected false --> |
| Gen3. Colosseum, external clock, lead. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::link_external_lead_unseen --> <!-- observed true, expected false --> |
| Gen3. Colosseum, external clock, replacement. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::link_external_replacement_unseen --> <!-- observed true, expected false --> |
| Gen3. Colosseum, external clock, switch. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::link_external_switch_unseen --> <!-- observed true, expected false --> |
| Gen3. Colosseum, internal clock, lead. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::link_internal_lead_unseen --> <!-- observed true, expected false --> |
| Gen3. Colosseum, internal clock, replacement. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::link_internal_replacement_unseen --> <!-- observed true, expected false --> |
| Gen3. Colosseum, internal clock, switch. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::link_internal_switch_unseen --> <!-- observed true, expected false --> |
| Gen3. Battle Tower, forced switch. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::tower_forced_unseen --> <!-- observed true, expected false --> |
| Gen3. Battle Tower, lead. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::tower_lead_unseen --> <!-- observed true, expected false --> |
| Gen3. Battle Tower, replacement. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::tower_replacement_unseen --> <!-- observed true, expected false --> |
| Gen3. Battle Tower, switch. | Eevee remains unseen. | Eevee is marked seen. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::tower::tower_switch_unseen --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Same new Eevee in a normal trainer battle, on each entry path. | Seen, never caught. |
| Start with Eevee already owned at every venue. | Both flags stay set. |
| Leave Marill on the bench. | Marill stays unseen. |

## Pay Day after a capture

**Cause.** [ExitBattle](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/core.asm#L8211-L8234) calls `CheckPayDay` for any local battle whose low result bits indicate victory. A successful capture takes that path. [The amount](#collecting-pay-day-money) is a separate issue.

**Possible correction.** On Gen3, skip the payment and its message when the player caught the opponent. Keep the other end-of-battle work and Core’s capture payout.

[Pay Day](https://wiki.pokemonwiki.com/wiki/ネコにこばん) 695179 explicitly exempts Generation II from the rule against collecting coins on a capture. The [capture cases](../tests/battles/pay_day/capture.rs) start with 700. The level 30 player and level 25 opponent can each use Pay Day once. All 32 cases pass on Core and PC16, and the 16 direct party additions pass on original Crystal. The table gives the change in the wallet after battle exit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Box 1, slot 1. Pay Day against Pay Day, Amulet Coin. | No money collected. | Collected 220. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_pay_day_against_pay_day_with_amulet_coin --> <!-- observed 220, expected 0 --> |
| Box 1, slot 1. Pay Day against Pay Day, no item. | No money collected. | Collected 110. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_pay_day_against_pay_day_with_no_item --> <!-- observed 110, expected 0 --> |
| Box 1, slot 1. Pay Day against Splash, Amulet Coin. | No money collected. | Collected 120. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_pay_day_against_splash_with_amulet_coin --> <!-- observed 120, expected 0 --> |
| Box 1, slot 1. Pay Day against Splash, no item. | No money collected. | Collected 60. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_pay_day_against_splash_with_no_item --> <!-- observed 60, expected 0 --> |
| Box 1, slot 1. Pay Day against Tackle, Amulet Coin. | No money collected. | Collected 120. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_pay_day_against_tackle_with_amulet_coin --> <!-- observed 120, expected 0 --> |
| Box 1, slot 1. Pay Day against Tackle, no item. | No money collected. | Collected 60. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_pay_day_against_tackle_with_no_item --> <!-- observed 60, expected 0 --> |
| Box 1, slot 1. Splash against Pay Day, Amulet Coin. | No money collected. | Collected 100. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_splash_against_pay_day_with_amulet_coin --> <!-- observed 100, expected 0 --> |
| Box 1, slot 1. Splash against Pay Day, no item. | No money collected. | Collected 50. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_splash_against_pay_day_with_no_item --> <!-- observed 50, expected 0 --> |
| Box 1, slot 1. Tackle against Pay Day, Amulet Coin. | No money collected. | Collected 100. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_tackle_against_pay_day_with_amulet_coin --> <!-- observed 100, expected 0 --> |
| Box 1, slot 1. Tackle against Pay Day, no item. | No money collected. | Collected 50. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::box_tackle_against_pay_day_with_no_item --> <!-- observed 50, expected 0 --> |
| Party slot 6. Pay Day against Pay Day, Amulet Coin. | No money collected. | Collected 220. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_pay_day_against_pay_day_with_amulet_coin --> <!-- observed 220, expected 0 --> |
| Party slot 6. Pay Day against Pay Day, no item. | No money collected. | Collected 110. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_pay_day_against_pay_day_with_no_item --> <!-- observed 110, expected 0 --> |
| Party slot 6. Pay Day against Splash, Amulet Coin. | No money collected. | Collected 120. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_pay_day_against_splash_with_amulet_coin --> <!-- observed 120, expected 0 --> |
| Party slot 6. Pay Day against Splash, no item. | No money collected. | Collected 60. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_pay_day_against_splash_with_no_item --> <!-- observed 60, expected 0 --> |
| Party slot 6. Pay Day against Tackle, Amulet Coin. | No money collected. | Collected 120. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_pay_day_against_tackle_with_amulet_coin --> <!-- observed 120, expected 0 --> |
| Party slot 6. Pay Day against Tackle, no item. | No money collected. | Collected 60. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_pay_day_against_tackle_with_no_item --> <!-- observed 60, expected 0 --> |
| Party slot 6. Splash against Pay Day, Amulet Coin. | No money collected. | Collected 100. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_splash_against_pay_day_with_amulet_coin --> <!-- observed 100, expected 0 --> |
| Party slot 6. Splash against Pay Day, no item. | No money collected. | Collected 50. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_splash_against_pay_day_with_no_item --> <!-- observed 50, expected 0 --> |
| Party slot 6. Tackle against Pay Day, Amulet Coin. | No money collected. | Collected 100. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_tackle_against_pay_day_with_amulet_coin --> <!-- observed 100, expected 0 --> |
| Party slot 6. Tackle against Pay Day, no item. | No money collected. | Collected 50. | [Gen3 a7d64730][game-a7d64730] <!-- test pay_day::capture::party_tackle_against_pay_day_with_no_item --> <!-- observed 50, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Catch the same opponent after Tackle or Splash without Pay Day. | The balance stays at 700 with or without Amulet Coin. |
| Check before exit, just after the successful throw. | Both branches still have 700. |

## Capturing a transformed Pokémon

**Cause.** The [capture handler](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/items/item_effects.asm#L352-L420) reloads the original species. After restoring the Transform flag it jumps over the saved move and PP slots. The fresh level-up moves have full PP.

**Possible correction.** Use the original wild moves and remaining PP on Gen3 even after a successful Transform. Leave the box’s normal recovery in place.

**Evidence.** [PP](https://wiki.pokemonwiki.com/wiki/PP) 651777 and [Transform](https://wiki.pokemonwiki.com/wiki/へんしん_(状態変化)) 711977 distinguish the user’s moves from temporary copies. [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Power_point) identifies the Generation II exception. In [Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/data/battle_scripts_1.s#L947-L956) PP is deducted before Transform and [the capture](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L10055-L10058) passes the original party record to [party or PC storage](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/pokemon.c#L4425-L4464). Only the latter restores PP.

The [copying tests](../tests/battles/capture/copying.rs) include the [Route 34 encounter](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/data/wild/johto_grass.asm#L1377-L1386). The saved wild PP is already nine before the throw. CSE [preserves the actual species](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/a7382255cc7ec69c1605872527be797f7ddf5235) where Crystal can turn Mew into Ditto. Mew’s species is tested separately.

**Local check.** Taking the saved-move path in a temporary Gen3 build passed all 76 copying checks.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Ditto copies Jolteon. | Transform has 9 PP. | Transform has 10 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::copying::party_ditto_uses_after_transform --> <!-- observed 10, expected 9 --> |
| Mew copies Jolteon. | Transform has 9 PP. | Transform has 10 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::copying::party_mew_uses_after_transform --> <!-- observed 10, expected 9 --> |
| Mew uses Pound before transforming. | Pound has 34 PP. | Pound has 35 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::copying::party_pound_after_transform --> <!-- observed 35, expected 34 --> |
| A level 10 Route 34 Ditto transforms. | Transform has 9 PP. | Transform has 10 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::copying::party_route_34_after_transform --> <!-- observed 10, expected 9 --> |
| Ditto copies Mew after Defense Curl. | Transform has 9 PP. | Transform has 10 PP. | [Gen3 a7d64730][game-a7d64730] <!-- test capture::copying::party_transform_against_a_regular_target --> <!-- observed 10, expected 9 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Let Mew transform first, so Ditto fails to transform. | Ditto keeps nine PP on joining the party in both generations. |
| Use Pound without transforming, then catch Mew. | Pound has 34 PP. |
| Fill the party first. | The PC restores both moves to full PP. |
| Capture the transformed Ditto on Core. | Transform has ten PP, as it does in Crystal. |

## Contest admission with full storage

**Cause.** The gate scripts test `VAR_BOXSPACE`. The [Core variable](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/overworld/variables.asm#L139-L142) and [Gen3 variable](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/overworld/variables.asm#L139-L142) count free database records. Both builds have 300 visible slots, with additional database capacity. Filling all slots leaves records free, so both gate scripts accept the player. The change dates to [Newbox](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/008aae81109e3050522c9609ec9ff5ac286f36df).

**Possible correction.** Check for a usable destination as well as a free database record. Preserve the bypass when the party has an empty slot.

The [gate tests](../tests/battles/contest/gates.rs) run the party-count and capacity branches of both map scripts. The [Route 35 refusal](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/maps/Route35NationalParkGate.asm#L128-L133) and [Route 36 refusal](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/maps/Route36NationalParkGate.asm#L180-L187) establish the intended full-storage behavior.

**Crystal.** Both full gates refuse entry. The original [variable](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/overworld/variables.asm#L126-L134) counts slots in the active box. The comparison fills that box, since Crystal cannot automatically choose another. The six paired gate controls also pass. <!-- crystal passes -->

**PC16.** Both failures match after the earlier [Newbox change](https://github.com/fellowship-of-the-roms/pokecrystal16/commit/ba72772a33d5562dc4528712d71f9925b3bafc46). <!-- pc16 matches -->

**Local check.** The isolated build checks visible space at the gate, returns immediately when allocation fails, and selects Park Ball before writing Gen3 caught data. All 98 contest checks pass on each branch. These tables record the unmodified game revisions.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Route 35 gate, six party members and no free box slots. | The officer refuses entry. | The officer proceeds to the participation prompt. | [Core 5a45cbe7][game-5a45cbe7] <!-- test contest::gates::route_35_party_of_6_with_0_free --> <!-- observed true, expected false --> |
| Core. Route 36 gate, six party members and no free box slots. | The officer refuses entry. | The officer proceeds to the participation prompt. | [Core 5a45cbe7][game-5a45cbe7] <!-- test contest::gates::route_36_party_of_6_with_0_free --> <!-- observed true, expected false --> |
| Gen3. Route 35 gate, six party members and no free box slots. | The officer refuses entry. | The officer proceeds to the participation prompt. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::gates::route_35_party_of_6_with_0_free --> <!-- observed true, expected false --> |
| Gen3. Route 36 gate, six party members and no free box slots. | The officer refuses entry. | The officer proceeds to the participation prompt. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::gates::route_36_party_of_6_with_0_free --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Leave one box slot available with a full team. | Both gates proceed. |
| Leave one party slot available with full storage. | Both gates proceed. |
| Leave 20 or more box slots available. | Both gates proceed. |

## Contest handoff into full Newbox storage

**Cause.** The [Core handoff](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/pokemon/caught_data.asm#L87-L143) and [Gen3 handoff](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/caught_data.asm#L83-L139) branch to `.BoxFull` when `NewStorageBoxPointer` fails. That label continues through caught-data writes and `UpdateStorageBoxMonFromTemp` using the previous buffer destination. In this fixture that destination is party slot 1. [The storage writer](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pc/bills_pc.asm#L507-L517) copies the buffer into the party when the saved box number is zero.

**Possible correction.** Return before any writes when allocation fails. Preserve the retained catch for a later handoff and provide a full-storage result to the caller. Fix admission too.

The [PC16 contest tests](../tests/pc16/contest.rs) compare the lead’s four move IDs before and after the real handoff. Filling storage uses the lead as its source and leaves `wBufferMonBox=0`, `wBufferMonSlot=1`. Capture presentation reuses part of the buffer. The failed allocation never loads the catch into it. The overwritten values are 109, 116, 120 and 118 instead of the existing move IDs 1, 2, 0 and 0.

The five reserves and box pointers remain intact. The handoff reports a boxed catch and clears the retained entry, although all 300 box occupants are unchanged. This is a reproducible stale-buffer condition. Other prior buffer destinations can produce different corruption. The tests begin after admission and do not claim to reproduce every overworld route into that buffer state.

**PC16.** All three failures and their one-free-slot controls reproduce on [PC16’s handoff](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/pokemon/caught_data.asm). Crystal has a different storage writer and refuses the full-storage admission tested above. <!-- pc16 matches -->

**Local check.** The isolated build checks visible space at the gate, returns immediately when allocation fails, and selects Park Ball before writing Gen3 caught data. All 98 contest checks pass on each branch. These tables record the unmodified game revisions.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. All boxes full, no prize. | The four move IDs remain [1, 2, 0, 0]. | The four move IDs become [109, 116, 120, 118]. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::contest::party_moves_after_prize_0_with_300_boxed --> <!-- observed [109, 116, 120, 118], expected [1, 2, 0, 0] --> |
| Core. All boxes full, first prize. | The four move IDs remain [1, 2, 0, 0]. | The four move IDs become [109, 116, 120, 118]. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::contest::party_moves_after_prize_1_with_300_boxed --> <!-- observed [109, 116, 120, 118], expected [1, 2, 0, 0] --> |
| Core. All boxes full, consolation prize. | The four move IDs remain [1, 2, 0, 0]. | The four move IDs become [109, 116, 120, 118]. | [Core 5a45cbe7][game-5a45cbe7] <!-- test pc16::contest::party_moves_after_prize_4_with_300_boxed --> <!-- observed [109, 116, 120, 118], expected [1, 2, 0, 0] --> |
| Gen3. All boxes full, no prize. | The four move IDs remain [1, 2, 0, 0]. | The four move IDs become [109, 116, 120, 118]. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::contest::party_moves_after_prize_0_with_300_boxed --> <!-- observed [109, 116, 120, 118], expected [1, 2, 0, 0] --> |
| Gen3. All boxes full, first prize. | The four move IDs remain [1, 2, 0, 0]. | The four move IDs become [109, 116, 120, 118]. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::contest::party_moves_after_prize_1_with_300_boxed --> <!-- observed [109, 116, 120, 118], expected [1, 2, 0, 0] --> |
| Gen3. All boxes full, consolation prize. | The four move IDs remain [1, 2, 0, 0]. | The four move IDs become [109, 116, 120, 118]. | [Gen3 a7d64730][game-a7d64730] <!-- test pc16::contest::party_moves_after_prize_4_with_300_boxed --> <!-- observed [109, 116, 120, 118], expected [1, 2, 0, 0] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Leave Box 15 slot 20 free, with the same prior buffer and prize. | Scyther occupies the free slot and the lead’s moves remain intact. |
| Compare no prize, first prize and the consolation prize. | The same three full-storage failures reproduce. The respective free-slot controls pass. |

## The contest prize changes the caught ball

**Cause.** The [prize scripts](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/events/std_scripts.asm#L333-L365) give an item before the catch is handed over. [Script_giveitem](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/overworld/scripting.asm#L1665-L1689) leaves that item in `wCurItem`. [SetBoxmonOrEggmonCaughtData](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/pokemon/caught_data.asm#L149-L178) then derives the caught ball from that item’s low index byte. The [three-byte caught-data change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/317863cc1d0f65b07f72554875d45fa71f7960d0) did not make the contest select its own ball at handoff.

**Possible correction.** Select Park Ball explicitly for the retained contest catch before writing its caught data. The prize must not supply the ball index.

The [result tests](../tests/battles/contest/results.rs) supply a placing to the judge and run the actual prize commands. They verify the prize quantity, return the original reserves and hand over the retained level 14 Scyther. The expected bytes are `[84, 14, 19]`, containing morning plus Park Ball, level 14, and National Park. First prize produces `[124, 14, 19]`, second `[83, 14, 19]`, third `[81, 14, 19]` and consolation `[80, 14, 19]`. Time, level and location survive in these cases.

[Park Ball](https://wiki.pokemonwiki.com/wiki/パークボール_(むしとりたいかい)) 609390 identifies the contest ball. [Trainer memo](https://wiki.pokemonwiki.com/wiki/トレーナーメモ) 632289 describes the record. CSE’s caught-data change establishes that Gen3 records the ball. Core does not store one.

**Local check.** The isolated build checks visible space at the gate, returns immediately when allocation fails, and selects Park Ball before writing Gen3 caught data. All 98 contest checks pass on each branch. These tables record the unmodified game revisions.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Party slot 6, consolation. | Caught data [84, 14, 19]. | Caught data [80, 14, 19]. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::results::party_of_5_consolation_metadata --> <!-- observed [80, 14, 19], expected [84, 14, 19] --> |
| Gen3. Party slot 6, first place. | Caught data [84, 14, 19]. | Caught data [124, 14, 19]. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::results::party_of_5_first_place_metadata --> <!-- observed [124, 14, 19], expected [84, 14, 19] --> |
| Gen3. Party slot 6, second place. | Caught data [84, 14, 19]. | Caught data [83, 14, 19]. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::results::party_of_5_second_place_metadata --> <!-- observed [83, 14, 19], expected [84, 14, 19] --> |
| Gen3. Party slot 6, third place. | Caught data [84, 14, 19]. | Caught data [81, 14, 19]. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::results::party_of_5_third_place_metadata --> <!-- observed [81, 14, 19], expected [84, 14, 19] --> |
| Gen3. Box 1 slot 1, consolation. | Caught data [84, 14, 19]. | Caught data [80, 14, 19]. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::results::party_of_6_consolation_metadata --> <!-- observed [80, 14, 19], expected [84, 14, 19] --> |
| Gen3. Box 1 slot 1, first place. | Caught data [84, 14, 19]. | Caught data [124, 14, 19]. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::results::party_of_6_first_place_metadata --> <!-- observed [124, 14, 19], expected [84, 14, 19] --> |
| Gen3. Box 1 slot 1, second place. | Caught data [84, 14, 19]. | Caught data [83, 14, 19]. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::results::party_of_6_second_place_metadata --> <!-- observed [83, 14, 19], expected [84, 14, 19] --> |
| Gen3. Box 1 slot 1, third place. | Caught data [84, 14, 19]. | Caught data [81, 14, 19]. | [Gen3 a7d64730][game-a7d64730] <!-- test contest::results::party_of_6_third_place_metadata --> <!-- observed [81, 14, 19], expected [84, 14, 19] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Hand over the same catch before awarding a prize. | The party and box both record Park Ball. |
| Award each prize on Core. | The party and box retain morning, level 14 and National Park. |
| Check the recipient’s identity, nickname and the returned reserves. | Those records remain correct at every placing. |

## Repeat the checks

1. [Build the reference games](../README.md#run-the-tests).
2. Run `cargo battle --no-fail-fast` for the ordinary tests and passing controls.
3. Run `cargo regressions` for all separate checks, or `cargo gen3 -- --ignored` for one branch.
4. Compare each failure with the applicable table. `python scripts/check-regressions.py gen3` repeats the run and checks the report automatically.
5. Build `crystal` and `pc16` with [the comparison commands](../README.md#compare-core-with-original-crystal). Run `python scripts/check-regressions.py core --crystal` to compare Core and its controls with the applicable upstream games.
6. On a new revision, repeat each check and its controls. Update commit links only after checking the new revision.
7. Verify the cause, check the evidence and record the new result. For a resolved case remove its row and ignore setting. Keep the test and its expected result. Update totals and remove empty groups.

A failure gives `cargo regressions` a nonzero exit code.
The [GitHub job](../.github/workflows/test.yml) checks each test name and the observed and expected values in the HTML comments.
A new pass, a missing check, a changed result or a harness error requires review.

[game-5a45cbe7]: https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7
[game-a7d64730]: https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/a7d64730b8a0059f9d2730f31c9bee747aa19de4
