//! CSE Generation 2 target.
const GEN: u8 = 2;
const PROFILE: &str = "core";
macro_rules! core_only { ($($body:item)*) => { $($body)* }; }
macro_rules! gen3_only {
    ($($body:item)*) => {};
}
// Keep the same test name and body when only Gen3 has a known discrepancy.
macro_rules! gen3_regression {
    ($reason:literal, $($case:item)+) => { $($case)+ };
}
macro_rules! core_regression {
    ($reason:literal, $($case:item)+) => { $(#[ignore = $reason] $case)+ };
}
include!("main.rs");
