use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BEAT_UP, types::DARK, 10, Some(10), Some(100))
}

mod party {
    use crate::support::{
        prelude::*,
        sides::{battle, both_sides, builder, play},
    };
    use item::{BLACKGLASSES, KINGS_ROCK, NO_ITEM};

    // Through Gen III each eligible member contributes its own level and base Attack.
    // Snorlax's base Defense is 65, regardless of level, DVs, IVs or stat stages.
    fn damage(level: u32, attack: u32) -> u16 {
        ((2 * level / 5 + 2) * 10 * attack / 65 / 50 + 2) as u16
    }

    fn lineup(side: Side, team: Vec<Mon>, stats: &[(u32, u32)]) -> Result<()> {
        let mut b = battle(side, team, mon(SNORLAX, [SPLASH]))?;
        let t = play(&mut b, side, BEAT_UP, SPLASH)?;
        assert_eq!(t.hits.len(), stats.len());
        assert_eq!(
            t.messages
                .as_slice()
                .iter()
                .filter(|m| m.as_str() == "BeatUpAttackText")
                .count(),
            stats.len()
        );
        for (h, &(level, attack)) in t.hits.iter().zip(stats) {
            assert_eq!(
                (h.user, h.movement, h.target),
                (side, BEAT_UP, side.other())
            );
            assert_eq!(h.damage(), damage(level, attack));
        }
        assert_eq!(
            t.before.active(side).pp(BEAT_UP),
            t.after.active(side).pp(BEAT_UP) + 1
        );
        Ok(())
    }

    fn size(side: Side, n: usize) -> Result<()> {
        let mut roster = vec![
            mon(SNEASEL, [BEAT_UP]),
            mon(MAGIKARP, [SPLASH]).level(5),
            mon(MACHAMP, [SPLASH]).level(80),
            mon(EEVEE, [SPLASH]).level(25),
            mon(MEW, [SPLASH]).level(65),
            mon(TYRANITAR, [SPLASH]).level(100),
        ];
        roster.truncate(n);
        lineup(
            side,
            roster,
            &[
                (50, 95),
                (5, 10),
                (80, 130),
                (25, 55),
                (65, 100),
                (100, 134),
            ][..n],
        )
    }
    both_sides!(party_of_1, size(1));
    both_sides!(party_of_2, size(2));
    both_sides!(party_of_3, size(3));
    both_sides!(party_of_4, size(4));
    both_sides!(party_of_5, size(5));
    both_sides!(party_of_6, size(6));

    fn reserve(side: Side, member: Mon, eligible: bool) -> Result<()> {
        let mut stats = vec![(50, 95)];
        if eligible {
            stats.push((50, 130));
        }
        stats.push((80, 55));
        lineup(
            side,
            vec![
                mon(SNEASEL, [BEAT_UP]),
                member,
                mon(EEVEE, [SPLASH]).level(80),
            ],
            &stats,
        )
    }
    both_sides!(
        healthy_reserve_contributes,
        reserve(mon(MACHAMP, [SPLASH]), true)
    );
    both_sides!(
        one_hp_is_enough,
        reserve(mon(MACHAMP, [SPLASH]).hp(1), true)
    );
    both_sides!(
        fainted_reserve_skipped,
        reserve(mon(MACHAMP, [SPLASH]).hp(0), false)
    );
    both_sides!(egg_skipped, reserve(egg(MACHOP, [SPLASH]), false));
    both_sides!(
        sleeping_reserve_skipped,
        reserve(mon(MACHAMP, [SPLASH]).status(Status::Sleep(3)), false)
    );
    both_sides!(
        burned_reserve_skipped,
        reserve(mon(MACHAMP, [SPLASH]).status(Status::Burn), false)
    );
    both_sides!(
        frozen_reserve_skipped,
        reserve(mon(MACHAMP, [SPLASH]).status(Status::Freeze), false)
    );
    both_sides!(
        paralyzed_reserve_skipped,
        reserve(mon(MACHAMP, [SPLASH]).status(Status::Paralysis), false)
    );
    both_sides!(
        poisoned_reserve_skipped,
        reserve(mon(MACHAMP, [SPLASH]).status(Status::Poison), false)
    );

    fn active(side: Side, status: Status) -> Result<()> {
        lineup(
            side,
            vec![
                mon(SNEASEL, [BEAT_UP]).status(status),
                mon(MACHAMP, [SPLASH]),
            ],
            &[(50, 130)],
        )
    }
    both_sides!(burned_user_sits_out, active(Status::Burn));
    both_sides!(poisoned_user_sits_out, active(Status::Poison));

