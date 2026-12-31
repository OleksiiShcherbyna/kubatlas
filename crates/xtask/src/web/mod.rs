//! The page on which one can try Kubatlas in a browser: questions, lessons and the map.
//!
//! Plain files without a line of JavaScript. What an answer does is said in CSS: the picture
//! lights up, the explanation comes, right answers are counted. The practices can be read here;
//! they are checked in the program, for that takes a cluster.

mod words;

use std::fmt::Write as _;
use std::path::Path;

use kubatlas_content::scene::{Kind as SceneKind, Look, NAME, NOTE, Scene, World};
use kubatlas_content::{
    Curriculum, Exam, Kind, Language, Lesson, Library, Part, Picture, Seed, Task,
};
use pulldown_cmark::{Event, Options, Parser, html};

use crate::Outcome;
use words::Words;

const REPOSITORY: &str = "https://github.com/Pitchfork-us/kubatlas";
/// Pictures of them, which the page of all programs shows too.
const PICTURES: &str = "https://pitchfork-us.github.io/i";
/// The living lessons, made by `cargo play`.
const PLAY: &str = "play/index.html";
const ADDRESS: &str = "https://pitchfork-us.github.io/kubatlas";

/// Letters that mean something in HTML.
fn safe(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Markdown as HTML. Tags in the texts are only words: `<name>` is a place to fill in.
fn marked(text: &str) -> String {
    let events = Parser::new_ext(text, Options::ENABLE_TABLES).map(|e| match e {
        Event::Html(t) | Event::InlineHtml(t) => Event::Text(t),
        e => e,
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

/// One line of Markdown, without a paragraph around it.
fn line(text: &str) -> String {
    let out = marked(text);
    let out = out.trim();
    match out.strip_prefix("<p>").and_then(|o| o.strip_suffix("</p>")) {
        Some(inner) if !inner.contains("<p>") => inner.to_owned(),
        _ => out.to_owned(),
    }
}

/// Commands, with their notes a little quieter.
fn shell(text: &str) -> String {
    let lines = text.trim().lines().map(|l| {
        let l = safe(l);
        if l.trim_start().starts_with('#') {
            format!("<i>{l}</i>")
        } else {
            l
        }
    });
    format!(
        "<pre><code>{}</code></pre>",
        lines.collect::<Vec<_>>().join("\n")
    )
}

/// The sign of the program.
const LOGO: &str = r##"<svg viewBox="0 0 100 100" aria-hidden="true" fill="none" stroke-width="11" stroke-linecap="round" stroke-linejoin="round"><path stroke="#8fb7dd" d="M50 9 85.5 29.5 85.5 70.5M85.5 29.5 50 50"/><path stroke="#e3c47c" d="M85.5 70.5 50 91 14.5 70.5M50 91 50 50"/><path stroke="#ea9f85" d="M14.5 70.5 14.5 29.5 50 9M14.5 29.5 50 50"/><circle cx="50" cy="50" r="13.5" fill="#fff" stroke="none"/><circle cx="50" cy="50" r="6" fill="#23262b" stroke="none"/></svg>"##;

/// Everything a page needs around its words.
struct Frame<'a> {
    language: Language,
    words: &'a Words,
    title: &'a str,
    about: &'a str,
    /// Its place below the folder of the language: `docker/first.html`.
    place: &'a str,
}

impl Frame<'_> {
    fn write(&self, out: &Path, body: &str) -> Outcome {
        let (w, code) = (self.words, self.language.code());
        let up = "../".repeat(1 + self.place.matches('/').count());
        let [mut others, mut same] = [String::new(), String::new()];
        for l in Language::ALL {
            let (c, here) = (l.code(), l == self.language);
            let here = if here { " aria-current=\"page\"" } else { "" };
            write!(
                others,
                "<a href=\"{up}{c}/{}\" hreflang=\"{c}\"{here}>{}</a>",
                self.place,
                c.to_uppercase()
            )?;
            write!(
                same,
                "<link rel=\"alternate\" hreflang=\"{c}\" href=\"{ADDRESS}/{c}/{}\">",
                self.place
            )?;
        }
        let file = out.join(code).join(self.place);
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let page = format!(
            "<!doctype html>\n<html lang=\"{code}\"><head><meta charset=\"utf-8\">\
             <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
             <title>{title}</title><meta name=\"description\" content=\"{about}\">\
             <meta property=\"og:title\" content=\"{title}\"><meta property=\"og:description\" content=\"{about}\">\
             <meta property=\"og:image\" content=\"{ADDRESS}/map.png\">{same}\
             <link rel=\"icon\" href=\"{up}icon.png\"><link rel=\"stylesheet\" href=\"{up}page.css\"></head>\n<body>\
             <header class=\"bar\"><div><a class=\"name\" href=\"{up}{code}/index.html\">{LOGO}Kubatlas</a>\
             <a href=\"{up}{code}/index.html#courses\">{courses}</a><a href=\"{REPOSITORY}\">GitHub</a>\
             <nav class=\"tongues\">{others}</nav><a class=\"go\" href=\"{REPOSITORY}/releases/latest\">{get}</a></div></header>\n\
             {body}\n<footer>{foot}</footer></body></html>\n",
            title = safe(self.title),
            about = safe(self.about),
            courses = w.courses,
            get = w.get,
            foot = w.foot,
        );
        std::fs::write(file, page)?;
        Ok(())
    }
}

/// A question that a page without a program can judge: one right answer.
fn asked(task: &Task) -> bool {
    task.kind() == Kind::Question && task.choices.iter().filter(|c| c.correct).count() == 1
}

/// What is shown of an exam: its tasks by domain, each with a number that is its place in the
/// picture.
struct Course<'a> {
    exam: &'a Exam,
    domains: Vec<Vec<(usize, Task)>>,
}

impl<'a> Course<'a> {
    fn new(exam: &'a Exam, library: &Library) -> Self {
        let seed = Seed("web".into());
        let mut number = 0;
        let domains = exam.domains.iter().map(|domain| {
            let start = format!("{}/{}/", exam.id, domain.id);
            let mine = library.of(&exam.id).filter(|t| {
                (t.kind() == Kind::Task || asked(t))
                    && t.topics
                        .iter()
                        .find(|p| p.split('/').next() == Some(&exam.id))
                        .is_some_and(|p| p.starts_with(&start))
            });
            let mut mine: Vec<Task> = mine.map(|t| t.drawn(&seed)).collect();
            mine.sort_by_key(|t| (t.kind() == Kind::Task, t.level));
            let numbered = mine.into_iter().map(|t| {
                number += 1;
                (number, t)
            });
            numbered.collect()
        });
        let domains = domains.collect();
        Self { exam, domains }
    }

    fn all(&self) -> impl Iterator<Item = &(usize, Task)> {
        self.domains.iter().flatten()
    }

    fn count(&self, kind: Kind) -> usize {
        self.all().filter(|(_, t)| t.kind() == kind).count()
    }

    /// The picture: a block for each task, in the colour of its domain. A practice bears a sign.
    fn picture(&self, l: Language) -> Outcome<String> {
        const WIDE: usize = 44;
        const HIGH: usize = 28;
        const GAP: usize = 4;
        let total = self.all().count().max(1);
        let rows = (total.div_ceil(16)).clamp(3, 7);
        let ship = self.exam.id == "docker";
        let floor = rows * (HIGH + GAP) + 10;
        let mut at = if ship { 60 } else { 10 };
        let mut blocks = String::new();
        for (d, tasks) in self.domains.iter().enumerate() {
            let wide = tasks.len().div_ceil(rows);
            write!(blocks, "<g class=\"c{}\">", d % 7)?;
            for (i, (number, task)) in tasks.iter().enumerate() {
                let (x, y) = (
                    at + (i % wide) * (WIDE + GAP),
                    floor - (i / wide + 1) * (HIGH + GAP),
                );
                let title = safe(&task.words(l).title);
                let (href, sign) = match task.kind() {
                    Kind::Question => (format!("#q{number}"), String::new()),
                    Kind::Task => (
                        format!("{}.html", task.id),
                        format!("<path d=\"M{} {}l5 5-5 5m8 0h7\"/>", x + 14, y + 9),
                    ),
                };
                write!(
                    blocks,
                    "<a id=\"b{number}\" href=\"{href}\"><title>{title}</title><rect x=\"{x}\" y=\"{y}\" width=\"{WIDE}\" height=\"{HIGH}\" rx=\"3\"/>{sign}</a>"
                )?;
            }
            write!(blocks, "</g>")?;
            at += wide * (WIDE + GAP) + if wide > 0 { 14 } else { 0 };
        }
        let (width, under, high) = if ship {
            let w = at + 40;
            let waves = (0..w / 40).fold(format!("M0 {}", floor + 48), |mut p, _| {
                p.push_str("q10-7 20 0t20 0");
                p
            });
            let hull = format!(
                "<path class=\"hull\" d=\"M12 {floor}H{}L{} {}H46Z\"/><path class=\"sea\" d=\"{waves}\"/>",
                w - 4,
                w - 50,
                floor + 44
            );
            (w, hull, floor + 58)
        } else {
            let line = format!("<path class=\"floor\" d=\"M0 {floor}H{at}\"/>");
            (at, line, floor + 6)
        };
        Ok(format!(
            "<svg class=\"map\" viewBox=\"0 0 {width} {high}\" preserveAspectRatio=\"xMinYMax\">{under}{blocks}</svg>"
        ))
    }

    /// Rules that light a block as soon as its question is answered rightly.
    fn lights(&self) -> String {
        let asked = self.all().filter(|(_, t)| t.kind() == Kind::Question);
        asked.fold(String::new(), |mut css, (n, _)| {
            let _ = write!(
                css,
                "body:has(#q{n} .yes:checked) #b{n} rect{{fill:var(--c)}}"
            );
            css
        })
    }
}

fn level(task: &Task, w: &Words) -> &'static str {
    w.levels[task.level as usize]
}

