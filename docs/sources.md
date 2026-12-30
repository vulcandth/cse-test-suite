# Battle test sources

The links below map rules to the Rust files and test names that use them. [Evidence policy](../CONTRIBUTING.md#evidence-order) applies to every group.

## Scope and intent

* [Core features and branch policy](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/README.md) and [Gen3 features and branch policy](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/README.md) describe an enhanced Crystal engine with generation branches. The maintainer's brief selects Generation II for Core and Generation III for Gen3 unless CSE specifies an exception. The pins have no separate FAQ or changelog. Check the [issue list](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues?q=is%3Aissue), decisions and history again when updating them.
* [Issue 46](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues/46) motivates independent branch runs. [Issue 13](https://github.com/fellowship-of-the-roms/CrystalShireEngine/issues/13) concerns the change list. Neither supplies a numerical battle rule. No issue report was used as the sole source for an expectation.
* [Linathan’s Battle Mechanics Mega List](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0) was checked by game and conditions. [Entry 173](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A174:I174) is the GSC check for curing Berserk Gene confusion with items. No Generation III entry matched. Results from newer cartridges cannot establish these earlier rules.
* Live Japanese wiki pages were inaccessible during review. Each Japanese title below links to the article and gives the **revision ID read from the [1 June 2025 archive](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601)**. Live article contents may change.
* The [PC source index](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/docs/sources.md) and [original tests](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/tests/battles) provide leads. Code links below identify harness entry points or explain observed behavior.

## Type chart

[type_chart](../tests/battles/type_chart.rs) uses [相性 · 736304](https://wiki.pokemonwiki.com/wiki/相性), the Generation II–V matrix. Each named attack row covers all 17 defenders. Steel still resists Ghost and Dark. Repeating the defender's type models a single type. The dual-type cases multiply both factors in either order. CSE stores effectiveness in [tenths](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/constants/battle_constants.asm#L20-L26), so a quarter reads as 2 in this intermediate field.

[みやぶる · 686136](https://wiki.pokemonwiki.com/wiki/みやぶる) supports the identified-target cases. Normal and Fighting can hit Ghost, with the second type still effective. Neither Ghost against Normal nor Ground against Flying loses its immunity. These cases set the identified flag directly.

## Fixed damage

[damage](../tests/battles/damage/fixed.rs) checks the pre-application damage word for a successful attack. It does not test immunity or remaining-HP clamping at application.

| Test | Rule for both targets | Reference |
| --- | --- | --- |
| `sonic_boom` | 20 at either level | [ソニックブーム · 689783](https://wiki.pokemonwiki.com/wiki/ソニックブーム) |
| `dragon_rage` | 40 at either level | [りゅうのいかり · 686173](https://wiki.pokemonwiki.com/wiki/りゅうのいかり) |
| `seismic_toss` | User's level | [ちきゅうなげ · 687899](https://wiki.pokemonwiki.com/wiki/ちきゅうなげ) |
| `night_shade` | User's level | [ナイトヘッド · 729029](https://wiki.pokemonwiki.com/wiki/ナイトヘッド) |
| `super_fang` | Half the target's current HP, rounded down with a minimum of one | [いかりのまえば · 684115](https://wiki.pokemonwiki.com/wiki/いかりのまえば) |

## Flail and Reversal

[power](../tests/battles/power.rs) tests `flail` and `reversal`. [じたばた · 715297](https://wiki.pokemonwiki.com/wiki/じたばた) refers to [きしかいせい · 685835](https://wiki.pokemonwiki.com/wiki/きしかいせい) for the shared power rule. Generations II and III use `floor(48 × current HP / maximum HP)`. The first values in each tier are 0, 2, 5, 10, 17 and 33. Powers are 200, 150, 100, 80, 40 and 20 respectively. The 64-based Generation IV scale does not apply.

Cross-checks include the [Gold/Silver and Ruby/Sapphire descriptions](https://upcarchive.playker.info/0/upokecenter/dex/index.html%3Flang%3Den%26move%3D175.html) and [Emerald's calculation](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L7817-L7829). See [the measured discrepancies](regressions.md) for inputs carried over from [PC's threshold tests](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/tests/battles/power/reversal.rs).

## Substitute

[substitute](../tests/battles/health/substitute.rs) follows [CSE's borrow fix](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/56998f32ae00eba82f82d4cf3d4a7a897fc77293), [みがわり · 725578](https://wiki.pokemonwiki.com/wiki/みがわり) and [みがわり (状態変化) · 708597](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29). Pay a quarter of max HP rounded down, require at least one HP left and refuse a second Substitute. At 403 max HP, 355 and 356 differ by whether subtracting 100 borrows from the high byte. Core debits HP [inline](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/move_effects/substitute.asm). Gen3 [calls a helper](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/substitute.asm). The harness skips the frame delay and Gen3's HUD refresh, then stops before text or animation.

## Stat stages

[stages](../tests/battles/stages/changes.rs) uses [ランク補正 · 668708](https://wiki.pokemonwiki.com/wiki/ランク補正) for seven stats, one- and two-stage commands, saturation at ±6 and failure at the limit. The tests check all stage bytes on both sides. The [CSE encoding](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/constants/battle_constants.asm#L9-L11) stores neutral as 7. The link flag removes the extra AI miss roll. No link connection is opened.

The Growl control lowers the target's Attack by one. Mist or an existing Substitute prevents that loss. See [なきごえ · 691071](https://wiki.pokemonwiki.com/wiki/なきごえ), [しろいきり · 685894](https://wiki.pokemonwiki.com/wiki/しろいきり) and [みがわり (状態変化) · 708597](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29). The test checks the active protection only, leaving duration and switching out of scope.

## Screens

[screens](../tests/battles/screens/damage.rs) compares pre-random damage with neither, each and both screens active. [リフレクター · 689859](https://wiki.pokemonwiki.com/wiki/リフレクター) reduces physical damage from Tackle and [ひかりのかべ · 689863](https://wiki.pokemonwiki.com/wiki/ひかりのかべ) reduces special damage from Water Gun. The unrelated screen must leave the result unchanged. See also [ダメージ · 731294](https://wiki.pokemonwiki.com/wiki/ダメージ) for generation-specific calculation order.

## Hidden Power

[Core's DV cases](../tests/battles/power/hidden_power.rs) and [Gen3's IV cases](../tests/battles/power/hidden_power.rs) use [めざめるパワー計算法 · 655612](https://wiki.pokemonwiki.com/wiki/めざめるパワー計算法) and [めざめるパワー · 690534](https://wiki.pokemonwiki.com/wiki/めざめるパワー). [CSE's Gen3 conversion](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/6af81c99295e4dad5fc4a7f74fa52a907ca4f92b) and [formula notes](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/2d75f77d50bd94410b8d097e283f77e95885fc9a) specify the IV change.

* Core combines Attack and Defense modulo four for 16 types. For power, weight the top bits of Attack, Defense, Speed and Special by 8, 4, 2 and 1. Add 31 to half of five times that sum plus Special modulo four, rounding down. The test crosses all 16 types with all 64 power inputs per side.
* Gen3 uses HP, Attack, Defense, Speed, Special Attack and Special Defense in increasing bit order. The low bits select `floor(mask × 15 / 63)`. The next bits give `30 + floor(mask × 40 / 63)`. All 64 × 64 pairs run per side using [CSE's packed fields](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/home/ivs.asm).

## Low Kick

[Core](../tests/battles/power/low_kick.rs) checks power 50 against light and heavy targets. [Gen3](../tests/battles/power/low_kick.rs) checks all six bands and exact 10 and 100 kg boundaries, including two species above index 255. [CSE's Low Kick change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/e3176362246cacde83f2319af1d7f30e1da25e54) specifies the Gen3 rule. The [command](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/move_effects/low_kick.asm) obtains the target's weight through the species table.

**Boundary conflict.** [けたぐり · 711286](https://wiki.pokemonwiki.com/wiki/けたぐり) assigns exact 10, 25, 50, 100 and 200 kg weights to the lighter tier through Generation IV. [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Low_Kick_%28move%29#Generation_III_onwards) places them in the heavier tier. Emerald's [weight table](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L754-L763) and [strict comparison](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_script_commands.c#L8894-L8907) advance to the next tier on equality. This exact-generation evidence supports the heavier tier. It is a disassembly cross-check, without a matching physical cartridge trial. Magikarp therefore expects 40 and Venusaur 100.

Weights used for the fixtures come from [Pikachu 6 kg](https://pokemondb.net/pokedex/pikachu), [Magikarp 10 kg](https://pokemondb.net/pokedex/magikarp), [Ivysaur 13 kg](https://pokemondb.net/pokedex/ivysaur), [Grimer 30 kg](https://pokemondb.net/pokedex/grimer), [Charizard 90.5 kg](https://pokemondb.net/pokedex/charizard), [Venusaur 100 kg](https://pokemondb.net/pokedex/venusaur), [Rhydon 120 kg](https://pokemondb.net/pokedex/rhydon), [Snorlax 460 kg](https://pokemondb.net/pokedex/snorlax), [Azurill 2 kg](https://pokemondb.net/pokedex/azurill), [Wailord 398 kg](https://pokemondb.net/pokedex/wailord).

## Move records and damage

[Move sources](move-sources.md) maps each [move module](../tests/battles/moves.rs) to an archived article and revision. Every module checks the move record through CSE's loader. Each interaction test uses the rule in that article for the specified generation, subject to these shared rules.

* [PP](https://wiki.pokemonwiki.com/wiki/PP) 651777 and the move articles give base PP. Use CSE's 16-bit move indexes for selection. They differ from National move numbers because CSE omits some double-battle moves.
* [タイプ](https://wiki.pokemonwiki.com/wiki/タイプ) and [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 give the pre-split categories. Physical types are Normal, Fighting, Flying, Poison, Ground, Rock, Bug, Ghost and Steel. Special types are Fire, Water, Grass, Electric, Psychic, Ice, Dragon and Dark. Charm, Sweet Kiss and Moonlight are Normal here. Curse has the special ??? type.
* [The neutral attack helper](../tests/battles/support/attacks.rs) uses different attacking and defending stats, no same-type bonus and neutral effectiveness. Multiply the level factor by the stated power and attack, divide by defense and 50, discard fractions and add two. Check the first strike before recoil, healing, end-of-turn effects or additional hits. For Core the random factor ranges from 217/255 to 255/255. For Gen3 use 85/100 through 100/100. Round down. See also [Bulbapedia's generation formulas](https://bulbapedia.bulbagarden.net/wiki/Damage#Generation_II).
* [まもる](https://wiki.pokemonwiki.com/wiki/まもる) 728812 blocks an ordinary strike on its active turn. [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 covers critical hits. Raw random byte 0 selects a critical hit and 255 misses the critical threshold. [ひんし](https://wiki.pokemonwiki.com/wiki/ひんし) 723198 describes the loss of the last eligible battler.
* [CSE's Razor Wind decision](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/af3a698be7a8acaeebc018ab5489cd202218cbba) and [Low Kick change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/e3176362246cacde83f2319af1d7f30e1da25e54) apply only to Gen3. [Mimic](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/fcbaa2c17) and [Pain Split](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/465671431) bypass accuracy in Gen3. Skip raw power comparisons for conditional effects and raw accuracy comparisons where the applicable rule bypasses that field.
* [Gen3's initial move import](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/32752d3d0e80a316698256bb04db9e31ecf1550a) mentions temporary animations. It gives no rule choosing later-generation power or PP. In particular, retain Gen3's 10 PP for Stockpile, 60 power for Dive and 70 power for Leaf Blade. Mark deviations for review. Keep PC's attack fixtures where applicable, but exclude later mechanics such as Fairy immunities and Clear Amulet.

[Stage limits](../tests/battles/stages/changes.rs), [Haze](../tests/battles/stages/haze.rs), [Speed](../tests/battles/stages/speed.rs) and the stat-changing moves use [ランク補正](https://wiki.pokemonwiki.com/wiki/ランク補正) 668708. Negative stages use whole percentages in Core and exact fractions in Gen3. For Mew at 120 Speed, −1, −4 and −5 yield 79, 39 and 33 in Core, versus 80, 40 and 34 in Gen3. Use [すばやさ](https://wiki.pokemonwiki.com/wiki/すばやさ) 666759 for turn order and the quarter-Speed paralysis penalty. Haze clears prior changes on both sides.

## Party records and turns

| Tests | Evidence and scope |
| --- | --- |
| [Link and Tower entry](../tests/battles/link/party.rs) | The [Gen3 caught-data change](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/317863cc1d0f65b07f72554875d45fa71f7960d0) adds a ball and expands caught level. Neither changes the battling Pokémon's level, status or HP. The [record fields](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/constants/pokemon_data_constants.asm#L103-L128) and identical player record provide the control. [通信対戦](https://wiki.pokemonwiki.com/wiki/通信対戦) 683413 and [バトルタワー](https://wiki.pokemonwiki.com/wiki/バトルタワー) 692834 identify the formats. These tests isolate an existing record after any level selection. |
| [Party setup](../tests/battles/setup.rs) and [fixtures](../tests/battles/fixtures.rs) | CSE's documented extended indexes and EV policy take precedence. Compare each specified value before and after send-out. [個体値](https://wiki.pokemonwiki.com/wiki/個体値) 683942 covers Core's shared Special DV and derived HP, and Gen3's individual IVs. [努力値](https://wiki.pokemonwiki.com/wiki/努力値) 668744 covers contributions to Speed. |
| [Gen3 natures](../tests/battles/natures.rs) | [せいかく](https://wiki.pokemonwiki.com/wiki/せいかく) 688636 gives the 25 stat pairs and the 1.1 and 0.9 multipliers. Level 50 Mew with 31 IVs and 0 EVs has 175 HP and 120 in each other stat. Test 132 and 108 in the affected columns. CSE has no switch to disable natures. |
| [Actions](../tests/battles/actions.rs) and [successive turns](../tests/battles/fixtures.rs) | [たいあたり](https://wiki.pokemonwiki.com/wiki/たいあたり) 734954, [なきごえ](https://wiki.pokemonwiki.com/wiki/なきごえ) 691071 and [はねる](https://wiki.pokemonwiki.com/wiki/はねる) 715323 give the move effects and PP. Use 35 power and 95 accuracy for Tackle in both generations. [すばやさ](https://wiki.pokemonwiki.com/wiki/すばやさ) 666759 and [優先度](https://wiki.pokemonwiki.com/wiki/優先度) 661733 govern order. |

## Harness tests

The [symbol reader tests](../src/rom.rs) check the [RGBDS symbol format](https://rgbds.gbdev.io/docs/v1.0.4/rgblink.1#SYMBOL_FILE) and bank constraints in the [PC reader](https://github.com/vulcandth/pc-test-suite/tree/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/src/rom.rs). They do not assert a game mechanic.
