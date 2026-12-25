//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// The language the interface is shown in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    En,
    Pl,
    ZhCn,
}

static LANGUAGE: AtomicU8 = AtomicU8::new(0);

pub fn language() -> Language {
    match LANGUAGE.load(Ordering::Relaxed) {
        1 => Language::Pl,
        2 => Language::ZhCn,
        _ => Language::En,
    }
}
pub fn set_language(lang: Language) {
    LANGUAGE.store(
        match lang {
            Language::En => 0,
            Language::Pl => 1,
            Language::ZhCn => 2,
        },
        Ordering::Relaxed,
    );
}
pub fn polish() -> bool {
    language() == Language::Pl
}
pub fn chinese() -> bool {
    language() == Language::ZhCn
}
pub fn set_polish(on: bool) {
    set_language(if on { Language::Pl } else { Language::En });
}

impl Language {
    /// Code for services that speak the user's language, such as the weather search.
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Pl => "pl",
            Language::ZhCn => "zh",
        }
    }
}

/// Which language Windows is set to, from its UI language id and locale name.
/// Traditional Chinese is left in English until it has a table of its own.
pub fn for_windows(language_id: u16, locale: &str) -> Language {
    let locale = locale.to_lowercase();
    if language_id & 0x3ff == 0x15 || locale.starts_with("pl") {
        Language::Pl
    } else if matches!(language_id, 0x0804 | 0x1004) || locale.starts_with("zh-cn") || locale.starts_with("zh-hans") || locale.starts_with("zh-sg") {
        Language::ZhCn
    } else {
        Language::En
    }
}

fn load(text: &'static str) -> HashMap<&'static str, &'static str> {
    text.lines().filter_map(|l| l.split_once(" = ")).collect()
}
fn table_pl() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| load(include_str!("pl.txt")))
}
fn table_zh() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| load(include_str!("zh.txt")))
}

