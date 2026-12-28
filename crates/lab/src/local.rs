//! This very machine, for machines that are thrown away afterwards: the checks on GitHub.

use std::time::Duration;

use crate::{Error, Host, MARK, Output, Result, Shell, State, run};

/// The machine the program runs on. It must carry the mark of a lab, which only someone who
/// means it puts there: `sudo install -D /dev/null /etc/kubatlas/lab`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Local;

impl Host for Local {
    fn state(&self) -> Result<State> {
        if std::path::Path::new(MARK).exists() {
            Ok(State::Running)
        } else {
            Err(Error::NotOurs)
        }
    }

    fn create(&self) -> Result<()> {
        Err(Error::NotOurs)
    }

    fn start(&self) -> Result<()> {
        Ok(())
    }

    fn stop(&self) -> Result<()> {
        Ok(())
    }

    fn remove(&self) -> Result<()> {
        Err(Error::NotOurs)
    }

    fn exec(&self, script: &str, timeout: Duration) -> Result<Output> {
        run("sudo", &["bash", "-s"], script, timeout)
    }

    fn shell(&self) -> Shell {
        Shell {
            program: "bash".into(),
            args: vec!["-l".into()],
        }
    }
}
