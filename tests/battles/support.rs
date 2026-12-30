pub(crate) mod attacks;
pub(crate) mod bag;
pub(crate) mod moves;
pub(crate) mod sides;
pub(crate) mod prelude {
    pub(crate) use cse_test_suite::prelude::*;
    pub(crate) type Battle = cse_test_suite::Battle<{ crate::GEN }>;
    pub(crate) type BattleBuilder = cse_test_suite::BattleBuilder<{ crate::GEN }>;
}
