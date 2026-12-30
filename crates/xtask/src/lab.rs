//! Everything a lab is made of, in one folder. A program that carries it downloads nothing.
//!
//! What is fetched is compared with the checksums of those who made it.

use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;

use kubatlas_lab::{K3S, Supply};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Outcome;

pub const UBUNTU: &str = "https://cloud-images.ubuntu.com/releases/noble/release-20261213";
const REGISTRY: &str = "https://registry-1.docker.io/v2";
/// The same images at Google, for the days when Docker Hub says "too many requests".
const MIRROR: &str = "https://mirror.gcr.io/v2";
/// What the finished tasks start.
const IMAGES: [(&str, &str); 1] = [("library/busybox", "1.37")];

pub fn curl(args: &[&str]) -> Outcome<Vec<u8>> {
    let out = Command::new("curl")
        .args(["-fsSL", "--retry", "5", "--retry-all-errors"])
        .args(args)
        .output()?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "{}: {}",
            args.last().unwrap_or(&""),
            String::from_utf8_lossy(&out.stderr)
        )
        .into())
    }
}

pub fn read(url: &str) -> Outcome<String> {
    Ok(String::from_utf8(curl(&[url])?)?)
}

fn hex(sum: impl AsRef<[u8]>) -> String {
    sum.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn sum_of_file(path: &Path) -> Outcome<String> {
    let mut sum = Sha256::new();
    let (mut file, mut part) = (fs::File::open(path)?, vec![0; 1 << 20]);
    loop {
        match file.read(&mut part)? {
            0 => break,
            n => sum.update(&part[..n]),
        }
    }
    Ok(hex(sum.finalize()))
}

/// Fetches a file unless it is there and right already.
fn fetch(url: &str, to: &Path, wanted: &str) -> Outcome {
    if to.exists() && sum_of_file(to)? == wanted {
        return Ok(());
    }
    println!("{url}");
    curl(&["-o", &to.to_string_lossy(), url])?;
    let found = sum_of_file(to)?;
    if found == wanted {
        Ok(())
    } else {
        fs::remove_file(to)?;
        Err(format!("{url}: the checksum is {found} and not {wanted}").into())
    }
}

/// The checksum of a file in a list as `sha256sum` writes it.
fn listed(list: &str, file: &str) -> Outcome<String> {
    list.lines()
        .filter_map(|line| line.split_once(' '))
        .find(|(_, name)| name.trim_start_matches([' ', '*']) == file)
        .map(|(sum, _)| sum.to_owned())
        .ok_or_else(|| format!("no checksum for {file}").into())
}

/// Where the images come from, and the pass for it.
struct Registry {
    address: &'static str,
    pass: Option<String>,
}

impl Registry {
    fn get(&self, path: &str, kinds: &str) -> Outcome<Vec<u8>> {
        let mut args = vec!["-H", kinds];
        if let Some(pass) = &self.pass {
            args.extend(["-H", pass]);
        }
        let url = format!("{}/{path}", self.address);
        args.push(&url);
        curl(&args)
    }

    fn docker_hub(name: &str) -> Outcome<Self> {
        let auth = read(&format!(
            "https://auth.docker.io/token?service=registry.docker.io&scope=repository:{name}:pull"
        ))?;
        let auth: Value = serde_json::from_str(&auth)?;
        Ok(Self {
            address: REGISTRY,
            pass: Some(format!("Authorization: Bearer {}", text(&auth, "token")?)),
        })
    }
}

/// The entry of an image for one processor.
fn build(from: &Registry, name: &str, tag: &str, arch: &str) -> Outcome<Value> {
    let kinds = "Accept: application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.list.v2+json";
    let all = from.get(&format!("{name}/manifests/{tag}"), kinds)?;
    let all: Value = serde_json::from_slice(&all)?;
    all["manifests"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|m| m["platform"]["architecture"] == arch && m["platform"]["os"] == "linux")
        .cloned()
        .ok_or_else(|| format!("{name} has no build for {arch}").into())
}

/// An image, and the registry that gave it: Docker Hub, or else the mirror.
fn found(name: &str, tag: &str, arch: &str) -> Outcome<(Registry, Value)> {
    let ask = |from: Registry| build(&from, name, tag, arch).map(|entry| (from, entry));
    Registry::docker_hub(name).and_then(ask).or_else(|e| {
        println!("{e}now from {MIRROR}");
        ask(Registry {
            address: MIRROR,
            pass: None,
        })
    })
}

/// Something of a registry by its digest, which is also its checksum.
fn blob(from: &Registry, path: &str, digest: &str) -> Outcome<Vec<u8>> {
    let kinds = "Accept: application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.v2+json";
    let bytes = from.get(&format!("{path}/{digest}"), kinds)?;
    if format!("sha256:{}", hex(Sha256::digest(&bytes))) == digest {
        Ok(bytes)
    } else {
        Err(format!("{path}: damaged").into())
    }
}

fn text<'a>(value: &'a Value, key: &str) -> Outcome<&'a str> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("no {key} in {value}").into())
}

