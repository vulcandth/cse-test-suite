//! CSE Generation 3 target.
const PROFILE: &str = "gen3";
macro_rules! core_only {
    ($($body:item)*) => {};
}
macro_rules! gen3_only { ($($body:item)*) => { $($body)* }; }
include!("main.rs");
