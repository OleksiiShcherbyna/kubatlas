//! People, processes and services, and how a lesson sets up its machine.

use crate::model::{Kind, Linux, Process, State, Unit, bytes, last};
use crate::shell::{Note, Out};
use crate::tools::{Flags, operand};

/// Where the files of services lie.
pub(crate) const UNITS: &str = "/etc/systemd/system";

/// What a unit file says after `key=`.
pub(crate) fn setting<'a>(file: &'a str, key: &str) -> Option<&'a str> {
    let mut lines = file.lines().filter_map(|l| l.trim().split_once('='));
    lines.find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim())
}

impl Linux {
    /// A machine as a lesson wants it. Lines that begin with `@` say what no command could:
    ///
    /// * `@file path text…` with `\n` for a new line, `@big path 2G`, `@age path 40`
    /// * `@process name user cpu [port=80] [holds=/path] [stubborn]`
    /// * `@disk 10G`, `@rights`
    /// * `@store /dev/sdb1 500G [ready]` is a disk that is not mounted
    /// * `@package name version`, `@packed name path text…`, `@installed name`, `@newer name version`
    /// * `@dns name address`, `@page address text…`, `@machine address name`, `@on address line`
    /// * `@night`: whatever is to happen at night happens
    ///
    /// # Errors
    /// The line that went wrong, and what it said.
    pub fn begin<'a>(lines: impl IntoIterator<Item = &'a str>) -> Result<Self, String> {
        let mut all = Self::default();
        all.meanwhile(lines)?;
        Ok(all)
    }

    /// The same for what happens between two steps.
    ///
    /// # Errors
    /// The line that went wrong, and what it said.
    pub fn meanwhile<'a>(
        &mut self,
        lines: impl IntoIterator<Item = &'a str>,
    ) -> Result<(), String> {
        for line in lines {
            if let Some(rest) = line.strip_prefix('@') {
                self.set(rest).ok_or_else(|| line.to_owned())?;
            } else {
                let said = self.run(line);
                if !said.ok {
                    return Err(format!("{line}: {}", said.lines.join(" ")));
                }
            }
        }
        self.printed.clear();
        self.before = None;
        Ok(())
    }

    fn set(&mut self, line: &str) -> Option<()> {
        let mut words = line.split(' ');
        match words.next()? {
            "file" => {
                let path = self.path(words.next()?);
                let text = words.collect::<Vec<_>>().join(" ").replace("\\n", "\n");
                let folder = crate::model::above(&path).to_owned();
                if !self.nodes.contains_key(&folder) {
                    let me = std::mem::replace(&mut self.me, "root".into());
                    let made = self.run(&format!("mkdir -p {folder}")).ok;
                    self.me = me;
                    made.then_some(())?;
                }
                let theirs = path.starts_with(&format!("{}/", self.home()));
                let me = self.me.clone();
                if !theirs {
                    self.me = "root".into();
                }
                self.lay(&path, Kind::File(text + "\n"));
                self.me = me;
            }
            "big" => {
                let path = self.path(words.next()?);
                let size = bytes(words.next()?)?;
                self.nodes.get_mut(&path)?.bulk = size;
            }
            "age" => {
                let path = self.path(words.next()?);
                let days = words.next()?.parse().ok()?;
                self.nodes.get_mut(&path)?.age = days;
            }
            "process" => {
                let (name, user) = (words.next()?.to_owned(), words.next()?.to_owned());
                let cpu = words.next()?.parse().ok()?;
                let pid = self.spawn(&name, &user, cpu);
                let one = self.processes.iter_mut().find(|p| p.pid == pid)?;
                for word in words {
                    if let Some(port) = word.strip_prefix("port=") {
                        one.port = Some(port.parse().ok()?);
                    } else if let Some(path) = word.strip_prefix("holds=") {
                        one.holds = Some(path.to_owned());
                    } else if word == "stubborn" {
                        one.stubborn = true;
                    } else {
                        return None;
                    }
                }
            }
            "disk" => self.disk = Some(bytes(words.next()?)?),
            "rights" => self.rights = true,
            what => return self.set_more(what, words),
        }
        Some(())
    }

    fn spawn(&mut self, name: &str, user: &str, cpu: u32) -> u32 {
        self.next += 11;
        self.processes.push(Process {
            pid: self.next,
            name: name.to_owned(),
            user: user.to_owned(),
            cpu,
            state: if cpu > 0 { State::Runs } else { State::Sleeps },
            port: None,
            holds: None,
            stubborn: false,
            unit: None,
        });
        self.next
    }

    /// Runs the rest as root. The arrows of the line were already opened as me.
    pub(crate) fn sudo(&mut self, words: &[String], given: Option<String>, behind: bool) -> Out {
        let (who, words) = match words {
            [flag, who, rest @ ..] if flag == "-u" => (who.as_str(), rest),
            _ => ("root", words),
        };
        let groups = self.users.get(&self.me);
        if self.me != "root" && !groups.is_some_and(|g| g.iter().any(|n| n == "sudo")) {
            let what = format!("{} is not in the sudoers file.", self.me);
            return Out::fail(what, Some(Note::NeedsRoot));
        }
        if !self.users.contains_key(who) {
            return Out::fail(format!("sudo: unknown user {who}"), None);
        }
        if words.first().is_some_and(|w| w == "cd") {
            return Out::fail("sudo: cd: command not found", None);
        }
        if words.is_empty() {
            return Out::fail("usage: sudo command", None);
        }
        let me = std::mem::replace(&mut self.me, who.to_owned());
        let host = self.host.clone();
        let out = self.call(words, given, behind);
        // `su` inside of it changes who sits here for good, and `ssh` leads to another computer.
        if !matches!(out.note, Some(Note::Became(_))) && self.host == host {
            self.me = me;
        }
        out
    }

    pub(crate) fn work(&mut self, name: &str, words: &[String], behind: bool) -> Option<Out> {
        let out = match name {
            "whoami" => Ok(Out::say(format!("{}\n", self.me))),
            "id" | "groups" => self.id(name, words),
            "su" => self.su(words),
            "exit" => Ok(self.exit()),
            "useradd" | "groupadd" | "usermod" => self.people(name, words),
            "ps" => Ok(self.ps()),
            "kill" | "pkill" => self.kill(name, words),
            "sleep" => {
                if behind {
                    let me = self.me.clone();
                    self.spawn("sleep", &me, 0);
                    Ok(Out::note(Note::Started("sleep".into())))
                } else {
                    Ok(Out::default())
                }
            }
            "ss" => Ok(self.ss()),
            "lsof" => Ok(self.lsof()),
            "systemctl" => self.systemctl(words),
            "journalctl" => self.journal(words),
            "true" => Ok(Out::default()),
            "false" => Ok(Out {
                bad: true,
                ..Out::default()
            }),
            _ => return None,
        };
        Some(out.unwrap_or_else(|out| out))
    }

    fn id(&self, name: &str, words: &[String]) -> Result<Out, Out> {
        let who = words.first().unwrap_or(&self.me);
        let Some(groups) = self.users.get(who) else {
            return Err(Out::fail(format!("'{who}': no such user"), None));
        };
        Ok(Out::say(if name == "groups" {
            format!("{}\n", groups.join(" "))
        } else {
            let own = groups.first().map_or("", String::as_str);
            format!("user={who} group={own} groups={}\n", groups.join(","))
        }))
    }

    fn su(&mut self, words: &[String]) -> Result<Out, Out> {
        let who = words
            .iter()
            .find(|w| *w != "-")
            .map_or("root", String::as_str);
        if !self.users.contains_key(who) {
            return Err(Out::fail(format!("user {who} does not exist"), None));
        }
        if self.me != "root" {
            return Err(Out::fail("Authentication failure", Some(Note::NeedsRoot)));
        }
        who.clone_into(&mut self.me);
        if words.iter().any(|w| w == "-") && self.nodes.contains_key(&self.home()) {
            self.at = self.home();
        }
        Ok(Out::note(Note::Became(who.to_owned())))
    }

    /// Back to the one who has logged in.
    fn exit(&mut self) -> Out {
        if self.me == self.login {
            return self.leave();
        }
        self.me.clone_from(&self.login);
        Out::note(Note::Became(self.me.clone()))
    }

    fn people(&mut self, name: &str, words: &[String]) -> Result<Out, Out> {
        let flags = match name {
            "useradd" => Flags::of(words, "m", "Gs")?,
            "usermod" => Flags::of(words, "a", "G")?,
            _ => Flags::of(words, "", "")?,
        };
        let who = flags.rest.first().ok_or_else(operand)?.clone();
        if self.me != "root" {
            return Err(Out::fail("Permission denied.", Some(Note::NeedsRoot)));
        }
        let more: Vec<String> = flags
            .get('G')
            .map_or_else(Vec::new, |g| g.split(',').map(str::to_owned).collect());
        if let Some(none) = more.iter().find(|g| !self.groups.contains(*g)) {
            return Err(Out::fail(format!("group '{none}' does not exist"), None));
        }
        match name {
            "groupadd" => {
                if !self.groups.insert(who.clone()) {
                    return Err(Out::fail(format!("group '{who}' already exists"), None));
                }
            }
            "useradd" => {
                if self.users.contains_key(&who) {
                    return Err(Out::fail(format!("user '{who}' already exists"), None));
                }
                self.groups.insert(who.clone());
                let mut groups = vec![who.clone()];
                groups.extend(more);
                self.users.insert(who.clone(), groups);
                if flags.has('m') {
                    let me = std::mem::replace(&mut self.me, who.clone());
                    self.lay(&format!("/home/{who}"), Kind::Folder);
                    self.me = me;
                }
            }
            _ => {
                let Some(groups) = self.users.get_mut(&who) else {
                    return Err(Out::fail(format!("user '{who}' does not exist"), None));
                };
                // Without `-a` the old groups are gone.
                if !flags.has('a') {
                    groups.truncate(1);
                }
                for one in more {
                    if !groups.contains(&one) {
                        groups.push(one);
                    }
                }
            }
        }
        Ok(Out::note(Note::Person(who)))
    }

    fn ps(&self) -> Out {
        let mut out = String::from("USER       PID %CPU STAT COMMAND\n");
        for p in &self.processes {
            let (user, pid, cpu, state) = (&p.user, p.pid, p.cpu, p.state.letter());
            out.push_str(&format!(
                "{user:<8} {pid:>5} {cpu:>4} {state:<4} {}\n",
                p.name
            ));
        }
        Out::say(out)
    }

    fn kill(&mut self, name: &str, words: &[String]) -> Result<Out, Out> {
        let mut signal = "TERM".to_owned();
        let mut whom = Vec::new();
        for word in words {
            match word.strip_prefix('-') {
                Some("f" | "x") if name == "pkill" => {}
                Some(sign) => signal = sign.trim_start_matches("SIG").to_owned(),
                None => whom.push(word.as_str()),
            }
        }
        if whom.is_empty() {
            return Err(operand());
        }
        let mut note = None;
        for word in whom {
            let hits = self.processes.iter();
            let hits: Vec<u32> = if name == "pkill" {
                hits.filter(|p| p.name.contains(word))
                    .map(|p| p.pid)
                    .collect()
            } else {
                hits.filter(|p| Ok(p.pid) == word.parse())
                    .map(|p| p.pid)
                    .collect()
            };
            if hits.is_empty() {
                let bad = Out {
                    bad: true,
                    ..Out::default()
                };
                return Err(if name == "pkill" {
                    bad
                } else {
                    Out::fail(
                        format!("({word}) - No such process"),
                        Some(Note::Missing(word.to_owned())),
                    )
                });
            }
            for pid in hits {
                note = Some(self.signal(pid, &signal)?);
            }
        }
        Ok(Out {
            note,
            ..Out::default()
        })
    }

    fn signal(&mut self, pid: u32, signal: &str) -> Result<Note, Out> {
        let Some(at) = self.processes.iter().position(|p| p.pid == pid) else {
            return Err(Out::fail(format!("({pid}) - No such process"), None));
        };
        let me = self.me.clone();
        let one = &mut self.processes[at];
        let name = one.name.clone();
        if me != "root" && one.user != me {
            let what = format!("({pid}) - Operation not permitted");
            return Err(Out::fail(what, Some(Note::NeedsRoot)));
        }
        match signal {
            "STOP" | "19" => one.state = State::Stopped,
            "CONT" | "18" => {
                one.state = if one.cpu > 0 {
                    State::Runs
                } else {
                    State::Sleeps
                };
                return Ok(Note::Started(name));
            }
            "TERM" | "15" | "INT" | "2" if one.stubborn => return Ok(Note::Stubborn(name)),
            "TERM" | "15" | "INT" | "2" | "KILL" | "9" => {
                let unit = one.unit.clone();
                self.processes.remove(at);
                if let Some(unit) = unit {
                    return Ok(self.fell(&unit, signal));
                }
                return Ok(Note::Ended(name));
            }
            _ => {
                let what = format!("{signal}: invalid signal specification");
                return Err(Out::fail(what, Some(Note::Unknown(signal.to_owned()))));
            }
        }
        Ok(Note::Paused(name))
    }

    /// A service has lost its process.
    fn fell(&mut self, name: &str, signal: &str) -> Note {
        let hard = matches!(signal, "KILL" | "9");
        let Some(unit) = self.units.get_mut(name) else {
            return Note::Ended(name.to_owned());
        };
        unit.log
            .push(format!("{name}.service: Main process exited"));
        let again = match setting(&unit.read, "Restart") {
            Some("always") => true,
            Some("on-failure") => hard,
            _ => false,
        };
        if again {
            unit.log
                .push(format!("{name}.service: Scheduled restart job"));
            if self.launch(name).is_ok() {
                return Note::Again(name.to_owned());
            }
        } else {
            unit.failed = hard;
        }
        Note::Ended(name.to_owned())
    }

    fn ss(&self) -> Out {
        let mut out = String::from("State  Local Address:Port Process\n");
        for p in &self.processes {
            if let Some(port) = p.port {
                // Whose process it is, only its owner and root may see.
                let who = if self.me == "root" || p.user == self.me {
                    format!("{},pid={}", p.name, p.pid)
                } else {
                    String::new()
                };
                out.push_str(format!("LISTEN 0.0.0.0:{port} {who}").trim_end());
                out.push('\n');
            }
        }
        Out::say(out)
    }

    fn lsof(&self) -> Out {
        let mut out = String::from("COMMAND PID USER SIZE NAME\n");
        for p in &self.processes {
            let Some(held) = &p.holds else { continue };
            let (size, name) = match held.strip_prefix("deleted:") {
                Some(size) => (size.parse().unwrap_or(0), "(deleted)"),
                None => (self.weight(held), held.as_str()),
            };
            let size = crate::model::human(size);
            out.push_str(&format!("{} {} {} {size} {name}\n", p.name, p.pid, p.user));
        }
        Out::say(out)
    }

    /// The process a service has, if it runs.
    #[must_use]
    pub fn of_unit(&self, name: &str) -> Option<&Process> {
        self.processes
            .iter()
            .find(|p| p.unit.as_deref() == Some(name))
    }

    fn unit_file(&self, name: &str) -> Option<String> {
        match &self.nodes.get(&format!("{UNITS}/{name}.service"))?.kind {
            Kind::File(text) => Some(text.clone()),
            _ => None,
        }
    }

    /// Whether the file of a service has changed since systemd read it.
    #[must_use]
    pub fn stale(&self, name: &str) -> bool {
        let read = self.units.get(name).map(|u| u.read.as_str());
        read.is_some() && self.unit_file(name).as_deref() != read
    }

    /// Starts the program of a service, or says why it could not.
    fn launch(&mut self, name: &str) -> Result<(), Note> {
        let file = self
            .units
            .get(name)
            .map(|u| u.read.clone())
            .unwrap_or_default();
        let line = setting(&file, "ExecStart").unwrap_or_default().to_owned();
        let mut words = line.split_whitespace();
        let program = words.next().unwrap_or_default().to_owned();
        let port = words.skip_while(|w| *w != "--port").nth(1);
        let port = port.and_then(|p| p.parse::<u16>().ok());
        let user = setting(&file, "User").unwrap_or("root").to_owned();
        let node = self.node(&program);
        let trouble = if node.is_none() {
            Some((
                format!("Unable to locate executable '{program}': No such file or directory"),
                None,
            ))
        } else if node.is_some_and(|n| n.mode & 0o111 == 0 || n.is_folder()) {
            Some((
                format!("Failed at step EXEC spawning {program}: Permission denied"),
                None,
            ))
        } else if !self.users.contains_key(&user) {
            Some((
                format!("Failed to determine user credentials: {user}: No such process"),
                None,
            ))
        } else {
            port.filter(|p| self.processes.iter().any(|o| o.port == Some(*p)))
                .map(|p| (format!("bind 0.0.0.0:{p}: Address already in use"), Some(p)))
        };
        if let Some((words, taken)) = trouble {
            if let Some(unit) = self.units.get_mut(name) {
                unit.failed = true;
                unit.log.push(words);
                unit.log
                    .push(format!("{name}.service: Failed with result 'exit-code'."));
            }
            return Err(taken.map_or(Note::Failed(name.to_owned()), Note::Taken));
        }
        if setting(&file, "Type") == Some("oneshot") {
            return self.once(name, &program, &user);
        }
        let pid = self.spawn(last(&program), &user, 0);
        if let Some(one) = self.processes.iter_mut().find(|p| p.pid == pid) {
            one.port = port;
            one.unit = Some(name.to_owned());
        }
        if let Some(unit) = self.units.get_mut(name) {
            unit.failed = false;
            unit.log.push(format!("Started {name}.service."));
        }
        Ok(())
    }

    fn halt(&mut self, name: &str) {
        let ran = self.of_unit(name).is_some();
        self.processes.retain(|p| p.unit.as_deref() != Some(name));
        if let Some(unit) = self.units.get_mut(name) {
            unit.failed = false;
            if ran {
                unit.log.push(format!("Stopped {name}.service."));
            }
        }
    }

    fn systemctl(&mut self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "N", "")?;
        let Some((verb, names)) = flags.rest.split_first() else {
            return Err(operand());
        };
        let looks = matches!(
            verb.as_str(),
            "status" | "is-active" | "is-enabled" | "cat" | "list-timers"
        );
        if !looks && self.me != "root" {
            return Err(Out::fail(
                "Interactive authentication required.",
                Some(Note::NeedsRoot),
            ));
        }
        if verb == "daemon-reload" {
            let names: Vec<String> = self.units.keys().cloned().collect();
            for name in names {
                match self.unit_file(&name) {
                    Some(file) => {
                        if let Some(unit) = self.units.get_mut(&name) {
                            unit.read = file;
                        }
                    }
                    None if self.of_unit(&name).is_none() => {
                        self.units.remove(&name);
                    }
                    None => {}
                }
            }
            return Ok(Out::default());
        }
        if verb == "list-timers" {
            return Ok(self.list_timers());
        }
        let name = names.first().ok_or_else(operand)?;
        if let Some(name) = name.strip_suffix(".timer") {
            return self.timer(verb, name, flags.has('N'));
        }
        let name = name.trim_end_matches(".service").to_owned();
        if !self.units.contains_key(&name) {
            let Some(read) = self.unit_file(&name) else {
                let what = format!("Unit {name}.service could not be found.");
                return Err(Out::fail(what, Some(Note::Missing(name))));
            };
            self.units.insert(
                name.clone(),
                Unit {
                    read,
                    ..Unit::default()
                },
            );
        }
        let stale = self.stale(&name);
        let runs = self.of_unit(&name).map(|p| p.pid);
        let unit = self.units.get(&name).cloned().unwrap_or_default();
        let state = match runs {
            Some(_) => "active (running)",
            None if unit.failed => "failed (Result: exit-code)",
            None => "inactive (dead)",
        };
        let bare = state.split(' ').next().unwrap_or_default();
        let enabled = if unit.enabled { "enabled" } else { "disabled" };
        let answer = |out: String, bad: bool| Out {
            bad,
            ..Out::say(out)
        };
        let mut out = match verb.as_str() {
            "status" => {
                let pid = runs.map_or(String::new(), |p| format!("   Main PID: {p}\n"));
                let tail = unit.log.len().saturating_sub(4);
                let log: String = unit.log[tail..].iter().map(|l| format!("{l}\n")).collect();
                let out = format!(
                    "{name}.service\n     Loaded: loaded ({UNITS}/{name}.service; {enabled})\n     Active: {state}\n{pid}{log}"
                );
                return Ok(answer(out, runs.is_none()));
            }
            "is-active" => return Ok(answer(format!("{bare}\n"), runs.is_none())),
            "is-enabled" => return Ok(answer(format!("{enabled}\n"), !unit.enabled)),
            "cat" => return Ok(Out::say(unit.read)),
            "start" | "restart" => self.begin_unit(&name, verb == "restart"),
            "stop" => {
                self.halt(&name);
                Out::note(Note::Ended(name.clone()))
            }
            "enable" | "disable" => {
                let on = verb == "enable";
                if on && setting(&unit.read, "WantedBy").is_none() {
                    let what = "The unit files have no installation config (WantedBy=).";
                    return Err(Out::fail(what, Some(Note::Failed(name))));
                }
                if let Some(unit) = self.units.get_mut(&name) {
                    unit.enabled = on;
                }
                match (flags.has('N'), on) {
                    (true, true) => self.begin_unit(&name, false),
                    (true, false) => {
                        self.halt(&name);
                        Out::note(Note::Ended(name.clone()))
                    }
                    (false, true) => Out::note(Note::Enabled(name.clone())),
                    (false, false) => Out::default(),
                }
            }
            _ => {
                let what = format!("Unknown command verb '{verb}'.");
                return Err(Out::fail(what, Some(Note::Unknown(verb.clone()))));
            }
        };
        if stale {
            let what = format!(
                "Warning: The unit file of {name}.service changed on disk. Run 'systemctl daemon-reload'.\n"
            );
            out.err.insert_str(0, &what);
            out.note = Some(Note::NotRead(name));
        }
        Ok(out)
    }

    fn begin_unit(&mut self, name: &str, again: bool) -> Out {
        if again {
            self.halt(name);
        } else if self.of_unit(name).is_some() {
            return Out::default();
        }
        match self.launch(name) {
            Ok(()) if self.of_unit(name).is_none() => Out::note(Note::Done(name.to_owned())),
            Ok(()) => Out::note(Note::Started(name.to_owned())),
            Err(note) => Out::fail(
                format!("Job for {name}.service failed. See 'journalctl -u {name}'."),
                Some(note),
            ),
        }
    }

    fn journal(&self, words: &[String]) -> Result<Out, Out> {
        let flags = Flags::of(words, "efx", "un")?;
        let name = flags.get('u').map(|u| u.trim_end_matches(".service"));
        if self.me != "root"
            && !self
                .users
                .get(&self.me)
                .is_some_and(|g| g.iter().any(|n| n == "sudo"))
        {
            return Err(Out::fail(
                "No journal files were opened due to insufficient permissions.",
                Some(Note::NeedsRoot),
            ));
        }
        let units = self
            .units
            .iter()
            .filter(|(n, _)| name.is_none_or(|u| u == *n));
        let lines: Vec<&String> = units.flat_map(|(_, u)| &u.log).collect();
        let most = flags
            .get('n')
            .and_then(|n| n.parse().ok())
            .unwrap_or(usize::MAX);
        let tail = lines.len().saturating_sub(most);
        Ok(Out::say(if lines.is_empty() {
            "-- No entries --\n".to_owned()
        } else {
            lines[tail..].iter().map(|l| format!("{l}\n")).collect()
        }))
    }
}