/// One question with everything that belongs to it.
fn question(number: usize, task: &Task, tone: usize, l: Language, w: &Words) -> Outcome<String> {
    let said = task.words(l);
    let mut out = format!(
        "<fieldset class=\"q c{tone}\" id=\"q{number}\"><legend>{}</legend>{}",
        line(&said.title),
        marked(&said.question)
    );
    for (choice, words) in task.choices.iter().zip(&said.choices) {
        let class = if choice.correct { "yes" } else { "no" };
        write!(
            out,
            "<label><input type=\"radio\" name=\"q{number}\" class=\"{class}\"><div>{}</div></label>",
            marked(words)
        )?;
    }
    write!(
        out,
        "<div class=\"why\">{}{}</div></fieldset>",
        marked(&said.explanation),
        docs(&task.docs, w)?
    )?;
    Ok(out)
}

fn docs(docs: &[kubatlas_content::Doc], w: &Words) -> Outcome<String> {
    let mut out = String::new();
    for (i, d) in docs.iter().enumerate() {
        let sep = if i == 0 { "" } else { ", " };
        write!(
            out,
            "{sep}<a href=\"{}\">{}</a>",
            safe(&d.url),
            safe(&d.label)
        )?;
    }
    Ok(if out.is_empty() {
        out
    } else {
        format!("<p class=\"meta\">{}: {out}</p>", w.docs)
    })
}

