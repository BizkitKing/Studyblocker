//! Defines common interfaces for blocking websites or apps.

pub mod hosts;
pub mod apps;

use crate::common::error::DaemonResult;

pub trait Blocker {
    fn block(&self, target: &str) -> DaemonResult<()>;
    fn unblock(&self, target: &str) -> DaemonResult<()>;
}

