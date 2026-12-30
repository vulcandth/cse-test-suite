use super::*;
use crate::support::sides::{battle, both_sides, builder, play};

fn victim() -> Mon {
    mon(SNORLAX, [SPLASH]).level(100)
}

fn scattering(side: Side, level: u8, attack: Move) -> Result<()> {
    let mut b = battle(side, user(level), victim())?;
    let start = b.money()?;
    let t = play(&mut b, side, attack, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    assert_eq!(b.money()?, start);
    assert_eq!(
        b.pay_day_money()?,
        if attack == PAY_DAY {
            payment(side, level)
        } else {
            0
        }
    );
    Ok(())
}

fn consecutive(side: Side, choice: Move, level: u8) -> Result<()> {
    let mut b = battle(side, user(level), victim())?;
    play(&mut b, side, PAY_DAY, SPLASH)?;
    play(&mut b, side, choice, SPLASH)?;
    let count = if choice == PAY_DAY { 2 } else { 1 };
    assert_eq!(b.pay_day_money()?, count * payment(side, level));
    Ok(())
}

fn both(side: Side, response: Move) -> Result<()> {
    let mut b = battle(side, user(30), user(40))?;
    let t = play(&mut b, side, PAY_DAY, response)?;
    assert_eq!(t.hits.len(), if response == PAY_DAY { 2 } else { 1 });
    let other = if response == PAY_DAY {
        payment(side.other(), 40)
    } else {
        0
    };
    assert_eq!(b.pay_day_money()?, payment(side, 30) + other);
    Ok(())
}
fn immunity(side: Side, species: Species) -> Result<()> {
    let mut b = battle(side, user(30), mon(species, [SPLASH]))?;
    let t = play(&mut b, side, PAY_DAY, SPLASH)?;
    assert_eq!(t.hits.is_empty(), species == GASTLY);
    assert_eq!(
        b.pay_day_money()?,
        if species == GASTLY {
            0
        } else {
            payment(side, 30)
        }
    );
    Ok(())
}
fn message(side: Side, response: Move, scattered: bool) -> Result<()> {
    let mut b = battle(side, user(30), mon(JOLTEON, [response]))?;
    let t = play(&mut b, side, PAY_DAY, response)?;
    assert_eq!(t.messages.contains("CoinsScattered"), scattered);
    if !scattered {
        assert_eq!(b.pay_day_money()?, 0);
    }
    Ok(())
}
fn accuracy(side: Side, roll: u8, hit: bool) -> Result<()> {
    let mut b = builder(side, user(30), victim())
        .stage(side, Accuracy, -1)
        .start()?;
    b.accuracy_roll(side, roll);
    let t = play(&mut b, side, PAY_DAY, SPLASH)?;
    assert_eq!(t.hits.is_empty(), !hit);
    assert_eq!(b.pay_day_money()?, if hit { payment(side, 30) } else { 0 });
    Ok(())
}
fn substitute(side: Side, level: u8, breaks: bool) -> Result<()> {
    let mut b = battle(side, user(level), mon(JOLTEON, [SUBSTITUTE, SPLASH]))?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let t = play(&mut b, side, PAY_DAY, SPLASH)?;
    assert!(t.hits[0].hit_substitute);
    assert_eq!(t.after.active(side.other()).behind_substitute(), !breaks);
    assert_eq!(
        b.pay_day_money()?,
        if crate::GEN == 2 {
            payment(side, level)
        } else {
            0
        }
    );
    Ok(())
}

both_sides!(
    level_1,
    scattering(1, PAY_DAY),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(tackle_at_level_1, scattering(1, TACKLE));

both_sides!(
    level_30,
    scattering(30, PAY_DAY),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(tackle_at_level_30, scattering(30, TACKLE));

both_sides!(
    level_51,
    scattering(51, PAY_DAY),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(tackle_at_level_51, scattering(51, TACKLE));

both_sides!(
    level_52,
    scattering(52, PAY_DAY),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(tackle_at_level_52, scattering(52, TACKLE));

both_sides!(
    level_63,
    scattering(63, PAY_DAY),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(tackle_at_level_63, scattering(63, TACKLE));

both_sides!(
    level_64,
    scattering(64, PAY_DAY),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(tackle_at_level_64, scattering(64, TACKLE));

both_sides!(
    level_100,
    scattering(100, PAY_DAY),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(tackle_at_level_100, scattering(100, TACKLE));

both_sides!(
    two_hits_add_two_amounts,
    consecutive(PAY_DAY, 30),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(
    tackle_keeps_the_first_amount,
    consecutive(TACKLE, 30),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(
    before_the_second_byte,
    consecutive(PAY_DAY, 63),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(
    a_carry_on_the_second_hit,
    consecutive(PAY_DAY, 64),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(
    both_sides_use_pay_day,
    both(PAY_DAY),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(
    only_one_side_uses_pay_day,
    both(SPLASH),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(a_ghost_prevents_the_payment, immunity(GASTLY));

both_sides!(
    a_normal_hit_scatter_value,
    immunity(EEVEE),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(a_hit_shows_the_coin_message, message(SPLASH, true));

both_sides!(protect_prevents_the_coin_message, message(PROTECT, false));

both_sides!(a_miss_gives_no_coins, accuracy(255, false));

both_sides!(
    a_hit_with_reduced_accuracy,
    accuracy(0, true),
    ignore_gen3 = "Pay Day adds twice the level for either side. See docs/regressions.md."
);

both_sides!(
    a_surviving_substitute,
    substitute(30, false),
    ignore_gen3 = "Pay Day scatters coins against a substitute. See docs/regressions.md."
);

both_sides!(
    a_broken_substitute,
    substitute(100, true),
    ignore_gen3 = "Pay Day scatters coins against a substitute. See docs/regressions.md."
);