fn practice(course: &Course, task: &Task, l: Language, w: &Words) -> Outcome<String> {
    let said = task.words(l);
    let mut out = format!(
        "<main class=\"read\"><p class=\"meta\"><a href=\"index.html\">{}</a> · {} · {} {}</p><h1>{}</h1>{}",
        safe(course.exam.label(l)),
        level(task, w),
        task.minutes,
        w.minutes,
        line(&said.title),
        marked(&said.question)
    );
    for (i, hint) in said.hints.iter().enumerate() {
        let summary = format!("{} {}", w.hint, i + 1);
        write!(
            out,
            "<details><summary>{summary}</summary>{}</details>",
            marked(hint)
        )?;
    }
    write!(
        out,
        "<details><summary>{}</summary>{}{}</details><h2>{}</h2><ul>",
        w.solution,
        shell(&task.solution_in(l)),
        marked(&said.explanation),
        w.checked
    )?;
    for (name, _) in &said.checks {
        write!(out, "<li>{}</li>", line(name))?;
    }
    write!(
        out,
        "</ul><p>{}</p><p><a class=\"go\" href=\"{REPOSITORY}/releases/latest\">{}</a></p>{}</main>",
        w.try_it,
        w.get,
        docs(&task.docs, w)?
    )?;
    Ok(out)
}

