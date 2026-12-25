//! Application service layer orchestrating domain logic, background workers, and UI events.

pub mod error;
pub mod event;
pub mod service;

pub use error::AppError;
pub use event::AppEvent;
pub use gihomo_infra::{run_supervisor as run_kernel_supervisor, trim_memory, SUPERVISOR_FLAG};
pub use service::AppService;
