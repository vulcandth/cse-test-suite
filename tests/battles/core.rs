//! CSE Generation 2 target.
const GEN: u8 = 2;
const PROFILE: &str = "core";
macro_rules! core_only { ($($body:item)*) => { $($body)* }; }
macro_rules! gen3_only {
    ($($body:item)*) => {};
}
include!("main.rs");
