use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

// "side" uses Counter or Mirror Coat. Check which move dealt each hit,
// not just the total HP change, since either side can take other damage.
fn check(t: &Turn, side: Side, reply: Move, amount: u16) {
    assert_eq!(t.first, side.other());
    let hits = t.hits_by(side).collect::<Vec<_>>();
    if amount > 0 {
        assert_eq!(hits.len(), 1);
        let h = hits[0];
        assert_eq!((h.movement, h.target), (reply, side.other()));
        assert_eq!(h.damage(), amount.min(h.hp_before));
    } else {
        assert_eq!(hits.len(), 0);
    }
    assert_eq!(
        t.after.active(side).pp(reply) + 1,
        t.before.active(side).pp(reply)
    );
}

fn response(t: &Turn, side: Side, attack: Move, reply: Move, returns: bool) {
    let h = t.hits_by(side.other()).next().expect("incoming attack");
    assert_eq!(h.movement, attack);
    assert!(!h.hit_substitute);
    assert!(h.damage() > 0);
    check(t, side, reply, if returns { 2 * h.damage() } else { 0 });
}
mod categories;
mod hits;
mod immunity;
mod items;
mod pivots;
mod substitute;
mod timing;
