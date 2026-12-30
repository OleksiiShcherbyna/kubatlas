//! What a machine needs day after day: disks, packages, timers, cron and the rotation of logs.

use crate::line::fits;
use crate::model::{Kind, Linux, Mount, Node, Package, Timer, bytes, human, last, within};
use crate::shell::{Note, Out};
use crate::tools::{Flags, joined, operand};
use crate::work::{UNITS, setting};

const CRONTABS: &str = "/var/spool/cron/crontabs";

/// A line of the table of mounts: what, and where.
fn entries(text: &str) -> Vec<(String, String, bool)> {
    let lines = text.lines().filter(|l| !l.trim_start().starts_with('#'));
    let lines = lines.map(|l| l.split_whitespace().collect::<Vec<_>>());
    lines
        .filter(|w| w.len() >= 4)
        .map(|w| (w[0].to_owned(), w[1].to_owned(), w[3].contains("nofail")))
        .collect()
}

/// The hour and minute of a timer or a line of cron, for the clock on the picture.
fn clock(when: &str) -> String {
    let time = when.split_whitespace().last().unwrap_or_default();
    match when {
        "daily" => "00:00".into(),
        _ => time.chars().take(5).collect(),
    }
}

fn needs_root() -> Out {
    Out::fail("Permission denied", Some(Note::NeedsRoot))
}

