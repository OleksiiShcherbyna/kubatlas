//! A look back at the way of the learner: where the time went, and what goes with less typing. It
//! only speaks of what stands in the lines, and says nothing where there is nothing to gain.

use kubatlas_content::Language;
use kubatlas_lab::Typed;

use crate::view::pick;

/// Shorter than this is no pause but reading.
const PAUSE: u64 = 60;
/// More advice at once nobody takes.
const MOST: usize = 3;

/// What can be shorter. Each stands for one habit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tip {
    Namespace,
    DryRun,
    Replace,
    Watch,
    Alias,
    Force,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Review {
    /// The longest pause in seconds, and the command after which it was.
    pub pause: Option<(u64, String)>,
    pub tips: Vec<Tip>,
}

/// `k` and `kubectl` are the same.
fn kubectl(line: &str) -> Option<Vec<&str>> {
    let mut words = line.split_whitespace();
    matches!(words.next(), Some("k" | "kubectl")).then(|| words.collect())
}

/// The namespace that is named in a command.
fn namespace<'a>(words: &[&'a str]) -> Option<&'a str> {
    let at = |w: &&str| matches!(*w, "-n" | "--namespace");
    let after = words.iter().position(at).and_then(|i| words.get(i + 1));
    let glued = words.iter().find_map(|w| w.strip_prefix("--namespace="));
    after.copied().or(glued)
}

/// Kinds for which there is a `kubectl create` or a `kubectl run`.
const DRAWN: [&str; 14] = [
    "Pod",
    "Deployment",
    "Service",
    "ConfigMap",
    "Secret",
    "Job",
    "CronJob",
    "Role",
    "RoleBinding",
    "ClusterRole",
    "ClusterRoleBinding",
    "ServiceAccount",
    "Ingress",
    "PodDisruptionBudget",
];

pub fn review(way: &[Typed]) -> Review {
    let mut pause = None;
    let stamped: Vec<_> = way.iter().filter_map(|t| Some((t.at?, &t.line))).collect();
    for pair in stamped.windows(2) {
        let long = pair[1].0.saturating_sub(pair[0].0);
        if long >= PAUSE && pause.as_ref().is_none_or(|(l, _)| long > *l) {
            pause = Some((long, pair[0].1.clone()));
        }
    }
    let asked: Vec<_> = way
        .iter()
        .filter_map(|t| Some((t, kubectl(&t.line)?)))
        .collect();
    let mut tips = Vec::new();
    let by_hand = way.iter().any(|t| {
        let kind = t.line.trim().strip_prefix("kind:").map(str::trim);
        kind.is_some_and(|k| DRAWN.contains(&k))
    });
    if by_hand && !way.iter().any(|t| t.line.contains("--dry-run")) {
        tips.push(Tip::DryRun);
    }
    let spaces: Vec<_> = asked.iter().filter_map(|(_, w)| namespace(w)).collect();
    let often = |name: &str| spaces.iter().filter(|s| **s == name).count() >= 5;
    if spaces.iter().any(|s| often(s)) {
        tips.push(Tip::Namespace);
    }
    // Deleted, and right after that made from a file again.
    let verb = |words: &[&str], verb: &str| words.contains(&verb);
    let mut pairs = asked.windows(2);
    if pairs.any(|p| {
        verb(&p[0].1, "delete")
            && !verb(&p[0].1, "namespace")
            && (verb(&p[1].1, "apply") || verb(&p[1].1, "create"))
            && verb(&p[1].1, "-f")
    }) {
        tips.push(Tip::Replace);
    }
    let same = |line: &str| -> u32 {
        let same = way.iter().filter(|t| t.line == line);
        same.map(|t| t.times).sum()
    };
    if asked
        .iter()
        .any(|(t, w)| verb(w, "get") && same(&t.line) >= 4)
    {
        tips.push(Tip::Watch);
    }
    let waited = asked.iter().any(|(_, w)| {
        verb(w, "delete") && (verb(w, "pod") || verb(w, "pods")) && !w.iter().any(|x| hurried(x))
    });
    if waited {
        tips.push(Tip::Force);
    }
    let long = way.iter().filter(|t| t.line.starts_with("kubectl "));
    if long.count() >= 5 {
        tips.push(Tip::Alias);
    }
    tips.truncate(MOST);
    Review { pause, tips }
}

fn hurried(word: &str) -> bool {
    word == "--now" || word.starts_with("--grace-period") || word == "--force"
}

