# Separate regression tests

**[Core 5eab7a80][game-5eab7a80] passed 13,568 of 13,612 checks. [Gen3 fc3e7710][game-fc3e7710] passed 16,320 of 16,414 checks.**

The tables below list 44 Core and 94 Gen3 failures in 12 groups. Each check is one Rust integration test on one game revision. Harness unit tests are counted separately.

All 27,803 checks that passed when [suite PR #15](https://github.com/vulcandth/cse-test-suite/pull/15) merged still pass. **Another 1,557 previously failing checks now pass.** The [first refresh](https://github.com/vulcandth/cse-test-suite/blob/64e6fae387b28b34cddf292e3320a5c29d50d4cf/docs/regressions.md) used the same game revisions as this report. All 81 additional failures come from new Day Care tests.

| Game | [Failures at #15](https://github.com/vulcandth/cse-test-suite/blob/a2d0414aa3e38148e2ad4092f6d2c88e7918c3d4/docs/regressions.md) | Now pass | Still fail | New Day Care failures | Current failures |
| --- | ---: | ---: | ---: | ---: | ---: |
| Core | 25 | 9 | 16 | 28 | 44 |
| Gen3 | 1,589 | 1,548 | 41 | 53 | 94 |

All nine restored Core checks cover [shop inventories](#shop-listings-during-item-collection). The same nine still fail on Gen3. Gen3’s 1,548 restored checks span 36 modules, led by [HP effects](../tests/battles/health.rs) (160), [status conditions](../tests/battles/status.rs) (158), [the Bag](../tests/battles/bag.rs) (135), [held item ownership](../tests/battles/ownership.rs) (134) and [move copying](../tests/battles/copying.rs) (126).

The [Day Care tests](sources.md#day-care-and-egg-moves) add 172 Core and 208 Gen3 checks. Both games miss moves inherited through level-up and compatible machines. When delivery follows the compatibility check, Gen3 also chooses the wrong parent in mixed pairs and lets a female Eevee pass Flail when deposited before Ditto. Both branches stop breeding after an Egg is declined. Only Gen3 counts that as a failure, following [Emerald](#declining-a-day-care-egg).

To replay the Day Care checks, including the failures below, run `cargo core pc16::breeding:: -- --include-ignored` or `cargo gen3 pc16::breeding:: -- --include-ignored`.

Original Crystal passes all 156 applicable Day Care checks. PC16 reproduces the same 28 failures as Core and passes the other 144 checks. The 16 collection checks use temporary IDs that original Crystal does not have. With the corrections described below, separate diagnostic builds passed all 172 Core and 208 Gen3 checks. The tables use unmodified builds at the linked commits.

A [second pass](sources.md#day-care-and-egg-moves) ran the Route 34 map script for every family and move-inheritance case. All 98 Core and 134 Gen3 outcomes matched the direct delivery checks, including the exact failure values. Each test counts once in the totals.

Another 49 Core and 50 Gen3 checks cover [saved link records](../tests/battles/link/records.rs), [move protection across the full list](../tests/battles/level/hms.rs) and [Whirlpool in the field](../tests/pc16/whirlpool.rs). All pass, including the 47 original Crystal and 49 PC16 comparisons.

Each **Cause** explains the operation behind the result.
A **Possible correction** describes a change to test. A **Rule to confirm** identifies an open design decision.
The failure tables give results from unmodified CSE builds.
Each row shows one failed check. **Expected** gives the rule from the [source index](sources.md).
**Actual** gives the measured result. **Game commit** links to the exact source for that observation.
The control tables show only tests that passed.

| Test group | Failed checks | Observed behavior |
| --- | ---: | --- |
| [Declining a Day Care Egg](#declining-a-day-care-egg) | 2 | The offer disappears and the same parents stop producing Eggs on Gen3. |
| [Gen3 parent selection at the Day Care](#gen3-parent-selection-at-the-day-care) | 20 | Gen3 uses the father’s family and the mother’s Egg moves in the tested mixed pairs. |
| [Gen3 move inheritance with Ditto](#gen3-move-inheritance-with-ditto) | 1 | A female Eevee passes Flail to its offspring when Ditto is deposited second. |
| [Shared level-up moves at the Day Care](#shared-level-up-moves-at-the-day-care) | 24 | Eevee and Squirtle miss moves that both parents know and the child can learn by level. |
| [TM and HM moves at the Day Care](#tm-and-hm-moves-at-the-day-care) | 34 | The search for compatible machines stops at the first move on both branches. |
| [Faint messages after recoil and Destiny Bond](#faint-messages-after-recoil-and-destiny-bond) | 8 | Gen3 announces the target before the attacker. |
| [Faint messages at the end of Perish Song](#faint-messages-at-the-end-of-perish-song) | 2 | Gen3 announces the player first even when the opponent is faster. |
| [Destiny Bond on either Double Kick strike](#destiny-bond-on-either-double-kick-strike) | 6 | Gen3 takes the attacker down on either strike. |
| [Shop listings during item collection](#shop-listings-during-item-collection) | 9 | Gen3 can drop the first item or replace it with another item from the same list. |
| [Traded Mail and recipient item IDs](#traded-mail-and-recipient-item-ids) | 12 | The recipient can see Flower Mail instead of Eon Mail or reattach a Berry instead of the letter. |
| [Portrait Mail and recipient species IDs](#portrait-mail-and-recipient-species-ids) | 4 | A letter written for Eevee selects the recipient’s Pikachu for its portrait. |
| [Mailbox item IDs after collection](#mailbox-item-ids-after-collection) | 16 | A stored letter loses its stationery when the item table clears or reuses the ID. |

## Declining a Day Care Egg

**Cause.** A [successful step](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/events/happiness_egg.asm#L214-L243) clears the compatibility flag and marks the Egg ready. [Accepting the Egg](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/events/daycare.asm#L375-L409) calls [DayCare_InitBreeding](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/events/daycare.asm#L512-L530) to restart the counter. Declining skips that call. The [Route 34 script](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/maps/Route34.asm#L52-L62) clears the Egg flag in both cases. After a refusal both flags are clear, so the step routine returns before checking for another Egg.

**Rule to confirm.** Crystal, PC16 and Core all leave breeding stopped. The Gen3 checks follow [Emerald](sources.md#day-care-and-egg-moves). Confirm whether Gen3 should retain Crystal’s behavior here.

**Evidence.** Run `cargo gen3 pc16::breeding::offer:: -- --include-ignored`. The [tests](../tests/pc16/breeding/offer.rs) deposit two compatible Eevee and answer the prompt in both deposit orders. After a refusal the party is unchanged and 256 more steps leave the counter stationary.

**Possible correction.** Calling `DayCare_InitBreeding` at `DayCareManOutside.Declined` before loading the reply text let the same parents produce another Egg. All eight offer checks passed with this change alone.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Mother first. Decline the Egg. | Another Egg from the same parents. | No new Egg. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::offer::decline_and_keep_the_same_parents::first --> <!-- observed false, expected true --> |
| Gen3. Mother second. Decline the Egg. | Another Egg from the same parents. | No new Egg. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::offer::decline_and_keep_the_same_parents::second --> <!-- observed false, expected true --> |

| Passing controls in both deposit orders | Result |
| --- | --- |
| Accept the first Egg and let the next check succeed. | Both Eggs enter the party. |
| Accept with a full party, make room and try again. | The original offer remains available until the Egg enters the sixth slot. |
| Decline and explicitly call `DayCare_InitBreeding` with the same parents. | The next successful check produces another Egg. |

## Gen3 parent selection at the Day Care

**Cause.** The [compatibility check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/pokemon/breeding.asm#L14-L36) leaves the second parent’s gender in `wTempMonGender`. When [generating the Egg](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/events/daycare.asm#L532-L578), the game copies the first parent’s IVs and species but leaves the gender unchanged. [GetGender](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/pokemon/mon_stats.asm#L124-L183) reads the gender bit from that temporary record. The [delivery tests](../tests/pc16/breeding.rs) collect the Egg immediately after the successful Day Care step. With that temporary value, the game chooses the male parent as the mother. It [uses the female parent’s moves](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/pokemon/breeding.asm#L569-L584) for inheritance. An intervening use of the temporary record can change the result.

**Possible correction.** Copy `wBreedMon1Gender` into `wTempMonGender` with the first parent’s IVs before calling `GetGender`.

**Evidence.** The [family checks](../tests/pc16/breeding/family.rs) use both deposit orders and include two reciprocal pairs. For the move checks, both parents are the same species. Only one knows the Egg move. Compare [the inheritance rules](sources.md#day-care-and-egg-moves).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Charmander mother and Squirtle father. Mother first. | Charmander. | Squirtle. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::charmander_and_squirtle::first --> <!-- observed SQUIRTLE, expected CHARMANDER --> |
| Gen3. Charmander mother and Squirtle father. Mother second. | Charmander. | Squirtle. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::charmander_and_squirtle::second --> <!-- observed SQUIRTLE, expected CHARMANDER --> |
| Gen3. Eevee mother and Meowth father. Mother first. | Eevee. | Meowth. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::eevee_and_meowth::first --> <!-- observed MEOWTH, expected EEVEE --> |
| Gen3. Eevee mother and Meowth father. Mother second. | Eevee. | Meowth. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::eevee_and_meowth::second --> <!-- observed MEOWTH, expected EEVEE --> |
| Gen3. Meowth mother and Eevee father. Mother first. | Meowth. | Eevee. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::meowth_and_eevee::first --> <!-- observed EEVEE, expected MEOWTH --> |
| Gen3. Meowth mother and Eevee father. Mother second. | Meowth. | Eevee. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::meowth_and_eevee::second --> <!-- observed EEVEE, expected MEOWTH --> |
| Gen3. Squirtle mother and Charmander father. Mother first. | Squirtle. | Charmander. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::squirtle_and_charmander::first --> <!-- observed CHARMANDER, expected SQUIRTLE --> |
| Gen3. Squirtle mother and Charmander father. Mother second. | Squirtle. | Charmander. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::squirtle_and_charmander::second --> <!-- observed CHARMANDER, expected SQUIRTLE --> |
| Gen3. Vaporeon mother and Meowth father. Mother first. | Eevee. | Meowth. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::vaporeon_and_meowth::first --> <!-- observed MEOWTH, expected EEVEE --> |
| Gen3. Vaporeon mother and Meowth father. Mother second. | Eevee. | Meowth. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::vaporeon_and_meowth::second --> <!-- observed MEOWTH, expected EEVEE --> |
| Gen3. Wartortle mother and Charmander father. Mother first. | Squirtle. | Charmander. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::wartortle_and_charmander::first --> <!-- observed CHARMANDER, expected SQUIRTLE --> |
| Gen3. Wartortle mother and Charmander father. Mother second. | Squirtle. | Charmander. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::family::wartortle_and_charmander::second --> <!-- observed CHARMANDER, expected SQUIRTLE --> |
| Gen3. Only the father knows Flail. Mother first. | Tackle, Tail Whip, Flail. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::only_father_knows_flail::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, FLAIL] --> |
| Gen3. Only the father knows Flail. Mother second. | Tackle, Tail Whip, Flail. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::only_father_knows_flail::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, FLAIL] --> |
| Gen3. Only the father knows Mirror Coat. Mother first. | Tackle, Tail Whip, Mirror Coat. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::only_father_knows_mirror_coat::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, MIRROR_COAT] --> |
| Gen3. Only the father knows Mirror Coat. Mother second. | Tackle, Tail Whip, Mirror Coat. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::only_father_knows_mirror_coat::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, MIRROR_COAT] --> |
| Gen3. Only the mother knows Flail. Mother first. | Tackle, Tail Whip. | Tackle, Tail Whip, Flail. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::only_mother_knows_flail::first --> <!-- observed [TACKLE, TAIL_WHIP, FLAIL], expected [TACKLE, TAIL_WHIP] --> |
| Gen3. Only the mother knows Flail. Mother second. | Tackle, Tail Whip. | Tackle, Tail Whip, Flail. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::only_mother_knows_flail::second --> <!-- observed [TACKLE, TAIL_WHIP, FLAIL], expected [TACKLE, TAIL_WHIP] --> |
| Gen3. Only the mother knows Mirror Coat. Mother first. | Tackle, Tail Whip. | Tackle, Tail Whip, Mirror Coat. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::only_mother_knows_mirror_coat::first --> <!-- observed [TACKLE, TAIL_WHIP, MIRROR_COAT], expected [TACKLE, TAIL_WHIP] --> |
| Gen3. Only the mother knows Mirror Coat. Mother second. | Tackle, Tail Whip. | Tackle, Tail Whip, Mirror Coat. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::only_mother_knows_mirror_coat::second --> <!-- observed [TACKLE, TAIL_WHIP, MIRROR_COAT], expected [TACKLE, TAIL_WHIP] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Load the first parent’s gender before generating the Egg. Keep the same six pairs and both orders. | All 12 Eggs have the correct species and mother slot. |
| Give both Eevee Flail or both Squirtle Mirror Coat. | The Egg inherits the move once in both orders. |

## Gen3 move inheritance with Ditto

**Cause.** With Ditto in the second slot, the [move selection routine](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/pokemon/breeding.asm#L585-L636) loads Eevee’s species and IVs. [GetGender](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/pokemon/mon_stats.asm#L155-L183) still reads the temporary gender byte left by Ditto. In this pair that byte has the female bit clear, so the game takes the female Eevee’s moves. Choosing the right species does not prevent this error.

**Possible correction.** In each Ditto path, copy the non-Ditto parent’s gender with its IVs. Test both orders independently of the [ordinary parent selection](#gen3-parent-selection-at-the-day-care).

**Evidence.** [Emerald’s parent selection](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/daycare.c#L762-L815) makes a male partner the father. A female Eevee does not pass Flail in these generations. Compare [the two orders](../tests/pc16/breeding/inheritance.rs) with the [Day Care rules](sources.md#day-care-and-egg-moves).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Female Eevee first, then Ditto. | Tackle, Tail Whip. | Tackle, Tail Whip, Flail. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::a_female_with_ditto::first --> <!-- observed [TACKLE, TAIL_WHIP, FLAIL], expected [TACKLE, TAIL_WHIP] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Deposit the same female Eevee second. | The Egg knows Tackle and Tail Whip. |
| Use a male Eevee with Flail in either slot. | The Egg also knows Flail. |

## Shared level-up moves at the Day Care

**Cause.** In [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/pokemon/breeding.asm#L508-L543) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/pokemon/breeding.asm#L499-L534), `GetEggMove` reads the level from the correct bank. It then calls `GetFarWord` with the level still in A. The word it compares with the parent’s move index comes from the wrong bank.

**Possible correction.** Reload the learnset bank with `ld a, b` immediately before `call GetFarWord` in `.learnset_loop`.

**Evidence.** [Both parents](../tests/pc16/breeding/inheritance.rs) know the same move. None of the six moves is in the child’s starting pair. Compare the [level-up rule](sources.md#day-care-and-egg-moves) and the [16-bit learnset change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/e92c62af7f22bc3da4231b0a7f6c75a9c38818f2).

**Crystal.** [Crystal](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/pokemon/breeding.asm#L421-L514) passes all 12 cases. <!-- crystal passes -->

**PC16.** [PC16](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/pokemon/breeding.asm#L514-L549) reproduces all 12 Core results. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Eevee with Bite. Mother first. | Tackle, Tail Whip, Bite. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_bite::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, BITE] --> |
| Core. Eevee with Bite. Mother second. | Tackle, Tail Whip, Bite. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_bite::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, BITE] --> |
| Core. Eevee with Quick Attack. Mother first. | Tackle, Tail Whip, Quick Attack. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_quick_attack::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, QUICK_ATTACK] --> |
| Core. Eevee with Quick Attack. Mother second. | Tackle, Tail Whip, Quick Attack. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_quick_attack::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, QUICK_ATTACK] --> |
| Core. Eevee with Sand-Attack. Mother first. | Tackle, Tail Whip, Sand-Attack. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_sand_attack::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SAND_ATTACK] --> |
| Core. Eevee with Sand-Attack. Mother second. | Tackle, Tail Whip, Sand-Attack. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_sand_attack::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SAND_ATTACK] --> |
| Core. Squirtle with Bubble. Mother first. | Tackle, Tail Whip, Bubble. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_bubble::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, BUBBLE] --> |
| Core. Squirtle with Bubble. Mother second. | Tackle, Tail Whip, Bubble. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_bubble::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, BUBBLE] --> |
| Core. Squirtle with Rapid Spin. Mother first. | Tackle, Tail Whip, Rapid Spin. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_rapid_spin::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, RAPID_SPIN] --> |
| Core. Squirtle with Rapid Spin. Mother second. | Tackle, Tail Whip, Rapid Spin. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_rapid_spin::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, RAPID_SPIN] --> |
| Core. Squirtle with Water Gun. Mother first. | Tackle, Tail Whip, Water Gun. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_water_gun::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATER_GUN] --> |
| Core. Squirtle with Water Gun. Mother second. | Tackle, Tail Whip, Water Gun. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_water_gun::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATER_GUN] --> |
| Gen3. Eevee with Bite. Mother first. | Tackle, Tail Whip, Bite. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_bite::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, BITE] --> |
| Gen3. Eevee with Bite. Mother second. | Tackle, Tail Whip, Bite. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_bite::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, BITE] --> |
| Gen3. Eevee with Quick Attack. Mother first. | Tackle, Tail Whip, Quick Attack. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_quick_attack::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, QUICK_ATTACK] --> |
| Gen3. Eevee with Quick Attack. Mother second. | Tackle, Tail Whip, Quick Attack. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_quick_attack::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, QUICK_ATTACK] --> |
| Gen3. Eevee with Sand-Attack. Mother first. | Tackle, Tail Whip, Sand-Attack. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_sand_attack::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SAND_ATTACK] --> |
| Gen3. Eevee with Sand-Attack. Mother second. | Tackle, Tail Whip, Sand-Attack. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_sand_attack::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SAND_ATTACK] --> |
| Gen3. Squirtle with Bubble. Mother first. | Tackle, Tail Whip, Bubble. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_bubble::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, BUBBLE] --> |
| Gen3. Squirtle with Bubble. Mother second. | Tackle, Tail Whip, Bubble. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_bubble::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, BUBBLE] --> |
| Gen3. Squirtle with Rapid Spin. Mother first. | Tackle, Tail Whip, Rapid Spin. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_rapid_spin::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, RAPID_SPIN] --> |
| Gen3. Squirtle with Rapid Spin. Mother second. | Tackle, Tail Whip, Rapid Spin. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_rapid_spin::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, RAPID_SPIN] --> |
| Gen3. Squirtle with Water Gun. Mother first. | Tackle, Tail Whip, Water Gun. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_water_gun::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATER_GUN] --> |
| Gen3. Squirtle with Water Gun. Mother second. | Tackle, Tail Whip, Water Gun. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_water_gun::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATER_GUN] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Give Quick Attack to only one Eevee, or Bubble to only one Squirtle. | The child keeps only Tackle and Tail Whip for either parent and either order. |
| Give both Eevee Flail or both Squirtle Mirror Coat. | Both orders add a third move with full PP. |

## TM and HM moves at the Day Care

**Cause.** [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/pokemon/breeding.asm#L482-L505) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/pokemon/breeding.asm#L473-L496) use `ld a, h` then `and l` to check for the zero word that ends the list. The first index is DynamicPunch (`$00df`) on Core or Focus Punch (`$0108`) on Gen3. The bitwise AND is zero in both cases. The loop exits before checking even the first TM.

**Possible correction.** In `.tmhm_loop`, replace `and l` with `or l` before `jr z, .done`. This tests whether both bytes are zero.

**Evidence.** Check [compatible machines](../tests/pc16/breeding/inheritance.rs) from TM01 through the last HM. Both parents know the move to isolate the search from the choice of parent. Compare [the inheritance rules](sources.md#day-care-and-egg-moves) and the [16-bit machine change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/e92c62af7f22bc3da4231b0a7f6c75a9c38818f2).

**Crystal.** [Crystal](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/pokemon/breeding.asm#L421-L514) passes all 16 cases. <!-- crystal passes -->

**PC16.** [PC16](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/pokemon/breeding.asm#L488-L511) reproduces all 16 Core results. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Core. Eevee with Protect. Mother first. | Tackle, Tail Whip, Protect. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_protect::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, PROTECT] --> |
| Core. Eevee with Protect. Mother second. | Tackle, Tail Whip, Protect. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_protect::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, PROTECT] --> |
| Core. Eevee with Shadow Ball. Mother first. | Tackle, Tail Whip, Shadow Ball. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_shadow_ball::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SHADOW_BALL] --> |
| Core. Eevee with Shadow Ball. Mother second. | Tackle, Tail Whip, Shadow Ball. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_shadow_ball::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SHADOW_BALL] --> |
| Core. Eevee with Toxic. Mother first. | Tackle, Tail Whip, Toxic. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_toxic::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, TOXIC] --> |
| Core. Eevee with Toxic. Mother second. | Tackle, Tail Whip, Toxic. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::eevee_toxic::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, TOXIC] --> |
| Core. Squirtle with DynamicPunch. Mother first. | Tackle, Tail Whip, DynamicPunch. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_dynamicpunch::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, DYNAMICPUNCH] --> |
| Core. Squirtle with DynamicPunch. Mother second. | Tackle, Tail Whip, DynamicPunch. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_dynamicpunch::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, DYNAMICPUNCH] --> |
| Core. Squirtle with Strength. Mother first. | Tackle, Tail Whip, Strength. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_strength::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, STRENGTH] --> |
| Core. Squirtle with Strength. Mother second. | Tackle, Tail Whip, Strength. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_strength::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, STRENGTH] --> |
| Core. Squirtle with Surf. Mother first. | Tackle, Tail Whip, Surf. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_surf::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SURF] --> |
| Core. Squirtle with Surf. Mother second. | Tackle, Tail Whip, Surf. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_surf::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SURF] --> |
| Core. Squirtle with Waterfall. Mother first. | Tackle, Tail Whip, Waterfall. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_waterfall::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATERFALL] --> |
| Core. Squirtle with Waterfall. Mother second. | Tackle, Tail Whip, Waterfall. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_waterfall::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATERFALL] --> |
| Core. Squirtle with Whirlpool. Mother first. | Tackle, Tail Whip, Whirlpool. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_whirlpool::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WHIRLPOOL] --> |
| Core. Squirtle with Whirlpool. Mother second. | Tackle, Tail Whip, Whirlpool. | Tackle, Tail Whip. | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::breeding::inheritance::squirtle_whirlpool::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WHIRLPOOL] --> |
| Gen3. Eevee with Protect. Mother first. | Tackle, Tail Whip, Protect. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_protect::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, PROTECT] --> |
| Gen3. Eevee with Protect. Mother second. | Tackle, Tail Whip, Protect. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_protect::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, PROTECT] --> |
| Gen3. Eevee with Shadow Ball. Mother first. | Tackle, Tail Whip, Shadow Ball. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_shadow_ball::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SHADOW_BALL] --> |
| Gen3. Eevee with Shadow Ball. Mother second. | Tackle, Tail Whip, Shadow Ball. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_shadow_ball::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SHADOW_BALL] --> |
| Gen3. Eevee with Toxic. Mother first. | Tackle, Tail Whip, Toxic. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_toxic::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, TOXIC] --> |
| Gen3. Eevee with Toxic. Mother second. | Tackle, Tail Whip, Toxic. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::eevee_toxic::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, TOXIC] --> |
| Gen3. Squirtle with Dive. Mother first. | Tackle, Tail Whip, Dive. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_dive::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, DIVE] --> |
| Gen3. Squirtle with Dive. Mother second. | Tackle, Tail Whip, Dive. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_dive::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, DIVE] --> |
| Gen3. Squirtle with Focus Punch. Mother first. | Tackle, Tail Whip, Focus Punch. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_focus_punch::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, FOCUS_PUNCH] --> |
| Gen3. Squirtle with Focus Punch. Mother second. | Tackle, Tail Whip, Focus Punch. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_focus_punch::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, FOCUS_PUNCH] --> |
| Gen3. Squirtle with Strength. Mother first. | Tackle, Tail Whip, Strength. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_strength::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, STRENGTH] --> |
| Gen3. Squirtle with Strength. Mother second. | Tackle, Tail Whip, Strength. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_strength::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, STRENGTH] --> |
| Gen3. Squirtle with Surf. Mother first. | Tackle, Tail Whip, Surf. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_surf::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SURF] --> |
| Gen3. Squirtle with Surf. Mother second. | Tackle, Tail Whip, Surf. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_surf::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, SURF] --> |
| Gen3. Squirtle with Water Pulse. Mother first. | Tackle, Tail Whip, Water Pulse. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_water_pulse::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATER_PULSE] --> |
| Gen3. Squirtle with Water Pulse. Mother second. | Tackle, Tail Whip, Water Pulse. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_water_pulse::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATER_PULSE] --> |
| Gen3. Squirtle with Waterfall. Mother first. | Tackle, Tail Whip, Waterfall. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_waterfall::first --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATERFALL] --> |
| Gen3. Squirtle with Waterfall. Mother second. | Tackle, Tail Whip, Waterfall. | Tackle, Tail Whip. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::breeding::inheritance::squirtle_waterfall::second --> <!-- observed [TACKLE, TAIL_WHIP], expected [TACKLE, TAIL_WHIP, WATERFALL] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Give both parents a listed Egg move with one and two PP left. | The child inherits Flail or Mirror Coat with full PP. |
| Use both corrections to the move lookup on a separate build. | All 28 Core and 30 Gen3 level-up and machine checks pass. |

