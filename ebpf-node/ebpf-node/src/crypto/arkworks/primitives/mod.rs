//! Primitive Constraints for R1CS
//!
//! Basic constraint operations: equality, inequality, less-than

pub mod equality;
pub mod inequality;
pub mod less_than;

// Re-export constraint types
pub use equality::*;
pub use inequality::*;
pub use less_than::*;