impl Linux {
    /// The lines with `@` that belong to this part.
    pub(crate) fn set_more<'a>(
        &mut self,
        what: &str,
        mut words: impl Iterator<Item = &'a str>,
    ) -> Option<()> {
        if what == "night" {
            self.night();
            return Some(());
        }
        let name = words.next()?.to_owned();
        match what {
            "store" => {
                let size = bytes(words.next()?)?;
                let me = std::mem::replace(&mut self.me, "root".into());
                if !self.nodes.contains_key("/dev") {
                    self.lay("/dev", Kind::Folder);
                }
                let kind = Kind::Disk {
                    size,
                    ready: words.next().is_some(),
                    inside: Default::default(),
                };
                self.lay(&name, kind);
                self.me = me;
            }
            "package" => {
                let version = words.next()?.to_owned();
                let one = Package {
                    version,
                    ..Package::default()
                };
                self.packages.insert(name, one);
            }
            "packed" => {
                let path = words.next()?.to_owned();
                let text = words.collect::<Vec<_>>().join(" ").replace("\\n", "\n");
                self.packages
                    .get_mut(&name)?
                    .files
                    .insert(path, text + "\n");
            }
            "installed" => {
                let one = self.packages.get_mut(&name)?;
                one.known = Some(one.version.clone());
                let me = std::mem::replace(&mut self.me, "root".into());
                self.unpack(&name);
                self.me = me;
            }
            "newer" => words
                .next()?
                .clone_into(&mut self.packages.get_mut(&name)?.version),
            "dns" => {
                self.dns.insert(name, words.next()?.to_owned());
            }
            "page" => self.host_at(&name).page = words.collect::<Vec<_>>().join(" "),
            "machine" => {
                let host = words.next()?.to_owned();
                // Its files have numbers of their own.
                let there = Self {
                    host,
                    made: 5000,
                    next: 700,
                    ..Self::default()
                };
                self.host_at(&name).inner = Some(Box::new(there));
            }
            "on" => {
                let line = words.collect::<Vec<_>>().join(" ");
                let there = self.host_at(&name).inner.as_mut()?;
                there.meanwhile([line.as_str()]).ok()?;
            }
            _ => return None,
        }
        Some(())
    }

    pub(crate) fn care(&mut self, name: &str, words: &[String]) -> Option<Out> {
        let out = match name {
            "vim" | "vi" | "nano" => self.open_editor(name, words),
            "lsblk" => Ok(self.lsblk(words)),
            "findmnt" => Ok(self.findmnt(words)),
            "mount" => self.mount(words),
            "umount" => self.umount(words),
            "mkfs.ext4" => self.mkfs(words),
            "apt" | "apt-get" => self.apt(words),
            "apt-mark" => self.mark(words),
            "dpkg" => self.dpkg(words),
            "crontab" => self.crontab(words),
            "logrotate" => self.logrotate(words),
            _ => return self.net(name, words),
        };
        Some(out.unwrap_or_else(|out| out))
    }

    // Disks.

    /// The mark of a disk that never changes.
    fn uuid(node: &Node) -> String {
        format!("{:04x}-{:04x}", 0x3a1c + node.id * 7, 0x9b02 + node.id * 13)
    }

    fn disks(&self) -> impl Iterator<Item = (&String, &Node, u64, bool)> {
        self.nodes
            .iter()
            .filter_map(|(path, node)| match node.kind {
                Kind::Disk { size, ready, .. } => Some((path, node, size, ready)),
                _ => None,
            })
    }

    /// Where a disk hangs.
    #[must_use]
    pub fn hangs(&self, disk: &str) -> Option<&String> {
        let mut all = self.mounts.iter();
        all.find(|(_, m)| m.disk == disk).map(|(at, _)| at)
    }

    fn lsblk(&self, words: &[String]) -> Out {
        let long = words.iter().any(|w| w == "-f");
        let mut out = String::from(if long {
            "NAME  FSTYPE UUID       MOUNTPOINT\nsda1  ext4   11aa-22bb  /\n"
        } else {
            "NAME  SIZE TYPE MOUNTPOINT\nsda1   20G part /\n"
        });
        for (path, node, size, ready) in self.disks() {
            let (name, at) = (last(path), self.hangs(path).map_or("", String::as_str));
            let line = if long && ready {
                format!("{name}  ext4   {}  {at}", Self::uuid(node))
            } else if long {
                name.to_owned()
            } else {
                format!("{name}  {:>4} part {at}", human(size))
            };
            out.push_str(line.trim_end());
            out.push('\n');
        }
        Out::say(out)
    }

    fn findmnt(&self, words: &[String]) -> Out {
        let asked = words.iter().find(|w| w.starts_with('/'));
        let mut all = self
            .mounts
            .iter()
            .filter(|(at, _)| asked.is_none_or(|a| a == *at));
        let lines: String = all
            .by_ref()
            .map(|(at, m)| format!("{at} {} ext4\n", m.disk))
            .collect();
        Out {
            bad: lines.is_empty() && asked.is_some(),
            ..Out::say(if lines.is_empty() {
                lines
            } else {
                format!("TARGET SOURCE FSTYPE\n{lines}")
            })
        }
    }

    /// The disk of a path, or of `UUID=…`.
    fn disk_of(&self, word: &str) -> String {
        match word.strip_prefix("UUID=") {
            Some(mark) => {
                let mut all = self.disks();
                let one = all.find(|(_, n, _, _)| Self::uuid(n) == mark);
                one.map_or_else(|| word.to_owned(), |(p, ..)| p.clone())
            }
            None => self.path(word),
        }
    }

    fn table(&self) -> Vec<(String, String, bool)> {
        match self.nodes.get("/etc/fstab").map(|n| &n.kind) {
            Some(Kind::File(text)) => entries(text),
            _ => Vec::new(),
        }
    }

    fn mount(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "a", "to")?;
        if flags.rest.is_empty() && !flags.has('a') {
            let mut out = String::from("/dev/sda1 on / type ext4\n");
            for (at, m) in &self.mounts {
                out.push_str(&format!("{} on {at} type ext4\n", m.disk));
            }
            return Ok(Out::say(out));
        }
        if self.me != "root" {
            return Err(needs_root());
        }
        if flags.has('a') {
            let mut note = None;
            for (what, at, may_fail) in self.table() {
                if self.mounts.contains_key(&at) {
                    continue;
                }
                match self.hang(&what, &at) {
                    Ok(out) => note = out.note,
                    Err(_) if may_fail && !self.nodes.contains_key(&self.disk_of(&what)) => {}
                    Err(out) => return Err(out),
                }
            }
            return Ok(Out {
                note,
                ..Out::default()
            });
        }
        match flags.rest.as_slice() {
            [disk, at] => self.hang(disk, at),
            [one] => {
                // The rest of it stands in the table.
                let path = self.path(one);
                let mut all = self.table().into_iter();
                let line = all.find(|(what, at, _)| *at == path || self.disk_of(what) == path);
                let Some((what, at, _)) = line else {
                    let what = format!("{one}: can't find in /etc/fstab.");
                    return Err(Out::fail(what, None));
                };
                self.hang(&what, &at)
            }
            _ => Err(operand()),
        }
    }

    /// Hangs a disk into a folder. What lay there is covered.
    fn hang(&mut self, disk: &str, at: &str) -> Result<Out, Out> {
        let (path, at) = (self.disk_of(disk), self.real(&self.path(at)));
        if !self.nodes.get(&at).is_some_and(Node::is_folder) {
            let what = format!("{at}: mount point does not exist.");
            return Err(Out::fail(what, Some(Note::Missing(at))));
        }
        if self.mounts.contains_key(&at) || self.hangs(&path).is_some() {
            let what = format!("{at}: {disk} already mounted or mount point busy.");
            return Err(Out::fail(what, None));
        }
        let inside = match self.nodes.get_mut(&path).map(|n| &mut n.kind) {
            Some(Kind::Disk { ready: false, .. }) => {
                let what = format!("{at}: wrong fs type, bad option, bad superblock on {disk}");
                return Err(Out::fail(what, Some(Note::NoShelves(last(&path).into()))));
            }
            Some(Kind::Disk { inside, .. }) => std::mem::take(inside),
            _ => {
                let what = format!("{at}: special device {disk} does not exist.");
                return Err(Out::fail(what, Some(Note::Missing(disk.to_owned()))));
            }
        };
        let under = self.lift(&at);
        for (name, node) in inside {
            self.nodes.insert(format!("{at}{name}"), node);
        }
        self.mounts.insert(at.clone(), Mount { disk: path, under });
        Ok(Out::note(Note::Mounted(at)))
    }

    /// Takes everything out of a folder. The names begin below it.
    fn lift(&mut self, at: &str) -> std::collections::BTreeMap<String, Node> {
        let all = self.nodes.keys();
        let names: Vec<String> = all.filter(|p| *p != at && within(p, at)).cloned().collect();
        let mut out = std::collections::BTreeMap::new();
        for name in names {
            if let Some(node) = self.nodes.remove(&name) {
                out.insert(name[at.len()..].to_owned(), node);
            }
        }
        out
    }

    fn umount(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "", "")?;
        let word = flags.rest.first().ok_or_else(operand)?;
        if self.me != "root" {
            return Err(needs_root());
        }
        let path = self.path(word);
        let at = self.hangs(&path).cloned().unwrap_or(path);
        if !self.mounts.contains_key(&at) {
            return Err(Out::fail(format!("{word}: not mounted."), None));
        }
        let held = |p: &crate::Process| p.holds.as_ref().is_some_and(|h| within(h, &at));
        let deeper = self.mounts.keys().any(|k| *k != at && within(k, &at));
        if within(&self.at, &at) || deeper || self.processes.iter().any(held) {
            let what = format!("{at}: target is busy.");
            return Err(Out::fail(what, Some(Note::Busy(at))));
        }
        let all = self.lift(&at);
        if let Some(mount) = self.mounts.remove(&at) {
            if let Some(Kind::Disk { inside, .. }) =
                self.nodes.get_mut(&mount.disk).map(|n| &mut n.kind)
            {
                *inside = all;
            }
            for (name, node) in mount.under {
                self.nodes.insert(format!("{at}{name}"), node);
            }
        }
        Ok(Out::note(Note::Unmounted(at)))
    }

    fn mkfs(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "qF", "L")?;
        let word = flags.rest.first().ok_or_else(operand)?;
        if self.me != "root" {
            return Err(needs_root());
        }
        let path = self.path(word);
        if self.hangs(&path).is_some() {
            let what = format!("{word} is mounted; will not make a filesystem here!");
            return Err(Out::fail(what, Some(Note::Busy(path))));
        }
        match self.nodes.get_mut(&path).map(|n| &mut n.kind) {
            Some(Kind::Disk { ready, inside, .. }) => {
                *ready = true;
                inside.clear();
                Ok(Out {
                    note: Some(Note::Shelves(last(&path).into())),
                    ..Out::say("Creating filesystem: done\n")
                })
            }
            _ => Err(Out::fail(
                format!("The file {word} does not exist and no size was specified."),
                Some(Note::Missing(word.clone())),
            )),
        }
    }

    // Packages.

    /// Lays the files of a package out, in the version the catalogue knows.
    fn unpack(&mut self, name: &str) {
        let Some(one) = self.packages.get_mut(name) else {
            return;
        };
        one.installed.clone_from(&one.known);
        for (path, text) in one.files.clone() {
            // Settings that are there already were changed by somebody. They stay.
            if path.starts_with("/etc") && self.nodes.contains_key(&path) {
                continue;
            }
            let folder = crate::model::above(&path).to_owned();
            if !self.nodes.contains_key(&folder) {
                self.call(&["mkdir".into(), "-p".into(), folder], None, false);
            }
            self.lay(&path, Kind::File(text));
            if path.contains("bin/")
                && let Some(node) = self.nodes.get_mut(&path)
            {
                node.mode = 0o755;
            }
        }
    }

    fn newer(&self) -> Vec<String> {
        let all = self.packages.iter();
        let all = all.filter(|(_, p)| p.installed.is_some() && p.installed != p.known);
        all.map(|(n, _)| n.clone()).collect()
    }

    fn apt(&mut self, words: &[String]) -> Result<Out, Out> {
        let has = |flag: &str| words.iter().any(|w| w == flag);
        let dry = has("-s") || has("--simulate");
        let mut rest = words.iter().filter(|w| !w.starts_with('-')).cloned();
        let verb = rest.next().ok_or_else(operand)?;
        let names: Vec<String> = rest.collect();
        let known = |one: &Package| one.known.clone().unwrap_or_default();
        if verb == "list" {
            let new = has("--upgradable");
            let mut out = String::from("Listing...\n");
            for (name, one) in &self.packages {
                let Some(now) = &one.installed else { continue };
                if !new {
                    out.push_str(&format!("{name} {now} [installed]\n"));
                } else if one.installed != one.known {
                    let then = known(one);
                    out.push_str(&format!("{name} {then} [upgradable from: {now}]\n"));
                }
            }
            return Ok(Out::say(out));
        }
        if !dry && self.me != "root" {
            let what = "Could not open lock file /var/lib/dpkg/lock-frontend: Permission denied";
            return Err(Out::fail(what, Some(Note::NeedsRoot)));
        }
        let mut out = String::new();
        let mut note = None;
        match verb.as_str() {
            "update" => {
                for one in self.packages.values_mut() {
                    one.known = Some(one.version.clone());
                }
                let new = self.newer().len();
                out = format!("Reading package lists... Done\n{new} packages can be upgraded.\n");
                note = Some(Note::Catalogue);
            }
            "upgrade" | "install" => {
                let all = if verb == "upgrade" {
                    let mut all = self.newer();
                    all.retain(|n| !self.packages.get(n).is_some_and(|p| p.held));
                    all
                } else {
                    names
                };
                for name in &all {
                    let one = self.packages.get(name).filter(|p| p.known.is_some());
                    let Some(one) = one else {
                        let what = format!("E: Unable to locate package {name}");
                        return Err(Out {
                            code: 100,
                            ..Out::fail(what, Some(Note::Missing(name.clone())))
                        });
                    };
                    if one.installed == one.known {
                        out.push_str(&format!("{name} is already the newest version.\n"));
                        continue;
                    }
                    out.push_str(&if dry {
                        format!("Inst {name} ({})\n", known(one))
                    } else {
                        format!("Setting up {name} ({}) ...\n", known(one))
                    });
                    if !dry {
                        self.unpack(name);
                        note = Some(Note::Installed(name.clone()));
                    }
                }
                if out.is_empty() {
                    out = "0 upgraded, 0 newly installed, 0 to remove.\n".into();
                }
            }
            "remove" | "purge" => {
                for name in &names {
                    let Some(one) = self.packages.get_mut(name) else {
                        let what = format!("E: Unable to locate package {name}");
                        return Err(Out::fail(what, Some(Note::Missing(name.clone()))));
                    };
                    let Some(version) = one.installed.clone() else {
                        // What was removed may still have its settings here.
                        if verb == "remove" || dry {
                            let what = format!("Package '{name}' is not installed.\n");
                            out.push_str(&what);
                            continue;
                        }
                        for path in one.files.clone().into_keys() {
                            self.drop_file(&path);
                        }
                        note = Some(Note::Removed(name.clone()));
                        continue;
                    };
                    if dry {
                        out.push_str(&format!("Remv {name} [{version}]\n"));
                        continue;
                    }
                    one.installed = None;
                    let files = one.files.clone().into_keys();
                    let all = verb == "purge";
                    for path in files.filter(|p| all || !p.starts_with("/etc")) {
                        self.drop_file(&path);
                    }
                    out.push_str(&format!("Removing {name} ({version}) ...\n"));
                    note = Some(Note::Removed(name.clone()));
                }
            }
            _ => {
                let what = format!("E: Invalid operation {verb}");
                return Err(Out::fail(what, Some(Note::Unknown(format!("apt {verb}")))));
            }
        }
        Ok(Out {
            note,
            ..Out::say(out)
        })
    }

    /// A file of a package goes, and the folder it was alone in.
    fn drop_file(&mut self, path: &str) {
        self.take(path);
        let folder = crate::model::above(path).to_owned();
        if folder.matches('/').count() > 1
            && folder.starts_with("/etc")
            && self.inside(&folder).next().is_none()
        {
            self.take(&folder);
        }
    }

    fn mark(&mut self, words: &[String]) -> Result<Out, Out> {
        let [verb, names @ ..] = words else {
            return Err(operand());
        };
        if self.me != "root" {
            return Err(needs_root());
        }
        let hold = verb == "hold";
        let mut out = String::new();
        for name in names {
            let Some(one) = self.packages.get_mut(name) else {
                let what = format!("E: Can't select package '{name}'");
                return Err(Out::fail(what, Some(Note::Missing(name.clone()))));
            };
            one.held = hold;
            let word = if hold {
                "set on hold"
            } else {
                "no longer on hold"
            };
            out.push_str(&format!("{name} {word}.\n"));
        }
        Ok(Out::say(out))
    }

    fn dpkg(&self, words: &[String]) -> Result<Out, Out> {
        let Some((flag, rest)) = words.split_first() else {
            return Err(operand());
        };
        let word = rest.first();
        let mut out = String::new();
        for (name, one) in &self.packages {
            let Some(version) = &one.installed else {
                continue;
            };
            let asked = word.is_none_or(|w| w == name);
            match flag.as_str() {
                "-l" if asked => out.push_str(&format!("ii  {name} {version}\n")),
                "-L" if word == Some(name) => out.push_str(&joined(one.files.keys().cloned())),
                "-S" => {
                    let hit = one.files.keys().find(|p| Some(*p) == word);
                    if let Some(path) = hit {
                        out.push_str(&format!("{name}: {path}\n"));
                    }
                }
                _ => {}
            }
        }
        if out.is_empty() {
            let word = word.map_or("", String::as_str);
            let what = format!("no packages found matching {word}");
            return Err(Out::fail(what, Some(Note::Missing(word.to_owned()))));
        }
        Ok(Out::say(out))
    }

    // Something every night.

    /// When a timer strikes, for its clock. Nothing if there is no timer of this name.
    #[must_use]
    pub fn strikes(&self, name: &str) -> Option<String> {
        match &self.nodes.get(&format!("{UNITS}/{name}.timer"))?.kind {
            Kind::File(text) => Some(setting(text, "OnCalendar").map_or(String::new(), clock)),
            _ => None,
        }
    }

    pub(crate) fn list_timers(&self) -> Out {
        let mut out = String::from("NEXT     UNIT         ACTIVATES\n");
        for (name, _) in self.timers.iter().filter(|(_, t)| t.runs) {
            let when = self.strikes(name).unwrap_or_default();
            out.push_str(&format!("{when}:00 {name}.timer {name}.service\n"));
        }
        Out::say(out)
    }

    pub(crate) fn timer(&mut self, verb: &str, name: &str, now: bool) -> Result<Out, Out> {
        let Some(when) = self.strikes(name) else {
            let what = format!("Unit {name}.timer could not be found.");
            return Err(Out::fail(
                what,
                Some(Note::Missing(format!("{name}.timer"))),
            ));
        };
        let file = match self
            .nodes
            .get(&format!("{UNITS}/{name}.timer"))
            .map(|n| &n.kind)
        {
            Some(Kind::File(text)) => text.clone(),
            _ => String::new(),
        };
        let one: &mut Timer = self.timers.entry(name.to_owned()).or_default();
        match verb {
            "start" | "restart" => one.runs = true,
            "stop" => one.runs = false,
            "enable" if setting(&file, "WantedBy").is_none() => {
                let what = "The unit files have no installation config (WantedBy=).";
                return Err(Out::fail(what, Some(Note::Failed(format!("{name}.timer")))));
            }
            "enable" => {
                one.enabled = true;
                one.runs |= now;
            }
            "disable" => {
                one.enabled = false;
                one.runs &= !now;
            }
            "is-active" | "status" | "is-enabled" | "cat" => {
                let state = if one.runs {
                    "active (waiting)"
                } else {
                    "inactive (dead)"
                };
                let enabled = if one.enabled { "enabled" } else { "disabled" };
                let bad = !one.runs;
                return Ok(match verb {
                    "cat" => Out::say(file),
                    "is-enabled" => Out::say(format!("{enabled}\n")),
                    _ => Out {
                        bad,
                        ..Out::say(format!(
                            "{name}.timer\n     Loaded: loaded ({enabled})\n     Active: {state}\n    Trigger: {when}\n"
                        ))
                    },
                });
            }
            _ => {
                let what = format!("Unknown command verb '{verb}'.");
                return Err(Out::fail(what, Some(Note::Unknown(verb.to_owned()))));
            }
        }
        let note = one.runs.then(|| Note::Started(format!("{name}.timer")));
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    fn crontab(&mut self, words: &[String]) -> Result<Out, Out> {
        let (user, words) = match words {
            [flag, user, rest @ ..] if flag == "-u" => (user.clone(), rest),
            _ => (self.me.clone(), words),
        };
        let path = format!("{CRONTABS}/{user}");
        let word = words.first().ok_or_else(operand)?;
        let none = || Out::fail(format!("no crontab for {user}"), None);
        let text = match self.nodes.get(&path).map(|n| &n.kind) {
            Some(Kind::File(text)) => Some(text.clone()),
            _ => None,
        };
        match word.as_str() {
            "-l" => text.map(Out::say).ok_or_else(none),
            "-r" => {
                text.ok_or_else(none)?;
                self.take(&path);
                Ok(Out::note(Note::Gone(format!("crontab {user}"))))
            }
            "-e" => {
                let me = std::mem::replace(&mut self.me, "root".into());
                self.shelf_for(&path);
                let out = self.edit(path, true);
                self.me = me;
                out
            }
            _ => {
                let new = self.read(&self.path(word))?;
                for (nth, line) in new.lines().enumerate() {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    let fields: Vec<&str> = line.split_whitespace().collect();
                    let good =
                        |f: &&str| f.chars().all(|c| c.is_ascii_digit() || "*/,-".contains(c));
                    if fields.len() < 6 || !fields[..5].iter().all(good) {
                        let what = format!(
                            "\"{word}\":{}: bad minute\nerrors in crontab file, can't install.",
                            nth + 1
                        );
                        return Err(Out::fail(what, None));
                    }
                }
                let me = std::mem::replace(&mut self.me, "root".into());
                self.shelf_for(&path);
                self.lay(&path, Kind::File(new));
                self.me = me;
                Ok(Out::note(Note::Wrote(format!("crontab {user}"))))
            }
        }
    }

    fn shelf_for(&mut self, path: &str) {
        let folder = crate::model::above(path).to_owned();
        if !self.nodes.contains_key(&folder) {
            self.call(&["mkdir".into(), "-p".into(), folder], None, false);
        }
    }

    /// Timers strike and cron runs its lists, each once.
    fn night(&mut self) {
        let all = self.timers.iter().filter(|(_, t)| t.runs);
        let names: Vec<String> = all.map(|(n, _)| n.clone()).collect();
        let me = std::mem::replace(&mut self.me, "root".into());
        for name in names {
            let line = format!("systemctl start {name}.service");
            self.run(&line);
        }
        self.me = me;
        let lists = self.inside(CRONTABS);
        let lists: Vec<(String, String)> = lists
            .filter_map(|(path, node)| match &node.kind {
                Kind::File(text) => Some((last(path).to_owned(), text.clone())),
                _ => None,
            })
            .collect();
        for (user, text) in lists {
            for line in text.lines().filter(|l| !l.trim().starts_with('#')) {
                let mut rest = line.trim_start();
                for _ in 0..5 {
                    rest = rest.split_once(char::is_whitespace).map_or("", |(_, r)| r);
                    rest = rest.trim_start();
                }
                let me = std::mem::replace(&mut self.me, user.clone());
                let home = self.home();
                let at = std::mem::replace(&mut self.at, home);
                self.cron = true;
                self.run(rest);
                self.cron = false;
                (self.me, self.at) = (me, at);
            }
        }
    }

    fn logrotate(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "fdv", "s")?;
        let word = flags.rest.first().ok_or_else(operand)?;
        let text = self.read(&self.path(word))?;
        let (mut out, mut note) = (String::new(), None);
        for block in text.split('}') {
            let Some((names, rules)) = block.split_once('{') else {
                continue;
            };
            let has = |rule: &str| rules.lines().any(|l| l.trim() == rule);
            let keep = rules.lines().find_map(|l| l.trim().strip_prefix("rotate "));
            let keep: usize = keep.and_then(|n| n.trim().parse().ok()).unwrap_or(0);
            let mut logs = Vec::new();
            for name in names.split_whitespace().filter(|n| !n.starts_with('#')) {
                let pattern = self.path(name);
                let hits = self.nodes.iter().filter(|(p, n)| {
                    !n.is_folder()
                        && crate::model::above(p) == crate::model::above(&pattern)
                        && fits(last(p), last(&pattern))
                });
                let hits: Vec<String> = hits.map(|(p, _)| p.clone()).collect();
                if hits.is_empty() && !has("missingok") {
                    let what =
                        format!("error: stat of {pattern} failed: No such file or directory");
                    return Err(Out::fail(what, Some(Note::Missing(name.to_owned()))));
                }
                logs.extend(hits);
            }
            for log in logs {
                if flags.has('d') || flags.has('v') {
                    out.push_str(&format!("rotating pattern: {log} ({keep} rotations)\n"));
                }
                if !flags.has('f') || flags.has('d') {
                    if flags.has('d') {
                        out.push_str(&format!("renaming {log} to {log}.1\n"));
                    }
                    continue;
                }
                self.room_for(&log)?;
                self.turn(&log, keep, has("create"), has("copytruncate"));
                note = Some(Note::Rotated(last(&log).to_owned()));
            }
        }
        Ok(Out {
            note,
            ..Out::say(out)
        })
    }

    /// One turn: each old log goes one place on, and the oldest away.
    fn turn(&mut self, log: &str, keep: usize, create: bool, empty: bool) {
        let nth = |n: usize| format!("{log}.{n}");
        if self.nodes.contains_key(&nth(keep)) {
            self.take(&nth(keep));
        }
        for n in (1..keep).rev() {
            if let Some(node) = self.nodes.remove(&nth(n)) {
                self.nodes.insert(nth(n + 1), node);
            }
        }
        let Some(old) = self.nodes.get(log).cloned() else {
            return;
        };
        if keep == 0 {
            self.take(log);
        } else {
            self.nodes.insert(nth(1), old.clone());
            self.nodes.remove(log);
            // Whoever writes into it still has the old one in the hand.
            for one in &mut self.processes {
                if one.holds.as_deref() == Some(log) && !empty {
                    one.holds = Some(nth(1));
                }
            }
        }
        if create || empty {
            self.made += 1;
            let new = Node {
                kind: Kind::File(String::new()),
                bulk: 0,
                age: 0,
                id: self.made,
                ..old
            };
            self.nodes.insert(log.to_owned(), new);
        }
    }
}