fn piece(part: &Part, seed: &str, l: Language, w: &Words, hidden: bool) -> Outcome<String> {
    let mut code = String::new();
    if !part.code.trim().is_empty() {
        write!(
            code,
            "<p class=\"meta\"><code>{}</code></p>{}",
            safe(&part.file),
            shell(&part.code)
        )?;
    }
    if !part.command().is_empty() {
        code.push_str(&shell(part.command()));
    }
    if let Some(prints) = part.prints.as_deref().filter(|p| !p.trim().is_empty()) {
        write!(
            code,
            "<pre class=\"out\"><code>{}</code></pre>",
            safe(prints.trim_end())
        )?;
    }
    if hidden && !code.is_empty() {
        code = format!("<details><summary>{}</summary>{code}</details>", w.answer);
    }
    let picture = part.picture.as_ref().map(|p| drawn(p, l, seed));
    Ok(marked(part.words(l)) + &picture.unwrap_or_default() + &code)
}

/// A picture of a lesson: a scene in the world of the course, as in the program. A phone gets one
/// that is laid out for it.
fn drawn(picture: &Picture, l: Language, seed: &str) -> String {
    // Without the font at hand the words are measured roughly, rather too wide.
    let rough = |words: &str, kind: SceneKind| {
        let size = if kind == SceneKind::Note { NOTE } else { NAME };
        words.chars().count() as f32 * size * 0.54
    };
    let (rows, world) = (picture.rows(l), World::of(seed));
    let mut out = String::from("<div class=\"sketch\">");
    for (class, room) in [("wide", 760.0), ("slim", 340.0)] {
        let scene = Scene::of(
            &rows,
            world,
            &format!("{seed}{class}"),
            room,
            Look::Both,
            rough,
        );
        let page = scene.page(world, "../../art/");
        out += &page.replacen("class=\"scene\"", &format!("class=\"scene {class}\""), 1);
    }
    out + "</div>\n"
}

fn lesson(
    course: &Course,
    [before, this, after]: [Option<&Lesson>; 3],
    l: Language,
    w: &Words,
) -> Outcome<String> {
    let Some(this) = this else {
        return Ok(String::new());
    };
    let mut out = format!(
        "<main class=\"read\"><p class=\"meta\"><a href=\"index.html\">{}</a> · {}</p><h1>{}</h1>",
        safe(course.exam.label(l)),
        w.lesson,
        line(this.title(l))
    );
    if this.tree.is_some() {
        let to = format!("../../{PLAY}#{}/{}", l.code(), this.id);
        write!(out, "<p><a class=\"go\" href=\"{to}\">{}</a></p>", w.living)?;
    }
    for (nth, part) in this.parts.iter().enumerate() {
        out += &piece(part, &format!("{}-{nth}", this.id), l, w, false)?;
    }
    if !this.tries.is_empty() {
        write!(out, "<h2>{}</h2>", w.yourself)?;
        for (nth, part) in this.tries.iter().enumerate() {
            out += &piece(part, &format!("{}-try{nth}", this.id), l, w, true)?;
        }
    }
    out += &docs(&this.docs, w)?;
    let link = |to: Option<&Lesson>, arrow: [&str; 2]| match to {
        Some(to) => format!(
            "<a href=\"lesson-{}.html\">{}{}{}</a>",
            to.id,
            arrow[0],
            line(to.title(l)),
            arrow[1]
        ),
        None => "<span></span>".into(),
    };
    write!(
        out,
        "<nav class=\"next\">{}{}</nav></main>",
        link(before, ["← ", ""]),
        link(after, ["", " →"])
    )?;
    Ok(out)
}

