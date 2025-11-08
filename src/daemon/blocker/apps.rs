//! Blocks apps by killing processes or managing cgroups.

use crate::common::error::DaemonResult;
use super::Blocker;
use std::process::Command;

pub struct AppBlocker;

impl Blocker for AppBlocker {
    fn block(&self, target: &str) -> DaemonResult<()> {
        // TODO: Use pkill to terminate app, or systemd-run to prevent launching.
        Command::new("pkill").arg(target).output()?;
        Ok(())
    }

    fn unblock(&self, _target: &str) -> DaemonResult<()> {
        // Nothing to do for now.
        Ok(())
    }
}

