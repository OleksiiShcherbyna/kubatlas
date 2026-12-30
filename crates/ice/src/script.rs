//! Scripts: files with commands, and the number each of them leaves behind.

use crate::model::{Kind, Linux, Strict, last};
use crate::shell::{Note, Out};

/// Where a shell looks for a program that is called by its bare name.
const PLACES: [&str; 3] = ["/usr/local/bin", "/usr/bin", "/usr/sbin"];

impl Linux {
    /// A file that is called as a program, if that is meant.
    pub(crate) fn runs(&mut self, name: &str, words: &[String]) -> Option<Out> {
        if matches!(name, "bash" | "sh") {
            return Some(self.bash(words));
        }
        let path = if name.contains('/') {
            self.path(name)
        } else {
            // The list of cron is shorter, and that is why scripts fail there.
            let places = &PLACES[usize::from(self.cron)..];
            let mut paths = places.iter().map(|p| format!("{p}/{name}"));
            paths.find(|p| self.nodes.contains_key(p))?
        };
        let real = self.real(&path);
        let Some(node) = self.nodes.get(&real) else {
            // `/usr/sbin/logrotate` and its like are known without a file.
            if PLACES.iter().any(|p| path.starts_with(p)) || path.starts_with("/bin/") {
                return None;
            }
            let what = format!("bash: {name}: No such file or directory");
            let out = Out::fail(what, Some(Note::Missing(name.to_owned())));
            return Some(Out { code: 127, ..out });
        };
        if node.is_folder() {
            let out = Out::fail(
                format!("bash: {name}: Is a directory"),
                Some(Note::Folder(name.to_owned())),
            );
            return Some(Out { code: 126, ..out });
        }
        if node.mode & 0o111 == 0 || !self.may(node, 1) || !self.way_to(&real) {
            let out = Out::fail(
                format!("bash: {name}: Permission denied"),
                Some(Note::Denied(real, 8)),
            );
            return Some(Out { code: 126, ..out });
        }
        Some(match &node.kind {
            Kind::File(text) if text.starts_with("#!") => {
                let text = text.clone();
                self.script(&text, words, Strict::default())
            }
            // What is not a script is a program, and does its work without a word.
            _ => Out::default(),
        })
    }

    fn bash(&mut self, words: &[String]) -> Out {
        let mut strict = Strict::default();
        let mut words = words;
        while let [flag, rest @ ..] = words {
            match flag.as_str() {
                "-e" => strict.stop = true,
                "-u" => strict.unset = true,
                "-eu" | "-ue" => (strict.stop, strict.unset) = (true, true),
                "-c" => {
                    let line = rest.first().cloned().unwrap_or_default();
                    return self.script(&line, rest.get(1..).unwrap_or_default(), strict);
                }
                _ => break,
            }
            words = rest;
        }
        let Some((file, rest)) = words.split_first() else {
            return Out::default();
        };
        match self.read(&self.path(file)) {
            Ok(text) => self.script(&text, rest, strict),
            Err(mut out) => {
                out.err.insert_str(0, "bash: ");
                Out { code: 127, ..out }
            }
        }
    }

    /// Runs the lines one after the other. It has its own variables and its own place.
    pub(crate) fn script(&mut self, text: &str, words: &[String], strict: Strict) -> Out {
        if self.deep > 5 {
            return Out::fail("bash: too many scripts inside each other", None);
        }
        let mut vars = std::mem::take(&mut self.vars);
        let outside = vars.clone();
        for (nth, word) in words.iter().enumerate() {
            vars.insert((nth + 1).to_string(), word.clone());
        }
        self.vars = vars;
        let strict = std::mem::replace(&mut self.strict, strict);
        let at = self.at.clone();
        self.deep += 1;
        let mut out = Out::default();
        let mut code = 0;
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(how) = line.strip_prefix("set -") {
                let letters = how.split(' ').next().unwrap_or_default();
                self.strict.stop |= letters.contains('e');
                self.strict.unset |= letters.contains('u');
                self.strict.pipe |= how.contains("pipefail");
                continue;
            }
            if let Some(number) = line.strip_prefix("exit") {
                code = number.trim().parse().unwrap_or(code);
                break;
            }
            let said = self.run(line);
            for line in said.lines {
                out.out.push_str(&line);
                out.out.push('\n');
            }
            code = if said.ok { 0 } else { self.code };
            let unbound = out.out.ends_with("unbound variable\n");
            if !said.ok && (self.strict.stop || unbound) {
                break;
            }
        }
        self.deep -= 1;
        (self.at, self.vars, self.strict) = (at, outside, strict);
        out.bad = code != 0;
        out.code = code;
        out.note = Some(Note::Code(code));
        out
    }

    /// A service that does its work and ends. What it says goes into the journal.
    pub(crate) fn once(&mut self, name: &str, program: &str, user: &str) -> Result<(), Note> {
        let me = std::mem::replace(&mut self.me, user.to_owned());
        let out = self.runs(program, &[]).unwrap_or_default();
        self.me = me;
        if let Some(unit) = self.units.get_mut(name) {
            let who = last(program);
            unit.log.push(format!("Starting {name}.service..."));
            let lines = out.out.lines().chain(out.err.lines());
            unit.log.extend(lines.map(|l| format!("{who}: {l}")));
            unit.failed = out.bad;
            unit.log.push(if out.bad {
                format!("{name}.service: Failed with result 'exit-code'.")
            } else {
                format!("Finished {name}.service.")
            });
        }
        if out.bad {
            Err(Note::Failed(name.to_owned()))
        } else {
            Ok(())
        }
    }
}
