//! The names agree with the game constants. The display names can be different.

macro_rules! ids {
    ($module:ident, $kind:ident, $int:ty; $($name:ident = $id:literal $(=> $alias:ident)?,)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[allow(non_camel_case_types)]
        #[repr($int)]
        pub enum $kind { $($name = $id,)+ }

        impl $kind {
            $($(pub const $alias: Self = Self::$name;)?)+

            /// These constants use the same order as the game data.
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            /// Use the exact name from the assembly constants.
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($name) $(| stringify!($alias))? => Some(Self::$name),)+
                    _ => None,
                }
            }

            pub const fn id(self) -> $int {
                self as $int
            }

            pub const fn from_id(id: $int) -> Option<Self> {
                match id {
                    $($id => Some(Self::$name),)+
                    _ => None,
                }
            }
        }

        pub mod $module {
            pub use super::$kind::*;
            $($(pub use super::$kind::$name as $alias;)?)+
        }
    };
}

// CSE assigns different 16-bit indexes to many of the same items.
macro_rules! index {
    (_) => {
        None
    };
    ($value:literal) => {
        Some($value)
    };
}

macro_rules! item_ids {
    ($($name:ident = $core:tt, $gen3:tt;)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[allow(non_camel_case_types)]
        pub enum Item { $($name,)+ }
        impl Item {
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];
            pub fn index(self, gen3:bool) -> Option<u16> {
                match self {
                    $(Self::$name => if gen3 {index!($gen3)} else {index!($core)},)+
                }
            }
            pub fn from_index(id:u16,gen3:bool)->Option<Self>{
                if id==0 { return Some(Self::NO_ITEM); }
                Self::ALL.iter().copied().find(|item|item.index(gen3)==Some(id))
            }
        }
        pub mod item {pub use super::Item::*;}
    }
}

include!("ids.rs");

ids!(types,Type,u8;
    NORMAL = 0, FIGHTING = 1, FLYING = 2, POISON = 3, GROUND = 4,
    ROCK = 5, BUG = 7, GHOST = 8, STEEL = 9, CURSE_TYPE = 19,
    FIRE = 20, WATER = 21, GRASS = 22, ELECTRIC = 23, PSYCHIC_TYPE = 24 => PSYCHIC,
    ICE = 25, DRAGON = 26, DARK = 27,
);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_index_round_trips() {
        for &m in Move::ALL {
            assert_eq!(Move::from_id(m.id()), Some(m));
        }
        for &s in Species::ALL {
            assert_eq!(Species::from_id(s.id()), Some(s));
        }
        for &item in Item::ALL {
            for gen3 in [false, true] {
                if let Some(n) = item.index(gen3) {
                    assert_eq!(Item::from_index(n, gen3), Some(item));
                }
            }
        }
    }

    #[test]
    fn index_256_is_distinct_from_zero() {
        assert_eq!(Species::from_id(256), Some(species::COMBUSKEN));
        assert_ne!(Move::from_id(256), Some(moves::NO_MOVE));
        assert_eq!(item::BERRY.index(true), Some(0x30f));
        assert_ne!(item::BERRY.index(true), item::BERRY.index(false));
    }
}
