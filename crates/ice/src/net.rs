//! Names, addresses and other computers.

use crate::model::{Host, Kind, Linux, last};
use crate::shell::{Note, Out};
use crate::tools::{Flags, operand};

/// What `~/.ssh/config` says about a name.
struct Target {
    user: String,
    address: String,
    key: String,
}

impl Linux {
    /// The address of a name, as every program asks for it: first the small book, then the big one.
    #[must_use]
    pub fn address(&self, name: &str) -> Option<String> {
        if name.split('.').count() == 4 && name.split('.').all(|p| p.parse::<u8>().is_ok()) {
            return Some(name.to_owned());
        }
        let small = self.nodes.get("/etc/hosts").map(|n| &n.kind);
        if let Some(Kind::File(text)) = small {
            for line in text.lines().filter(|l| !l.starts_with('#')) {
                let mut words = line.split_whitespace();
                let address = words.next();
                if words.any(|w| w == name) {
                    return address.map(str::to_owned);
                }
            }
        }
        if name == "localhost" {
            return Some("127.0.0.1".into());
        }
        self.dns.get(name).cloned()
    }

    /// The names that lead to an address.
    #[must_use]
    pub fn names_of(&self, address: &str) -> Vec<String> {
        let mut all: Vec<String> = self.dns.keys().cloned().collect();
        if let Some(Kind::File(text)) = self.nodes.get("/etc/hosts").map(|n| &n.kind) {
            let lines = text.lines().filter(|l| !l.starts_with('#'));
            all.extend(lines.flat_map(|l| l.split_whitespace().skip(1).map(str::to_owned)));
        }
        all.retain(|n| self.address(n).as_deref() == Some(address));
        all.sort();
        all.dedup();
        all
    }

    pub(crate) fn net(&mut self, name: &str, words: &[String]) -> Option<Out> {
        let out = match name {
            "getent" => self.getent(words),
            "dig" => {
                let name = words.iter().find(|w| !w.starts_with(['+', '-']));
                let found = name.and_then(|n| self.dns.get(n));
                Ok(Out::say(found.map_or(String::new(), |a| format!("{a}\n"))))
            }
            "ping" => self.ping(words),
            "curl" => self.curl(words),
            "ip" => Ok(Out::say(match words.first().map(String::as_str) {
                Some("route" | "r") => {
                    "default via 10.0.0.1 dev eth0\n10.0.0.0/24 dev eth0 src 10.0.0.2\n"
                }
                _ => "1: lo\n    inet 127.0.0.1/8\n2: eth0\n    inet 10.0.0.2/24 brd 10.0.0.255\n",
            })),
            "hostname" => Ok(Out::say(if self.host.is_empty() {
                "laptop\n".to_owned()
            } else {
                format!("{}\n", self.host)
            })),
            "ssh-keygen" => self.keygen(words),
            "ssh-copy-id" => self.copy_id(words),
            "ssh" => self.ssh(words),
            "scp" => self.scp(words),
            _ => return None,
        };
        Some(out.unwrap_or_else(|out| out))
    }

    fn getent(&self, words: &[String]) -> Result<Out, Out> {
        let [_, name] = words else {
            return Err(operand());
        };
        match self.address(name) {
            Some(address) => Ok(Out::say(format!("{address:<15} {name}\n"))),
            None => Err(Out {
                bad: true,
                code: 2,
                note: Some(Note::NoName(name.clone())),
                ..Out::default()
            }),
        }
    }

