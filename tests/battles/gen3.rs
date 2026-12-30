//! CSE Generation 3 target.
const GEN: u8 = 3;
const PROFILE: &str = "gen3";
macro_rules! core_only {
    ($($body:item)*) => {};
}
macro_rules! gen3_only { ($($body:item)*) => { $($body)* }; }
// Keep the same test name and body when only Gen3 has a known discrepancy.
macro_rules! gen3_regression {
    ($reason:literal, $($case:item)+) => { $(#[ignore = $reason] $case)+ };
}
macro_rules! core_regression {
    ($reason:literal, $($case:item)+) => { $($case)+ };
}
include!("main.rs");