/// The images of the tasks as one archive in the layout of the OCI.
fn images(to: &Path, arch: &str) -> Outcome {
    let mut tar = tar::Builder::new(fs::File::create(to)?);
    let mut add = |name: &str, bytes: &[u8]| -> Outcome {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        tar.append_data(&mut header, name, bytes)?;
        Ok(())
    };
    let mut index = Vec::new();
    for (name, tag) in IMAGES {
        println!("{name}:{tag}");
        let (from, mut entry) = found(name, tag, arch)?;
        let mut put =
            |digest: &str, bytes: &[u8]| add(&format!("blobs/{}", digest.replace(':', "/")), bytes);
        let digest = text(&entry, "digest")?.to_owned();
        let manifest = blob(&from, &format!("{name}/manifests"), &digest)?;
        put(&digest, &manifest)?;
        let manifest: Value = serde_json::from_slice(&manifest)?;
        let layers = manifest["layers"].as_array().into_iter().flatten();
        for part in std::iter::once(&manifest["config"]).chain(layers) {
            let digest = text(part, "digest")?;
            put(digest, &blob(&from, &format!("{name}/blobs"), digest)?)?;
        }
        // By this name Kubernetes looks for it.
        entry["annotations"] = json!({
            "io.containerd.image.name": format!("docker.io/{name}:{tag}"),
            "org.opencontainers.image.ref.name": tag,
        });
        index.push(entry);
    }
    let index = json!({
        "schemaVersion": 2,
        "mediaType": "application/vnd.oci.image.index.v1+json",
        "manifests": index,
    });
    add("index.json", index.to_string().as_bytes())?;
    add("oci-layout", br#"{"imageLayoutVersion":"1.0.0"}"#)?;
    tar.into_inner()?.sync_all()?;
    Ok(())
}

pub fn make(folder: &Path, only: Option<&str>) -> Outcome {
    let (arch, k3s) = match std::env::consts::ARCH {
        "aarch64" => ("arm64", "k3s-arm64"),
        "x86_64" => ("amd64", "k3s"),
        other => return Err(format!("no lab for {other}").into()),
    };
    fs::create_dir_all(folder)?;
    let from = format!(
        "https://github.com/k3s-io/k3s/releases/download/{}",
        K3S.replace('+', "%2B")
    );
    let sums = read(&format!("{from}/sha256sum-{arch}.txt"))?;
    let system = format!("k3s-airgap-images-{arch}.tar.zst");
    for (file, name) in [(k3s, Supply::K3S), (&system, Supply::SYSTEM)] {
        let url = format!("{from}/{file}");
        fetch(&url, &folder.join(name), &listed(&sums, file)?)?;
    }
    images(&folder.join(Supply::TASKS), arch)?;
    let mut names = vec![Supply::K3S, Supply::SYSTEM, Supply::TASKS];
    if only != Some("cluster") {
        let file = format!("ubuntu-24.04-server-cloudimg-{arch}.img");
        let sums = read(&format!("{UBUNTU}/SHA256SUMS"))?;
        let to = folder.join(Supply::UBUNTU);
        fetch(&format!("{UBUNTU}/{file}"), &to, &listed(&sums, &file)?)?;
        names.push(Supply::UBUNTU);
        let [mac, windows] = Supply::INSTALLERS;
        let installer = match std::env::consts::OS {
            "macos" => Some(mac),
            "windows" => Some(windows),
            // On Linux it is one command of the system.
            _ => None,
        };
        if let Some((name, file, sum)) = installer {
            fetch(
                &format!("{}/{file}", Supply::MULTIPASS),
                &folder.join(name),
                sum,
            )?;
            names.push(name);
        }
    }
    let mut list = String::new();
    for name in names {
        list += &format!("{}  {name}\n", sum_of_file(&folder.join(name))?);
    }
    fs::write(folder.join(Supply::VERSION), K3S)?;
    // Last: a folder without it does not count.
    fs::write(folder.join(Supply::SUMS), list)?;
    println!("done: {}", folder.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checksum_is_found_by_the_whole_name() {
        let list = "aa *ubuntu.img.xz\nbb *ubuntu.img\ncc  k3s\n";
        assert_eq!(listed(list, "ubuntu.img").unwrap(), "bb");
        assert_eq!(listed(list, "k3s").unwrap(), "cc");
        assert!(listed(list, "ubuntu").is_err());
    }

    #[test]
    #[ignore = "asks the internet"]
    fn the_mirror_has_the_same_images() {
        for (name, tag) in IMAGES {
            let mirror = Registry {
                address: MIRROR,
                pass: None,
            };
            let hub = Registry::docker_hub(name).expect("Docker Hub");
            for arch in ["amd64", "arm64"] {
                let [a, b] = [&hub, &mirror].map(|from| build(from, name, tag, arch).expect(arch));
                assert_eq!(a["digest"], b["digest"], "{name} {arch}");
                let digest = text(&b, "digest").expect("a digest");
                blob(&mirror, &format!("{name}/manifests"), digest).expect("the manifest");
            }
        }
    }
}
