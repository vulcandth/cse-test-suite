# Known battle discrepancies

## Flail and Reversal at high maximum HP

Both pinned builds select the next lower power one HP early at three tested boundaries. This is an observed difference from the [Generation II and III formula](sources.md#flail-and-reversal). Whether CSE intends to preserve the inherited Core rounding behavior remains open.

| CSE build | 115/325 expected → observed | 223/325 expected → observed | 358/522 expected → observed |
| --- | --- | --- | --- |
| [Core `5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7`](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7) | 80 → 40 | 40 → 20 | 40 → 20 |
| [Gen3 `a7d64730b8a0059f9d2730f31c9bee747aa19de4`](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/a7d64730b8a0059f9d2730f31c9bee747aa19de4) | 80 → 40 | 40 → 20 | 40 → 20 |

Each cell reproduces for Flail and Reversal, for both player and enemy. The [tests](../tests/common/damage.rs) load the move via CSE's index table and set user HP and maximum HP on a fresh machine. Read register D at entry to `BattleCommand_DamageCalc` to observe base power before random variation or damage modifiers.

| Failing input | Same maximum, one HP less | Same maximum, one HP more | Same current HP, changed maximum |
| --- | --- | --- | --- |
| 115/325 | 114/325 gives 80 | 116/325 gives 40 | 115/324 gives 40 |
| 223/325 | 222/325 gives 40 | 224/325 gives 20 | 223/324 gives 20 |
| 358/522 | 357/522 gives 40 | 359/522 gives 20 | 358/520 gives 20 |

All controls passed. For example, `floor(48 × 115 / 325) = 16`. [Core](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/5a45cbe7dd0de10dddafe34d4e8e58a1bdb3a9e7/engine/battle/effect_commands.asm#L3302-L3356) and [Gen3](https://github.com/fellowship-of-the-roms/CrystalShireEngine/blob/a7d64730b8a0059f9d2730f31c9bee747aa19de4/engine/battle/effect_commands_1.asm#L3206-L3260) shift the product and the maximum right twice to fit the divisor in one byte. Truncating 325 to 81 during division by four gives `floor(1380 / 81) = 17`. The effective maximum becomes 324. The same operation reduces 522 to 520. The [earlier optimization](https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/067d05eb11438415acc4df30950c0450a746f048) does not establish an intentional change to the mechanic.

### Reproduce

Build both targets per the [README](../README.md#run-the-tests). Run active controls first. The second command currently reports three failing assertions per target.

```sh
cargo battle uneven_max_hp_controls
cargo battle --no-fail-fast uneven_max_hp -- --ignored
```

The expected powers stay in the tests. On a new game commit, recheck the controls and remove each ignore marker once its case passes.
