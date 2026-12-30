//! What a hand can do: the commands for a thing that is pressed, and for one that is carried onto
//! another.

use crate::model::{Kind, Linux, Spot, State, above, last};

/// A word that a shell would take apart gets quotes.
fn quoted(word: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "/._-~+=:,%@".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else {
        format!("'{word}'")
    }
}

impl Linux {
    /// Everything that can be pressed.
    #[must_use]
    pub fn spots(&self) -> Vec<Spot> {
        let mut all = vec![Spot::Me];
        for (path, node) in &self.nodes {
            all.push(if node.is_folder() {
                Spot::Folder(path.clone())
            } else {
                Spot::File(path.clone())
            });
        }
        all.extend(self.processes.iter().map(|p| Spot::Process(p.pid)));
        all.extend(self.services().into_iter().map(Spot::Unit));
        all.extend(self.hosts.keys().cloned().map(Spot::Host));
        if self.outer.is_some() {
            all.push(Spot::Host(String::new()));
        }
        if self.disk.is_some() {
            all.push(Spot::Disk);
        }
        all
    }

    /// The names of all services, also of those systemd has not read yet.
    #[must_use]
    pub fn services(&self) -> Vec<String> {
        let files = self.nodes.keys();
        let files = files.filter_map(|p| p.strip_prefix("/etc/systemd/system/"));
        let files = files.filter_map(|n| n.strip_suffix(".service"));
        let mut all: Vec<String> = files.map(str::to_owned).collect();
        all.extend(self.units.keys().cloned());
        all.sort();
        all.dedup();
        all
    }

