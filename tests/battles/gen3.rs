//! CSE Generation 3 target.
const GEN: u8 = 3;
const PROFILE: &str = "gen3";
macro_rules! core_only {
    ($($body:item)*) => {};
}
macro_rules! gen3_only { ($($body:item)*) => { $($body)* }; }
include!("main.rs");
