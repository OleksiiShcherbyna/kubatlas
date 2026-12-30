//! The machine a lab is on.

use std::path::Path;
use std::time::Duration;

use crate::{Output, Result, State, Supply};

/// A machine the lab can be made on.
pub trait Host: Send + Sync {
    /// Whether it is there and runs.
    ///
    /// # Errors
    /// It cannot be found out.
    fn state(&self) -> Result<State>;
    /// Makes it, from this image of Ubuntu if there is one.
    ///
    /// # Errors
    /// It cannot be made.
    fn create(&self, image: Option<&Path>) -> Result<()>;
    /// Switches it on.
    ///
    /// # Errors
    /// It does not start.
    fn start(&self) -> Result<()>;
    /// Switches it off; everything on it stays.
    ///
    /// # Errors
    /// It does not stop.
    fn stop(&self) -> Result<()>;
    /// Deletes it with everything on it.
    ///
    /// # Errors
    /// It cannot be deleted.
    fn remove(&self) -> Result<()>;
    /// Whether it is known on this side that Kubatlas made it, without asking the machine.
    fn noted(&self) -> bool {
        false
    }
    /// Whether it has a kernel of its own. A container shares that of the computer.
    fn own_kernel(&self) -> bool {
        true
    }
    /// How much memory it has, in gigabytes. `None` where that cannot be chosen.
    fn memory(&self) -> Option<u32> {
        None
    }
    /// Gives it this much memory. It has to be switched off.
    ///
    /// # Errors
    /// The computer does not allow it.
    fn set_memory(&self, _gigabytes: u32) -> Result<()> {
        Ok(())
    }
    /// Fetches the files for a new one to this computer, while it is being made.
    fn gather(&self) -> Option<Supply> {
        None
    }
    /// How long to wait before a silent machine is asked again.
    fn pause(&self) -> Duration {
        Duration::from_secs(3)
    }
    /// Runs a bash script as root. The script is sent through standard input, so it is not left
    /// on the machine for the learner to find.
    ///
    /// # Errors
    /// The machine does not answer in time.
    fn exec(&self, script: &str, timeout: Duration) -> Result<Output>;
    /// Copies a file onto it, as root.
    ///
    /// # Errors
    /// The file cannot be read or written.
    fn put(&self, from: &Path, to: &str) -> Result<()>;
    /// The program that opens a shell for the learner.
    fn shell(&self) -> Shell;
    /// The same with a command of its own on the machine instead of the usual shell.
    fn shell_with(&self, command: [String; 4]) -> Shell {
        let [program, args @ ..] = command;
        Shell {
            program,
            args: args.to_vec(),
        }
    }
}

/// A program for a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shell {
    /// The program.
    pub program: String,
    /// Its arguments.
    pub args: Vec<String>,
}

/// How far the making of a lab has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    /// The machine is being made or started.
    Machine,
    /// Kubernetes is being installed or started.
    Kubernetes,
    /// Waiting until everything in the cluster runs.
    Settling,
    /// It can be used.
    Ready,
}
