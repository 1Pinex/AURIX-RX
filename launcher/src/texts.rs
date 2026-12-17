//! The launcher's texts, one table a language (`texts/<code>.rs`), every one with the same keys
//! in order; `{0}`, `{1}`... take [`fmt`]'s arguments. Windows' own language is the first one
//! shown, where it is here; the player's choice is kept.

mod de;
mod en;
mod es;
mod fr;
mod it;
mod ja;
mod ko;
mod pt;
mod ru;
mod zh;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Pt,
    Es,
    Fr,
    De,
    It,
    Ru,
    Zh,
    Ja,
    Ko,
}

impl Lang {
    /// Every language, as the list shows them.
    pub const ALL: [Lang; 10] = [Lang::En, Lang::Pt, Lang::Es, Lang::Fr, Lang::De, Lang::It, Lang::Ru, Lang::Zh, Lang::Ja, Lang::Ko];

    /// Its code in `launcher.ini`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Pt => "pt",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::It => "it",
            Lang::Ru => "ru",
            Lang::Zh => "zh",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
        }
    }

    /// Its own name.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Pt => "Português",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
            Lang::It => "Italiano",
            Lang::Ru => "Русский",
            Lang::Zh => "简体中文",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
        }
    }

    pub fn of_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code().eq_ignore_ascii_case(code.trim()))
    }

    /// The language of a Windows language id (its low ten bits: the language, whatever the
    /// country); English where it is not here.
    pub fn of_windows(id: u16) -> Lang {
        match id & 0x3ff {
            0x16 => Lang::Pt,
            0x0a => Lang::Es,
            0x0c => Lang::Fr,
            0x07 => Lang::De,
            0x10 => Lang::It,
            0x19 => Lang::Ru,
            0x04 => Lang::Zh,
            0x11 => Lang::Ja,
            0x12 => Lang::Ko,
            _ => Lang::En,
        }
    }

    /// The game layer's own language nearest to it (it has fewer).
    pub fn of_game(self) -> &'static str {
        match self {
            Lang::Pt => "pt-BR",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Zh => "zh-CN",
            _ => "en",
        }
    }

    /// The marks between thousands and before decimals.
    pub fn marks(self) -> (char, char) {
        match self {
            Lang::En | Lang::Zh | Lang::Ja | Lang::Ko => (',', '.'),
            Lang::Pt | Lang::Es | Lang::De | Lang::It => ('.', ','),
            Lang::Fr | Lang::Ru => ('\u{a0}', ','),
        }
    }

    /// Whether its letters are not in Segoe UI (a font of Windows' own is read for it).
    pub fn asian(self) -> bool {
        matches!(self, Lang::Zh | Lang::Ja | Lang::Ko)
    }

    fn table(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Lang::En => en::T,
            Lang::Pt => pt::T,
            Lang::Es => es::T,
            Lang::Fr => fr::T,
            Lang::De => de::T,
            Lang::It => it::T,
            Lang::Ru => ru::T,
            Lang::Zh => zh::T,
            Lang::Ja => ja::T,
            Lang::Ko => ko::T,
        }
    }
}

fn find(lang: Lang, key: &str) -> Option<&'static str> {
    let t = lang.table();
    t.binary_search_by(|e| e.0.cmp(key)).ok().map(|i| t[i].1)
}

/// The text of `key` in `lang`, else in English (the key itself where there is none, so that a
/// missing one shows).
pub fn text(lang: Lang, key: &str) -> &'static str {
    find(lang, key).or_else(|| find(Lang::En, key)).unwrap_or_else(|| Box::leak(key.to_owned().into_boxed_str()))
}

/// `template` with `{n}` (and `{n:...}`) replaced by `args[n]`, already formatted by the caller.
pub fn fmt(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + 32);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let inner = &after[..close];
        let index = inner.split(':').next().unwrap_or("");
        match index.parse::<usize>().ok().and_then(|i| args.get(i)) {
            Some(arg) => out.push_str(arg),
            None => {
                out.push('{');
                out.push_str(inner);
                out.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The places a text takes arguments at, in order of number.
    fn places(s: &str) -> Vec<String> {
        let mut v: Vec<String> = s.match_indices('{').filter_map(|(i, _)| s[i..].find('}').map(|e| s[i..=i + e].to_owned())).collect();
        v.sort();
        v.dedup();
        v
    }

    #[test]
    fn every_language_has_every_key_in_order_with_its_arguments() {
        let keys: Vec<&str> = en::T.iter().map(|e| e.0).collect();
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "English is out of order");
        for lang in Lang::ALL {
            let t = lang.table();
            for (e, o) in en::T.iter().zip(t) {
                assert_eq!(e.0, o.0, "{lang:?}");
                assert_eq!(places(e.1), places(o.1), "{lang:?}: {}", e.0);
                assert!(!o.1.trim().is_empty() || e.1.trim().is_empty(), "{lang:?}: {} is empty", e.0);
            }
            assert_eq!(t.len(), en::T.len(), "{lang:?}");
        }
    }

    #[test]
    fn arguments_take_their_places() {
        assert_eq!(fmt("a {0} b {1:N0} c {2}", &["x", "12"]), "a x b 12 c {2}");
        assert_eq!(text(Lang::En, "no_such_key"), "no_such_key");
    }

    #[test]
    fn windows_language_and_codes() {
        assert_eq!(Lang::of_windows(0x0416), Lang::Pt);
        assert_eq!(Lang::of_windows(0x080a), Lang::Es);
        assert_eq!(Lang::of_windows(0x0804), Lang::Zh);
        assert_eq!(Lang::of_windows(0x041d), Lang::En);
        for l in Lang::ALL {
            assert_eq!(Lang::of_code(l.code()), Some(l));
        }
        assert_eq!(Lang::of_code(""), None);
    }
}
