//! The file people download, made from a finished `cargo build --release`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ed25519_dalek::{Signer, SigningKey};
use kubatlas_update::{File, NAME, Release, bytes, hex, platform, sum_of};

use crate::Outcome;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The half that every copy of the program carries.
const PUBLIC_KEY: &str = include_str!("../../update/release.pub");

/// Runs a program of the system and minds how it ended.
fn call(program: &str, args: &[&str]) -> Outcome {
    let status = Command::new(program).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program}: {status}").into())
    }
}

fn info_plist() -> String {
    let text = |key: &str, value: &str| format!("  <key>{key}</key><string>{value}</string>\n");
    let entries = [
        ("CFBundleName", "Kubatlas"),
        ("CFBundleDisplayName", "Kubatlas"),
        ("CFBundleIdentifier", "io.github.oleksiishcherbyna.kubatlas"),
        ("CFBundleExecutable", "kubatlas"),
        ("CFBundleIconFile", "kubatlas"),
        ("CFBundlePackageType", "APPL"),
        ("CFBundleShortVersionString", VERSION),
        ("CFBundleVersion", VERSION),
        ("LSMinimumSystemVersion", "12.0"),
        ("LSApplicationCategoryType", "public.app-category.education"),
    ];
    let entries: String = entries.iter().map(|(k, v)| text(k, v)).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n{entries}  \
         <key>NSHighResolutionCapable</key><true/>\n</dict>\n</plist>\n"
    )
}

/// Packs a folder under its own name.
fn tar_gz(folder: &Path, to: &Path) -> Outcome {
    let packed = flate2::write::GzEncoder::new(fs::File::create(to)?, flate2::Compression::best());
    let mut tar = tar::Builder::new(packed);
    tar.append_dir_all(folder.file_name().unwrap_or_default(), folder)?;
    tar.into_inner()?.finish()?;
    Ok(())
}

/// `Kubatlas.app` with its icon, made anew.
fn bundle(root: &Path, app: &Path) -> Outcome {
    if app.exists() {
        fs::remove_dir_all(app)?;
    }
    let (programs, resources) = (app.join("Contents/MacOS"), app.join("Contents/Resources"));
    fs::create_dir_all(&programs)?;
    fs::create_dir_all(&resources)?;
    let built = root.join("target/release/kubatlas");
    fs::copy(built, programs.join("kubatlas"))?;
    let icon = root.join("assets/kubatlas.icns");
    fs::copy(icon, resources.join("kubatlas.icns"))?;
    for file in ["LICENSE", "NOTICE"] {
        fs::copy(root.join(file), resources.join(file))?;
    }
    fs::write(app.join("Contents/Info.plist"), info_plist())?;
    // Signed for no one: without any signature Apple silicon refuses to start it.
    let path = app.to_string_lossy();
    call("codesign", &["--force", "--sign", "-", &path])
}

/// Builds the program and opens it, on a Mac as an application with its icon.
pub fn open(root: &Path) -> Outcome {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    if !cfg!(target_os = "macos") {
        return call(&cargo, &["run", "--release", "-p", "kubatlas"]);
    }
    call(&cargo, &["build", "--release", "-p", "kubatlas"])?;
    let app = root.join("dist").join(NAME);
    bundle(root, &app)?;
    let path = app.to_string_lossy();
    println!("{path}");
    call("open", &["-n", &path])
}

/// The application, packed for the installer and in a disk image.
fn mac(root: &Path, dist: &Path, stage: &Path) -> Outcome {
    let app = stage.join(NAME);
    bundle(root, &app)?;
    tar_gz(&app, &dist.join(format!("Kubatlas-{}.tar.gz", platform())))?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("/Applications", stage.join("Applications"))?;
    let image = dist.join(format!("Kubatlas-{}.dmg", platform()));
    let (stage, image) = (stage.to_string_lossy(), image.to_string_lossy());
    let how = [
        "create", "-quiet", "-ov", "-volname", "Kubatlas", "-format", "UDZO",
    ];
    call(
        "hdiutil",
        &[&how[..], &["-srcfolder", &stage, &image]].concat(),
    )
}

/// A folder with the program and what belongs to it.
fn folder(root: &Path, stage: &Path, files: &[(&str, &str)]) -> Outcome<PathBuf> {
    let folder = stage.join(NAME);
    fs::create_dir_all(&folder)?;
    for (from, name) in files {
        fs::copy(root.join(from), folder.join(name)).map_err(|e| format!("{from}: {e}"))?;
    }
    Ok(folder)
}

