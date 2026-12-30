use super::*;

fn stats(
    level: u8,
    attack: u8,
    defense: u8,
    effort: [u8; 2],
    nature: Nature,
    expected: Species,
) -> Result<()> {
    let [a, d] = effort;
    let member = candidate(TYROGUE, level)
        .evs([0, a, d, 0, 0, 0])
        .nature(nature);
    let member = if crate::GEN == 2 {
        let hp = (attack & 1) * 8 + (defense & 1) * 4 + 3;
        member.dvs([hp, attack, defense, 15, 15, 15])
    } else {
        member.ivs([31, attack * 2, defense * 2, 31, 31, 31])
    };
    let mut b = gain(member, TimeOfDay::Day)?;
    let p = b.party(Player, 1)?;
    // The comparison must see the intended displayed stats, including ties.
    if level >= 20 {
        let ordering = match expected {
            HITMONLEE => std::cmp::Ordering::Greater,
            HITMONCHAN => std::cmp::Ordering::Less,
            HITMONTOP => std::cmp::Ordering::Equal,
            _ => unreachable!(),
        };
        assert_eq!(
            p.attack.cmp(&p.defense),
            ordering,
            "attack={}, defense={}",
            p.attack,
            p.defense
        );
    }
    b.finish()?;
    check(&b, 1, expected)
}

#[test]
fn level_19_higher_attack() -> Result<()> {
    stats(19, 15, 0, [0, 0], nature::HARDY, TYROGUE)
}

#[test]
fn level_20_higher_attack() -> Result<()> {
    stats(20, 15, 0, [0, 0], nature::HARDY, HITMONLEE)
}

#[test]
fn level_21_higher_attack() -> Result<()> {
    stats(21, 15, 0, [0, 0], nature::HARDY, HITMONLEE)
}

#[test]
fn level_19_higher_defense() -> Result<()> {
    stats(19, 0, 15, [0, 0], nature::HARDY, TYROGUE)
}

#[test]
fn level_20_higher_defense() -> Result<()> {
    stats(20, 0, 15, [0, 0], nature::HARDY, HITMONCHAN)
}

#[test]
fn level_21_higher_defense() -> Result<()> {
    stats(21, 0, 15, [0, 0], nature::HARDY, HITMONCHAN)
}

#[test]
fn level_19_equal() -> Result<()> {
    stats(19, 15, 15, [0, 0], nature::HARDY, TYROGUE)
}

#[test]
fn level_20_equal() -> Result<()> {
    stats(20, 15, 15, [0, 0], nature::HARDY, HITMONTOP)
}

#[test]
fn level_21_equal() -> Result<()> {
    stats(21, 15, 15, [0, 0], nature::HARDY, HITMONTOP)
}

#[test]
fn rounding_ties_14_and_13() -> Result<()> {
    stats(20, 14, 13, [0, 0], nature::HARDY, HITMONTOP)
}

#[test]
fn rounding_ties_13_and_14() -> Result<()> {
    stats(20, 13, 14, [0, 0], nature::HARDY, HITMONTOP)
}

#[test]
fn attack_effort() -> Result<()> {
    stats(20, 15, 15, [252, 0], nature::HARDY, HITMONLEE)
}

#[test]
fn defense_effort() -> Result<()> {
    stats(20, 15, 15, [0, 252], nature::HARDY, HITMONCHAN)
}

#[test]
fn equal_effort() -> Result<()> {
    stats(20, 15, 15, [252, 252], nature::HARDY, HITMONTOP)
}

gen3_only! {
    #[test]
    fn adamant_breaks_a_tie() -> Result<()> {
        stats(20, 15, 15, [0, 0], nature::ADAMANT, HITMONLEE)
    }

    #[test]
    fn bold_breaks_a_tie() -> Result<()> {
        stats(20, 15, 15, [0, 0], nature::BOLD, HITMONCHAN)
    }

    #[test]
    fn timid_breaks_a_tie() -> Result<()> {
        stats(20, 15, 15, [0, 0], nature::TIMID, HITMONCHAN)
    }

    #[test]
    fn gentle_breaks_a_tie() -> Result<()> {
        stats(20, 15, 15, [0, 0], nature::GENTLE, HITMONLEE)
    }
}
