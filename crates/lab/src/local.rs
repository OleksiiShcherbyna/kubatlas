//! This very machine, for machines that are thrown away afterwards: the checks on GitHub.

use std::path::Path;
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

    fn create(&self, _: Option<&Path>) -> Result<()> {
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

    fn put(&self, from: &Path, to: &str) -> Result<()> {
        let from = from.to_string_lossy();
        let out = run("sudo", &["cp", &from, to], "", Duration::from_secs(300))?;
        if out.code == 0 {
            Ok(())
        } else {
            Err(Error::Failed(out.last_words()))
        }
    }

    fn shell(&self) -> Shell {
        Shell {
            program: "bash".into(),
            args: vec!["-l".into()],
        }
    }
}