    fn rock(side: Side, status: Status, roll: u8, flinch: bool) -> Result<()> {
        let mut b = battle(
            side,
            mon(SNEASEL, [BEAT_UP]).status(status).item(KINGS_ROCK),
            mon(SNORLAX, [SWORDS_DANCE]),
        )?;
        let t = play(
            b.optional_roll_for("BattleCommand_HeldFlinch", roll),
            side,
            BEAT_UP,
            SWORDS_DANCE,
        )?;
        assert_eq!(t.first, side);
        assert_eq!(t.hits.len(), usize::from(status == Status::Healthy));
        assert_eq!(
            t.after.active(side.other()).stage(Attack),
            if flinch { 0 } else { 2 }
        );
        Ok(())
    }
    both_sides!(one_member_can_flinch, rock(Status::Healthy, 0, true));
    both_sides!(
        one_member_can_fail_to_flinch,
        rock(Status::Healthy, 255, false)
    );
    both_sides!(failed_beat_up_cannot_flinch, rock(Status::Burn, 0, false));

    fn unavailable(side: Side, reserve: Status) -> Result<()> {
        let mut b = battle(
            side,
            [
                mon(SNEASEL, [BEAT_UP])
                    .status(Status::Burn)
                    .item(KINGS_ROCK),
                mon(MACHAMP, [SPLASH]).status(reserve),
            ],
            mon(SNORLAX, [SWORDS_DANCE]),
        )?;
        let t = play(
            b.optional_roll_for("BattleCommand_HeldFlinch", 0),
            side,
            BEAT_UP,
            SWORDS_DANCE,
        )?;
        assert_eq!(t.first, side);
        assert_eq!(t.hits.len(), usize::from(reserve == Status::Healthy));
        assert_eq!(
            t.after.active(side.other()).stage(Attack),
            if reserve == Status::Healthy { 0 } else { 2 }
        );
        Ok(())
    }
    both_sides!(no_available_member_cannot_flinch, unavailable(Status::Burn));
    both_sides!(
        one_available_reserve_can_flinch,
        unavailable(Status::Healthy)
    );

    fn modifiers(side: Side, item: Item, attack: i8, defense: i8, level: u8) -> Result<()> {
        let mut b = builder(
            side,
            mon(SNEASEL, [BEAT_UP]).item(item),
            mon(SNORLAX, [SPLASH]).level(level),
        )
        .stage(side, Attack, attack)
        .stage(side.other(), Defense, defense)
        .start()?;
        let t = play(&mut b, side, BEAT_UP, SPLASH)?;
        assert_eq!(t.hits.len(), 1);
        assert_eq!(t.hits[0].damage(), damage(50, 95));
        Ok(())
    }
    both_sides!(no_same_type_bonus, modifiers(NO_ITEM, 0, 0, 50));
    both_sides!(ignores_blackglasses, modifiers(BLACKGLASSES, 0, 0, 50));
    both_sides!(ignores_attack_boost, modifiers(NO_ITEM, 6, 0, 50));
    both_sides!(ignores_defense_boost, modifiers(NO_ITEM, 0, 6, 50));
    both_sides!(ignores_target_level, modifiers(NO_ITEM, 0, 0, 100));

    fn cover(side: Side, action: Move, n: usize) -> Result<()> {
        let mut b = battle(
            side,
            vec![mon(SNEASEL, [BEAT_UP, SUBSTITUTE, SPLASH]); n],
            mon(SNORLAX, [PROTECT, DETECT, SPLASH, DRAGON_RAGE]),
        )?;
        let setup = play(&mut b, side, SUBSTITUTE, SPLASH)?;
        let shield = setup.after.active(side).substitute_hp;
        assert!(shield > 0);
        let t = play(&mut b, side, BEAT_UP, action)?;
        assert_eq!(t.hits.len(), if action == SPLASH { n } else { 0 });
        assert_eq!(t.after.active(side).substitute_hp, shield);
        let attack = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
        assert!(attack.hits[0].hit_substitute);
        assert_eq!(attack.hits[0].damage(), 0);
        Ok(())
    }
    both_sides!(one_member_keeps_substitute, cover(SPLASH, 1));
    both_sides!(two_members_keep_substitute, cover(SPLASH, 2));
    both_sides!(protect_keeps_users_substitute, cover(PROTECT, 2));
    both_sides!(detect_keeps_users_substitute, cover(DETECT, 2));

    fn knockout(side: Side, hp: u16, count: usize) -> Result<()> {
        let mut b = battle(
            side,
            [mon(SNEASEL, [BEAT_UP]), mon(MACHAMP, [SPLASH])],
            mon(SNORLAX, [SPLASH]).hp(hp),
        )?;
        let t = play(&mut b, side, BEAT_UP, SPLASH)?;
        assert_eq!(t.hits.len(), count);
        assert_eq!(t.after.active(side.other()).hp, 0);
        Ok(())
    }
    both_sides!(first_member_knocks_out, knockout(damage(50, 95), 1));
    both_sides!(second_member_knocks_out, knockout(damage(50, 95) + 1, 2));
}
