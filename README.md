# cse-test-suite

[![Test](https://github.com/vulcandth/cse-test-suite/actions/workflows/test.yml/badge.svg)](https://github.com/vulcandth/cse-test-suite/actions/workflows/test.yml)

Test the battle engine and 16-bit ID system from [CrystalShireEngine](https://github.com/fellowship-of-the-roms/CrystalShireEngine) in a Game Boy Color emulator.
Each target builds a different game revision. Both targets run the [shared tests](tests/battles), then apply their own generation rules.

| Target | CSE revision | Branch-specific checks |
| --- | --- | --- |
| [Core](tests/battles/core.rs) | [`5eab7a802`](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b) | Generation II Hidden Power DVs and fixed-power Low Kick |
| [Gen3](tests/battles/gen3.rs) | [`fc3e77106`](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/fc3e77106c610710f19b1032b25a846eac8a452f) | Generation III Hidden Power IVs, Low Kick weight bands and 16-bit species indexes |

The shared files cover move data, damage rolls, move order, accuracy, evasion, PP, all 289 single-type matchups in both directions, dual types, Foresight, fixed damage, Flail, Reversal, Substitute, seven stat stages, Mist, Reflect, Light Screen, switching, fainting, hazards, escape, Bag items, held items, theft, berry timing, critical hits, sleep, freeze, flinching, attraction, confusion, status damage, cures, multi-turn moves, Disable, Encore, individual strikes, Beat Up, Counter, Mirror Coat, protection, healing, recoil, HP costs, Destiny Bond, weather, binding, delayed attacks, end-of-turn order, experience, evolution, rewards and party effects.
The [Cable Club tests](docs/sources.md#cable-club-and-link-battles) connect two emulators, exchange parties and play Colosseum battles from both clock roles. [Trade Center checks](docs/sources.md#trade-center-and-mail) cover offers, eligibility, evolution, Mail and both copies of the trade save.
The [PC16 tests](tests/pc16) check species, move and item conversion, garbage collection, saves, Hall of Fame records, Day Care, [box storage and withdrawal](docs/sources.md#pc16-box-storage), Battle Tower opponents and pending rewards. Each fixture starts with fresh emulator memory. No player save file is opened.

The [source index](docs/sources.md) explains the expected results. [Known discrepancies](docs/regressions.md) list the failures, evidence and controls for each build.

## Run the tests

Install Rust 1.88 or newer, Git, Bash, GNU Make, a C compiler, standard Unix build tools and [RGBDS 1.0.4](https://github.com/gbdev/rgbds/releases/tag/v1.0.4).
Put the four RGBDS executables on your PATH or in `.local/rgbds/`. On Windows, use MSYS2 UCRT64 or WSL for the build. See [CSE installation](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/INSTALL.md) for platform help.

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
| `cargo battle` | Harness, battles and PC16 on both targets |
| `cargo core pc16::` | Core conversion tables and the systems that use them |
| `cargo core evolution::stones::` | Stone compatibility, item use and Everstone |
| `cargo gen3 pc16::stones::` | Reusing temporary IDs before a stone evolution |
| `cargo core link::trade::` | Trade Center decisions, records, evolution and Mail |
| `cargo gen3 pc16::trade::` | Trade saves under conversion table pressure |
| `cargo core pc16::mail::` | Mailbox item IDs during collection and reuse |
| `cargo core link::` | Cable Club, linked turns, records, Tower entry and PC16 transfers |
| `cargo core link::records::` | Repeat opponents, record limits and sorting on both consoles |
| `cargo gen3 pc16::tower` | Tower opponents, retries and locked IDs |
| `cargo core pc16::mart::` | Shop stock, sale prices and ID collection while loading a list |
| `cargo gen3 pc16::inventory::` | Bag stacks, full pockets and items in the PC |
| `cargo core pc16::scripts::` | Map locks, script operands and item names |
| `cargo gen3 pc16::machines::` | TM and HM numbers, names, moves and compatibility |
| `cargo gen3 level::hms::` | Move protection across the full list and in level-up prompts |
| `cargo gen3 pc16::whirlpool::` | The Johto field prompt, party search, Glacier Badge and map tile |
| `cargo gen3 pc16::release::` | Release decisions for party and boxed Pokémon |
| `cargo core pc16::breeding::` | Day Care compatibility, Egg moves, ID collection and hatch cycles |
| `cargo gen3 pc16::breeding::` | Parent selection, inheritance and delivery in both deposit orders |
| `cargo gen3 pc16::breeding::offer::` | Accept an Egg, return with room or restart breeding after declining |
| `cargo core pc16::hall_of_fame` | Hall of Fame records before and after saving |
| `cargo core moves::tackle` | One move |
| `cargo core locks::disable` | Disable, PP Ups and forced Struggle |
| `cargo gen3 locks::rampage` | Forced turns, interruptions and fatigue |
| `cargo core items::stat_cap` | Light Ball and Thick Club around each cap boundary |
| `cargo core setup::commands` | Check the bank and address of each battle command |
| `cargo gen3 accuracy::sweep` | All pairs of accuracy and evasion stages on both sides |
| `cargo gen3 accuracy::underwater` | Surf, Whirlpool and Defense Curl during Dive |
| `cargo gen3 copying::printed` | Selected, announced and counter moves across turns |
| `cargo gen3 copying::taken` | Mirror Move history across hits, misses and switches |
| `cargo gen3 copying::` | Transform, copied moves and species-specific items |
| `cargo gen3 ownership::` | Thief, Covet, Trick, Knock Off and Recycle |
| `cargo core contest::` | Park Balls, timer, scoring, judging, prizes and retained catches |
| `cargo gen3 pc16::contest::` | Hidden reserves and catch delivery under storage and ID pressure |
| `cargo core ai::` | Trainer choices, medicine, switches and wild move selection |
| `cargo gen3 messages::` | Text callbacks and move announcements in turn order |
| `cargo core diagnostics::` | Rejected actions, unused choices and turn records |
| `cargo core exit::` | Held items, status, experience and party data after battle |
| `cargo core rules::tower::` | Tower restrictions, prizes and switch offers |
| `cargo gen3 faints::double::` | Last-member knockouts and faint messages |
| `cargo core pay_day::` | Coin amounts, Tower wins, trainer prizes and Mom’s savings |
| `cargo gen3 post_battle::` | Eggs, Shuckle and Pokérus after battle |
| `cargo core evolution::` | Evolution after a knockout and cancellation |
| `cargo gen3 evolution::shedinja` | Extra party member after evolving Nincada |
| `cargo core level::` | Awards, Pokérus, friendship and move learning |
| `cargo gen3 level::awards::hoenn` | Base experience and EVs for each Hoenn species |
| `cargo core weather::` | Weather, move power and HP loss |
| `cargo gen3 end_turn::` | Residual order, delayed attacks and timers |
| `cargo core items::metal_powder` | Exact damage against Ditto |
| `cargo gen3 berries::conditions` | Held status cures |
| `cargo gen3 damage::chance` | Critical hit ranks |
| `cargo core bag::ether` | Restore PP from the Bag |
| `cargo core wild::encounter::` | Grass and water encounters, radio music, Repel and Cleanse Tag |
| `cargo gen3 abilities::` | Lead abilities, encounter rates, levels and type selection |
| `cargo gen3 pc16::encounter::` | Encounter selection and held items during ID collection |
| `cargo gen3 wild::speed` | Escape checks with controlled random bytes |
| `cargo gen3 natures` | The 25 natures |
| `cargo core type_chart` | Core type matchups |
| `cargo gen3 low_kick` | Gen3 weight checks |
| `cargo gen3 -- --list` | Test names |
| `cargo regressions` | Documented discrepancies across both branches |
| `cargo gen3 health::destiny_bond::double_kick_last_hit_bond -- --ignored` | One Gen3 regression on each side |
| `cargo battle --no-fail-fast -- --include-ignored` | All tests, including known failures |

CI builds each branch independently. The default tests must pass. A separate step checks the totals in the report and verifies the name and observed value of every known discrepancy. Running `cargo regressions` directly returns a failing status while the discrepancies remain.

## Compare Core with original Crystal

Use the original Crystal revision merged into CSE to replay Core controls and investigate any new failures. CI runs these comparisons even when every Core check passes.

```sh
bash scripts/build-rom.sh crystal
bash scripts/build-rom.sh pc16
python scripts/check-regressions.py core --crystal
```

The script verifies [Crystal v1.0](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/roms.sha1) and runs comparable Core discrepancies and [selected Core controls](scripts/crystal-controls.txt) against it. The control lists keep resolved cases in the comparison and record exact outcomes where the reference games differ. The [Core comparison](docs/sources.md#original-crystal-comparison) distinguishes changes made in CSE from inherited behavior. A documented CSE change takes precedence. The comparison uses Crystal’s native IDs and zero stat experience. It rejects fixtures with nonzero CSE EVs. The two CSE targets keep separate pins and expectations.

Original Crystal has no runtime conversion tables. For those checks the same command replays the [PC16 scenarios and controls](scripts/pc16-controls.txt) against [pokecrystal16](https://github.com/fellowship-of-the-roms/pokecrystal16/commit/356283992119605718e8cd8a31e82579408a9a86). The Tower selection checks run against both games. See the [PC16 evidence](docs/sources.md#pc16-conversion-tables-and-save-data) for intentional differences and save layout.

## Writing a battle

Each [test module](tests/battles/main.rs) runs on both branches unless it uses `core_only!` or `gen3_only!`. The branch prelude selects the build. The same [side helpers](tests/battles/support/sides.rs) can put the attacker on either side. A shared `both_sides!` case can use `ignore_gen3` or `ignore_core` for a documented discrepancy on one generation. Keep the intended expectation in the test. [Damage comparisons](tests/battles/support.rs) run two battles with the same rolls and change one item or status. Use an exact HP assertion alongside the comparison when the amount matters.

```rust
use crate::support::prelude::*;

#[test]
fn player_spends_pp_from_selected_slot() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE, GROWL, SPLASH, LEER]),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let before = b.player().pp(LEER);
    b.turn(LEER, SPLASH)?;
    assert_eq!(b.player().pp(LEER), before - 1);
    Ok(())
}
```

See [actions](tests/battles/actions.rs), [multi-turn fixtures](tests/battles/fixtures.rs), [individual moves](docs/move-sources.md) and [Gen3 natures](tests/battles/natures.rs).

## What runs

The [Rust harness](src/battle.rs) runs each CSE build with [vibe-emu-core 1.0.0](https://crates.io/crates/vibe-emu-core/1.0.0). It initializes independent parties and RAM, resolves game IDs through CSE's conversion tables, and calls the game's stat and move routines.

For [wild encounters](docs/sources.md#wild-selection-and-field-abilities), use [`field`](tests/battles/support/encounter.rs) to load the map and party. `try_wild_encounter` supplies a byte for each call to `Random` and returns the threshold, rolls and any selected species and level before battle.

[Turn tests](src/turn.rs) drive the compiled battle loop with scripted choices and random bytes. They record the move order, hit damage, accuracy checks, message labels and battle state. They bypass graphics and sound. The move-history callback inside the text script still runs. Script a voluntary change with `switch(2)`, queue a replacement with `b.send_in(Player, 3)`, or check a choice with `b.check_action(Player, TACKLE)`. Slot numbers start at one. Supply items with `.bag([(item::POTION, 2)])` on the builder. Select `use_item(item::POTION).on(2)` for the second party member or omit `.on(2)` to heal the active member. [Bag tests](tests/battles/bag.rs) also cover a refused item, a move choice for Ether and item consumption.

Use `.trainer(trainer::PRYCE)` on the builder to load a trainer’s class and items. In `b.turn(SPLASH, Auto)?`, the game chooses the opponent’s action. Read `turn.opponent_action` and `b.trainer_items()?` to check the result. `ai_move_rolls` targets slot draws and `ai_switch_rolls` targets trainer switch decisions. An explicit move still overrides the trainer. See [trainer tests](tests/battles/ai.rs).

`turn.messages.moves()` gives the side and move at each announcement. The [message tests](tests/battles/messages.rs) check their order alongside the effect labels. The [bench](tests/battles/bench.rs) and [immunity](tests/battles/immunities.rs) cases compare complete turns.

For [level-up moves](tests/battles/level/learn.rs), set `.xp_to_next(1)` and queue `b.replace_move(TACKLE, BUBBLE)` or `b.decline_move(BUBBLE)` before the knockout. Check `turn.learned_moves` for the party slot and move. [Award tests](tests/battles/level/awards.rs) compare experience and training separately. `b.training(Player, 1)` reads six EVs in CSE and five stat experience values in original Crystal.

The [shop checks](docs/sources.md#shop-listings-and-item-collection) compare the ordered items and prices before a purchase. [Map commands](docs/sources.md#bag-pc-and-map-commands) read their normal operands from test memory. `item_from_id` resolves a live item ID without allocating another entry. Use the [machine tests](docs/sources.md#machines-and-hm-protection) for numbered TMs and HMs.

Use `.tower()` on the builder for [Battle Tower rules](docs/sources.md#battle-exit-and-tower-rules). The game sets the battle style before the harness supplies the teams. The tests stop before the Tower’s post-battle healing.

Call `b.finish()?` once after the final turn to run [battle exit](src/turn/after.rs). Queue `b.cancel_evolution(1)` or move choices for the evolved form after the turn and before finishing. The result records attempts, messages, moves and payouts. Read `b.party(Player, 1)?` for the updated party. The turn snapshots still show the pre-evolution battler. [Evolution tests](tests/battles/evolution.rs) cover both generations.

[Capture tests](tests/battles/capture.rs) throw a ball through the Bag with `b.turn(use_item(item::POKE_BALL), SPLASH)?` in a wild battle. Use `b.catch_roll(byte)` for Core’s initial decision or `b.shake_rolls([0, 0, 0, 124])` for the four Gen3 checks. The turn’s `capture` records the modified rate, rolls, shakes and result. See [the species rates](docs/capture-sources.md) and [ball rules](docs/sources.md#catching-pokémon).

Set `.storage(2, 20)` to fill Box 1 and start with Box 2 selected. After a capture, use `b.boxed(2, 1)?` to [read the saved record](src/storage.rs) through the game's own decoder in a second emulator. This leaves the battle and its ID mappings untouched. [Capture checks](tests/battles/capture/storage.rs) compare party and PC results after `b.finish()?`.

`.start()?` supplies the active leads directly. To test the game's send-out code, use `let mut emu = builder.roster()?` and `emu.send_out(Entry::Lead)?`. The [Tower checks](tests/battles/link/opening.rs) sample a team from each room and compare the original party with the active opponent. The [Pokédex registration checks](tests/battles/capture/tower.rs) begin with both teams in memory.

Use `.contest(20)` for a Bug-Catching Contest and select `ParkBall` as the action. Supply an existing catch with `.previous_entry(mon(...))` and answer its replacement prompt with `b.keep_entry()` or `b.replace_entry()`. `.leave_with_officer(reserves)` puts the rest of the team through the officer’s party handling. After `b.finish()?`, `b.contest_results(&[0, 25, 100, 200, 225], &[0; 10])?` draws five opponents, scores the entries, returns the podium and awards the prize. To supply first place directly, use `b.contest_prize(1)?`. Then call `b.claim_entry()?` to receive the catch. See [contest scope and references](docs/sources.md#bug-catching-contest).

Use `.wallet(100)`, `.trainer_reward(8)` or `.savings(500, 1)` to set the starting balances, trainer class reward and one-quarter deposit. [Pay Day tests](tests/battles/pay_day.rs) compare `b.pay_day_money()?` during battle with `end.money` and `end.savings` after `let end = b.finish()?`. For [party effects](tests/battles/post_battle.rs), use `.visited_goldenrod()` at setup and `b.after_roll(add, sub)` before finishing.

If either action is invalid, `turn` rejects it before the game advances. Correct the action and retry with the same queued inputs. If the game ran but left a required choice unused, the [diagnostic](tests/battles/diagnostics/unused.rs) names the remaining values. Start that case again with corrected inputs.

For [random choices](tests/battles/rng.rs), use `accuracy_roll`, `critical_roll`, `damage_roll` or `effect_roll` to target a side. Use `roll_for` with the caller label from `turn.random_checks` for another decision. For [Metronome](tests/battles/copying/metronome.rs), offer moves in order with `b.metronome([THIEF, SWORDS_DANCE])` and check the sampled indexes in `turn.metronome_draws`. The game decides whether to reroll. Required rolls must be consumed. The optional versions expire after one turn. `Battle::builder(...).seed(12345)` supplies repeatable bytes for otherwise unspecified rolls.

Tests of a specific routine can also use the [emulator](src/emulator.rs) directly. [Link and Tower entry](tests/battles/link/party.rs) checks an existing party record. For a serial exchange, [CableClub](src/link.rs) takes two independent rosters. Call `.enter()`, `.exchange_parties()`, `.send_out()` and `.into_battle()` to run the [opening](tests/battles/link/entry.rs). For [turn tests](tests/battles/link/turns.rs), `.battle(Some(stream))` exchanges parties and initializes both leads directly to test later turns independently of the opening. Only the first console is seeded.

Use `CableClub::new` for an empty Colosseum record. To test a [rematch](tests/battles/link/records.rs), write the previous scores into each emulator’s SRAM and pass both rosters to `CableClub::with_records`. Call `.finish()?` after the battle to update the scores.

For [Day Care checks](docs/sources.md#day-care-and-egg-moves), start with two deposited parents and call `DayCare_InitBreeding`. When one step remains, `emu.day_care_roll(roll)?` advances the game through the Egg check. It supplies the final random byte on Core or a value from 0 to 99 on Gen3. Once an Egg is ready, `emu.day_care_offer(true)?` accepts it on Route 34. Pass `false` to decline. The script runs through the flag update or the full-party exit.

For [evolution stones](docs/sources.md#evolution-stones), supply the stack with `.bag(...)` and start from `.roster()?`. Use `emu.stone_labels(stone)?` for the party menu, `emu.use_stone(stone, slot)?` for the item effect and `emu.bag_quantity(stone)?` for the remaining count.

For [trades](src/link/trade.rs), call `.trade_center()?` on a fresh `CableClub`. Use `.summary(...)` to inspect a party, `.trade(1, 2)?` to exchange the first player slot for the second opponent slot, or `.offer(...)` to answer the prompts separately. `.finish()?` stops at the exit to `ExitLinkCommunications`. Saves stay in emulator memory.

The scripted opponent starts with its supplied stats. On trainer replacement the fixture supplies its genetic inputs before the game recalculates stats. Use zero EVs for trainer reserves, since this loader omits EVs.

The [PC suite at 32c81cb](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb) supplied the team builder, state views, turn and hit records, side helpers, test organization and many case designs. The [coverage map](docs/pc-coverage.md) lists all 47 PC battle families, their CSE equivalents and gaps. The [evidence index](docs/sources.md) explains changes to their expectations.

See [Contributing](CONTRIBUTING.md) to add a case or a generation.
