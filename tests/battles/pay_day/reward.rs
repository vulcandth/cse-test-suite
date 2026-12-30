use super::*;

fn opponent(level: u8) -> Mon {
    mon(MAGIKARP, [SPLASH]).level(level).hp(1)
}
fn prize(level: u8, base: u8, holder: Item, expected: u32) -> Result<()> {
    let mut b = Battle::builder(user(50).item(holder), opponent(level))
        .trainer_reward(base)
        .wallet(199)
        .start()?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.money()?, 199);
    let end = b.finish()?;
    assert_eq!(end.money, 199 + expected);
    Ok(())
}
fn last(first: u8, last: u8, expected: u32) -> Result<()> {
    let mut b = Battle::builder(user(50), [opponent(first), opponent(last)])
        .trainer_reward(8)
        .start()?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.finish()?.money, expected);
    Ok(())
}

fn deposit(wallet: u32, saved: u32, enabled: bool, held: Item, expected: (u32, u32)) -> Result<()> {
    let mut b = Battle::builder(user(50).item(held), opponent(25))
        .trainer_reward(8)
        .wallet(wallet)
        .savings(saved, u8::from(enabled))
        .start()?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!((b.money()?, b.savings()?), (wallet, saved));
    let end = b.finish()?;
    assert_eq!((end.money, end.savings), expected);
    Ok(())
}
fn scattered(held: Item, choice: Move) -> Result<()> {
    let mut b = Battle::builder(user(50).item(held), opponent(25))
        .trainer_reward(8)
        .wallet(100)
        .savings(500, 1)
        .start()?;
    b.turn(choice, SPLASH)?;
    let end = b.finish()?;
    let factor = if held == item::AMULET_COIN { 2 } else { 1 };
    assert_eq!(end.savings, 500 + 200 * factor);
    let coins = if choice == PAY_DAY {
        end.messages
            .assert_order(&["SentSomeToMom", "PickedUpPayDayMoney"]);
        payment(Player, 50)
    } else {
        end.messages.assert_contains("SentSomeToMom");
        end.messages.assert_absent("PickedUpPayDayMoney");
        0
    };
    assert_eq!(end.money, 100 + (600 + coins) * factor);
    Ok(())
}

#[test]
fn level_1_base_4() -> Result<()> {
    prize(1, 4, item::NO_ITEM, 16)
}

#[test]
fn level_1_base_8() -> Result<()> {
    prize(1, 8, item::NO_ITEM, 32)
}

#[test]
fn level_1_base_30() -> Result<()> {
    prize(1, 30, item::NO_ITEM, 120)
}

#[test]
fn level_5_base_4() -> Result<()> {
    prize(5, 4, item::NO_ITEM, 80)
}

#[test]
fn level_5_base_8() -> Result<()> {
    prize(5, 8, item::NO_ITEM, 160)
}

#[test]
fn level_5_base_30() -> Result<()> {
    prize(5, 30, item::NO_ITEM, 600)
}

#[test]
fn level_25_base_4() -> Result<()> {
    prize(25, 4, item::NO_ITEM, 400)
}

#[test]
fn level_25_base_8() -> Result<()> {
    prize(25, 8, item::NO_ITEM, 800)
}

#[test]
fn level_25_base_30() -> Result<()> {
    prize(25, 30, item::NO_ITEM, 3000)
}

#[test]
fn level_99_base_4() -> Result<()> {
    prize(99, 4, item::NO_ITEM, 1584)
}

#[test]
fn level_99_base_8() -> Result<()> {
    prize(99, 8, item::NO_ITEM, 3168)
}

#[test]
fn level_99_base_30() -> Result<()> {
    prize(99, 30, item::NO_ITEM, 11880)
}

#[test]
fn level_100_base_4() -> Result<()> {
    prize(100, 4, item::NO_ITEM, 1600)
}

#[test]
fn level_100_base_8() -> Result<()> {
    prize(100, 8, item::NO_ITEM, 3200)
}

#[test]
fn level_100_base_30() -> Result<()> {
    prize(100, 30, item::NO_ITEM, 12000)
}

#[test]
fn amulet_coin_at_level_1() -> Result<()> {
    prize(1, 8, item::AMULET_COIN, 64)
}

#[test]
fn amulet_coin_at_level_25() -> Result<()> {
    prize(25, 8, item::AMULET_COIN, 1600)
}

