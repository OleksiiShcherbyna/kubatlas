//! As much YAML as stands in the files of the lessons.

use std::collections::BTreeMap;

/// Each value under its whole path: `spec.template.spec.containers.0.image`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sheet(BTreeMap<String, String>);

impl Sheet {
    pub fn get(&self, path: &str) -> Option<&str> {
        self.0.get(path).map(String::as_str)
    }

    /// The keys right below a path, with their values.
    pub fn below(&self, path: &str) -> BTreeMap<String, String> {
        let start = format!("{path}.");
        let all = self.0.iter();
        all.filter_map(|(key, value)| Some((key.strip_prefix(&start)?.to_owned(), value.clone())))
            .collect()
    }

    /// Everything whose path ends like this.
    pub fn ending(&self, end: &str) -> Vec<String> {
        let all = self.0.iter().filter(|(key, _)| key.ends_with(end));
        all.map(|(_, value)| value.clone()).collect()
    }
}

/// The sheets of a file, which `---` keeps apart.
pub fn sheets(text: &str) -> Vec<Sheet> {
    let mut all = Vec::new();
    for part in text.split("\n---") {
        let mut sheet = Sheet::default();
        // How far each key is indented, and what it is called.
        let mut path: Vec<(usize, String)> = Vec::new();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for line in part.lines() {
            let bare = line.trim_start();
            if bare.is_empty() || bare.starts_with('#') || bare.starts_with("---") {
                continue;
            }
            let mut deep = line.len() - bare.len();
            let mut rest = bare;
            let is_item = rest.starts_with("- ");
            path.retain(|(d, name)| {
                let number = name.parse::<usize>().is_ok();
                *d < deep || (is_item && *d == deep && !number)
            });
            if let Some(item) = rest.strip_prefix("- ") {
                let here: Vec<&str> = path.iter().map(|(_, n)| n.as_str()).collect();
                let nth = counts.entry(here.join(".")).or_default();
                path.push((deep, nth.to_string()));
                *nth += 1;
                deep += 2;
                rest = item.trim_start();
            }
            let mut put = |path: &[(usize, String)], value: &str| {
                let here: Vec<&str> = path.iter().map(|(_, n)| n.as_str()).collect();
                let value = value.trim_matches(['"', '\'']).to_owned();
                sheet.0.insert(here.join("."), value);
            };
            match rest.split_once(':') {
                Some((key, value)) if value.is_empty() || value.starts_with(' ') => {
                    path.push((deep, key.trim().to_owned()));
                    if !value.trim().is_empty() {
                        put(&path, value.trim());
                    }
                }
                _ => put(&path, rest),
            }
        }
        if !sheet.0.is_empty() {
            all.push(sheet);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_has_its_path() {
        let text = "kind: Pod\nspec:\n  containers:\n  - name: a\n    image: \"nginx:1.29\"\n    ports:\n    - containerPort: 80\n  - name: b\n---\nkind: Service";
        let all = sheets(text);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].get("spec.containers.0.image"), Some("nginx:1.29"));
        assert_eq!(
            all[0].get("spec.containers.0.ports.0.containerPort"),
            Some("80")
        );
        assert_eq!(all[0].get("spec.containers.1.name"), Some("b"));
        assert_eq!(all[1].get("kind"), Some("Service"));
    }
}
