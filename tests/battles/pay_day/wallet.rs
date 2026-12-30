use super::*;
use item::{AMULET_COIN, NO_ITEM};

fn foe() -> Mon {
    mon(SNORLAX, [SPLASH]).level(25).hp(38)
}
fn victory(lead: Item, bench: Item, change: bool, amount: u32, attack: Move) -> Result<()> {
    let mut b = Battle::builder([user(30).item(lead), user(30).item(bench)], foe())
        .wallet(700)
        .wild()
        .start()?;
    b.turn(attack, SPLASH)?;
    if change {
        b.turn(switch(2), SPLASH)?;
    }
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    assert_eq!(b.money()?, 700);
    let end = b.finish()?;
    assert_eq!(
        end.messages.contains("PickedUpPayDayMoney"),
        attack == PAY_DAY
    );
    let expected = payment(Player, 30) * amount;
    assert_eq!(b.money()? - 700, expected);
    assert_eq!(end.coins, expected);
    Ok(())
}
fn leave(action: Action, outcome: Outcome, movement: Move) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [PAY_DAY, TACKLE, ROAR, TELEPORT]).level(30), foe())
        .wild()
        .wallet(300)
        .start()?;
    b.turn(movement, SPLASH)?;
    assert!(movement != PAY_DAY || b.pay_day_money()? > 0);
    let t = b.turn(action, SPLASH)?;
    assert_eq!(t.after.outcome, outcome);
    let end = b.finish()?;
    assert_eq!(end.money, 300);
    end.messages.assert_absent("PickedUpPayDayMoney");
    Ok(())
}
fn defeat(wild: bool) -> Result<()> {
    let enemy = mon(SNORLAX, [SPLASH, DRAGON_RAGE]).level(25);
    let builder = Battle::builder(user(30).hp(1), enemy).wallet(300);
    let mut b = if wild { builder.wild() } else { builder }.start()?;
    b.turn(PAY_DAY, SPLASH)?;
    assert!(b.pay_day_money()? > 0);
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    let end = b.finish()?;
    end.messages.assert_absent("PickedUpPayDayMoney");
    assert!(end.money <= 300);
    Ok(())
}
fn opponent(choice: Move) -> Result<()> {
    let mut b = Battle::wild(mon(SNORLAX, [SPLASH, DRAGON_RAGE]), user(30).hp(38))?;
    b.turn(SPLASH, choice)?;
    b.turn(DRAGON_RAGE, TACKLE)?;
    let end = b.finish()?;
    assert_eq!(
        end.money,
        if choice == PAY_DAY {
            payment(Opponent, 30)
        } else {
            0
        }
    );
    Ok(())
}
fn trainer(held: Item, attack: Move, tower: bool) -> Result<()> {
    let setup = Battle::builder(user(30).item(held), foe().hp(1)).trainer_reward(8);
    let mut b = if tower { setup.tower() } else { setup }.start()?;
    let t = b.turn(attack, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    let end = b.finish()?;
    let bonus = if held == AMULET_COIN { 2 } else { 1 };
    let coins = if attack == PAY_DAY {
        payment(Player, 30)
    } else {
        0
    };
    assert_eq!(
        end.money,
        if tower {
            if crate::GEN == 2 { coins } else { 0 }
        } else {
            bonus * (800 + coins)
        }
    );
    Ok(())
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn a_wild_victory_pays_the_recorded_amount() -> Result<()> {
        victory(NO_ITEM, NO_ITEM, false, 1, PAY_DAY)
    }
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn an_active_amulet_coin_doubles_the_amount() -> Result<()> {
        victory(AMULET_COIN, NO_ITEM, false, 2, PAY_DAY)
    }
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn an_unused_amulet_coin_gives_no_bonus() -> Result<()> {
        victory(NO_ITEM, AMULET_COIN, false, 1, PAY_DAY)
    }
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn sending_in_an_amulet_coin_after_pay_day_doubles_the_amount() -> Result<()> {
        victory(NO_ITEM, AMULET_COIN, true, 2, PAY_DAY)
    }
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn withdrawing_an_amulet_coin_holder_keeps_the_bonus() -> Result<()> {
        victory(AMULET_COIN, NO_ITEM, true, 2, PAY_DAY)
    }
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn a_second_amulet_coin_cannot_double_the_bonus_again() -> Result<()> {
        victory(AMULET_COIN, AMULET_COIN, true, 2, PAY_DAY)
    }
}

#[test]
fn an_escape_gives_no_payment() -> Result<()> {
    leave(Run, Outcome::Escaped, PAY_DAY)
}

#[test]
fn roar_gives_no_payment() -> Result<()> {
    leave(ROAR.into(), Outcome::Fled, PAY_DAY)
}

#[test]
fn teleport_gives_no_payment() -> Result<()> {
    leave(TELEPORT.into(), Outcome::Escaped, PAY_DAY)
}

#[test]
fn an_escape_after_tackle() -> Result<()> {
    leave(Run, Outcome::Escaped, TACKLE)
}

#[test]
fn a_wild_defeat_gives_no_payment() -> Result<()> {
    defeat(true)
}

#[test]
fn a_trainer_defeat_gives_no_payment() -> Result<()> {
    defeat(false)
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn a_wild_opponent_uses_pay_day() -> Result<()> {
        opponent(PAY_DAY)
    }
}

#[test]
fn a_wild_opponents_tackle_gives_no_coins() -> Result<()> {
    opponent(TACKLE)
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn a_trainer_knockout_adds_coins_to_the_prize() -> Result<()> {
        trainer(NO_ITEM, PAY_DAY, false)
    }
}

#[test]
fn tackle_earns_the_prize_only() -> Result<()> {
    trainer(NO_ITEM, TACKLE, false)
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn amulet_coin_doubles_both_coins_and_prize() -> Result<()> {
        trainer(AMULET_COIN, PAY_DAY, false)
    }
}

#[test]
fn amulet_coin_doubles_the_prize() -> Result<()> {
    trainer(AMULET_COIN, TACKLE, false)
}

gen3_regression! {
    "Pay Day credits the player in the Tower. See docs/regressions.md.",
    #[test]
    fn tower_coins_follow_the_generation() -> Result<()> {
        trainer(NO_ITEM, PAY_DAY, true)
    }
}

#[test]
fn the_battle_tower_pays_no_prize_for_tackle() -> Result<()> {
    trainer(NO_ITEM, TACKLE, true)
}

fn lineup(move_used: Move, tower: bool) -> Result<()> {
    let team = [
        mon(PERSIAN, [PAY_DAY, SLASH]).level(30),
        mon(EEVEE, [TACKLE]).level(30),
        mon(PIKACHU, [THUNDERSHOCK]).level(30),
    ];
    let opponents = [MAGIKARP, HOPPIP, SKIPLOOM].map(|s| mon(s, [SPLASH]).level(30).hp(1));
    let builder = Battle::builder(team, opponents)
        .wallet(100)
        .trainer_reward(4);
    let mut b = if tower { builder.tower() } else { builder }.start()?;
    let before = b.experience(Player, 1)?;
    for _ in 0..3 {
        b.turn(move_used, SPLASH)?;
    }
    assert_eq!(b.state().outcome, Outcome::Won);
    assert_eq!(b.experience(Player, 1)? == before, tower);
    let end = b.finish()?;
    let coins = if move_used == PAY_DAY && (!tower || crate::GEN == 2) {
        3 * payment(Player, 30)
    } else {
        0
    };
    assert_eq!(end.money, 100 + coins + if tower { 0 } else { 480 });
    Ok(())
}
// Gen3's Tower reserve loader shifts the level into the status byte.
// The single-opponent pair above isolates the payment on that branch.
// See link::party::tower_entry_keeps_level_status_and_hp.
core_only! {
    #[test]
    fn three_tower_opponents_and_pay_day() -> Result<()> {
        lineup(PAY_DAY, true)
    }
    #[test]
    fn three_tower_opponents_and_slash() -> Result<()> {
        lineup(SLASH, true)
    }
}
gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn three_trainer_opponents_and_pay_day() -> Result<()> {
        lineup(PAY_DAY, false)
    }
}
#[test]
fn three_trainer_opponents_and_slash() -> Result<()> {
    lineup(SLASH, false)
}

