# Battle test coverage by PC suite family

Use the first column to find the CSE tests for a family in the [PC suite at b8868103](https://github.com/vulcandth/pc-test-suite/tree/b8868103a19a81e454e585dee8c3972119ff79fe). The middle column counts the 13,112 Rust battle tests listed at that revision, grouped by the first part of their test names. It is a fixed inventory of the PC suite.

A row identifies related scenarios and differences that affect porting. It does not certify that every case has been ported. Some CSE tests sweep an entire set of inputs in one function. Others split one scenario by side, generation or control. Check the [evidence](sources.md) before copying an expectation and the [regression report](regressions.md) for cases that currently fail.

| Family | PC tests | CSE coverage and limits |
| --- | ---: | --- |
| [abilities](../tests/battles/abilities.rs) | 402 | Gen3 field ability lookup, encounter rates, attraction and levels. The PC battle abilities have no equivalent in these builds. |
| [accuracy](../tests/battles/accuracy.rs) | 236 | Boundary rolls, stages, evasion, weather and hidden targets. The Gen3 stage sweep checks all 169 pairs, with and without Foresight. |
| [actions](../tests/battles/actions.rs) | 8 | Move choice, PP, order, damage and last-member knockouts. |
| [ai](../tests/battles/ai.rs) | 69 | Choice scores, status, medicine, reserves and wild moves. The available moves and trainer routines differ. |
| [bag](../tests/battles/bag.rs) | 265 | Ball modifiers, medicine and battle items. Use the items and effects available on each branch. |
| [bench](../tests/battles/bench.rs) | 12 | Fainted and one-HP reserves, manual switches and forced replacements. |
| [berries](../tests/battles/berries.rs) | 946 | HP recovery, status cures and MysteryBerry. CSE uses the older Berry set, without the PC ability and pinch Berry combinations. |
| [capture](../tests/battles/capture.rs) | 133 | Rates, shakes, storage, Pokédex updates and saved catches. Both branches also cover converted indexes. No critical capture mechanic. |
| [contest](../tests/battles/contest.rs) | 31 | Park Balls, eligibility, time, judging, scoring and delivery. Core uses DVs and Gen3 uses IVs. |
| [copying](../tests/battles/copying.rs) | 352 | Transform, Metronome, Sketch, Mimic and Mirror Move. Gen3 distinguishes selected and announced moves. |
| [counterattacks](../tests/battles/counterattacks.rs) | 194 | Categories, damage, timing, immunity, Substitute and switching. Use the branch’s physical and special categories. |
| [damage](../tests/battles/damage.rs) | 107 | Rolls, critical hits, same-type bonuses and fixed damage. Later items such as Life Orb are absent. |
| [diagnostics](../tests/battles/diagnostics.rs) | 76 | Invalid decisions, retries, snapshots and unused choices. The two harnesses expose different prompts and errors. |
| [end_turn](../tests/battles/end_turn.rs) | 236 | Residual order, poison, trapping, timers and Future Sight. Later held items are absent. |
| [evolution](../tests/battles/evolution.rs) | 560 | Party, cancellation, friendship, level, held items, stones and Gen3 species rules. See also [trade evolution](../tests/battles/link/trade.rs). |
| [exit](../tests/battles/exit.rs) | 62 | Restored party data, status, held items, prizes and Tower exits. See [link outcomes](../tests/battles/link/results.rs) for cable battles. |
| [faints](../tests/battles/faints.rs) | 99 | Single and double knockouts, replacements, Spikes, Perish Song and wild battles. |
| [fixtures](../tests/battles/fixtures.rs) | 19 | HP, PP, levels, stats and persistence. [Setup](../tests/battles/setup.rs) also checks leads, Eggs and fainted reserves. |
| [freeze](../tests/battles/freeze.rs) | 10 | Thaw rolls, PP and freeze effects under different weather. |
| [hazards](../tests/battles/hazards.rs) | 66 | Spikes, grounded targets and Rapid Spin. No Heavy-Duty Boots or ability-based immunity. |
| [health](../tests/battles/health.rs) | 952 | Drain, recoil, healing, Substitute, self-damage and knockouts. PC ability reactions and later moves such as Roost are absent. |
| [hits](../tests/battles/hits.rs) | 275 | Hit counts, per-hit records, Substitute, recovery, survival and reactions. Contact abilities are absent. |
| [immunities](../tests/battles/immunities.rs) | 21 | Full turns for type and status interactions, including generation differences for powder and paralysis. |
| [inventory](../tests/battles/inventory.rs) | 13 | Stack use, pockets and targeting in battle. See [conversion tests](../tests/pc16/inventory.rs) for capacities and PC storage. |
| [items](../tests/battles/items.rs) | 526 | Held effects, species restrictions, timing and stat caps for the CSE item set. |
| [level](../tests/battles/level.rs) | 53 | Experience, effort, sharing, learning and replacement prompts. The CSE award tables and effort system have separate checks. |
| [link](../tests/battles/link.rs) | 382 | Two connected emulators cover the Cable Club, parties, turns, replacements, results and trades. Mode-specific PC choices and outcomes require separate review. |
| [locks](../tests/battles/locks.rs) | 485 | PP, forced turns, charge, Bide, rampage, Disable, Encore and Struggle. Pressure affects wild levels only. |
| [messages](../tests/battles/messages.rs) | 41 | Text callbacks, order, arguments, status and Leech Seed. No Synchronize battle messages. |
| [moves](../tests/battles/moves.rs) | 836 | Move records and turn effects for each branch. Cross-cutting effects also have their own families. |
| [natures](../tests/battles/natures.rs) | 50 | All 25 Gen3 natures. Core has none and Gen3 lacks the PC option to disable them. |
| [order](../tests/battles/order.rs) | 216 | Speed, priority tiers, ties, switches and held items. PC ability priority is absent. |
| [ownership](../tests/battles/ownership.rs) | 450 | Thief, wild battles and retention, plus Gen3 Covet, Trick, Knock Off and Recycle. Follow the generation-specific return rules. |
| [pay_day](../tests/battles/pay_day.rs) | 68 | Coins, wallet limits, trainer prizes and capture outcomes. |
| [post_battle](../tests/battles/post_battle.rs) | 266 | Party state, Eggs, outcomes, Goldenrod and Pokérus. No Pickup, Natural Cure or Honey Gather ability processing. |
| [power](../tests/battles/power.rs) | 338 | Hidden Power sweeps, Reversal, Flail and Low Kick. See [Magnitude](../tests/battles/moves/magnitude.rs) for random power. |
| [protection](../tests/battles/protection.rs) | 263 | Direct effects, field effects, repeated use, survival, residual damage and Roar. No Magic Bounce. |
| [rng](../tests/battles/rng.rs) | 16 | Scripted draws, ordering, bounds and independent damage and critical rolls. |
| [rules](../tests/battles/rules.rs) | 173 | Experience and Tower restrictions. PC settings for affection, inverse battles and optional mechanics do not apply. |
| safari | 65 | No equivalent Safari battle loop. See [Ball tests](../tests/battles/bag.rs) and [Bug-Catching Contest](../tests/battles/contest.rs) for related mechanics with different rules. |
| [screens](../tests/battles/screens.rs) | 331 | Reflect, Light Screen, Safeguard, Mist, timing and Gen3 Brick Break. |
| [stages](../tests/battles/stages.rs) | 307 | Stat changes, damage, accuracy, Speed and Haze. |
| [status](../tests/battles/status.rs) | 1,128 | Existing status, application order, flinching, confusion, cures, sleep and wake-up effects. Ability reactions are outside these builds. |
| [switches](../tests/battles/switches.rs) | 571 | Recall, replacement, trapping, history, Pursuit, Baton Pass and switch style. PC ability activation and later switch items are absent. |
| [type_chart](../tests/battles/type_chart.rs) | 656 | All 289 ordered pairs from 17 types, plus dual types and Foresight. CSE has no Fairy type or inverse mode. |
| [weather](../tests/battles/weather.rs) | 660 | Weather changes, duration, order, damage, freeze, SolarBeam and Gen3 Weather Ball. No weather-setting abilities. |
| [wild](../tests/battles/wild.rs) | 87 | Escape, speed, trapping and roaming. [Encounter tests](../tests/battles/wild/encounter.rs) also exercise field selection and Repel. |

The CSE-specific [16-bit ID tests](../tests/pc16/mod.rs) also exercise storage, collection and reuse across systems. Run `cargo core pc16::` or `cargo gen3 pc16::` to include those cases separately.