fn course(course: &Course, lessons: &[&Lesson], l: Language, w: &Words) -> Outcome<String> {
    let exam = course.exam;
    let mut side = String::new();
    let mut body = course.picture(l)?;
    let questions = course.count(Kind::Question);
    let hint = if questions > 0 {
        w.picture
    } else {
        w.picture_practices
    };
    write!(body, "<p class=\"meta\">{hint}</p>")?;
    if !lessons.is_empty() {
        write!(
            body,
            "<div class=\"part\" id=\"lessons\"><h2>{}</h2></div><ul class=\"list\">",
            w.lessons
        )?;
        for lesson in lessons {
            write!(
                body,
                "<li><a href=\"lesson-{}.html\">{}</a></li>",
                lesson.id,
                line(lesson.title(l))
            )?;
        }
        body.push_str("</ul>");
    }
    body.push_str("<form autocomplete=\"off\">");
    for (d, (domain, tasks)) in exam.domains.iter().zip(&course.domains).enumerate() {
        let (tone, name) = (d % 7, safe(domain.title(l)));
        write!(
            side,
            "<li class=\"c{tone}\"><a href=\"#part{d}\"><span class=\"dot\">{}</span>{name}<span>{}%</span></a></li>",
            d + 1,
            domain.weight
        )?;
        write!(
            body,
            "<div class=\"part c{tone}\" id=\"part{d}\"><span class=\"dot\">{}</span><h2>{name}</h2><span class=\"meta\">{}</span></div>",
            d + 1,
            tasks.len()
        )?;
        for (number, task) in tasks.iter().filter(|(_, t)| t.kind() == Kind::Question) {
            body += &question(*number, task, tone, l, w)?;
        }
        body.push_str("<ul class=\"list\">");
        for (_, task) in tasks.iter().filter(|(_, t)| t.kind() == Kind::Task) {
            write!(
                body,
                "<li><a href=\"{}.html\">{}<span>{} · {} {}</span></a></li>",
                task.id,
                line(&task.words(l).title),
                level(task, w),
                task.minutes,
                w.minutes
            )?;
        }
        body.push_str("</ul>");
    }
    write!(
        body,
        "<div class=\"score\"><b>{}</b><button type=\"reset\">{}</button></div></form>",
        w.right, w.again
    )?;
    Ok(format!(
        "<style>{}</style><main class=\"two\"><aside class=\"side\"><h1>{}</h1><p class=\"meta\">{}</p><p class=\"meta\">{}: {questions}<br>{}: {}</p><ol>{side}</ol></aside><div>{body}</div></main>",
        course.lights(),
        safe(exam.label(l)),
        about(exam, l),
        w.questions,
        w.practices,
        course.count(Kind::Task),
    ))
}

/// What stands under the name of a course.
fn about(exam: &Exam, l: Language) -> String {
    let subjects = Curriculum::official().subjects;
    let own = subjects
        .iter()
        .find(|s| s.id == exam.subject)
        .and_then(|s| s.about.get(l.code()));
    safe(own.filter(|_| exam.own).unwrap_or(&exam.name))
}

