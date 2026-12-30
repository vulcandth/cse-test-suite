//! Capture a wild opponent, then read the party record or use the game's
//! box decoder with empty ID tables. Change just one index at a time.
use super::*;

fn capture(size: usize, foe: Mon) -> Result<Battle> {
    let mut b = Battle::builder(vec![lead(); size], foe)
        .wild()
        .bag([(MASTER_BALL, 1)])
        .start()?;
    let turn = b.turn(use_item(MASTER_BALL), SPLASH)?;
    assert_eq!(turn.after.outcome, Outcome::Caught);
    b.finish()?;
    Ok(b)
}

fn member(b: &Battle, size: usize) -> Result<Member> {
    if size == 6 {
        Ok(b.boxed(1, 1)?.expect("box slot").member)
    } else {
        b.party(Player, (size + 1) as u8)
    }
}

fn indexes(size: usize, species: Species, held: Item, moves: [Move; 4]) -> Result<()> {
    let b = capture(size, mon(species, moves).item(held).level(47))?;
    let caught = member(&b, size)?;
    assert_eq!(caught.species, species);
    assert_eq!(caught.level, 47);
    assert_eq!(caught.item, held);
    assert_eq!(caught.moves, moves);
    assert!(b.caught(species)?);
    assert!(b.seen(species)?);
    Ok(())
}
#[test]
fn party_berry() -> Result<()> {
    indexes(5, EEVEE, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_repel() -> Result<()> {
    indexes(5, EEVEE, item::REPEL, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_no_item() -> Result<()> {
    indexes(5, EEVEE, item::NO_ITEM, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_metal_coat() -> Result<()> {
    indexes(5, EEVEE, item::METAL_COAT, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_master_ball() -> Result<()> {
    indexes(5, EEVEE, item::MASTER_BALL, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_poke_ball() -> Result<()> {
    indexes(5, EEVEE, item::POKE_BALL, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_moon_stone() -> Result<()> {
    indexes(5, EEVEE, item::MOON_STONE, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_bulbasaur() -> Result<()> {
    indexes(5, BULBASAUR, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_gyarados() -> Result<()> {
    indexes(5, GYARADOS, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_mew() -> Result<()> {
    indexes(5, MEW, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_celebi() -> Result<()> {
    indexes(5, CELEBI, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_magikarp() -> Result<()> {
    indexes(5, MAGIKARP, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_ditto() -> Result<()> {
    indexes(5, DITTO, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_unown() -> Result<()> {
    indexes(5, UNOWN, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn party_move_pound() -> Result<()> {
    indexes(5, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, POUND])
}

#[test]
fn party_move_whirlpool() -> Result<()> {
    indexes(
        5,
        EEVEE,
        item::BERRY,
        [SPLASH, TACKLE, TAIL_WHIP, WHIRLPOOL],
    )
}

#[test]
fn party_move_beat_up() -> Result<()> {
    indexes(5, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, BEAT_UP])
}

#[test]
fn party_move_disable() -> Result<()> {
    indexes(5, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, DISABLE])
}

#[test]
fn party_move_growl() -> Result<()> {
    indexes(5, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, GROWL])
}

#[test]
fn box_berry() -> Result<()> {
    indexes(6, EEVEE, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_repel() -> Result<()> {
    indexes(6, EEVEE, item::REPEL, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_no_item() -> Result<()> {
    indexes(6, EEVEE, item::NO_ITEM, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_metal_coat() -> Result<()> {
    indexes(6, EEVEE, item::METAL_COAT, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_master_ball() -> Result<()> {
    indexes(6, EEVEE, item::MASTER_BALL, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_poke_ball() -> Result<()> {
    indexes(6, EEVEE, item::POKE_BALL, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_moon_stone() -> Result<()> {
    indexes(6, EEVEE, item::MOON_STONE, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_bulbasaur() -> Result<()> {
    indexes(6, BULBASAUR, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_gyarados() -> Result<()> {
    indexes(6, GYARADOS, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_mew() -> Result<()> {
    indexes(6, MEW, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_celebi() -> Result<()> {
    indexes(6, CELEBI, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_magikarp() -> Result<()> {
    indexes(6, MAGIKARP, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_ditto() -> Result<()> {
    indexes(6, DITTO, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_unown() -> Result<()> {
    indexes(6, UNOWN, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
}

#[test]
fn box_move_pound() -> Result<()> {
    indexes(6, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, POUND])
}

#[test]
fn box_move_whirlpool() -> Result<()> {
    indexes(
        6,
        EEVEE,
        item::BERRY,
        [SPLASH, TACKLE, TAIL_WHIP, WHIRLPOOL],
    )
}

#[test]
fn box_move_beat_up() -> Result<()> {
    indexes(6, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, BEAT_UP])
}

#[test]
fn box_move_disable() -> Result<()> {
    indexes(6, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, DISABLE])
}

#[test]
fn box_move_growl() -> Result<()> {
    indexes(6, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, GROWL])
}

gen3_only! {
    #[test]
    fn party_torchic() -> Result<()> {
        indexes(5, TORCHIC, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn party_combusken() -> Result<()> {
        indexes(5, COMBUSKEN, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn party_blaziken() -> Result<()> {
        indexes(5, BLAZIKEN, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn party_deoxys() -> Result<()> {
        indexes(5, DEOXYS, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn party_jirachi() -> Result<()> {
        indexes(5, JIRACHI, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn party_chimecho() -> Result<()> {
        indexes(5, CHIMECHO, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn party_absol() -> Result<()> {
        indexes(5, ABSOL, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn party_move_spit_up() -> Result<()> {
        indexes(5, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, SPIT_UP])
    }

    #[test]
    fn party_move_swallow() -> Result<()> {
        indexes(5, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, SWALLOW])
    }

    #[test]
    fn party_move_heat_wave() -> Result<()> {
        indexes(
            5,
            EEVEE,
            item::BERRY,
            [SPLASH, TACKLE, TAIL_WHIP, HEAT_WAVE],
        )
    }

    #[test]
    fn party_move_psycho_boost() -> Result<()> {
        indexes(
            5,
            EEVEE,
            item::BERRY,
            [SPLASH, TACKLE, TAIL_WHIP, PSYCHO_BOOST],
        )
    }

    #[test]
    fn party_move_doom_desire() -> Result<()> {
        indexes(
            5,
            EEVEE,
            item::BERRY,
            [SPLASH, TACKLE, TAIL_WHIP, DOOM_DESIRE],
        )
    }

    #[test]
    fn party_move_water_pulse() -> Result<()> {
        indexes(
            5,
            EEVEE,
            item::BERRY,
            [SPLASH, TACKLE, TAIL_WHIP, WATER_PULSE],
        )
    }

    #[test]
    fn party_zero_low_byte_in_slot_1() -> Result<()> {
        indexes(
            5,
            COMBUSKEN,
            item::RED_APRICORN,
            [SWALLOW, SPLASH, WHIRLPOOL, BEAT_UP],
        )
    }

    #[test]
    fn party_zero_low_byte_in_slot_2() -> Result<()> {
        indexes(
            5,
            COMBUSKEN,
            item::RED_APRICORN,
            [SPLASH, SWALLOW, WHIRLPOOL, BEAT_UP],
        )
    }

    #[test]
    fn party_zero_low_byte_in_slot_3() -> Result<()> {
        indexes(
            5,
            COMBUSKEN,
            item::RED_APRICORN,
            [SPLASH, TACKLE, SWALLOW, BEAT_UP],
        )
    }

    #[test]
    fn party_zero_low_byte_in_slot_4() -> Result<()> {
        indexes(
            5,
            COMBUSKEN,
            item::RED_APRICORN,
            [SPLASH, TACKLE, WHIRLPOOL, SWALLOW],
        )
    }

    #[test]
    fn party_all_high_with_berry() -> Result<()> {
        indexes(
            5,
            DEOXYS,
            item::BERRY,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn party_all_high_with_repel() -> Result<()> {
        indexes(
            5,
            DEOXYS,
            item::REPEL,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn party_all_high_with_red_apricorn() -> Result<()> {
        indexes(
            5,
            DEOXYS,
            item::RED_APRICORN,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn party_all_high_with_master_ball() -> Result<()> {
        indexes(
            5,
            DEOXYS,
            item::MASTER_BALL,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn party_all_high_with_no_item() -> Result<()> {
        indexes(
            5,
            DEOXYS,
            item::NO_ITEM,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn party_all_high_with_max_elixir() -> Result<()> {
        indexes(
            5,
            DEOXYS,
            item::MAX_ELIXIR,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn party_all_high_with_gold_berry() -> Result<()> {
        indexes(
            5,
            DEOXYS,
            item::GOLD_BERRY,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn party_all_high_with_metal_coat() -> Result<()> {
        indexes(
            5,
            DEOXYS,
            item::METAL_COAT,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn box_torchic() -> Result<()> {
        indexes(6, TORCHIC, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn box_combusken() -> Result<()> {
        indexes(6, COMBUSKEN, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn box_blaziken() -> Result<()> {
        indexes(6, BLAZIKEN, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn box_deoxys() -> Result<()> {
        indexes(6, DEOXYS, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn box_jirachi() -> Result<()> {
        indexes(6, JIRACHI, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn box_chimecho() -> Result<()> {
        indexes(6, CHIMECHO, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn box_absol() -> Result<()> {
        indexes(6, ABSOL, item::BERRY, [SPLASH, POUND, GROWL, BEAT_UP])
    }

    #[test]
    fn box_move_spit_up() -> Result<()> {
        indexes(6, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, SPIT_UP])
    }

    #[test]
    fn box_move_swallow() -> Result<()> {
        indexes(6, EEVEE, item::BERRY, [SPLASH, TACKLE, TAIL_WHIP, SWALLOW])
    }

    #[test]
    fn box_move_heat_wave() -> Result<()> {
        indexes(
            6,
            EEVEE,
            item::BERRY,
            [SPLASH, TACKLE, TAIL_WHIP, HEAT_WAVE],
        )
    }

    #[test]
    fn box_move_psycho_boost() -> Result<()> {
        indexes(
            6,
            EEVEE,
            item::BERRY,
            [SPLASH, TACKLE, TAIL_WHIP, PSYCHO_BOOST],
        )
    }

    #[test]
    fn box_move_doom_desire() -> Result<()> {
        indexes(
            6,
            EEVEE,
            item::BERRY,
            [SPLASH, TACKLE, TAIL_WHIP, DOOM_DESIRE],
        )
    }

    #[test]
    fn box_move_water_pulse() -> Result<()> {
        indexes(
            6,
            EEVEE,
            item::BERRY,
            [SPLASH, TACKLE, TAIL_WHIP, WATER_PULSE],
        )
    }

    #[test]
    fn box_zero_low_byte_in_slot_1() -> Result<()> {
        indexes(
            6,
            COMBUSKEN,
            item::RED_APRICORN,
            [SWALLOW, SPLASH, WHIRLPOOL, BEAT_UP],
        )
    }

    #[test]
    fn box_zero_low_byte_in_slot_2() -> Result<()> {
        indexes(
            6,
            COMBUSKEN,
            item::RED_APRICORN,
            [SPLASH, SWALLOW, WHIRLPOOL, BEAT_UP],
        )
    }

    #[test]
    fn box_zero_low_byte_in_slot_3() -> Result<()> {
        indexes(
            6,
            COMBUSKEN,
            item::RED_APRICORN,
            [SPLASH, TACKLE, SWALLOW, BEAT_UP],
        )
    }

    #[test]
    fn box_zero_low_byte_in_slot_4() -> Result<()> {
        indexes(
            6,
            COMBUSKEN,
            item::RED_APRICORN,
            [SPLASH, TACKLE, WHIRLPOOL, SWALLOW],
        )
    }

    #[test]
    fn box_all_high_with_berry() -> Result<()> {
        indexes(
            6,
            DEOXYS,
            item::BERRY,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn box_all_high_with_repel() -> Result<()> {
        indexes(
            6,
            DEOXYS,
            item::REPEL,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn box_all_high_with_red_apricorn() -> Result<()> {
        indexes(
            6,
            DEOXYS,
            item::RED_APRICORN,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn box_all_high_with_master_ball() -> Result<()> {
        indexes(
            6,
            DEOXYS,
            item::MASTER_BALL,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn box_all_high_with_no_item() -> Result<()> {
        indexes(
            6,
            DEOXYS,
            item::NO_ITEM,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn box_all_high_with_max_elixir() -> Result<()> {
        indexes(
            6,
            DEOXYS,
            item::MAX_ELIXIR,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn box_all_high_with_gold_berry() -> Result<()> {
        indexes(
            6,
            DEOXYS,
            item::GOLD_BERRY,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }

    #[test]
    fn box_all_high_with_metal_coat() -> Result<()> {
        indexes(
            6,
            DEOXYS,
            item::METAL_COAT,
            [SWALLOW, HEAT_WAVE, PSYCHO_BOOST, SPLASH],
        )
    }
}
fn restore(target: Species) -> Result<()> {
    let b = capture(6, mon(target, [SPLASH]))?;
    let dots = b.emulator().elapsed_dots();
    let state = *b.state();
    let first = b.boxed(1, 1)?.expect("stored");
    assert_eq!(first.species, target);
    assert_eq!(b.boxed(1, 1)?, Some(first));
    assert!(b.boxed(1, 2)?.is_none());
    assert_eq!(b.emulator().elapsed_dots(), dots);
    assert_eq!(*b.state(), state);
    Ok(())
}
#[test]
fn reading_the_box_does_not_advance_the_battle() -> Result<()> {
    restore(EEVEE)
}
