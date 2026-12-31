# Separate regression tests

**[Core 5eab7a80][game-5eab7a80] passed 13,375 of 13,391 checks. [Gen3 fc3e7710][game-fc3e7710] passed 16,115 of 16,156 checks.**

The tables below list 16 Core and 41 Gen3 failures in 7 groups. Each check is one Rust integration test on one game revision. Harness unit tests are counted separately.

The [previous report](https://github.com/vulcandth/cse-test-suite/blob/a2d0414aa3e38148e2ad4092f6d2c88e7918c3d4/docs/regressions.md) recorded 25 Core and 1,589 Gen3 failures. The [Core comment update](https://github.com/fellowship-of-the-roms/CrystalShireEngine/pull/160) produced a byte-identical ROM. The [shop fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/pull/166) restored nine Core checks. The [Gen3 changes](https://github.com/fellowship-of-the-roms/CrystalShireEngine/compare/ee16b4cea8e8eef3fc1aa8f18eb6d6afccec7820...fc3e77106c610710f19b1032b25a846eac8a452f) returned **1,548 checks** to the default suite. All 24 [Magnitude cases](https://github.com/vulcandth/cse-test-suite/blob/a2d0414aa3e38148e2ad4092f6d2c88e7918c3d4/docs/regressions.md#magnitude-command-dispatch-on-gen3) now complete, and the [linked battles and Tower opponents](https://github.com/vulcandth/cse-test-suite/blob/a2d0414aa3e38148e2ad4092f6d2c88e7918c3d4/docs/regressions.md#link-and-battle-tower-opponent-data) load the correct level and HP. All 41 [Nest Ball checks](../tests/battles/bag/nest_ball.rs) pass, including the level 29 rounding case and the cutoff at level 30. The remaining failures reproduced their previous values. The last [Core guide](https://github.com/fellowship-of-the-roms/CrystalShireEngine/pull/167) and [Gen3 guide](https://github.com/fellowship-of-the-roms/CrystalShireEngine/pull/168) updates left both ROMs and both symbol files byte-for-byte unchanged.

The [Johto field rule](https://github.com/fellowship-of-the-roms/CrystalShireEngine/pull/161#issuecomment-8266521159) keeps Whirlpool protected alongside Rock Smash and Dive. All three moves now block replacement and release. The [new damage roll](https://github.com/fellowship-of-the-roms/CrystalShireEngine/pull/143) changes eight Gen3 link expectations. With the same cable bytes, Tackle deals 18 HP and Present deals 29 or 43 HP at power 80 or 120. The fourth Tackle consumes three bytes on Gen3 and four on Core.

The [Gen3 escape change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/pull/139) moved the threshold to register B. The harness now records the byte the game compares. At 50 Speed against 150, [attempt nine](../tests/battles/wild/speed.rs) always succeeds on Core. Gen3 wraps to 26, so a roll of 25 succeeds and 26 fails.

This run adds 6 Core checks and 124 Gen3 checks. Both builds exercise command dispatch and a linked battle from party exchange through the final score. Gen3 also covers move histories, temporary IDs, delayed attacks, accuracy, Dive, Bounce, Knock Off and Recycle. All the new checks pass. PC16 reproduces all 16 Core failures and the [nine earlier shop failures](https://github.com/fellowship-of-the-roms/pokecrystal16/issues/46). Original Crystal passes the eight comparable Mail exchanges and all 38 ordinary shop checks. It uses fixed item numbers and has no equivalent of collection during a shop lookup. See the [Core comparison](sources.md#original-crystal-comparison).

Each **Cause** explains the operation behind the result.
A **Possible correction** describes a change to test. A **Rule to confirm** identifies an open design decision.
The failure tables give results from unmodified CSE builds.
Each row shows one failed check. **Expected** gives the rule from the [source index](sources.md).
**Actual** gives the measured result. **Game commit** links to the exact source for that observation.
The control tables show only tests that passed.

| Test group | Failed checks | Observed behavior |
| --- | ---: | --- |
| [Faint messages after recoil and Destiny Bond](#faint-messages-after-recoil-and-destiny-bond) | 8 | Gen3 announces the target before the attacker. |
| [Faint messages at the end of Perish Song](#faint-messages-at-the-end-of-perish-song) | 2 | Gen3 announces the player first even when the opponent is faster. |
| [Destiny Bond on either Double Kick strike](#destiny-bond-on-either-double-kick-strike) | 6 | Gen3 takes the attacker down on either strike. |
| [Shop listings during item collection](#shop-listings-during-item-collection) | 9 | Gen3 can drop the first item or replace it with another item from the same list. |
| [Traded Mail and recipient item IDs](#traded-mail-and-recipient-item-ids) | 12 | The recipient can see Flower Mail instead of Eon Mail or reattach a Berry instead of the letter. |
| [Portrait Mail and recipient species IDs](#portrait-mail-and-recipient-species-ids) | 4 | A letter written for Eevee selects the recipient’s Pikachu for its portrait. |
| [Mailbox item IDs after collection](#mailbox-item-ids-after-collection) | 16 | A stored letter loses its stationery when the item table clears or reuses the ID. |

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
