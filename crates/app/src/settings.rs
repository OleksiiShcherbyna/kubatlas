//! The page with the settings.

use iced::widget::{column, container, row, toggler};
use iced::{Center, Fill};
use kubatlas_content::Language;
use kubatlas_lab::Condition;
use kubatlas_store::Closing;

use crate::app::{App, Care, LabState, Message, Stock, Sure, Update};
use crate::bench::keys;
use crate::icon::{Icon, icon};
use crate::smooth::{self, meter};
use crate::theme::{self, BODY, GAP, Look, NEAR, ROOM, SMALL, TIGHT, TITLE, WIDE};
use crate::view::{
    MARGIN, View, loud, name_of, page, press, rule, section, segments, small, strong, tabs, text,
};

/// Where the source is.
const HOME: &str = "https://github.com/Pitchfork-us/kubatlas";

impl App {
    pub fn settings(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let names = [w.look, w.lab, w.program];
        let names = names
            .into_iter()
            .enumerate()
            .map(|(i, name)| (name, Message::SettingsTab(i)));
        let head = column![
            loud(w.settings, TITLE),
            column![tabs(c, Some(self.settings_tab), names), rule(c)]
        ]
        .spacing(ROOM);
        let part = match self.settings_tab {
            0 => column(self.look_settings()).spacing(WIDE),
            1 => column(self.lab_settings()).spacing(WIDE),
            _ => column![
                column(self.version_settings()).spacing(WIDE),
                self.section(w.key_names, self.key_settings()),
                self.section(w.carry, self.carry_settings()),
                self.section(w.own_tasks, self.own_settings()),
                self.section(w.practice, self.practice_settings()),
            ]
            .spacing(MARGIN),
        };
        page(
            c,
            760.0,
            column![head, self.soft(c.ground, part)].spacing(WIDE),
        )
    }

