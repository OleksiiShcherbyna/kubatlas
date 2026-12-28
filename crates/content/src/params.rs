//! Names and numbers that change with every attempt, so that a task is understood rather than
//! remembered.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The values drawn for one attempt.
pub type Values = BTreeMap<String, String>;

/// Where a value comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Param {
    /// One of these.
    Choice {
        /// The possible values.
        choice: Vec<String>,
    },
    /// A whole number, both ends included.
    Range {
        /// The smallest.
        min: u32,
        /// The largest.
        max: u32,
    },
    /// `prefix-3fa9`.
    Prefix {
        /// What it begins with.
        prefix: String,
    },
}

/// The number an attempt is drawn from. The same seed gives the same exam.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seed(pub String);

impl Seed {
    /// A seed from the clock and the process.
    #[must_use]
    pub fn fresh() -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let sum = Sha256::digest(format!("{now}/{}", std::process::id()));
        Self(sum.iter().take(3).map(|b| format!("{b:02x}")).collect())
    }

    /// A number that depends only on the seed and `what`.
    #[must_use]
    pub fn number(&self, what: &str) -> u64 {
        let sum = Sha256::digest(format!("{}\0{what}", self.0));
        sum.iter().take(8).fold(0, |n, b| (n << 8) | u64::from(*b))
    }

    /// Draws every value of a task.
    #[must_use]
    pub fn draw(&self, task: &str, params: &BTreeMap<String, Param>) -> Values {
        params
            .iter()
            .map(|(name, param)| {
                let n = self.number(&format!("{task}\0{name}"));
                let value = match param {
                    Param::Choice { choice } => choice
                        .get((n % choice.len().max(1) as u64) as usize)
                        .cloned()
                        .unwrap_or_default(),
                    Param::Range { min, max } => {
                        let span = u64::from(max.saturating_sub(*min)) + 1;
                        (u64::from(*min) + n % span).to_string()
                    }
                    Param::Prefix { prefix } => format!("{prefix}-{:04x}", n & 0xffff),
                };
                (name.clone(), value)
            })
            .collect()
    }
}

/// Puts the values where `{{name}}` stands. A name without a value is left as it is, which the
/// check of the library reports.
#[must_use]
pub fn fill(text: &str, values: &Values) -> String {
    let mut out = text.to_owned();
    for (name, value) in values {
        out = out.replace(&format!("{{{{{name}}}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_draws_the_same_values() {
        let params = BTreeMap::from([
            (
                "ns".to_owned(),
                Param::Choice {
                    choice: vec!["a".into(), "b".into(), "c".into()],
                },
            ),
            ("n".to_owned(), Param::Range { min: 2, max: 4 }),
            (
                "app".to_owned(),
                Param::Prefix {
                    prefix: "web".into(),
                },
            ),
        ]);
        let one = Seed("abc".into()).draw("t", &params);
        assert_eq!(one, Seed("abc".into()).draw("t", &params));
        let differ = (0..20).any(|i| Seed(i.to_string()).draw("t", &params) != one);
        assert!(differ);
        for i in 0..50 {
            let n: u32 = Seed(i.to_string()).draw("t", &params)["n"].parse().unwrap();
            assert!((2..=4).contains(&n));
        }
        assert!(one["app"].starts_with("web-"));
    }

    #[test]
    fn values_are_put_in_place() {
        let values = Values::from([("ns".into(), "shop".into())]);
        assert_eq!(fill("-n {{ns}} {{other}}", &values), "-n shop {{other}}");
    }
}