fn windows(root: &Path, dist: &Path, stage: &Path) -> Outcome {
    let files = [
        ("target/release/kubatlas.exe", "kubatlas.exe"),
        ("target/release/kubatlas-cli.exe", "kubatlas-cli.exe"),
        ("LICENSE", "LICENSE"),
        ("NOTICE", "NOTICE"),
    ];
    let folder = folder(root, stage, &files)?;
    let file = fs::File::create(dist.join(format!("Kubatlas-{}.zip", platform())))?;
    let mut zip = zip::ZipWriter::new(file);
    for (_, name) in files {
        zip.start_file(
            format!("{NAME}/{name}"),
            zip::write::SimpleFileOptions::default(),
        )?;
        std::io::copy(&mut fs::File::open(folder.join(name))?, &mut zip)?;
    }
    zip.finish()?;
    Ok(())
}

fn linux(root: &Path, dist: &Path, stage: &Path) -> Outcome {
    let files = [
        ("target/release/kubatlas", "kubatlas"),
        ("target/release/kubatlas-cli", "kubatlas-cli"),
        ("packaging/kubatlas.desktop", "kubatlas.desktop"),
        ("assets/icon-256.png", "kubatlas.png"),
        ("LICENSE", "LICENSE"),
        ("NOTICE", "NOTICE"),
    ];
    let folder = folder(root, stage, &files)?;
    tar_gz(
        &folder,
        &dist.join(format!("Kubatlas-{}.tar.gz", platform())),
    )
}

pub fn make(root: &Path) -> Outcome {
    let dist = root.join("dist");
    let stage = dist.join("stage");
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    fs::create_dir_all(&stage)?;
    match std::env::consts::OS {
        "macos" => mac(root, &dist, &stage),
        "windows" => windows(root, &dist, &stage),
        _ => linux(root, &dist, &stage),
    }?;
    fs::remove_dir_all(&stage)?;
    let lab = dist.join("lab");
    if kubatlas_lab::Supply::at(lab.clone()).is_some() {
        // Its files are packed already; to try it again only takes time.
        let mut tar = tar::Builder::new(fs::File::create(
            dist.join(format!("Kubatlas-lab-{}.tar", platform())),
        )?);
        tar.append_dir_all("lab", lab)?;
        tar.finish()?;
    }
    println!("done: {}", dist.display());
    Ok(())
}

/// Writes `latest.json` for the files of a release, and signs it if there is a key.
pub fn describe(folder: &Path, signed: bool) -> Outcome {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let stem = ["tar.gz", "zip", "tar"]
            .iter()
            .find_map(|end| name.strip_suffix(&format!(".{end}")));
        let Some(rest) = stem.and_then(|s| s.strip_prefix("Kubatlas-")) else {
            continue;
        };
        let (part, platform) = match rest.strip_prefix("lab-") {
            Some(platform) => ("lab", platform),
            None => ("kubatlas", rest),
        };
        files.push(File {
            part: part.into(),
            platform: platform.into(),
            sha256: sum_of(&path)?,
            size: fs::metadata(&path)?.len(),
            name,
        });
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    let release = Release {
        version: VERSION.into(),
        files,
    };
    let text = serde_json::to_string_pretty(&release)?;
    fs::write(folder.join("latest.json"), &text)?;
    let key = std::env::var("KUBATLAS_RELEASE_KEY").unwrap_or_default();
    let key: Option<[u8; 32]> = bytes(&key).and_then(|k| k.try_into().ok());
    let key = key.map(|key| SigningKey::from_bytes(&key));
    if signed {
        // Installed copies would refuse what is not signed with the other half.
        let ours = key.as_ref().map(|k| hex(k.verifying_key().to_bytes()));
        if ours.as_deref() != Some(PUBLIC_KEY.trim()) {
            return Err("KUBATLAS_RELEASE_KEY is missing or does not belong to release.pub".into());
        }
    }
    if let Some(key) = key {
        let signature = key.sign(text.as_bytes());
        fs::write(folder.join("latest.json.sig"), hex(signature.to_bytes()))?;
        println!("signed");
    }
    println!("{text}");
    Ok(())
}