    /// `sudo ` where the folder of a path does not let me write.
    fn by_root(&self, path: &str) -> &'static str {
        if self.room_for(path).is_ok() {
            ""
        } else {
            "sudo "
        }
    }

    fn as_owner(&self, path: &str) -> &'static str {
        let mine = self.nodes.get(path).is_some_and(|n| n.owner == self.me);
        if mine || self.me == "root" {
            ""
        } else {
            "sudo "
        }
    }

    fn root(&self) -> &'static str {
        if self.me == "root" { "" } else { "sudo " }
    }

    /// The commands for a thing. Names of what is still to be made come from the goal.
    #[must_use]
    pub fn offers(&self, what: &Spot, goal: &Self) -> Vec<String> {
        let mut all = Vec::new();
        // Everything that is pressed would go into the editor.
        if self.editor.is_some() {
            return all;
        }
        match what {
            Spot::Me => {
                all.extend(["pwd".into(), "ls -la".into(), "id".into()]);
                if self.at != "/" {
                    all.push("cd ..".into());
                }
                if self.at != self.home() {
                    all.push("cd ~".into());
                }
                if self.me != self.login || self.outer.is_some() {
                    all.push("exit".into());
                } else if goal.me == "root" {
                    all.push("sudo su -".into());
                }
            }
            Spot::Folder(path) => self.for_folder(path, goal, &mut all),
            Spot::File(path) => self.for_file(path, goal, &mut all),
            Spot::Process(pid) => {
                let Some(one) = self.processes.iter().find(|p| p.pid == *pid) else {
                    return all;
                };
                let sudo = if one.user == self.me { "" } else { self.root() };
                all.push("ps aux".into());
                all.push(format!("{sudo}kill {pid}"));
                all.push(if one.state == State::Stopped {
                    format!("{sudo}kill -CONT {pid}")
                } else {
                    format!("{sudo}kill -STOP {pid}")
                });
                all.push(format!("{sudo}kill -9 {pid}"));
            }
            Spot::Unit(name) => {
                let sudo = self.root();
                all.push(format!("systemctl status {name}"));
                all.push(format!("journalctl -u {name}"));
                if self.stale(name) {
                    all.push(format!("{sudo}systemctl daemon-reload"));
                }
                if self.of_unit(name).is_some() {
                    all.push(format!("{sudo}systemctl restart {name}"));
                    all.push(format!("{sudo}systemctl stop {name}"));
                } else {
                    all.push(format!("{sudo}systemctl start {name}"));
                }
                let on = self.units.get(name).is_some_and(|u| u.enabled);
                let verb = if on { "disable" } else { "enable" };
                all.push(format!("{sudo}systemctl {verb} {name}"));
                if self.strikes(name).is_some() {
                    let on = self.timers.get(name).is_some_and(|t| t.enabled);
                    let verb = if on { "disable" } else { "enable" };
                    all.push(format!("{sudo}systemctl {verb} --now {name}.timer"));
                }
            }
            // The one without an address is the computer I came from.
            Spot::Host(address) if address.is_empty() => all.push("exit".into()),
            Spot::Host(address) => {
                let name = self.names_of(address).into_iter().next();
                let name = name.unwrap_or_else(|| address.clone());
                all.push(format!("ping -c 1 {name}"));
                let host = self.hosts.get(address);
                if host.is_some_and(|h| !h.page.is_empty()) {
                    all.push(format!("curl http://{name}"));
                }
                if host.is_some_and(|h| h.inner.is_some()) {
                    all.push(format!("ssh-copy-id {}@{name}", self.me));
                    all.push(format!("ssh {}@{name}", self.me));
                }
            }
            Spot::Disk => {
                all.extend(["df -h".into(), "sudo du -sh /*".into()]);
                if self.processes.iter().any(|p| p.holds.is_some()) {
                    all.push("sudo lsof".into());
                }
            }
        }
        all
    }

    fn for_folder(&self, path: &str, goal: &Self, all: &mut Vec<String>) {
        let word = self.word(path);
        if path != self.at {
            all.push(format!("cd {}", quoted(&word)));
        }
        all.push(if path == self.at {
            "ls -l".into()
        } else {
            format!("ls -l {}", quoted(&word))
        });
        // What the goal has here and this machine has not.
        for (new, node) in goal
            .inside(path)
            .filter(|(p, _)| !self.nodes.contains_key(*p))
        {
            let (sudo, name) = (self.by_root(new), quoted(&self.word(new)));
            let same = |of: &Kind| {
                let one = self
                    .nodes
                    .iter()
                    .find(|(_, n)| n.kind == *of && n.size() > 0);
                one.map(|(p, _)| (p, goal.nodes.contains_key(p)))
            };
            all.push(match &node.kind {
                Kind::Folder => format!("{sudo}mkdir {name}"),
                Kind::Link(to) => format!("{sudo}ln -s {} {name}", quoted(to)),
                Kind::Pack(_) => {
                    let names = self.inside(path).map(|(p, _)| last(p)).collect::<Vec<_>>();
                    match names.iter().find(|n| last(new).starts_with(**n)) {
                        Some(one) => format!("{sudo}tar -czf {name} {one}"),
                        None => continue,
                    }
                }
                Kind::File(text) => match same(&node.kind) {
                    Some((from, true)) => format!("{sudo}cp {} {name}", quoted(&self.word(from))),
                    Some((from, false)) => format!("{sudo}mv {} {name}", quoted(&self.word(from))),
                    None if text.is_empty() => format!("{sudo}touch {name}"),
                    None if text.lines().count() == 1 && sudo.is_empty() => {
                        format!("echo {} > {name}", quoted(text.trim_end()))
                    }
                    None => continue,
                },
                Kind::Disk { .. } => continue,
            });
        }
        if self.rights {
            self.for_rights(path, goal, all);
        }
        if self.disk.is_some() {
            all.push(format!("{}du -sh {}", self.root(), quoted(&word)));
        }
        let wanted = goal.mounts.get(path);
        if let Some(mount) = wanted.filter(|_| !self.mounts.contains_key(path)) {
            let disk = &mount.disk;
            all.push(format!("{}mount {disk} {}", self.root(), quoted(&word)));
        }
        if self.mounts.contains_key(path) {
            all.push(format!("findmnt {path}"));
            all.push(format!("{}umount {}", self.root(), quoted(&word)));
            return;
        }
        let home = path == "/" || path == self.home() || crate::model::within(&self.at, path);
        if !home {
            let empty = self.inside(path).next().is_none();
            let how = if empty { "rmdir" } else { "rm -r" };
            all.push(format!("{}{how} {}", self.by_root(path), quoted(&word)));
        }
    }

    fn for_file(&self, path: &str, goal: &Self, all: &mut Vec<String>) {
        let Some(node) = self.nodes.get(path) else {
            return;
        };
        let name = quoted(&self.word(path));
        let sudo = if self.way_to(path) && self.may(node, 4) {
            ""
        } else {
            self.root()
        };
        match &node.kind {
            Kind::Disk { ready, .. } => {
                all.push("lsblk".into());
                all.push("lsblk -f".into());
                match self.hangs(path) {
                    Some(at) => all.push(format!("{}umount {at}", self.root())),
                    None if !ready => all.push(format!("{}mkfs.ext4 {name}", self.root())),
                    None => {}
                }
                return;
            }
            Kind::File(text) if text.starts_with("#!") => {
                all.push(format!("{sudo}cat {name}"));
                if node.mode & 0o111 == 0 {
                    all.push(format!("{}chmod +x {name}", self.as_owner(path)));
                }
                let whole = if name.starts_with('/') {
                    name.clone()
                } else {
                    format!("./{name}")
                };
                all.push(whole);
            }
            Kind::Pack(_) => {
                all.push(format!("{sudo}tar -tf {name}"));
                all.push(format!("{sudo}tar -xzf {name}"));
            }
            Kind::Link(_) => {
                all.push(format!("readlink {name}"));
                all.push(format!("cat {name}"));
            }
            _ => {
                all.push(format!("{sudo}cat {name}"));
                let many = match &node.kind {
                    Kind::File(text) => text.lines().count(),
                    _ => 0,
                };
                if many > 5 {
                    all.push(format!("{sudo}head -n 3 {name}"));
                    all.push(format!("{sudo}tail -n 3 {name}"));
                    all.push(format!("{sudo}wc -l {name}"));
                }
            }
        }
        // One line more in the goal.
        if let (Kind::File(now), Some(Kind::File(then))) =
            (&node.kind, goal.nodes.get(path).map(|n| &n.kind))
            && let Some(more) = then
                .strip_prefix(now.as_str())
                .filter(|m| m.lines().count() == 1)
        {
            let more = quoted(more.trim_end());
            all.push(if self.may(node, 2) {
                format!("echo {more} >> {name}")
            } else {
                format!("echo {more} | sudo tee -a {name}")
            });
        }
        if self.rights {
            self.for_rights(path, goal, all);
        }
        all.push(format!("{}cp {name} {name}.bak", self.by_root(path)));
        all.push(format!("{}rm {name}", self.by_root(path)));
    }

    /// The rights as the goal has them.
    fn for_rights(&self, path: &str, goal: &Self, all: &mut Vec<String>) {
        let (Some(now), Some(then)) = (self.nodes.get(path), goal.nodes.get(path)) else {
            return;
        };
        let name = quoted(&self.word(path));
        if now.mode != then.mode {
            all.push(format!(
                "{}chmod {:o} {name}",
                self.as_owner(path),
                then.mode
            ));
        }
        if (&now.owner, &now.group) != (&then.owner, &then.group) {
            let (owner, group) = (&then.owner, &then.group);
            all.push(format!("{}chown {owner}:{group} {name}", self.root()));
        }
    }

    /// The commands that need no thing to point at.
    #[must_use]
    pub fn at_hand(&self, goal: &Self) -> Vec<String> {
        if let Some(e) = &self.editor {
            let keys: &[&str] = match (e.nano, e.writes) {
                _ if e.asks => &["Y", "N"],
                (true, _) => &["^O", "^X", "^K"],
                (_, true) => &["Esc"],
                _ => &["i", "dd", "u", ":wq", ":q!"],
            };
            return keys.iter().map(|k| (*k).to_owned()).collect();
        }
        let mut all: Vec<String> = vec!["ls -l".into(), "pwd".into()];
        let sudo = self.root();
        for group in goal.groups.iter().filter(|g| !self.groups.contains(*g)) {
            if !goal.users.contains_key(group) {
                all.push(format!("{sudo}groupadd {group}"));
            }
        }
        for (name, groups) in &goal.users {
            match self.users.get(name) {
                None => all.push(format!("{sudo}useradd -m {name}")),
                Some(now) => {
                    let more = groups.iter().filter(|g| !now.contains(g));
                    let more = more.filter(|g| self.groups.contains(*g));
                    all.extend(more.map(|g| format!("{sudo}usermod -aG {g} {name}")));
                }
            }
        }
        if !self.processes.is_empty() {
            all.push("ps aux".into());
        }
        if self.processes.iter().any(|p| p.port.is_some()) {
            all.push(format!("{sudo}ss -ltnp"));
        }
        if self.disk.is_some() || !self.mounts.is_empty() {
            all.push("df -h".into());
        }
        if !self.packages.is_empty() {
            all.push(format!("{sudo}apt update"));
            all.push("apt list --upgradable".into());
        }
        for (name, one) in &self.packages {
            let then = goal.packages.get(name).and_then(|p| p.installed.as_ref());
            match (&one.installed, then) {
                (None, Some(_)) => all.push(format!("{sudo}apt install {name}")),
                (Some(_), None) => all.push(format!("{sudo}apt remove {name}")),
                (now, then) if now.as_ref() != then => all.push(format!("{sudo}apt upgrade")),
                _ => {}
            }
        }
        if self
            .nodes
            .contains_key(&format!("/var/spool/cron/crontabs/{}", self.me))
        {
            all.push("crontab -l".into());
        }
        if !self.timers.is_empty() {
            all.push("systemctl list-timers".into());
        }
        if self.outer.is_some() {
            all.push("exit".into());
        }
        all
    }

    /// The command for letting one thing go on another.
    #[must_use]
    pub fn carried(&self, what: &Spot, onto: &Spot) -> Option<String> {
        if self.editor.is_some() {
            return None;
        }
        let there = |address: &String| {
            let host = self.hosts.get(address)?;
            host.inner.as_ref()?;
            let name = self.names_of(address).into_iter().next();
            Some(name.unwrap_or_else(|| address.clone()))
        };
        match (what, onto) {
            (Spot::Me, Spot::Host(to)) if to.is_empty() => Some("exit".into()),
            (Spot::Me, Spot::Host(to)) => Some(format!("ssh {}@{}", self.me, there(to)?)),
            (Spot::File(path), Spot::Host(to)) => {
                let (name, to) = (quoted(&self.word(path)), there(to)?);
                Some(format!("scp {name} {}@{to}:", self.me))
            }
            // A disk carried to a folder is mounted there.
            (Spot::File(disk), Spot::Folder(to))
                if matches!(
                    self.nodes.get(disk).map(|n| &n.kind),
                    Some(Kind::Disk { .. })
                ) =>
            {
                let free = !self.mounts.contains_key(to) && !disk.starts_with(to.as_str());
                let (root, to) = (self.root(), quoted(&self.word(to)));
                free.then(|| format!("{root}mount {disk} {to}"))
            }
            (Spot::Me, Spot::Folder(to)) if *to != self.at => {
                Some(format!("cd {}", quoted(&self.word(to))))
            }
            // A file brought to the penguin, or the penguin to a file.
            (Spot::File(path), Spot::Me) | (Spot::Me, Spot::File(path)) => {
                Some(format!("cat {}", quoted(&self.word(path))))
            }
            (Spot::File(from) | Spot::Folder(from), Spot::Folder(to))
                if above(from) != to && !crate::model::within(to, from) && from != "/" =>
            {
                let sudo = if self.by_root(from).is_empty() {
                    self.by_root(&format!("{}/x", to.trim_end_matches('/')))
                } else {
                    self.root()
                };
                let to = quoted(&self.word(to));
                let to = if to.starts_with('.') {
                    to
                } else {
                    format!("{to}/")
                };
                Some(format!("{sudo}mv {} {to}", quoted(&self.word(from))))
            }
            _ => None,
        }
    }
}
