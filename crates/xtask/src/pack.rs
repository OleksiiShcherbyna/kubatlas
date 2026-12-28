//! The file people download, made from a finished `cargo build --release`.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;

use crate::Outcome;

const VERSION: &str = env!("CARGO_PKG_VERSION");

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

/// `Kubatlas.app` in a disk image.
fn mac(root: &Path, dist: &Path) -> Outcome {
    let stage = dist.join("image");
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    let app = stage.join("Kubatlas.app");
    let (programs, resources) = (app.join("Contents/MacOS"), app.join("Contents/Resources"));
    fs::create_dir_all(&programs)?;
    fs::create_dir_all(&resources)?;
    fs::copy(
        root.join("target/release/kubatlas"),
        programs.join("kubatlas"),
    )?;
    fs::copy(
        root.join("assets/kubatlas.icns"),
        resources.join("kubatlas.icns"),
    )?;
    for file in ["LICENSE", "NOTICE"] {
        fs::copy(root.join(file), resources.join(file))?;
    }
    fs::write(app.join("Contents/Info.plist"), info_plist())?;
    // Signed for no one: without any signature Apple silicon refuses to start it.
    call(
        "codesign",
        &["--force", "--sign", "-", &app.to_string_lossy()],
    )?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("/Applications", stage.join("Applications"))?;
    let image = dist.join(format!(
        "Kubatlas-{VERSION}-macos-{}.dmg",
        std::env::consts::ARCH
    ));
    call(
        "hdiutil",
        &[
            "create",
            "-quiet",
            "-ov",
            "-volname",
            "Kubatlas",
            "-format",
            "UDZO",
            "-srcfolder",
            &stage.to_string_lossy(),
            &image.to_string_lossy(),
        ],
    )
}

fn windows(root: &Path, dist: &Path) -> Outcome {
    let file = fs::File::create(dist.join(format!("Kubatlas-{VERSION}-windows-x86_64.zip")))?;
    let mut zip = zip::ZipWriter::new(file);
    for path in [
        "target/release/kubatlas.exe",
        "target/release/kubatlas-cli.exe",
        "LICENSE",
        "NOTICE",
    ] {
        let name = path.rsplit('/').next().unwrap_or(path);
        zip.start_file(name, zip::write::SimpleFileOptions::default())?;
        zip.write_all(&fs::read(root.join(path))?)?;
    }
    zip.finish()?;
    Ok(())
}

fn linux(root: &Path, dist: &Path) -> Outcome {
    let name = format!("Kubatlas-{VERSION}-linux-x86_64.tar.gz");
    let file = fs::File::create(dist.join(name))?;
    let packed = flate2::write::GzEncoder::new(file, flate2::Compression::best());
    let mut tar = tar::Builder::new(packed);
    for (path, name) in [
        ("target/release/kubatlas", "kubatlas"),
        ("target/release/kubatlas-cli", "kubatlas-cli"),
        ("packaging/kubatlas.desktop", "kubatlas.desktop"),
        ("assets/icon-256.png", "kubatlas.png"),
        ("LICENSE", "LICENSE"),
        ("NOTICE", "NOTICE"),
    ] {
        tar.append_path_with_name(root.join(path), format!("Kubatlas-{VERSION}/{name}"))?;
    }
    tar.into_inner()?.finish()?;
    Ok(())
}

pub fn make(root: &Path) -> Outcome {
    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    match std::env::consts::OS {
        "macos" => mac(root, &dist),
        "windows" => windows(root, &dist),
        _ => linux(root, &dist),
    }?;
    println!("done: {}", dist.display());
    Ok(())
}
