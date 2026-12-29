//! The window opens on every computer, also where the graphics card or its driver does not play
//! along. Then the processor draws, which every computer can do. If that fails too, the program
//! says why instead of vanishing.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

/// What iced looks at to choose who draws.
const CHOICE: &str = "ICED_BACKEND";
const PROCESSOR: &str = "tiny-skia";
/// A start that never came to its end is most likely one that the driver brought down. One such
/// can be chance: the computer was turned off, for example.
const CHANCES: u32 = 2;

/// The window has been seen and answers.
static STANDS: AtomicBool = AtomicBool::new(false);

/// Where the starts that did not come to their end are counted.
fn count_file() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("kubatlas/start"))
}

/// How many starts of this version failed in a row. A new version gets new chances.
fn failed(file: &Path) -> u32 {
    let said = std::fs::read_to_string(file).unwrap_or_default();
    let mut parts = said.split_whitespace();
    if parts.next() != Some(env!("CARGO_PKG_VERSION")) {
        return 0;
    }
    parts.next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// Where nothing can be written the program starts all the same, so mistakes are left alone.
fn count(file: &Path, starts: u32) {
    if let Some(folder) = file.parent() {
        drop(std::fs::create_dir_all(folder));
    }
    let said = format!("{} {starts}\n", env!("CARGO_PKG_VERSION"));
    drop(std::fs::write(file, said));
}

fn by_processor() -> bool {
    std::env::var(CHOICE).is_ok_and(|b| b == PROCESSOR)
}

/// Starts the program anew, with the processor drawing. Says whether that worked.
fn again() -> bool {
    std::env::current_exe().is_ok_and(|program| {
        let mut next = Command::new(program);
        next.args(std::env::args_os().skip(1));
        next.env(CHOICE, PROCESSOR).spawn().is_ok()
    })
}

/// Tells why there is no window, on the screen, in the terminal and in a file.
fn say(why: &str) {
    eprintln!("Kubatlas: {why}");
    if let Some(folder) = dirs::data_dir() {
        let folder = folder.join("kubatlas");
        drop(std::fs::create_dir_all(&folder));
        drop(std::fs::write(folder.join("trouble.txt"), why));
    }
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Kubatlas")
        .set_description(
            crate::words::of(crate::words::system())
                .no_window
                .replace("{why}", why),
        )
        .show();
}

/// Before the window. `false` means that another start has taken over.
pub fn begin() -> bool {
    if let Some(file) = count_file()
        && !by_processor()
        && std::env::var_os(CHOICE).is_none()
    {
        let before = failed(&file);
        if before >= CHANCES && again() {
            return false;
        }
        count(&file, before + 1);
    }
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        usual(info);
        // Later on it is no matter of the window, and the work must not start anew by itself.
        if std::thread::current().name() == Some("main") && !STANDS.load(Ordering::Relaxed) {
            give_up(&info.to_string());
            // Without the report of a crash that the system would show.
            std::process::exit(1);
        }
    }));
    true
}

/// There is no window: the other way is tried, and after that the reason is told.
pub fn give_up(why: &str) {
    if by_processor() || !again() {
        say(why);
    }
}

/// The window is there and answers. Whoever draws may go on drawing.
pub fn stands() {
    if !STANDS.swap(true, Ordering::Relaxed)
        && !by_processor()
        && let Some(file) = count_file()
    {
        drop(std::fs::remove_file(file));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_that_failed_are_counted_for_this_version_only() {
        let folder = std::env::temp_dir().join(format!("kubatlas-start-{}", std::process::id()));
        let file = folder.join("deep/start");
        assert_eq!(failed(&file), 0, "no file");
        count(&file, 2);
        assert_eq!(failed(&file), 2);
        std::fs::write(&file, "0.0.1 7").unwrap();
        assert_eq!(failed(&file), 0, "another version");
        std::fs::write(&file, "\u{0} rubbish").unwrap();
        assert_eq!(failed(&file), 0);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
