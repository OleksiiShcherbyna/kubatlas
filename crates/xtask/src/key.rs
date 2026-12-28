//! The pair of keys for releases. The secret half never goes to the screen or into the project.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use ed25519_dalek::SigningKey;
use kubatlas_update::hex;

use crate::Outcome;

/// Makes both halves: the public one into the project, the secret one into the home folder.
pub fn make(public: &Path) -> Outcome {
    let home = std::env::home_dir().ok_or("there is no home folder")?;
    pair(public, &home.join(".kubatlas-release-key"))
}

fn pair(public: &Path, secret: &Path) -> Outcome {
    if !std::fs::read_to_string(public)?.trim().is_empty() {
        return Err(
            "there is a key already; with a new one installed copies would refuse every \
                    further release"
                .into(),
        );
    }
    let mut key = [0; 32];
    getrandom::fill(&mut key).map_err(|e| e.to_string())?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options
        .open(secret)
        .map_err(|e| format!("{}: {e}", secret.display()))?;
    file.write_all(hex(key).as_bytes())?;
    file.sync_all()?;
    let other = SigningKey::from_bytes(&key).verifying_key();
    std::fs::write(public, format!("{}\n", hex(other.to_bytes())))?;
    println!(
        "The secret half is in {}. Keep a copy in a safe place, and show it to nobody.\n\
         It belongs into the secret KUBATLAS_RELEASE_KEY of the project on GitHub.\n\
         The public half is in {}: commit it.",
        secret.display(),
        public.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_halves_belong_together_and_are_made_once() {
        let folder = std::env::temp_dir().join(format!("kubatlas-key-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (public, secret) = (folder.join("release.pub"), folder.join("secret"));
        std::fs::write(&public, "").unwrap();
        pair(&public, &secret).unwrap();
        let bytes = kubatlas_update::bytes(&std::fs::read_to_string(&secret).unwrap()).unwrap();
        let key = SigningKey::from_bytes(&bytes.try_into().unwrap());
        let shown = std::fs::read_to_string(&public).unwrap();
        assert_eq!(shown.trim(), hex(key.verifying_key().to_bytes()));
        assert!(pair(&public, &secret).is_err(), "never a second time");
        std::fs::write(&public, "").unwrap();
        assert!(
            pair(&public, &secret).is_err(),
            "the secret is never overwritten"
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