#[test]
fn tackle_no_item_lead_no_item_reserve() -> Result<()> {
    victory(NO_ITEM, NO_ITEM, false, 0, TACKLE)
}

#[test]
fn tackle_amulet_coin_lead_no_item_reserve() -> Result<()> {
    victory(AMULET_COIN, NO_ITEM, false, 0, TACKLE)
}

#[test]
fn tackle_no_item_lead_amulet_coin_reserve() -> Result<()> {
    victory(NO_ITEM, AMULET_COIN, false, 0, TACKLE)
}

#[test]
fn tackle_no_item_lead_amulet_coin_reserve_sent_in() -> Result<()> {
    victory(NO_ITEM, AMULET_COIN, true, 0, TACKLE)
}

#[test]
fn tackle_amulet_coin_lead_no_item_reserve_sent_in() -> Result<()> {
    victory(AMULET_COIN, NO_ITEM, true, 0, TACKLE)
}

#[test]
fn tackle_amulet_coin_lead_amulet_coin_reserve_sent_in() -> Result<()> {
    victory(AMULET_COIN, AMULET_COIN, true, 0, TACKLE)
}

fn level_up(first: Move, last: Move) -> Result<()> {
    let enemy = mon(MAGIKARP, [SPLASH]).level(7).hp(1);
    let mut b = Battle::builder(user(30).xp_to_next(1), [enemy.clone(), enemy])
        .trainer_reward(4)
        .start()?;
    assert_eq!(b.party(Player, 1)?.level, 30);
    b.turn(first, SPLASH)?;
    assert_eq!(b.party(Player, 1)?.level, 31);
    b.turn(last, SPLASH)?;
    let end = b.finish()?;
    let coins = if first == PAY_DAY {
        payment(Player, 30)
    } else {
        0
    } + if last == PAY_DAY {
        payment(Player, 31)
    } else {
        0
    };
    assert_eq!(end.money, 112 + coins);
    Ok(())
}
fn limit(wallet: u32, choice: Move, expected: u32) -> Result<()> {
    let mut b = Battle::builder(user(30), foe().hp(1))
        .wild()
        .wallet(wallet)
        .start()?;
    b.turn(choice, SPLASH)?;
    let end = b.finish()?;
    assert_eq!(end.money, expected);
    Ok(())
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn pay_day_before_level_31_and_pay_day_after() -> Result<()> {
        level_up(PAY_DAY, PAY_DAY)
    }
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn pay_day_before_level_31_and_tackle_after() -> Result<()> {
        level_up(PAY_DAY, TACKLE)
    }
}

#[test]
fn pay_day_with_59_left_in_the_wallet() -> Result<()> {
    limit(999940, PAY_DAY, 999999)
}

#[test]
fn pay_day_with_1_left_in_the_wallet() -> Result<()> {
    limit(999998, PAY_DAY, 999999)
}

#[test]
fn pay_day_with_0_left_in_the_wallet() -> Result<()> {
    limit(999999, PAY_DAY, 999999)
}

gen3_regression! {
    "Pay Day credits twice the level for either side. See docs/regressions.md.",
    #[test]
    fn tackle_before_level_31_and_pay_day_after() -> Result<()> {
        level_up(TACKLE, PAY_DAY)
    }
}

#[test]
fn tackle_before_level_31_and_tackle_after() -> Result<()> {
    level_up(TACKLE, TACKLE)
}

#[test]
fn tackle_with_59_left_in_the_wallet() -> Result<()> {
    limit(999940, TACKLE, 999940)
}

#[test]
fn tackle_with_1_left_in_the_wallet() -> Result<()> {
    limit(999998, TACKLE, 999998)
}

#[test]
fn tackle_with_0_left_in_the_wallet() -> Result<()> {
    limit(999999, TACKLE, 999999)
}