fn home(
    courses: &[Course],
    lessons: &[Lesson],
    practices: usize,
    questions: usize,
    l: Language,
    w: &Words,
) -> Outcome<String> {
    let mut grid = String::new();
    for c in courses {
        let ways = c.exam.domains.iter().enumerate();
        let ways = ways.fold(String::new(), |mut s, (i, d)| {
            let _ = write!(
                s,
                "<i class=\"c{}\" style=\"flex:{}\"></i>",
                i % 7,
                d.weight
            );
            s
        });
        write!(
            grid,
            "<a href=\"{}/index.html\"><h3>{}<span>{}</span></h3><p>{}</p><div class=\"ways\">{ways}</div></a>",
            c.exam.id,
            safe(c.exam.label(l)),
            c.all().count(),
            about(c.exam, l)
        )?;
    }
    let mut living = String::new();
    for ((course, world), said) in [
        ("git", "git"),
        ("linux", "linux"),
        ("docker", "docker"),
        ("cka", "kube"),
    ]
    .iter()
    .zip(w.worlds)
    {
        let first = lessons
            .iter()
            .find(|l| l.tree.is_some() && l.exam == *course);
        let first = first.map_or("", |l| &l.id);
        let code = l.code();
        write!(
            living,
            "<a href=\"../{PLAY}#{code}/{first}\"><img src=\"{PICTURES}/{world}-{code}.webp\" alt=\"\" width=\"1000\" height=\"520\"><b>{said}</b></a>"
        )?;
    }
    let points = w.points.iter().fold(String::new(), |mut s, (name, what)| {
        let _ = write!(s, "<li><b>{name}</b>{what}</li>");
        s
    });
    Ok(format!(
        "<main><section class=\"first\"><div><h1>{}</h1><p>{}</p><p><a class=\"go\" href=\"{REPOSITORY}/releases/latest\">{}</a><a href=\"#courses\">{}</a></p></div>\
         <img src=\"../map.png\" alt=\"{}\" width=\"2720\" height=\"1710\"></section>\
         <h2>{}</h2><p class=\"meta\">{}</p><div class=\"living\">{living}</div>\
         <a class=\"daily\" href=\"../{PLAY}#{}/daily\">{SIREN}<span><b>{}</b>{}</span></a>\
         <h2 id=\"courses\">{}</h2><p class=\"meta\">{}: {questions}. {}: {practices}.</p><div class=\"courses\">{grid}</div>\
         <h2>{}</h2><ul class=\"more\">{points}</ul></main>",
        w.headline,
        w.lead,
        w.get,
        w.here,
        w.map_alt,
        w.living_title,
        w.living_lead,
        l.code(),
        w.daily[0],
        w.daily[1],
        w.courses,
        w.questions,
        w.practices,
        w.only
    ))
}

/// The sign of the breakage of the day.
const SIREN: &str = include_str!("../../../app/assets/icons/siren.svg");

