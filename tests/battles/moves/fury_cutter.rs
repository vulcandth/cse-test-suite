use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FURY_CUTTER, types::BUG, 20, Some(10), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FURY_CUTTER, types::BUG, Physical(10), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FURY_CUTTER, types::BUG, Physical(10), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FURY_CUTTER, types::BUG)
}

mod sequence {
    use crate::support::{
        prelude::*,
        sides::{battle, both_sides, play},
    };

    fn start(side: Side) -> Result<Battle> {
        battle(
            side,
            [
                mon(MEW, [FURY_CUTTER, SPLASH]).level(30),
                mon(MAGIKARP, [SPLASH]),
            ],
            mon(SNORLAX, [SPLASH, PROTECT]),
        )
    }
    fn strength(b: &Battle, side: Side, n: u8) -> u16 {
        let a = u32::from(b.state().active(side).attack);
        let d = u32::from(b.state().active(side.other()).defense);
        let base = |p: u32| 14 * p * a / d / 50 + 2;
        let growth = 1 << (n.min(5) - 1);
        (if crate::GEN == 2 {
            base(10) * growth
        } else {
            base(10 * growth)
        }) as u16
    }
    fn damage(side: Side, n: u8) -> Result<()> {
        let mut b = start(side)?;
        let expected = strength(&b, side, n);
        let pp = b.state().active(side).pp(FURY_CUTTER);
        for turn in 1..=n {
            let t = play(&mut b, side, FURY_CUTTER, SPLASH)?;
            assert_eq!(t.hits[0].movement, FURY_CUTTER);
            assert_eq!(t.after.active(side).pp(FURY_CUTTER), pp - turn);
            b.check_action(side, SPLASH)?;
            b.check_action(side, switch(2))?;
            if turn == n {
                assert_eq!(t.hits[0].damage(), expected);
            }
        }
        Ok(())
    }

    both_sides!(hit_1_damage, damage(1));
    both_sides!(
        hit_2_damage,
        damage(2),
        ignore_gen3 = "Gen3 still multiplies the final damage. See docs/regressions.md."
    );
    both_sides!(
        hit_3_damage,
        damage(3),
        ignore_gen3 = "Gen3 still multiplies the final damage. See docs/regressions.md."
    );
    both_sides!(
        hit_4_damage,
        damage(4),
        ignore_gen3 = "Gen3 still multiplies the final damage. See docs/regressions.md."
    );
    both_sides!(
        hit_5_damage,
        damage(5),
        ignore_gen3 = "Gen3 still multiplies the final damage. See docs/regressions.md."
    );
    both_sides!(
        hit_6_damage,
        damage(6),
        ignore_gen3 = "Gen3 still multiplies the final damage. See docs/regressions.md."
    );

    fn reset(side: Side, action: Move, reply: Move, n: u8) -> Result<()> {
        let mut b = start(side)?;
        play(&mut b, side, FURY_CUTTER, SPLASH)?;
        if action == FURY_CUTTER && reply == SPLASH {
            b.accuracy_roll(side, 255);
        }
        assert!(play(&mut b, side, action, reply)?.hits.is_empty());
        let t = play(&mut b, side, FURY_CUTTER, SPLASH)?;
        assert_eq!(t.hits[0].damage(), strength(&b, side, n));
        Ok(())
    }
    both_sides!(miss_resets_the_chain, reset(FURY_CUTTER, SPLASH, 1));
    both_sides!(protect_resets_the_chain, reset(FURY_CUTTER, PROTECT, 1));
    both_sides!(
        splash_between_strikes,
        reset(SPLASH, SPLASH, if crate::GEN == 2 { 1 } else { 2 }),
        ignore_gen3 = "An intervening move clears the Gen3 count. See docs/regressions.md."
    );
}
