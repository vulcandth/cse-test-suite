// Both test targets use the same module tree and Cargo filters.
mod accuracy;
mod actions;
mod bag;
mod berries;
mod counterattacks;
mod damage;
mod faints;
mod fixtures;
mod freeze;
mod hazards;
mod health;
mod hits;
mod inventory;
mod items;
mod link;
mod locks;
mod moves;
gen3_only! { mod natures; }
mod copying;
mod end_turn;
mod order;
mod ownership;
#[path = "../pc16/mod.rs"]
mod pc16;
mod power;
mod protection;
mod rng;
mod screens;
mod setup;
mod stages;
mod status;
mod support;
mod switches;
mod type_chart;
mod weather;
mod wild;
