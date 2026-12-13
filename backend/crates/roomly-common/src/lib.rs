#![forbid(unsafe_code)]

pub mod auth;
pub mod config;
pub mod error;
pub mod metrics;
pub mod telemetry;

pub use config::AppConfig;
pub use error::{AppError, AppResult};
