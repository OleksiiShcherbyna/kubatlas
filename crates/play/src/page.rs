//! The page around the lesson: its address, its language, its links. In a window there is none of
//! it, so there the name of the lesson comes from `LESSON`.

use kubatlas_content::Language;

/// What the address asks for: `#ru/docker-networks`, or a part of it.
pub fn read(address: &str) -> (Option<Language>, &str) {
    let address = address.trim_start_matches('#');
    let (first, rest) = address.split_once('/').unwrap_or((address, ""));
    match Language::ALL.into_iter().find(|l| l.code() == first) {
        Some(language) => (Some(language), rest),
        None => (None, address),
    }
}

/// The address of a lesson, as `read` understands it.
pub fn written(language: Language, lesson: &str) -> String {
    format!("#{}/{lesson}", language.code())
}

#[cfg(target_arch = "wasm32")]
mod place {
    use web_sys::window;

    pub fn address() -> String {
        let hash = window().and_then(|w| w.location().hash().ok());
        hash.unwrap_or_default()
    }

    /// `ru-RU`, as the browser is set.
    pub fn tongue() -> String {
        let tongue = window().and_then(|w| w.navigator().language());
        tongue.unwrap_or_default()
    }

    pub fn dark() -> bool {
        let asked = window().and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok()?);
        asked.is_some_and(|m| m.matches())
    }

    /// The address and the name of the tab follow the lesson, so that it can be sent and found.
    pub fn tell(address: &str, title: &str) {
        if let Some(document) = window().and_then(|w| w.document()) {
            document.set_title(title);
        }
        let history = window().and_then(|w| w.history().ok());
        if let Some(history) = history {
            let nothing = web_sys::wasm_bindgen::JsValue::NULL;
            // A page opened from a file may refuse it. The lesson goes on without an address.
            let _ = history.replace_state_with_url(&nothing, "", Some(address));
        }
    }

    const NOTE: &str = "kubatlas";

    /// What was kept at the last visit. A browser may be set to keep nothing.
    pub fn kept() -> String {
        let store = window().and_then(|w| w.local_storage().ok()?);
        let note = store.and_then(|s| s.get_item(NOTE).ok()?);
        note.unwrap_or_default()
    }

    pub fn keep(note: &str) {
        if let Some(store) = window().and_then(|w| w.local_storage().ok()?) {
            // Without it the lesson goes on, it only begins anew next time.
            let _ = store.set_item(NOTE, note);
        }
    }

    /// Milliseconds since 1970.
    pub fn now() -> f64 {
        js_sys::Date::now()
    }

    /// The day where the visitor is, in days since 1970.
    pub fn today() -> usize {
        let away = js_sys::Date::new_0().get_timezone_offset() * 60_000.0;
        ((now() - away) / 86_400_000.0).max(0.0) as usize
    }

    /// This page with another end of the address.
    pub fn link(end: &str) -> String {
        let place = window().map(|w| w.location());
        let part = |p: Option<String>| p.unwrap_or_default();
        let origin = part(place.as_ref().and_then(|p| p.origin().ok()));
        let path = part(place.as_ref().and_then(|p| p.pathname().ok()));
        format!("{origin}{path}{end}")
    }

    /// Whether the browser took it. Without a safe connection there is no clipboard.
    pub fn copy(words: &str) -> bool {
        let window = window().filter(|w| w.is_secure_context());
        window.is_some_and(|w| {
            let _ = w.navigator().clipboard().write_text(words);
            true
        })
    }

    pub fn open(link: &str) {
        if let Some(window) = window() {
            let _ = window.open_with_url_and_target(link, "_blank");
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod place {
    pub fn address() -> String {
        std::env::var("LESSON").unwrap_or_default()
    }

    pub fn tongue() -> String {
        std::env::var("LANG").unwrap_or_default()
    }

    pub fn dark() -> bool {
        false
    }

    pub fn kept() -> String {
        String::new()
    }

    pub fn keep(_: &str) {}

    pub fn tell(_: &str, _: &str) {}

    pub fn now() -> f64 {
        let now = std::time::SystemTime::now();
        let since = now.duration_since(std::time::UNIX_EPOCH);
        since.map_or(0.0, |d| d.as_secs_f64() * 1000.0)
    }

    /// `DAY` stands for another date.
    pub fn today() -> usize {
        let set = std::env::var("DAY").ok().and_then(|d| d.parse().ok());
        set.unwrap_or((now() / 86_400_000.0) as usize)
    }

    pub fn link(end: &str) -> String {
        format!("https://pitchfork-us.github.io/kubatlas/play/{end}")
    }

    pub fn copy(words: &str) -> bool {
        println!("{words}");
        true
    }

    pub fn open(link: &str) {
        // Without a browser the link simply does not open.
        let _ = open::that_detached(link);
    }
}

pub use place::*;