/// Writes the whole site into a folder.
pub fn make(root: &Path, out: &Path) -> Outcome {
    let library = Library::built_in()?;
    let curriculum = Curriculum::official();
    let lessons = Lesson::built_in();
    let courses: Vec<Course> = curriculum
        .exams
        .iter()
        .map(|e| Course::new(e, &library))
        .collect();
    let count = |kind| library.tasks.iter().filter(|t| t.kind() == kind).count();
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("page.css"), include_str!("page.css"))?;
    for (from, to) in [
        (
            "crates/app/assets/fonts/SourceSans3-Variable.ttf",
            "sans.ttf",
        ),
        (
            "crates/app/assets/fonts/JetBrainsMono-Variable.ttf",
            "mono.ttf",
        ),
        ("assets/icon-256.png", "icon.png"),
        ("docs/pages/map.png", "map.png"),
    ] {
        std::fs::copy(root.join(from), out.join(to))?;
    }
    std::fs::create_dir_all(out.join("art"))?;
    for (name, file) in kubatlas_content::art::ALL {
        std::fs::write(out.join("art").join(format!("{name}.svg")), file)?;
    }
    let mut addresses = String::new();
    for l in Language::ALL {
        let w = &words::of(l);
        let mut write = |place: &str, title: &str, about: &str, body: &str| {
            let _ = writeln!(addresses, "{ADDRESS}/{}/{place}", l.code());
            let title = &format!("{title} | Kubatlas");
            Frame {
                language: l,
                words: w,
                title,
                about,
                place,
            }
            .write(out, body)
        };
        let body = home(
            &courses,
            &lessons,
            count(Kind::Task),
            count(Kind::Question),
            l,
            w,
        )?;
        write("index.html", w.headline, w.lead, &body)?;
        for c in &courses {
            let id = &c.exam.id;
            let from = c.exam.lessons.as_ref().unwrap_or(id);
            let mine: Vec<&Lesson> = lessons.iter().filter(|l| &l.exam == from).collect();
            let place = |name: &str| format!("{id}/{name}.html");
            let label = c.exam.label(l);
            write(&place("index"), label, w.lead, &course(c, &mine, l, w)?)?;
            for (_, task) in c.all().filter(|(_, t)| t.kind() == Kind::Task) {
                let title = task.words(l).title;
                write(
                    &place(&task.id),
                    &title,
                    w.try_it,
                    &practice(c, task, l, w)?,
                )?;
            }
            for (i, this) in mine.iter().enumerate() {
                let before = i.checked_sub(1).map(|i| mine[i]);
                let near = [before, Some(*this), mine.get(i + 1).copied()];
                let name = format!("lesson-{}", this.id);
                write(
                    &place(&name),
                    this.title(l),
                    w.lead,
                    &lesson(c, near, l, w)?,
                )?;
            }
        }
    }
    std::fs::write(out.join("sitemap.txt"), &addresses)?;
    // Whoever comes to the address itself is sent to the English page, where the languages are.
    std::fs::write(
        out.join("index.html"),
        "<!doctype html><meta charset=\"utf-8\"><title>Kubatlas</title><meta http-equiv=\"refresh\" content=\"0;url=en/index.html\"><a href=\"en/index.html\">Kubatlas</a>\n",
    )?;
    println!("{} pages in {}", addresses.lines().count(), out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every link inside the site leads to a page that is there, in all languages.
    #[test]
    fn no_link_leads_into_the_void() {
        let out = std::env::temp_dir().join(format!("kubatlas-web-{}", std::process::id()));
        make(&crate::root(), &out).unwrap();
        let lessons = Lesson::built_in();
        let (mut looked, mut living) = (0, 0);
        for l in Language::ALL {
            for dir in std::fs::read_dir(out.join(l.code())).unwrap().flatten() {
                let dir = dir.path();
                let files = if dir.is_dir() {
                    let files = std::fs::read_dir(&dir).unwrap().flatten();
                    files.map(|f| f.path()).collect()
                } else {
                    vec![dir.clone()]
                };
                for file in files {
                    let page = std::fs::read_to_string(&file).unwrap();
                    // `{{ $value }}` with a space belongs to Prometheus, `{{ns}}` to us.
                    let open = page
                        .split("{{")
                        .skip(1)
                        .find(|p| p.starts_with(char::is_alphabetic));
                    assert!(
                        open.is_none() || file.to_string_lossy().contains("lesson-"),
                        "{}: an open place",
                        file.display()
                    );
                    for link in page
                        .split("href=\"")
                        .skip(1)
                        .filter_map(|p| p.split('"').next())
                    {
                        if link.starts_with("http") {
                            continue;
                        }
                        // Made by `cargo play`; here only the name of the lesson can be wrong.
                        if let Some((_, there)) = link.split_once(PLAY) {
                            let id = there.rsplit('/').next();
                            if id == Some("daily") {
                                continue;
                            }
                            let named = |l: &&Lesson| l.tree.is_some() && Some(&*l.id) == id;
                            assert!(lessons.iter().any(|l| named(&l)), "{link}");
                            living += 1;
                            continue;
                        }
                        let (to, at) = link.split_once('#').unwrap_or((link, ""));
                        let to = if to.is_empty() {
                            file.clone()
                        } else {
                            file.with_file_name("").join(to)
                        };
                        assert!(to.exists(), "{}: {link}", file.display());
                        if link.starts_with('#') {
                            assert!(
                                page.contains(&format!("id=\"{at}\"")),
                                "{}: {link}",
                                file.display()
                            );
                        }
                        looked += 1;
                    }
                }
            }
        }
        assert!(looked > 5000, "{looked}");
        assert!(living > 200, "{living}");
        std::fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn words_in_angle_brackets_stay_words() {
        assert_eq!(line("Type <name> & go"), "Type &lt;name&gt; &amp; go");
        assert!(!marked("<script>x</script>").contains("<script>"));
    }
}
