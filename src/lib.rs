#![forbid(unsafe_code)]
// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh

pub mod api;
pub mod catalog;
pub mod config;
pub mod domain;
pub mod gateway;
pub mod health;
pub mod history;
pub mod metrics;
pub mod protocol;
pub mod providers;
pub mod runtime;

pub const SERVICE_NAME: &str = "market-stream-gateway";