#[test]
fn amulet_coin_at_level_100() -> Result<()> {
    prize(100, 8, item::AMULET_COIN, 6400)
}

#[test]
fn last_slot_25_after_5() -> Result<()> {
    last(5, 25, 800)
}

#[test]
fn last_slot_5_after_25() -> Result<()> {
    last(25, 5, 160)
}

#[test]
fn last_slot_25_after_20() -> Result<()> {
    last(20, 25, 800)
}

#[test]
fn last_slot_20_after_25() -> Result<()> {
    last(25, 20, 640)
}

#[test]
fn decline_savings() -> Result<()> {
    deposit(100, 500, false, item::NO_ITEM, (900, 500))
}

#[test]
fn save_a_quarter() -> Result<()> {
    deposit(100, 500, true, item::NO_ITEM, (700, 700))
}

#[test]
fn save_a_quarter_with_amulet_coin() -> Result<()> {
    deposit(100, 500, true, item::AMULET_COIN, (1300, 900))
}

#[test]
fn savings_already_full() -> Result<()> {
    deposit(100, 999999, true, item::NO_ITEM, (900, 999999))
}

#[test]
fn one_space_in_savings() -> Result<()> {
    deposit(100, 999998, true, item::NO_ITEM, (700, 999999))
}

#[test]
fn exact_space_in_savings() -> Result<()> {
    deposit(100, 999799, true, item::NO_ITEM, (700, 999999))
}

#[test]
fn savings_one_below_cap() -> Result<()> {
    deposit(100, 999798, true, item::NO_ITEM, (700, 999998))
}

#[test]
fn wallet_at_cap() -> Result<()> {
    deposit(999999, 100, true, item::NO_ITEM, (999999, 300))
}

#[test]
fn one_space_in_wallet() -> Result<()> {
    deposit(999998, 500, false, item::NO_ITEM, (999999, 500))
}

#[test]
fn exact_space_in_wallet() -> Result<()> {
    deposit(999199, 500, false, item::NO_ITEM, (999999, 500))
}

#[test]
fn wallet_one_below_cap() -> Result<()> {
    deposit(999198, 500, false, item::NO_ITEM, (999998, 500))
}

#[test]
fn both_full() -> Result<()> {
    deposit(999999, 999999, true, item::NO_ITEM, (999999, 999999))
}

#[test]
fn amulet_coin_near_both_caps() -> Result<()> {
    deposit(999998, 999998, true, item::AMULET_COIN, (999999, 999999))
}

#[test]
fn carry_across_the_low_byte() -> Result<()> {
    deposit(235, 205, true, item::NO_ITEM, (835, 405))
}

#[test]
fn carry_across_the_middle_byte() -> Result<()> {
    deposit(65500, 65500, true, item::NO_ITEM, (66100, 65700))
}

gen3_regression! {
    "Pay Day adds twice the player’s level to the wallet. See docs/regressions.md.",
    #[test]
    fn save_only_from_the_prize_with_no_item() -> Result<()> {
        scattered(item::NO_ITEM, PAY_DAY)
    }
}

gen3_regression! {
    "Pay Day adds twice the player’s level to the wallet. See docs/regressions.md.",
    #[test]
    fn save_only_from_the_prize_with_amulet_coin() -> Result<()> {
        scattered(item::AMULET_COIN, PAY_DAY)
    }
}

#[test]
fn a_wild_battle_has_no_trainer_prize() -> Result<()> {
    let mut b = Battle::builder(user(50), opponent(25))
        .trainer_reward(8)
        .wallet(19)
        .savings(75, 1)
        .wild()
        .start()?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    let end = b.finish()?;
    assert_eq!((end.money, end.savings), (19, 75));
    Ok(())
}
#[test]
fn a_loss_has_no_prize() -> Result<()> {
    let mut b = Battle::builder(user(50).hp(1), mon(MEW, [DRAGON_RAGE]))
        .trainer_reward(8)
        .savings(75, 1)
        .start()?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    let end = b.finish()?;
    assert_eq!((end.money, end.savings), (0, 75));
    Ok(())
}

#[test]
fn save_after_tackle_with_no_item() -> Result<()> {
    scattered(item::NO_ITEM, TACKLE)
}

#[test]
fn save_after_tackle_with_amulet_coin() -> Result<()> {
    scattered(item::AMULET_COIN, TACKLE)
}
