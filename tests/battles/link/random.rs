//! Link RNG is a ten-byte block shared over the cable. The ninth
//! draw refreshes all ten bytes before the tenth could be returned.
use super::*;

const NEXT: [u8; 10] = [52, 42, 213, 22, 12, 2, 248, 238, 228, 218];

fn initial(side: Side, values: [u8; 10]) -> Result<()> {
    let b = teams()?.battle(Some(values))?;
    assert_eq!(b.random(side)?, LinkRandom { values, index: 0 });
    Ok(())
}

both_sides!(
    the_first_value_can_be_zero,
    initial([0, 8, 15, 65, 23, 51, 99, 9, 199, 252])
);
both_sides!(
    the_last_allowed_value_can_start_the_sequence,
    initial([252, 0, 2, 3, 4, 5, 6, 7, 8, 9])
);

fn invalid(byte: u8) -> Result<()> {
    let e = teams()?
        .battle(Some([byte; 10]))
        .err()
        .expect("accepted a control byte");
    assert!(e.to_string().contains("reserved link seed byte"));
    Ok(())
}
#[test]
fn fd_is_a_preamble_byte() -> Result<()> {
    invalid(0xfd)
}
#[test]
fn fe_is_the_no_data_byte() -> Result<()> {
    invalid(0xfe)
}
#[test]
fn ff_ends_a_patch_list() -> Result<()> {
    invalid(0xff)
}

#[test]
fn both_consoles_use_the_clock_sources_generated_sequence() -> Result<()> {
    let b = teams()?.battle(None)?;
    let r = b.random(Player)?;
    assert!(r.values.iter().all(|&v| v < 253));
    assert_ne!(r.values, [0; 10]);
    assert_eq!(b.random(Opponent)?, r);
    Ok(())
}

fn draws(side: Side, choice: Move, used: &[u8]) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, choice, SPLASH)?;
    for s in [Player, Opponent] {
        let v = t.view(s);
        assert_eq!(v.rolls, used);
        assert_eq!(usize::from(v.random.index), used.len());
    }
    synced(&t);
    Ok(())
}
both_sides!(tackle_uses_three_bytes, draws(TACKLE, &[215, 213, 196]));
both_sides!(splash_uses_no_random_bytes, draws(SPLASH, &[]));

fn block(side: Side, turns: usize, values: [u8; 10], index: u8, rolls: &[u8]) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [TACKLE]), wall())?;
    for _ in 1..turns {
        play(&mut b, side, TACKLE, SPLASH)?;
    }
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    for s in [Player, Opponent] {
        assert_eq!(t.view(s).rolls, rolls);
        assert_eq!(t.view(s).random, LinkRandom { values, index });
    }
    synced(&t);
    Ok(())
}
both_sides!(
    the_sixth_byte_keeps_the_original_block,
    block(2, STREAM, 6, &[209, 207, 205])
);
both_sides!(
    the_ninth_byte_updates_all_ten_seeds,
    block(3, NEXT, 0, &[203, 201, 199])
);
// Core rotates 42 to 21 and retries the damage roll. Gen3 uses the
// low nibble of 42 for 95%, so 213 becomes the accuracy roll.
core_only! {
    both_sides!(
        the_next_turn_starts_at_the_first_new_seed,
        block(4, NEXT, 4, &[52, 42, 213, 22])
    );
}
gen3_only! {
    both_sides!(
        the_next_turn_starts_at_the_first_new_seed,
        block(4, NEXT, 3, &[52, 42, 213])
    );
}

#[test]
fn replaying_a_team_pair_starts_at_turn_one() -> Result<()> {
    let mut first = ready()?;
    first.turn(TACKLE, SPLASH)?;
    let fresh = ready()?;
    for side in [Player, Opponent] {
        assert_eq!(
            fresh.random(side)?,
            LinkRandom {
                values: STREAM,
                index: 0
            }
        );
        assert_eq!(fresh.state(side).turns, 0);
        assert_eq!(first.random(side)?.index, 3);
    }
    Ok(())
}