pub fn tr_in(lang: Language, en: &'static str) -> &'static str {
    match lang {
        Language::En => en,
        Language::Pl => table_pl().get(en).copied().unwrap_or(en),
        Language::ZhCn => table_zh().get(en).copied().unwrap_or(en),
    }
}
pub fn tr(en: &'static str) -> &'static str {
    tr_in(language(), en)
}
pub fn known_in(lang: Language, en: &str) -> bool {
    match lang {
        Language::En => true,
        Language::Pl => table_pl().contains_key(en),
        Language::ZhCn => table_zh().contains_key(en),
    }
}
/// Whether every translation table has a line for `en`.
pub fn known(en: &str) -> bool {
    known_in(Language::Pl, en) && known_in(Language::ZhCn, en)
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"], "个应用")`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3], zh: &str) -> String {
    plural_in(language(), n, one, many, pl, zh)
}
pub fn plural_in(lang: Language, n: u64, one: &str, many: &str, pl: [&str; 3], zh: &str) -> String {
    let word = match lang {
        Language::En if n == 1 => one,
        Language::En => many,
        Language::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Language::ZhCn => return format!("{n}{zh}"),
    };
    format!("{n} {word}")
}

/// Chinese words for counted things, kept with the other Chinese forms.
pub const ZH_WINDOW: &str = "个窗口";
pub const ZH_AGENT_WAITS: &str = "个代理正在等待";
pub const ZH_AGENT_WORKS: &str = "个代理正在工作";
pub const ZH_ITEM: &str = "项";
pub const ZH_CHARACTER: &str = "个字符";
pub const ZH_ACCOUNT: &str = "个有额度限制的账户";
pub const ZH_RESET: &str = "次重置机会";
pub const ZH_CN_NAME: &str = "简体中文";

/// `15 min` / `15分钟`.
pub fn minutes(n: i64) -> String {
    plural(n.max(0) as u64, "min", "min", ["min", "min", "min"], "分钟")
}
/// `in 15 min` / `15分钟后`.
pub fn in_minutes(n: i64) -> String {
    tr("in {} min").replace("{}", &n.to_string())
}
/// How long ago something happened: `5 min`, `2 h`, `3 days` / `5分钟前`, `2小时前`, `3天前`.
pub fn ago(secs: i64) -> String {
    let s = secs.max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => tr("{} min").replace("{}", &(s / 60).to_string()),
        3600..=86399 => tr("{} h").replace("{}", &(s / 3600).to_string()),
        _ => plural((s / 86400) as u64, "day", "days", ["dzień", "dni", "dni"], "天前"),
    }
}
/// The time of day; Chinese 12-hour times use 上午 and 下午.
pub fn clock(minutes: i64, h24: bool) -> String {
    clock_in(language(), minutes, h24)
}
pub fn clock_in(lang: Language, minutes: i64, h24: bool) -> String {
    if lang != Language::ZhCn || h24 {
        return crate::date::clock(minutes, h24);
    }
    let (h, m) = (minutes / 60 % 24, minutes % 60);
    let hour = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{} {hour}:{m:02}", if h < 12 { "上午" } else { "下午" })
}
/// A short duration: `4h 13m`, `8m`, `20s` / `4小时13分`, `8分钟`, `20秒`.
pub fn span(secs: i64) -> String {
    span_in(language(), secs)
}
pub fn span_in(lang: Language, secs: i64) -> String {
    let zh = lang == Language::ZhCn;
    if (1..60).contains(&secs) {
        return if zh { format!("{secs}秒") } else { format!("{secs}s") };
    }
    let m = (secs.max(0) + 30) / 60;
    if zh {
        if m >= 1440 {
            let (d, h) = (m / 1440, m / 60 % 24);
            if h == 0 {
                format!("{d}天")
            } else {
                format!("{d}天{h}小时")
            }
        } else if m >= 60 {
            let (h, mm) = (m / 60, m % 60);
            if mm == 0 {
                format!("{h}小时")
            } else {
                format!("{h}小时{mm}分")
            }
        } else {
            format!("{m}分")
        }
    } else if m >= 1440 {
        format!("{}d {}h", m / 1440, m / 60 % 24)
    } else if m >= 60 {
        format!("{}h {}m", m / 60, m % 60)
    } else {
        format!("{m}m")
    }
}
/// The same without rounding, for what somebody has asked for: `1m 30s` / `1分30秒`.
pub fn exact(secs: i64) -> String {
    exact_in(language(), secs)
}
pub fn exact_in(lang: Language, secs: i64) -> String {
    match secs {
        61..3600 if secs % 60 != 0 => {
            if lang == Language::ZhCn {
                format!("{}分{}秒", secs / 60, secs % 60)
            } else {
                format!("{}m {}s", secs / 60, secs % 60)
            }
        }
        _ => span_in(lang, secs),
    }
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_ZH: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const DAYS_ZH: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
const SHORT_ZH: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

pub fn weekday_in(lang: Language, w: usize) -> &'static str {
    match lang {
        Language::En => DAYS[w % 7],
        Language::Pl => DAYS_PL[w % 7],
        Language::ZhCn => DAYS_ZH[w % 7],
    }
}
pub fn weekday(w: usize) -> &'static str {
    weekday_in(language(), w)
}
pub fn weekday_short_in(lang: Language, w: usize) -> &'static str {
    match lang {
        Language::En => &DAYS[w % 7][..3],
        Language::Pl => SHORT_PL[w % 7],
        Language::ZhCn => SHORT_ZH[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    weekday_short_in(language(), w)
}
pub fn month_in(lang: Language, m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match lang {
        Language::En => MONTHS[i],
        Language::Pl => MONTHS_PL_NOM[i],
        Language::ZhCn => MONTHS_ZH[i],
    }
}
pub fn month(m: u8) -> &'static str {
    month_in(language(), m)
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `2026年12月24日 星期四`.
pub fn long_date_in(lang: Language, d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match lang {
        Language::En => format!("{}, {} {}", weekday_in(lang, d.weekday()), MONTHS[i], d.d),
        Language::Pl => format!("{}, {} {}", weekday_in(lang, d.weekday()), d.d, MONTHS_PL[i]),
        Language::ZhCn => format!("{}年{}月{}日 {}", d.y, d.m, d.d, weekday_in(lang, d.weekday())),
    }
}
pub fn long_date(d: crate::date::Date) -> String {
    long_date_in(language(), d)
}
/// `December 2026` / `Grudzień 2026` / `2026年12月`.
pub fn month_year(y: i32, m: u8) -> String {
    month_year_in(language(), y, m)
}
pub fn month_year_in(lang: Language, y: i32, m: u8) -> String {
    match lang {
        Language::ZhCn => format!("{y}年{}", month_in(lang, m)),
        _ => format!("{} {y}", month_in(lang, m)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;

    fn entries(text: &'static str) -> Vec<(&'static str, &'static str)> {
        text.lines().map(|l| l.split_once(" = ").unwrap_or_else(|| panic!("bad line: {l}"))).collect()
    }
    #[test]
    fn tables_agree_and_have_no_gaps() {
        let pl = entries(include_str!("pl.txt"));
        let zh = entries(include_str!("zh.txt"));
        assert!(pl.len() > 480 && zh.len() == pl.len(), "pl: {}, zh: {}", pl.len(), zh.len());
        let mut pkeys: Vec<_> = pl.iter().map(|(k, _)| *k).collect();
        let mut zkeys: Vec<_> = zh.iter().map(|(k, _)| *k).collect();
        pkeys.sort_unstable();
        zkeys.sort_unstable();
        let (pl_count, zh_count) = (pkeys.len(), zkeys.len());
        pkeys.dedup();
        zkeys.dedup();
        assert_eq!(pkeys.len(), pl_count, "duplicate keys in pl.txt");
        assert_eq!(zkeys.len(), zh_count, "duplicate keys in zh.txt");
        assert_eq!(pkeys, zkeys);
        for (k, v) in zh {
            assert!(!v.trim().is_empty(), "empty translation for {k:?}");
        }
        assert!(known_in(Language::Pl, "Copy") && known_in(Language::ZhCn, "Copy"));
    }
    #[test]
    fn chinese_text_dates_and_plurals() {
        assert_eq!(tr_in(Language::ZhCn, "Copy"), "复制");
        assert_eq!(tr_in(Language::En, "Copy"), "Copy");
        let p = ["plik", "pliki", "plików"];
        assert_eq!(plural_in(Language::En, 2, "file", "files", p, "个文件"), "2 files");
        assert_eq!(plural_in(Language::ZhCn, 2, "file", "files", p, "个文件"), "2个文件");
        assert_eq!(plural_in(Language::Pl, 5, "file", "files", p, "个文件"), "5 plików");
        assert_eq!((0..7).map(|d| capital(weekday_in(Language::ZhCn, d))).collect::<String>(), "星期一星期二星期三星期四星期五星期六星期日");
        assert_eq!(weekday_short_in(Language::ZhCn, 0), "周一");
        assert_eq!(month_in(Language::ZhCn, 12), "12月");
        assert_eq!(long_date_in(Language::ZhCn, Date::new(2026, 12, 24)), "2026年12月24日 星期四");
        assert_eq!(month_year_in(Language::ZhCn, 2026, 12), "2026年12月");
        assert_eq!(month_year_in(Language::En, 2026, 12), "December 2026");
        assert_eq!(clock_in(Language::ZhCn, 0, false), "上午 12:00");
        assert_eq!(clock_in(Language::ZhCn, 13 * 60 + 5, false), "下午 1:05");
        assert_eq!(clock_in(Language::ZhCn, 13 * 60 + 5, true), "13:05");
        assert_eq!(span_in(Language::ZhCn, 4 * 3600 + 13 * 60), "4小时13分");
        assert_eq!(span_in(Language::ZhCn, 1440 * 60), "1天");
        assert_eq!(span_in(Language::ZhCn, 90 * 60), "1小时30分");
        assert_eq!(span_in(Language::ZhCn, 4), "4秒");
        assert_eq!(exact_in(Language::ZhCn, 90), "1分30秒");
    }
    #[test]
    fn polish_and_english_still_work() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural_in(Language::Pl, n, "file", "files", p, "个文件");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!((0..7).map(|d| capital(weekday_in(Language::Pl, d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!(long_date_in(Language::Pl, Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        assert_eq!(long_date_in(Language::En, Date::new(2026, 12, 24)), "Thursday, December 24");
    }
    #[test]
    fn missing_keys_fall_back_to_english() {
        assert_eq!(tr_in(Language::Pl, "No such interface string"), "No such interface string");
        assert_eq!(tr_in(Language::ZhCn, "No such interface string"), "No such interface string");
        assert_eq!(tr_in(Language::En, "Copy"), "Copy");
    }
    #[test]
    fn windows_language_detection() {
        assert_eq!(for_windows(0x0804, "zh-CN"), Language::ZhCn);
        assert_eq!(for_windows(0x0415, "pl-PL"), Language::Pl);
        assert_eq!(for_windows(0x0409, "en-US"), Language::En);
        assert_eq!(for_windows(0x0404, "zh-TW"), Language::En);
        assert_eq!(Language::ZhCn.code(), "zh");
    }
}