impl Tip {
    /// The command that does it.
    pub fn command(self) -> &'static str {
        match self {
            Self::Namespace => "k config set-context --current --namespace=shop",
            Self::DryRun => {
                "k create deployment web --image=nginx --dry-run=client -o yaml > web.yaml"
            }
            Self::Replace => "k replace --force -f pod.yaml",
            Self::Watch => "k get pods -w",
            Self::Alias => "alias k=kubectl",
            Self::Force => "k delete pod web --now",
        }
    }

    pub fn words(self, language: Language) -> &'static str {
        let all = match self {
            Self::Namespace => [
                "You named the same namespace again and again. Say it once and leave out `-n`. At the exam set it anew for each task.",
                "Ви знову й знову називали той самий простір імен. Скажіть його один раз і не пишіть `-n`. На іспиті ставте його для кожного завдання наново.",
                "Вы снова и снова называли одно и то же пространство имён. Скажите его один раз и не пишите `-n`. На экзамене ставьте его для каждого задания заново.",
            ],
            Self::DryRun => [
                "You wrote the file by hand. Let `kubectl` draw it and add only what is missing.",
                "Ви писали файл руками. Хай його накреслить `kubectl`, а ви допишіть лише те, чого бракує.",
                "Вы писали файл руками. Пусть его набросает `kubectl`, а вы допишите только то, чего не хватает.",
            ],
            Self::Replace => [
                "Deleting and making it anew goes in one command.",
                "Видалити й створити наново можна однією командою.",
                "Удалить и создать заново можно одной командой.",
            ],
            Self::Watch => [
                "You asked the same thing several times. `-w` stays and shows each change; `kubectl wait` and `rollout status` return when it is done.",
                "Ви кілька разів питали те саме. `-w` лишається й показує кожну зміну; `kubectl wait` і `rollout status` повертаються, коли готово.",
                "Вы несколько раз спрашивали одно и то же. `-w` остаётся и показывает каждое изменение; `kubectl wait` и `rollout status` возвращаются, когда готово.",
            ],
            Self::Alias => [
                "`k` is the same as `kubectl` and is already there, here and at the exam.",
                "`k` це те саме, що `kubectl`, і воно вже є: і тут, і на іспиті.",
                "`k` это то же самое, что `kubectl`, и оно уже есть: и здесь, и на экзамене.",
            ],
            Self::Force => [
                "A pod may take 30 seconds to say goodbye. In practice and at the exam you need not wait for that.",
                "Под може прощатися 30 секунд. У навчанні й на іспиті чекати на це не треба.",
                "Под может прощаться 30 секунд. В учёбе и на экзамене ждать этого не нужно.",
            ],
        };
        pick(language, all)
    }
}

/// How long the longest pause was; the command before it stands below.
pub fn paused(language: Language, seconds: u64) -> String {
    let words = pick(
        language,
        [
            "The longest pause, {}, was after:",
            "Найдовша пауза, {}, після:",
            "Самая долгая пауза, {}, после:",
        ],
    );
    words.replace("{}", &format!("{}:{:02}", seconds / 60, seconds % 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(lines: &[(&str, u64)]) -> Vec<Typed> {
        let typed = |(line, at): &(&str, u64)| Typed {
            line: (*line).to_owned(),
            at: Some(*at).filter(|at| *at > 0),
            times: 1,
        };
        lines.iter().map(typed).collect()
    }

    #[test]
    fn the_longest_pause_is_found_and_reading_is_none() {
        let said = review(&way(&[("k get pods", 100), ("k describe pod a", 130)]));
        assert_eq!(said, Review::default());
        let all = way(&[("a", 100), ("b", 170), ("c", 400), ("d", 410)]);
        assert_eq!(review(&all).pause, Some((230, "b".into())));
        assert_eq!(
            paused(Language::English, 230),
            "The longest pause, 3:50, was after:"
        );
    }

    #[test]
    fn habits_are_seen_in_the_lines() {
        let named = [("k -n shop get pods", 0), ("k get svc -n shop", 0)];
        let named = [named[0], named[1], named[1], named[0], named[1]];
        assert_eq!(review(&way(&named)).tips, [Tip::Namespace]);
        let drawn = way(&[("cat > a.yaml <<E", 0), ("kind: Deployment", 0)]);
        assert_eq!(review(&drawn).tips, [Tip::DryRun]);
        // For this there is no command that draws it.
        assert!(review(&way(&[("kind: NetworkPolicy", 0)])).tips.is_empty());
        let anew = [("k delete pod a --now", 0), ("k apply -f a.yaml", 0)];
        assert_eq!(review(&way(&anew)).tips, [Tip::Replace]);
        assert_eq!(review(&way(&[("k delete pod a", 0)])).tips, [Tip::Force]);
        let mut again = way(&[("k get pods", 0)]);
        again[0].times = 4;
        assert_eq!(review(&again).tips, [Tip::Watch]);
        let long = [("kubectl get nodes", 0); 1];
        assert!(review(&way(&long)).tips.is_empty());
    }

    #[test]
    fn code_stands_in_the_same_signs_in_every_language() {
        for tip in [
            Tip::Namespace,
            Tip::DryRun,
            Tip::Replace,
            Tip::Watch,
            Tip::Alias,
            Tip::Force,
        ] {
            let signs = Language::ALL.map(|l| tip.words(l).matches('`').count());
            assert!(signs[0] == signs[1] && signs[1] == signs[2], "{tip:?}");
        }
    }
}