## Shop listings during item collection

**Cause.** [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/items/mart.asm#L240-L289) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/items/mart.asm#L235-L284) turn each shop index into a temporary item ID before looking up prices. A later allocation can fill the table and trigger collection. The [Gen3 collector](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/16/table_functions.asm#L110-L161) does not mark `wCurMartItems`. [Only new allocations](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/16/macros.asm#L143-L204) enter the [eight recent slots](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/constants/16_bit_translation_constants.asm#L28-L32). An existing ID may already be outside that window.

**Possible correction.** Keep the IDs in the active shop list live while constructing and using it. Follow the [Core fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/pull/166). Stop at the first free slot or the terminator. All 65 shop checks now pass on Core. The [elevator and mailbox](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/ram/wram.asm#L2156-L2173) share that space. Limit retention to the active shop to avoid protecting unrelated bytes.

**PC16.** The [item collector](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/16/table_functions.asm#L106-L153) reproduces [all nine Gen3 outcomes](https://github.com/fellowship-of-the-roms/pokecrystal16/issues/46). Original Crystal [copies fixed item numbers](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/items/mart.asm#L221-L248) and has no runtime ID table.

The [tests](../tests/pc16/mart/collection.rs) fill the table with valid items outside the [chosen shop](sources.md#shop-listings-and-item-collection). A new ID is first allocated inside the shop. An old one is already present when the shop opens. With eight or nine free slots, the tenth listing triggers collection. With a full table and an old first ID, the second listing triggers it. The table shows the first entry and its price, or the index when the ID was freed. The tests do not attempt to buy an item with a freed ID.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Celadon 2F, second counter. New ID, nine slots free. | Poké Ball, index 515. | Unassigned ID, index 0. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::celadon::collect_on_the_tenth_entry --> <!-- observed 0, expected 515 --> |
| Gen3. Celadon 2F, second counter. Old ID, eight slots free. | Poké Ball, 200. | Parlyz Heal, 200. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::celadon::reuse_the_first_id_then_collect_on_the_tenth_entry --> <!-- observed (PARLYZ_HEAL, 200), expected (POKE_BALL, 200) --> |
| Gen3. Cherrygrove before the Pokédex. Old ID, full table. | Potion, 300. | Antidote, 100. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::cherrygrove::reuse_the_first_id --> <!-- observed (ANTIDOTE, 100), expected (POTION, 300) --> |
| Gen3. Cherrygrove with the Pokédex. Old ID, full table. | Poké Ball, 200. | Potion, 300. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::cherrygrove_dex::reuse_the_first_id --> <!-- observed (POTION, 300), expected (POKE_BALL, 200) --> |
| Gen3. Fallback shop. Old ID, full table. | Poké Ball, 200. | Potion, 300. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::default_mart::reuse_the_first_id --> <!-- observed (POTION, 300), expected (POKE_BALL, 200) --> |
| Gen3. Ecruteak. New ID, nine slots free. | Poké Ball, index 515. | Unassigned ID, index 0. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::ecruteak::collect_on_the_tenth_entry --> <!-- observed 0, expected 515 --> |
| Gen3. Ecruteak. Old ID, eight slots free. | Poké Ball, 200. | Revive, 1,500. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::ecruteak::reuse_the_first_id_then_collect_on_the_tenth_entry --> <!-- observed (REVIVE, 1500), expected (POKE_BALL, 200) --> |
| Gen3. Violet. New ID, nine slots free. | Poké Ball, index 515. | Unassigned ID, index 0. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::violet::collect_on_the_tenth_entry --> <!-- observed 0, expected 515 --> |
| Gen3. Violet. Old ID, eight slots free. | Poké Ball, 200. | Flower Mail, 50. | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mart::collection::violet::reuse_the_first_id_then_collect_on_the_tenth_entry --> <!-- observed (FLOWER_MAIL, 50), expected (POKE_BALL, 200) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Give a ten-item list ten free slots, or collect on the ninth entry. | Poké Ball at 200, followed by all nine other listings. |
| Give the old first ID a separate reference in `wCurItem`. | The entire list and all prices stay intact. |
| Start the short lists with a full table and allocate the first ID in the shop. | Collection happens before the first listing is written. Every item and price is correct. |
| Read all ordinary and sale lists without pressure on Crystal, PC16, Core and Gen3. | All 38 checks pass on each build. |

## Traded Mail and recipient item IDs

**Cause.** The [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/link/link.asm#L2155-L2169) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/link/link.asm#L2151-L2165) trade routines copy the entire letter from `wLinkOTMail` to `sPartyMail`. The [party exchange](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/link/link.asm#L1096-L1134) translates the held item into the recipient’s item table. The separate stationery byte in the letter keeps the sender’s ID. The backup preserves that byte too.

In the [exchange](../tests/battles/link/trade/mail.rs), Eevee carries a letter with item ID 1. The recipient trades Pikachu and keeps Raichu with a Berry. ID 1 already means Berry here. Eevee arrives holding the correct Mail under a different ID. The [viewer](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/pokemon/mail_2.asm#L85-L146) cannot match the saved ID to stationery and selects the first design. [Reattaching](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/pokemon/mail.asm#L83-L114) the stored letter writes the old byte into the held item. The message and author survive.

**Possible correction.** For an incoming letter, store the recipient’s translated held item as the stationery byte before saving. An isolated build using this change selected Eon Mail and restored both kinds of Mail in these cases.

**Crystal.** The same [exchange](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/link/link.asm#L1418-L2064) uses fixed item numbers. All six checks pass. <!-- crystal passes -->

**PC16.** The [letter copy](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/link/link.asm#L2184-L2198) reproduces both the wrong design and the wrong item in both directions. <!-- pc16 matches -->

See [Trade Center and Mail](sources.md#trade-center-and-mail) for the expected designs and the mailbox rules.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player sends Eon Mail. Open the letter. | `LoadEonMailGFX`. | `LoadFlowerMailGFX`. | [Core 5eab7a80][game-5eab7a80] <!-- test link::trade::mail::eon_design_with_a_berry_on_the_reserve::player --> <!-- observed "LoadFlowerMailGFX", expected "LoadEonMailGFX" --> |
| Opponent sends Eon Mail. Open the letter. | `LoadEonMailGFX`. | `LoadFlowerMailGFX`. | [Core 5eab7a80][game-5eab7a80] <!-- test link::trade::mail::eon_design_with_a_berry_on_the_reserve::opponent --> <!-- observed "LoadFlowerMailGFX", expected "LoadEonMailGFX" --> |
| Player sends Eon Mail. Reattach it. | Eon Mail. | Berry. | [Core 5eab7a80][game-5eab7a80] <!-- test link::trade::mail::eon_mail_reattaches_with_a_berry_on_the_reserve::player --> <!-- observed BERRY, expected EON_MAIL --> |
| Opponent sends Eon Mail. Reattach it. | Eon Mail. | Berry. | [Core 5eab7a80][game-5eab7a80] <!-- test link::trade::mail::eon_mail_reattaches_with_a_berry_on_the_reserve::opponent --> <!-- observed BERRY, expected EON_MAIL --> |
| Player sends Flower Mail. Reattach it. | Flower Mail. | Berry. | [Core 5eab7a80][game-5eab7a80] <!-- test link::trade::mail::flower_mail_reattaches_with_a_berry_on_the_reserve::player --> <!-- observed BERRY, expected FLOWER_MAIL --> |
| Opponent sends Flower Mail. Reattach it. | Flower Mail. | Berry. | [Core 5eab7a80][game-5eab7a80] <!-- test link::trade::mail::flower_mail_reattaches_with_a_berry_on_the_reserve::opponent --> <!-- observed BERRY, expected FLOWER_MAIL --> |
| Player sends Eon Mail. Open the letter. | `LoadEonMailGFX`. | `LoadFlowerMailGFX`. | [Gen3 fc3e7710][game-fc3e7710] <!-- test link::trade::mail::eon_design_with_a_berry_on_the_reserve::player --> <!-- observed "LoadFlowerMailGFX", expected "LoadEonMailGFX" --> |
| Opponent sends Eon Mail. Open the letter. | `LoadEonMailGFX`. | `LoadFlowerMailGFX`. | [Gen3 fc3e7710][game-fc3e7710] <!-- test link::trade::mail::eon_design_with_a_berry_on_the_reserve::opponent --> <!-- observed "LoadFlowerMailGFX", expected "LoadEonMailGFX" --> |
| Player sends Eon Mail. Reattach it. | Eon Mail. | Berry. | [Gen3 fc3e7710][game-fc3e7710] <!-- test link::trade::mail::eon_mail_reattaches_with_a_berry_on_the_reserve::player --> <!-- observed BERRY, expected EON_MAIL --> |
| Opponent sends Eon Mail. Reattach it. | Eon Mail. | Berry. | [Gen3 fc3e7710][game-fc3e7710] <!-- test link::trade::mail::eon_mail_reattaches_with_a_berry_on_the_reserve::opponent --> <!-- observed BERRY, expected EON_MAIL --> |
| Player sends Flower Mail. Reattach it. | Flower Mail. | Berry. | [Gen3 fc3e7710][game-fc3e7710] <!-- test link::trade::mail::flower_mail_reattaches_with_a_berry_on_the_reserve::player --> <!-- observed BERRY, expected FLOWER_MAIL --> |
| Opponent sends Flower Mail. Reattach it. | Flower Mail. | Berry. | [Gen3 fc3e7710][game-fc3e7710] <!-- test link::trade::mail::flower_mail_reattaches_with_a_berry_on_the_reserve::opponent --> <!-- observed BERRY, expected FLOWER_MAIL --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Keep Raichu without a held item. Read Eon Mail in either direction. | The viewer selects `LoadEonMailGFX`. |
| Leave the same item slot empty. Store and reattach either letter in either direction. | Eon Mail and Flower Mail each return as the original item. |

## Portrait Mail and recipient species IDs

**Cause.** [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/link/link.asm#L2155-L2169) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/link/link.asm#L2151-L2165) also copy the sender’s species byte into the letter. The [viewer](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/pokemon/mail_2.asm#L91-L99) places it into `wCurPartySpecies` for [the portrait](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/pokemon/mail_2.asm#L562-L590). The recipient interprets it in a different species table.

[GivePokeMail](../tests/battles/support/mail.rs) writes a letter for Eevee. The other console keeps Pikachu and offers Raichu. Eevee arrives in the second slot with Portrait Mail. The [test](../tests/battles/link/trade/mail.rs) checks the species at entry to `LoadPortraitMailGFX`, before drawing. The same ID now means Pikachu. See [the portrait rule](sources.md#trade-center-and-mail).

**Possible correction.** Exchange the original portrait species as a stable index and translate it on receipt. Using the received member’s species passed these direct exchanges in an isolated build. A forwarded letter can depict a different species from its current holder, so the original identity needs to travel with the letter.

**Crystal.** Fixed species IDs preserve Eevee in both directions. <!-- crystal passes -->

**PC16.** The [same copy](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/link/link.asm#L2184-L2198) selects Pikachu in both directions. <!-- pc16 matches -->

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player sends Portrait Mail. Check the species for the portrait. | Eevee. | Pikachu. | [Core 5eab7a80][game-5eab7a80] <!-- test link::trade::mail::portrait_when_the_recipient_has_a_pikachu::player --> <!-- observed PIKACHU, expected EEVEE --> |
| Opponent sends Portrait Mail. Check the species for the portrait. | Eevee. | Pikachu. | [Core 5eab7a80][game-5eab7a80] <!-- test link::trade::mail::portrait_when_the_recipient_has_a_pikachu::opponent --> <!-- observed PIKACHU, expected EEVEE --> |
| Player sends Portrait Mail. Check the species for the portrait. | Eevee. | Pikachu. | [Gen3 fc3e7710][game-fc3e7710] <!-- test link::trade::mail::portrait_when_the_recipient_has_a_pikachu::player --> <!-- observed PIKACHU, expected EEVEE --> |
| Opponent sends Portrait Mail. Check the species for the portrait. | Eevee. | Pikachu. | [Gen3 fc3e7710][game-fc3e7710] <!-- test link::trade::mail::portrait_when_the_recipient_has_a_pikachu::opponent --> <!-- observed PIKACHU, expected EEVEE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The recipient keeps Eevee instead of Pikachu. Trade in either direction. | The drawing routine receives Eevee. |

## Mailbox item IDs after collection

**Cause.** [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/16/table_functions.asm#L107-L176) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/16/table_functions.asm#L110-L162) retain held items during collection but omit the types in occupied mailbox entries. [SendMailToPC](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/pokemon/mail.asm#L1-L35) removes the held item and leaves a one-byte type in the mailbox. [Saving the tables](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b/engine/menus/save.asm#L374-L396) can also collect unused IDs.

The [storage tests](../tests/pc16/mail.rs) write the letter locally, deposit it and request eight other items to move the original ID out of the recent list. After collection, reattaching the letter returns an ID with no index. If the allocator has reused the slot for Berry, the member gets a Berry. The table shows the permanent item index read through the restored byte. No trade is involved.

**Possible correction.** Mark the item type of every occupied mailbox entry during collection. Stop at the mailbox count so a deleted letter cannot retain the ID. The analogous [reward protection](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/c7b84dceff0885da33ddfe25e08f12e1e07a9736) also checks saved values. Both isolated builds preserved the letters and released the deleted entries with this change.

**PC16.** Its [item collector](https://github.com/fellowship-of-the-roms/pokecrystal16/blob/356283992119605718e8cd8a31e82579408a9a86/engine/16/table_functions.asm#L106) reproduces all eight Core outcomes. Original Crystal has no runtime item table. <!-- pc16 matches -->

See [stored Mail](sources.md#trade-center-and-mail) for the deposit and withdrawal rules.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Eon Mail after collection. | Eon Mail (151). | Empty slot (0). | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::mail::eon::after_collection --> <!-- observed 0, expected 151 --> |
| Eon Mail after refilling the table. | Eon Mail (151). | Berry (142). | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::mail::eon::after_refilling_the_table --> <!-- observed 142, expected 151 --> |
| Eon Mail after saving the table. | Eon Mail (151). | Empty slot (0). | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::mail::eon::after_saving_the_table --> <!-- observed 0, expected 151 --> |
| Flower Mail after collection. | Flower Mail (133). | Empty slot (0). | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::mail::flower::after_collection --> <!-- observed 0, expected 133 --> |
| Flower Mail after refilling the table. | Flower Mail (133). | Berry (142). | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::mail::flower::after_refilling_the_table --> <!-- observed 142, expected 133 --> |
| Flower Mail after saving the table. | Flower Mail (133). | Empty slot (0). | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::mail::flower::after_saving_the_table --> <!-- observed 0, expected 133 --> |
| Eon Mail in the second slot after collection. | Eon Mail (151). | Empty slot (0). | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::mail::second_letter_survives_collection --> <!-- observed 0, expected 151 --> |
| Eon Mail in the tenth slot after collection. | Eon Mail (151). | Empty slot (0). | [Core 5eab7a80][game-5eab7a80] <!-- test pc16::mail::tenth_letter_survives_collection --> <!-- observed 0, expected 151 --> |
| Eon Mail after collection. | Eon Mail (134). | Empty slot (0). | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mail::eon::after_collection --> <!-- observed 0, expected 134 --> |
| Eon Mail after refilling the table. | Eon Mail (134). | Berry (783). | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mail::eon::after_refilling_the_table --> <!-- observed 783, expected 134 --> |
| Eon Mail after saving the table. | Eon Mail (134). | Empty slot (0). | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mail::eon::after_saving_the_table --> <!-- observed 0, expected 134 --> |
| Flower Mail after collection. | Flower Mail (118). | Empty slot (0). | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mail::flower::after_collection --> <!-- observed 0, expected 118 --> |
| Flower Mail after refilling the table. | Flower Mail (118). | Berry (783). | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mail::flower::after_refilling_the_table --> <!-- observed 783, expected 118 --> |
| Flower Mail after saving the table. | Flower Mail (118). | Empty slot (0). | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mail::flower::after_saving_the_table --> <!-- observed 0, expected 118 --> |
| Eon Mail in the second slot after collection. | Eon Mail (134). | Empty slot (0). | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mail::second_letter_survives_collection --> <!-- observed 0, expected 134 --> |
| Eon Mail in the tenth slot after collection. | Eon Mail (134). | Empty slot (0). | [Gen3 fc3e7710][game-fc3e7710] <!-- test pc16::mail::tenth_letter_survives_collection --> <!-- observed 0, expected 134 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Reattach either letter without collection, or collect while the ID is recent. | The restored index identifies the original stationery. |
| Another member holds the same kind of Mail during collection. | The held item keeps the index live. |
| Delete the second or tenth letter before collection. | The deleted Eon Mail ID is free. |

## Faint messages after recoil and Destiny Bond

**Cause.** The Gen3 [turn handlers](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/battle/core.asm#L931-L1000) check the target before the attacker. Whichever handler runs first announces [its own faint](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/battle/core.asm#L2277-L2303) before checking for a second one. This happens in both the [opponent](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/battle/core.asm#L2077-L2085) and [player](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/battle/core.asm#L2610-L2618) paths.

**Possible correction.** For Gen3 recoil and Destiny Bond, resolve the attacker’s faint before resuming the target’s faint. Keep the separate order for Explosion and Selfdestruct. Preserve the battle result and check replacement and experience handling when reserves remain.

The [tests](../tests/battles/faints/double.rs) use a 1 HP Raichu and a 1 HP Snorlax. Raichu uses the named move. Against Destiny Bond, Snorlax uses Tackle and is the attacker. The [Gen III scripts](sources.md#last-members-and-faint-messages) check the attacker first in these cases. Both members faint and the player loses without a prize in all eight runs.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Opponent uses Destiny Bond. | Player then opponent. | Opponent then player. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::destiny_bond::faint_messages::opponent --> <!-- observed [Opponent, Player], expected [Player, Opponent] --> |
| Gen3. Player uses Destiny Bond. | Opponent then player. | Player then opponent. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::destiny_bond::faint_messages::player --> <!-- observed [Player, Opponent], expected [Opponent, Player] --> |
| Gen3. Opponent uses Double-Edge. | Opponent then player. | Player then opponent. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::double_edge::faint_messages::opponent --> <!-- observed [Player, Opponent], expected [Opponent, Player] --> |
| Gen3. Player uses Double-Edge. | Player then opponent. | Opponent then player. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::double_edge::faint_messages::player --> <!-- observed [Opponent, Player], expected [Player, Opponent] --> |
| Gen3. Opponent uses Struggle. | Opponent then player. | Player then opponent. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::struggle::faint_messages::opponent --> <!-- observed [Player, Opponent], expected [Opponent, Player] --> |
| Gen3. Player uses Struggle. | Player then opponent. | Opponent then player. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::struggle::faint_messages::player --> <!-- observed [Opponent, Player], expected [Player, Opponent] --> |
| Gen3. Opponent uses Take Down. | Opponent then player. | Player then opponent. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::take_down::faint_messages::opponent --> <!-- observed [Player, Opponent], expected [Opponent, Player] --> |
| Gen3. Player uses Take Down. | Player then opponent. | Opponent then player. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::take_down::faint_messages::player --> <!-- observed [Opponent, Player], expected [Player, Opponent] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Explosion or Selfdestruct with the same two members. | Target then attacker. |
| Repeat the four moves on Core. | Target then attacker, matching Crystal and PC16. |
| Play out the final knockouts in the Tower. | The player loses and keeps 100 money. |

## Faint messages at the end of Perish Song

**Cause.** [Perish Song](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/battle/core.asm#L1217-L1284) visits both members. In a local battle, the [subsequent faint check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/battle/core.asm#L254-L277) always [starts with the player](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/battle/core.asm#L284-L307).

**Possible correction.** In Gen3, process the final counts and faint messages in [end-of-turn order](sources.md#last-members-and-faint-messages). Keep the result check after both counts.

Let either member [use Perish Song](../tests/battles/faints/double.rs), then use Splash for three turns. Raichu is faster than Snorlax. Both faint and the player loses in either position.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Opponent sings as Raichu. | Opponent then player. | Player then opponent. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::perish_song::faint_messages::opponent --> <!-- observed [Player, Opponent], expected [Opponent, Player] --> |
| Gen3. Player sings as Snorlax. | Opponent then player. | Player then opponent. | [Gen3 fc3e7710][game-fc3e7710] <!-- test faints::double::slower_perish_song_user::player --> <!-- observed [Player, Opponent], expected [Opponent, Player] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Give Raichu to the player and let either side sing. | Player then opponent. |
| Repeat on Core with either side faster. | Player then opponent, matching Crystal and PC16. |

## Destiny Bond on either Double Kick strike

**Cause.** The [faint check](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/fc3e77106c610710f19b1032b25a846eac8a452f/engine/battle/effect_commands_1.asm#L2255-L2336) takes down the attacker whenever the target has the bond. Both strikes reach this check.

**Possible correction.** Skip Destiny Bond on a Double Kick KO in Gen3. The retail games clear the trigger before each strike. Keep ordinary single-hit attacks as positive controls.

Jolteon uses Destiny Bond at 1 HP or 32 HP. Snorlax knocks it out with the first or second strike in [health/destiny_bond](../tests/battles/health/destiny_bond.rs). [Sources](sources.md#hp-costs-and-recovery).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Gen3. Player. First strike. Snorlax with no item. | Snorlax survived. | Snorlax fainted. | [Gen3 fc3e7710][game-fc3e7710] <!-- test health::destiny_bond::destiny_bond_against_double_kick_no_item::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. First strike. Snorlax with no item. | Snorlax survived. | Snorlax fainted. | [Gen3 fc3e7710][game-fc3e7710] <!-- test health::destiny_bond::destiny_bond_against_double_kick_no_item::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. First strike. Snorlax with Focus Band. | Snorlax survived. | Snorlax fainted. | [Gen3 fc3e7710][game-fc3e7710] <!-- test health::destiny_bond::destiny_bond_against_double_kick_focus_band::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. First strike. Snorlax with Focus Band. | Snorlax survived. | Snorlax fainted. | [Gen3 fc3e7710][game-fc3e7710] <!-- test health::destiny_bond::destiny_bond_against_double_kick_focus_band::opponent --> <!-- observed true, expected false --> |
| Gen3. Player. Second strike. Snorlax with no item. | Snorlax survived. | Snorlax fainted. | [Gen3 fc3e7710][game-fc3e7710] <!-- test health::destiny_bond::double_kick_last_hit_bond::player --> <!-- observed true, expected false --> |
| Gen3. Opponent. Second strike. Snorlax with no item. | Snorlax survived. | Snorlax fainted. | [Gen3 fc3e7710][game-fc3e7710] <!-- test health::destiny_bond::double_kick_last_hit_bond::opponent --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Splash in place of Destiny Bond. | Snorlax survived both KO timings. |
| Repeat on Core. | The bond took Snorlax down on either strike. |
| Use Tackle against Destiny Bond. | The attacker fainted in both games. |

## Repeat the checks

1. [Build the reference games](../README.md#run-the-tests).
2. Run `cargo battle --no-fail-fast` for the ordinary tests and passing controls.
3. Run `cargo regressions` for all separate checks, or `cargo gen3 -- --ignored` for one branch.
4. Compare each failure with the applicable table. `python scripts/check-regressions.py gen3` repeats the run and checks the report automatically.
5. Build `crystal` and `pc16` with [the comparison commands](../README.md#compare-core-with-original-crystal). Run `python scripts/check-regressions.py core --crystal` to compare Core and its controls with the applicable upstream games.
6. On a new revision, repeat each check and its controls. Update commit links only after checking the new revision.
7. Verify the cause, check the evidence and record the new result. For a resolved case remove its row and ignore setting. Keep the test and its expected result. Update totals and remove empty groups.

A failure gives `cargo regressions` a nonzero exit code.
The [GitHub job](../.github/workflows/test.yml) checks every failing test name and the assertion values or complete turn fault recorded in the HTML comments.
A new pass, a missing check, a changed result or a harness error requires review.

[game-5eab7a80]: https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5eab7a8029b4cfc36f209be1a4a9c8765ad57d8b
[game-fc3e7710]: https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/fc3e77106c610710f19b1032b25a846eac8a452f