    fn ping(&self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "", "cW")?;
        let name = flags.rest.first().ok_or_else(operand)?;
        let Some(address) = self.address(name) else {
            let what = format!("{name}: Name or service not known");
            return Err(Out::fail(what, Some(Note::NoName(name.clone()))));
        };
        let there = address == "127.0.0.1" || self.hosts.contains_key(&address);
        let many = if there { 1 } else { 0 };
        let loss = if there { 0 } else { 100 };
        let out = format!(
            "PING {name} ({address})\n1 packets transmitted, {many} received, {loss}% packet loss\n"
        );
        Ok(Out {
            bad: !there,
            ..Out::say(out)
        })
    }

    fn curl(&self, words: &[String]) -> Result<Out, Out> {
        let mut own: Option<(String, String)> = None;
        let mut url = None;
        let mut rest = words.iter();
        while let Some(word) = rest.next() {
            if word == "--resolve" {
                let parts: Vec<&str> = rest.next().map_or("", String::as_str).split(':').collect();
                if let [name, _, address] = parts.as_slice() {
                    own = Some(((*name).to_owned(), (*address).to_owned()));
                }
            } else if !word.starts_with('-') {
                url = Some(word);
            }
        }
        let url = url.ok_or_else(operand)?.trim_start_matches("http://");
        let place = url.split('/').next().unwrap_or_default();
        let (name, port) = place.split_once(':').unwrap_or((place, "80"));
        let own = own.filter(|(n, _)| n == name).map(|(_, a)| a);
        let Some(address) = own.or_else(|| self.address(name)) else {
            let what = format!("(6) Could not resolve host: {name}");
            return Err(Out {
                code: 6,
                ..Out::fail(what, Some(Note::NoName(name.to_owned())))
            });
        };
        let here = self.processes.iter();
        let mut here = here.filter(|_| address == "127.0.0.1");
        let page = match here.find(|p| p.port.map(|p| p.to_string()).as_deref() == Some(port)) {
            Some(one) => Some(format!("hello from {}", one.name)),
            None => self.hosts.get(&address).map(|h| h.page.clone()),
        };
        match page.filter(|p| !p.is_empty()) {
            Some(page) => Ok(Out::say(page + "\n")),
            None => Err(Out {
                code: 7,
                ..Out::fail(format!("(7) Failed to connect to {name} port {port}"), None)
            }),
        }
    }

    fn keygen(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "qy", "tNCfb")?;
        let home = format!("{}/.ssh", self.home());
        let path = match flags.get('f') {
            Some(word) => self.path(word),
            None => format!("{home}/id_ed25519"),
        };
        if flags.has('y') {
            let tag = self.secret(&path)?;
            return Ok(Out::say(format!("ssh-ed25519 {tag}\n")));
        }
        if self.nodes.contains_key(&path) {
            return Err(Out::fail(format!("{path} already exists."), None));
        }
        if path.starts_with(&home) && !self.nodes.contains_key(&home) {
            self.lay(&home, Kind::Folder);
            if let Some(node) = self.nodes.get_mut(&home) {
                node.mode = 0o700;
            }
        }
        self.room_for(&path)?;
        // The same place gives the same key, so that two ways to it can be compared.
        let sum = path.bytes().chain(self.host.bytes());
        let sum = sum.fold(7u32, |s, b| s.wrapping_mul(31).wrapping_add(u32::from(b)));
        let who = format!("{}@laptop", self.me);
        let who = flags.get('C').unwrap_or(&who);
        self.lay(&path, Kind::File(format!("secret key {sum:08x}\n")));
        if let Some(node) = self.nodes.get_mut(&path) {
            node.mode = 0o600;
        }
        let open = format!("{path}.pub");
        self.lay(&open, Kind::File(format!("ssh-ed25519 {sum:08x} {who}\n")));
        Ok(Out::note(Note::Keys(last(&path).to_owned())))
    }

    /// The mark of a secret key, if ssh is ready to use it.
    fn secret(&self, path: &str) -> Result<String, Out> {
        let text = self.read(path)?;
        if self.node(path).is_some_and(|n| n.mode & 0o077 != 0) {
            let what = format!(
                "WARNING: UNPROTECTED PRIVATE KEY FILE!\nPermissions for '{path}' are too open."
            );
            let note = Some(Note::OpenKey(last(path).to_owned()));
            return Err(Out::fail(what, note));
        }
        let mark = text.trim().strip_prefix("secret key ");
        mark.map(str::to_owned)
            .ok_or_else(|| Out::fail(format!("Load key \"{path}\": invalid format"), None))
    }

    /// Who is meant by `anna@10.0.0.5`, or by a short name out of the config.
    fn aim(&self, word: &str, key: Option<&str>) -> Result<Target, Out> {
        let (user, name) = match word.split_once('@') {
            Some((user, name)) => (Some(user.to_owned()), name),
            None => (None, word),
        };
        let mut all = Target {
            user: self.me.clone(),
            address: name.to_owned(),
            key: format!("{}/.ssh/id_ed25519", self.home()),
        };
        let config = format!("{}/.ssh/config", self.home());
        if let Some(Kind::File(text)) = self.nodes.get(&config).map(|n| &n.kind) {
            let mut mine = false;
            for line in text.lines() {
                let Some((what, value)) = line.trim().split_once(' ') else {
                    continue;
                };
                let value = value.trim();
                match what.to_lowercase().as_str() {
                    "host" => mine = value.split(' ').any(|n| n == name || n == "*"),
                    "hostname" if mine => value.clone_into(&mut all.address),
                    "user" if mine => value.clone_into(&mut all.user),
                    "identityfile" if mine => all.key = self.path(value),
                    _ => {}
                }
            }
        }
        if let Some(user) = user {
            all.user = user;
        }
        if let Some(key) = key {
            all.key = self.path(key);
        }
        all.address = self.address(&all.address).ok_or_else(|| {
            let what = format!("Could not resolve hostname {name}: Name or service not known");
            Out::fail(what, Some(Note::NoName(name.to_owned())))
        })?;
        Ok(all)
    }

    /// The other computer, if there is one at this address.
    fn beyond(&mut self, address: &str) -> Result<&mut Self, Out> {
        let host = self.hosts.get_mut(address);
        host.and_then(|h| h.inner.as_deref_mut()).ok_or_else(|| {
            let what = format!("connect to host {address} port 22: Connection refused");
            Out::fail(what, None)
        })
    }

    /// The same, if it lets me in.
    fn enter(&mut self, to: &Target) -> Result<&mut Self, Out> {
        self.beyond(&to.address)?;
        let denied = || {
            let what = format!("{}@{}: Permission denied (publickey).", to.user, to.address);
            Out::fail(what, Some(Note::NoKey(to.address.clone())))
        };
        if !self.nodes.contains_key(&to.key) {
            return Err(denied());
        }
        let mark = self.secret(&to.key)?;
        let there = self.beyond(&to.address)?;
        let locks = format!("/home/{}/.ssh/authorized_keys", to.user);
        let open = match there.nodes.get(&locks).map(|n| &n.kind) {
            Some(Kind::File(text)) => text
                .lines()
                .any(|l| l.split(' ').nth(1) == Some(mark.as_str())),
            _ => false,
        };
        if !open || !there.users.contains_key(&to.user) {
            return Err(denied());
        }
        Ok(there)
    }

    fn copy_id(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "", "ip")?;
        let key = flags.get('i').map(|k| k.trim_end_matches(".pub"));
        let to = self.aim(flags.rest.first().ok_or_else(operand)?, key)?;
        let open = format!("{}.pub", to.key);
        if !self.nodes.contains_key(&open) {
            let what = "ERROR: No identities found";
            return Err(Out::fail(what, Some(Note::Missing(self.word(&open)))));
        }
        let text = self.read(&open)?;
        let there = self.beyond(&to.address)?;
        if !there.users.contains_key(&to.user) {
            return Err(Out::fail("Permission denied (password).", None));
        }
        let me = std::mem::replace(&mut there.me, to.user.clone());
        let folder = format!("/home/{}/.ssh", to.user);
        let locks = format!("{folder}/authorized_keys");
        if !there.nodes.contains_key(&folder) {
            there.lay(&folder, Kind::Folder);
            if let Some(node) = there.nodes.get_mut(&folder) {
                node.mode = 0o700;
            }
        }
        let done = there.open(&locks, true);
        if done.is_ok() {
            if let Some(node) = there.nodes.get_mut(&locks) {
                node.mode = 0o600;
            }
            there.append(&locks, &text);
        }
        there.me = me;
        done?;
        Ok(Out {
            note: Some(Note::Keys(to.address)),
            ..Out::say("Number of key(s) added: 1\n")
        })
    }

    fn ssh(&mut self, words: &[String]) -> Result<Out, Out> {
        // What follows the name belongs to the other side.
        let mut end = 0;
        while let Some(word) = words.get(end).filter(|w| w.starts_with('-')) {
            end += if matches!(word.as_str(), "-i" | "-p" | "-F") {
                2
            } else {
                1
            };
        }
        let flags = Flags::of(words.get(..end).unwrap_or_default(), "Gv", "ipF")?;
        let name = words.get(end).ok_or_else(operand)?;
        let to = self.aim(name, flags.get('i'))?;
        if flags.has('G') {
            return Ok(Out::say(format!(
                "user {}\nhostname {}\nport 22\nidentityfile {}\n",
                to.user, to.address, to.key
            )));
        }
        let there = self.enter(&to)?;
        let (me, at) = (there.me.clone(), there.at.clone());
        there.me.clone_from(&to.user);
        there.at = there.home();
        let line = words.get(end + 1..).unwrap_or_default().join(" ");
        if !line.is_empty() {
            let said = there.run(&line);
            (there.me, there.at) = (me, at);
            return Ok(Out {
                bad: !said.ok,
                note: said.note,
                ..Out::say(
                    said.lines
                        .iter()
                        .map(|l| format!("{l}\n"))
                        .collect::<String>(),
                )
            });
        }
        there.login.clone_from(&to.user);
        let host = self.hosts.get_mut(&to.address);
        let Some(there) = host.and_then(|h| h.inner.take()) else {
            return Err(operand());
        };
        let name = there.host.clone();
        let here = std::mem::replace(self, *there);
        self.outer = Some((to.address, Box::new(here)));
        Ok(Out::note(Note::Entered(name)))
    }

    /// Back to the computer I came from.
    pub(crate) fn leave(&mut self) -> Out {
        let Some((address, here)) = self.outer.take() else {
            return Out::default();
        };
        let there = std::mem::replace(self, *here);
        if let Some(host) = self.hosts.get_mut(&address) {
            host.inner = Some(Box::new(there));
        }
        Out {
            note: Some(Note::Entered("laptop".into())),
            ..Out::say("logout\n")
        }
    }

    fn scp(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "r", "iP")?;
        let [from, to] = flags.rest.as_slice() else {
            return Err(operand());
        };
        let key = flags.get('i').map(str::to_owned);
        let (file, text, node);
        if let Some((host, path)) = from.split_once(':') {
            let target = self.aim(host, key.as_deref())?;
            let there = self.enter(&target)?;
            there.me.clone_from(&target.user);
            there.at = there.home();
            let path = there.path(path);
            (file, text) = (last(&path).to_owned(), there.read(&path)?);
            let into = self.path(to);
            let into = if self.node(&into).is_some_and(|n| n.is_folder()) {
                format!("{}/{file}", into.trim_end_matches('/'))
            } else {
                into
            };
            self.open(&into, false)?;
            self.append(&into, &text);
            return Ok(Out::note(Note::Copied(file)));
        }
        let Some((host, path)) = to.split_once(':') else {
            return Err(operand());
        };
        node = self.path(from);
        (file, text) = (last(&node).to_owned(), self.read(&node)?);
        let target = self.aim(host, key.as_deref())?;
        let there = self.enter(&target)?;
        there.me.clone_from(&target.user);
        there.at = there.home();
        let into = if path.is_empty() {
            there.home()
        } else {
            there.path(path)
        };
        let into = if there.node(&into).is_some_and(|n| n.is_folder()) {
            format!("{into}/{file}")
        } else {
            into
        };
        there.open(&into, false)?;
        there.append(&into, &text);
        Ok(Out::note(Note::Copied(file)))
    }

    pub(crate) fn host_at(&mut self, address: &str) -> &mut Host {
        self.hosts.entry(address.to_owned()).or_default()
    }
}
