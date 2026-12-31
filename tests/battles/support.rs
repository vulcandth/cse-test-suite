pub(crate) mod attacks;
pub(crate) mod bag;
pub(crate) mod capture;
pub(crate) mod encounter;
pub(crate) mod items;
pub(crate) mod mail;
pub(crate) mod moves;
pub(crate) mod sides;
pub(crate) mod prelude {
    pub(crate) use cse_test_suite::prelude::*;
    pub(crate) type Battle = cse_test_suite::Battle<{ crate::GEN }>;
    pub(crate) type BattleBuilder = cse_test_suite::BattleBuilder<{ crate::GEN }>;
}

use self::prelude::*;
use std::cmp::Ordering;

/// Only one item or status changes between the two battles.
pub(super) trait DamageCondition: Copy + std::fmt::Debug {
    fn apply(self, member: Mon) -> Mon;
}

impl DamageCondition for Item {
    fn apply(self, member: Mon) -> Mon {
        member.item(self)
    }
}

impl DamageCondition for Status {
    fn apply(self, member: Mon) -> Mon {
        member.status(self)
    }
}

pub(super) struct Damage {
    attacker: Mon,
    target: Mon,
    attack: Move,
    setup: Option<(Move, Move)>,
    critical: bool,
    first: Option<Side>,
}

impl Damage {
    pub(super) fn new(attacker: Mon, target: Mon, attack: Move) -> Self {
        Self {
            attacker,
            target,
            attack,
            setup: None,
            critical: false,
            first: None,
        }
    }

    pub(super) fn after(mut self, player: Move, opponent: Move) -> Self {
        self.setup = Some((player, opponent));
        self
    }

    pub(super) fn critical(mut self) -> Self {
        self.critical = true;
        self
    }

    pub(super) fn first(mut self, side: Side) -> Self {
        self.first = Some(side);
        self
    }

    fn sample(&self, side: Side, condition: impl DamageCondition) -> Result<(Battle, u16)> {
        let mut attacker = self.attacker.clone();
        let mut target = self.target.clone();
        match side {
            Player => attacker = condition.apply(attacker),
            Opponent => target = condition.apply(target),
        }
        let mut b = Battle::new(attacker, target)?;
        if let Some((p, o)) = self.setup {
            b.turn(p, o)?;
        }
        let t = b
            .critical_roll(Player, if self.critical { 0 } else { 255 })
            .damage_roll(Player, 255)
            .turn(self.attack, SPLASH)?;
        if let Some(first) = self.first {
            assert_eq!(t.first, first);
        }
        let mut hits = t.hits_by(Player);
        let hit = hits.next().expect("attack must connect");
        assert_eq!(hit.movement, self.attack);
        assert_eq!(hit.critical, self.critical);
        assert!(hits.next().is_none(), "expected a single strike");
        assert!(hit.hp_after > 0, "a knockout can limit the damage");
        assert!(hit.damage() > 0, "the target must lose HP");
        Ok((b, hit.damage()))
    }

    pub(super) fn compare<T: DamageCondition>(
        &self,
        side: Side,
        subject: T,
        control: T,
        expected: Ordering,
    ) -> Result<()> {
        let (_test_battle, actual) = self.sample(side, subject)?;
        let (_control_battle, baseline) = self.sample(side, control)?;
        assert_eq!(
            actual.cmp(&baseline),
            expected,
            "{:?} damage with {subject:?} = {actual}, with {control:?} = {baseline}",
            self.attack
        );
        Ok(())
    }
}