    /// The shortcuts, each with its keys.
    fn key_settings(&self) -> Vec<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let enter = if cfg!(target_os = "macos") {
            "↑ ↓ Return"
        } else {
            "↑ ↓ Enter"
        };
        [
            (w.key_check, keys('K')),
            (w.key_hint, keys('I')),
            (w.key_next, keys('N')),
            (w.key_wide, keys('E')),
            (w.key_list, enter.into()),
        ]
        .into_iter()
        .map(|(name, keys)| {
            let words = text(keys).size(SMALL).font(theme::STRONG);
            let cap = container(words)
                .padding([4, 10])
                .style(theme::field(c.raised, 6.0));
            self.line(name, "", cap)
        })
        .collect()
    }

    /// A card with one line for each setting.
    fn section<'a>(&self, name: &'a str, lines: Vec<View<'a>>) -> View<'a> {
        let c = self.colors();
        section(c, name, column(lines).spacing(20))
    }

    /// What it is on the left, and what changes it on the right.
    fn line<'a>(
        &self,
        name: impl iced::widget::text::IntoFragment<'a>,
        why: &'a str,
        control: impl Into<View<'a>>,
    ) -> View<'a> {
        let c = self.colors();
        let mut words = column![text(name).size(BODY)].spacing(TIGHT).width(Fill);
        if !why.is_empty() {
            words = words.push(small(why, c.soft));
        }
        row![words, control.into()]
            .spacing(WIDE)
            .align_y(Center)
            .into()
    }

    fn switch<'a>(&self, on: bool, message: fn(bool) -> Message) -> View<'a> {
        toggler(on)
            .size(22)
            .style(theme::toggle(self.colors()))
            .on_toggle(message)
            .into()
    }

    /// Something that cannot be undone: asked about before it is done.
    fn dangerous<'a>(&self, name: &'a str, why: &'a str, what: Sure, possible: bool) -> View<'a> {
        let (c, w) = (self.colors(), self.words());
        if self.sure == Some(what) {
            let answers = row![
                press(c, Look::Danger, w.delete, Some(Message::Do(what))),
                press(c, Look::Plain, w.cancel, Some(Message::Ask(None))),
            ];
            return self.line(name, w.really, answers.spacing(NEAR));
        }
        let ask = possible.then_some(Message::Ask(Some(what)));
        self.line(name, why, press(c, Look::Danger, w.delete, ask))
    }

    fn look_settings(&self) -> Vec<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let settings = &self.progress.settings;
        let language = Language::ALL.iter().position(|l| *l == self.language);
        let languages = Language::ALL.map(|l| (name_of(l), Message::Language(l)));
        let day = [
            (w.day, Message::Theme(false)),
            (w.night, Message::Theme(true)),
        ];
        let scales = [(90, "90%"), (100, "100%"), (115, "115%"), (130, "130%")];
        let scale = scales.iter().position(|(n, _)| *n == settings.scale);
        let scales = scales.map(|(n, name)| (name, Message::Scale(n)));
        let sizes = [(12, "12"), (14, "14"), (16, "16"), (18, "18")];
        let size = sizes.iter().position(|(n, _)| *n == settings.terminal);
        let sizes = sizes.map(|(n, name)| (name, Message::TerminalSize(n)));
        vec![
            self.line(w.language, w.language_why, segments(c, language, languages)),
            self.line(
                w.colours,
                "",
                segments(c, Some(usize::from(self.dark)), day),
            ),
            self.line(w.size, "", segments(c, scale, scales)),
            self.line(w.terminal, "", segments(c, size, sizes)),
            self.line(
                w.calm,
                w.calm_why,
                self.switch(settings.calm, Message::Calm),
            ),
        ]
    }

    fn practice_settings(&self) -> Vec<View<'_>> {
        let w = self.words();
        let any = !self.progress.tasks.is_empty() || !self.progress.exams.is_empty();
        vec![self.dangerous(w.forget, w.forget_why, Sure::ForgetProgress, any)]
    }

    /// Tasks from files.
    fn own_settings(&self) -> Vec<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let mut all = vec![
            self.line(
                w.own_open,
                w.own_open_why,
                press(c, Look::Plain, w.carry_open, Some(Message::OwnOpen)),
            ),
            self.line(
                w.own_sample,
                w.own_sample_why,
                press(c, Look::Plain, w.carry_save, Some(Message::OwnSample)),
            ),
        ];
        if let Some(task) = &self.offered {
            let answers = row![
                press(c, Look::Primary, w.own_take, Some(Message::OwnTake(true))),
                press(c, Look::Plain, w.cancel, Some(Message::OwnTake(false))),
            ];
            let line = self.line(
                task.words(self.language).title.clone(),
                w.own_trust,
                answers.spacing(NEAR),
            );
            let card = container(line)
                .padding(ROOM)
                .style(theme::field(c.raised, theme::RADIUS));
            all.push(card.into());
        }
        for task in self.library.own() {
            let answers = row![
                press(
                    c,
                    Look::Plain,
                    w.own_go,
                    Some(Message::Open(task.id.clone()))
                ),
                press(
                    c,
                    Look::Danger,
                    w.delete,
                    (!self.busy).then(|| Message::OwnDrop(task.id.clone())),
                ),
            ];
            let title = task.words(self.language).title.clone();
            all.push(self.line(title, "", answers.spacing(NEAR)));
        }
        all
    }

    /// Several computers that keep the same progress by themselves.
    pub fn share_line(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let folder = &self.progress.settings.folder;
        if folder.is_empty() {
            let pick = press(c, Look::Plain, w.share_pick, Some(Message::Share));
            return self.line(w.share, w.share_why, pick);
        }
        let state = if self.apart.is_some() {
            w.share_apart
        } else {
            w.share_on
        };
        let stop = press(c, Look::Plain, w.share_stop, Some(Message::Unshare));
        self.line(state, folder, stop)
    }

    /// To another computer, and from it.
    fn carry_settings(&self) -> Vec<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let said = |what, why| {
            if self.carried == Some(what) {
                what
            } else {
                why
            }
        };
        let any = !self.progress.is_empty();
        let out = any.then_some(Message::CarryOut);
        vec![
            self.share_line(),
            self.line(
                w.carry_out,
                said(w.carry_saved, w.carry_out_why),
                press(c, Look::Plain, w.carry_save, out),
            ),
            self.line(
                w.carry_in,
                said(w.carry_added, w.carry_in_why),
                press(c, Look::Plain, w.carry_open, Some(Message::CarryIn)),
            ),
        ]
    }

    fn lab_settings(&self) -> Vec<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let state = format!("{}: {}", w.lab, self.lab_words().1);
        let (name, message) = match self.lab_state {
            LabState::Unknown => (w.lab_look, Some(Message::LabLook)),
            LabState::Missing => (self.missing().get, Some(Message::LabInstall)),
            LabState::Absent => (w.lab_make, Some(Message::LabUp)),
            LabState::Stopped => (w.lab_start, Some(Message::LabUp)),
            LabState::Running => (w.lab_stop, Some(Message::LabStop)),
            LabState::Busy(_) => (w.lab_make, None),
            LabState::Leaving | LabState::Going => (w.lab_start, None),
        };
        let message = message.filter(|_| !self.busy && !self.installing);
        let files = if self.lab_inside() {
            w.files_here
        } else {
            w.files_away
        };
        let closing = [
            (w.close_ask, Closing::Ask),
            (w.close_stop, Closing::Stop),
            (w.close_keep, Closing::Keep),
        ];
        let chosen = self.progress.settings.closing;
        let closed = closing.iter().position(|(_, c)| *c == chosen);
        let closing = closing.map(|(name, closing)| (name, Message::Closing(closing)));
        let on = self.lab_state == LabState::Running;
        let ahead: View<'_> = match self.stock {
            Stock::There => row![
                icon(Icon::Check, c.signs[0].ink, 18.0),
                text(w.ahead_there).size(BODY).color(c.signs[0].ink)
            ]
            .spacing(NEAR)
            .align_y(Center)
            .into(),
            Stock::Coming => press(c, Look::Plain, w.ahead_coming, None),
            Stock::Unknown => {
                let get = (on && !self.busy).then_some(Message::Stock);
                press(c, Look::Plain, w.ahead_get, get)
            }
        };
        let ahead_why = if on { w.ahead_why } else { w.ahead_off };
        let there = matches!(self.lab_state, LabState::Stopped | LabState::Running);
        vec![
            small(w.lab_why, c.soft).into(),
            self.line(state, files, press(c, Look::Plain, name, message)),
            self.house_settings(),
            self.care_settings(on),
        ]
        .into_iter()
        .chain(self.memory_settings())
        .chain([
            self.line(w.closing, w.closing_why, segments(c, closed, closing)),
            self.line(w.ahead, ahead_why, ahead),
            rule(c),
            self.dangerous(
                w.delete_lab,
                w.delete_lab_why,
                Sure::DeleteLab,
                there && !self.busy,
            ),
        ])
        .collect()
    }

    /// A virtual machine or a container.
    fn house_settings(&self) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let docker = self.progress.settings.docker;
        let kinds = [
            ("Multipass", Message::InDocker(false)),
            ("Docker", Message::InDocker(true)),
        ];
        let choice = segments(c, Some(usize::from(docker)), kinds);
        self.line(w.house, w.house_why, choice)
    }

    /// What was found out about the lab, and the button for it.
    fn care_settings(&self, on: bool) -> View<'_> {
        let (c, w) = (self.colors(), self.words());
        let ask = (on && !self.busy).then_some(Message::Care);
        let name = if self.care == Care::Looking {
            w.care_looking
        } else {
            w.care_look
        };
        let why = if on { w.care_why } else { w.ahead_off };
        let line = self.line(w.care, why, press(c, Look::Plain, name, ask));
        let Care::Done(all) = &self.care else {
            return line;
        };
        let mut list = column![].spacing(NEAR);
        for (part, how) in all {
            let (which, tone, said) = match how {
                Condition::Good => (Icon::Check, c.signs[0].ink, w.care_good),
                Condition::Mended => (Icon::Check, c.signs[1].ink, w.care_mended),
                Condition::Bad => (Icon::Close, c.signs[2].ink, w.care_bad),
            };
            let (name, help) = w.part(*part);
            let mut words = column![text(name).size(BODY)].spacing(TIGHT).width(Fill);
            if *how == Condition::Bad {
                words = words.push(small(help, c.soft));
            }
            let row = row![icon(which, tone, 18.0), words, small(said, tone)];
            list = list.push(row.spacing(GAP));
        }
        let list = container(list)
            .padding(ROOM)
            .width(Fill)
            .style(theme::field(c.raised, theme::RADIUS));
        column![line, list].spacing(GAP).into()
    }

    fn memory_settings(&self) -> Option<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let now = self.memory?;
        let sizes = [(3, "3"), (4, "4"), (6, "6"), (8, "8")];
        let here = sizes.iter().position(|(n, _)| *n == now);
        let sizes = sizes.map(|(n, name)| (name, Message::GiveMemory(n)));
        Some(self.line(w.memory, w.memory_why, segments(c, here, sizes)))
    }

    fn version_settings(&self) -> Vec<View<'_>> {
        let (c, w) = (self.colors(), self.words());
        let name = strong(concat!("Kubatlas ", env!("CARGO_PKG_VERSION")), BODY);
        let source = smooth::press(c, Look::Link, text("GitHub").size(SMALL))
            .padding(0)
            .on_press(Message::Link(HOME.into()));
        let mut said = column![row![name, source].spacing(GAP).align_y(Center)]
            .spacing(TIGHT)
            .width(Fill);
        let look = || press(c, Look::Plain, w.look_update, Some(Message::UpdateLook));
        let note = |words: String| small(words, c.soft);
        let button = match &self.updates {
            _ if kubatlas_update::installed().is_none() => {
                said = said.push(note(w.from_source.into()));
                None
            }
            Update::Unknown => Some(look()),
            Update::Looking => {
                said = said.push(smooth::running(c.raised, c.hue.bar, 4.0));
                Some(press(c, Look::Plain, w.looking, None))
            }
            Update::Latest => {
                said = said.push(note(w.latest.into()));
                Some(look())
            }
            Update::Found(release) => {
                said = said.push(note(format!("{} {}", w.there_is, release.version)));
                Some(press(
                    c,
                    Look::Primary,
                    w.get_update,
                    Some(Message::UpdateGet),
                ))
            }
            Update::Coming(share) => {
                said = said
                    .push(note(w.coming.into()))
                    .push(meter(*share, c.raised, c.hue.bar, 6.0));
                None
            }
            Update::Ready => {
                said = said.push(note(w.update_ready.into()));
                Some(press(
                    c,
                    Look::Primary,
                    w.restart_now,
                    Some(Message::Restart),
                ))
            }
            Update::Failed(why) => {
                said = said.push(note(format!("{} {why}", w.update_failed)));
                Some(look())
            }
        };
        let mut version = row![said].spacing(WIDE).align_y(Center);
        if let Some(button) = button {
            version = version.push(button);
        }
        let auto = self.switch(!self.progress.settings.quiet, |on| Message::Quiet(!on));
        vec![
            version.into(),
            self.line(w.auto_update, w.auto_update_why, auto),
        ]
    }
}
