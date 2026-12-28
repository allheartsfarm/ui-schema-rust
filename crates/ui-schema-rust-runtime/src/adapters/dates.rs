// The date engine of the date-time adapter type: Luxon's DateTime as Material UI's date pickers use it through
// AdapterLuxon (parse a text by a format, format a date by a format, now, validity), answered in Rust, and Luxon's own
// ports for a package that calls it directly (luxon.DateTime.fromFormat, fromMillis, now; a date's toFormat, toMillis,
// toISO, isValid ...). Written from Luxon's documented tokens and rules (v3), held to the real Luxon on the same calls
// (convert/test/rust-ui-dates.test.mjs): formats and parses answer the same text, the same instant and the same reason
// when invalid, exactly.
// What it covers: the Gregorian calendar; every language whose names, weeks and macro patterns the table read from Luxon
// holds (adapters/date_locales.rs, written by rust-js/date-locales.mjs; a tag it doesn't hold falls back to its language,
// else to en-US, as Intl does); the zone UTC (the system zone of a host on UTC; a parsed offset is kept as the instant,
// as Luxon does without setZone) and fixed offsets. A named zone, or a macro the table couldn't prove for a language,
// answers an invalid date or "Invalid DateTime", never a wrong text.
use crate::rt::*;

pub const LIBRARIES: &[&str] = &["luxon"];


/// a date: the instant (ms since 1970 UTC), its zone's offset in minutes and the zone's name, or why it is invalid
#[derive(Clone, Debug, PartialEq)]
pub struct Dt { pub ts: f64, pub offset: i32, pub zone: String, pub invalid: Option<(String, String)>, pub locale: String }
use crate::adapters::date_locales::{self as locales, Loc, LOCALES};
/// a language tag's row in the table (its language's, else en-US's, as Intl falls back)
pub fn loc_of(tag: &str) -> &'static Loc { &LOCALES[locales::find(tag).or_else(|| locales::find("en-US")).unwrap_or(0)] }
// the language a parse reads names and macros in (set by parse_in for its call)
thread_local! { static PARSING: std::cell::Cell<&'static Loc> = std::cell::Cell::new(loc_of("en-US")); }
fn parsing() -> &'static Loc { PARSING.with(|c| c.get()) }

#[derive(Clone, Copy, Debug, Default)]
pub struct Parts { pub year: i64, pub month: i64, pub day: i64, pub hour: i64, pub minute: i64, pub second: i64, pub ms: i64 }

// ---- the calendar ----------------------------------------------------------------------------------------------------
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
pub fn leap(y: i64) -> bool { y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) }
pub fn days_in_month(y: i64, m: i64) -> i64 { match m { 2 => if leap(y) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 } }
impl Dt {
    pub fn parts(&self) -> Parts {
        let local = self.ts + self.offset as f64 * 60000.0;
        let days = (local / 86400000.0).floor() as i64;
        let mut rest = (local - days as f64 * 86400000.0) as i64;
        let (year, month, day) = civil_from_days(days);
        let ms = rest % 1000; rest /= 1000;
        let second = rest % 60; rest /= 60;
        let minute = rest % 60; rest /= 60;
        Parts { year, month, day, hour: rest, minute, second, ms }
    }
    fn days(&self) -> i64 { ((self.ts + self.offset as f64 * 60000.0) / 86400000.0).floor() as i64 }
    /// Monday 1 ... Sunday 7
    pub fn weekday(&self) -> i64 { (self.days() + 3).rem_euclid(7) + 1 }
    pub fn ordinal(&self) -> i64 { let p = self.parts(); self.days() - days_from_civil(p.year, 1, 1) + 1 }
    /// ISO week number and week year (weeks start on Monday, the first holds a Thursday)
    pub fn iso_week(&self) -> (i64, i64) { week_of(self.parts().year, self.ordinal(), self.weekday(), 1, 4) }
    /// the language's local week (en-US: weeks start on Sunday, the first holds January 1st)
    pub fn local_week(&self) -> (i64, i64) { let (first, min) = loc_of(&self.locale).week; week_of(self.parts().year, self.ordinal(), self.weekday(), first, min) }
    pub fn utc(ts: f64) -> Dt { Dt { ts, offset: 0, zone: "UTC".into(), invalid: None, locale: "en-US".into() } }
    pub fn invalid(reason: &str, explanation: &str) -> Dt { Dt { ts: f64::NAN, offset: 0, zone: "UTC".into(), invalid: Some((reason.into(), explanation.into())), locale: "en-US".into() } }
    pub fn is_valid(&self) -> bool { self.invalid.is_none() }
}
// week number, week year: weeks start on `first` (1 Monday ... 7 Sunday); week 1 holds at least `min_days` of the year
fn week_of(year: i64, ordinal: i64, weekday: i64, first: i64, min_days: i64) -> (i64, i64) {
    let weeks_in = |y: i64| -> i64 {
        let jan1 = (days_from_civil(y, 1, 1) + 3).rem_euclid(7) + 1;
        let offset = (jan1 - first).rem_euclid(7); // days of week 0 before Jan 1st
        let len = if leap(y) { 366 } else { 365 };
        let start = if 7 - offset >= min_days { -offset } else { 7 - offset }; // ordinal-1 of week 1's first day
        let jan1n = (days_from_civil(y + 1, 1, 1) + 3).rem_euclid(7) + 1;
        let offn = (jan1n - first).rem_euclid(7);
        let startn = len + if 7 - offn >= min_days { -offn } else { 7 - offn };
        (startn - start) / 7
    };
    let jan1 = (days_from_civil(year, 1, 1) + 3).rem_euclid(7) + 1;
    let offset = (jan1 - first).rem_euclid(7);
    let start = if 7 - offset >= min_days { -offset } else { 7 - offset };
    let _ = weekday;
    let n = (ordinal - 1 - start).div_euclid(7) + 1;
    if n < 1 { (year - 1, weeks_in(year - 1)) } else if n > weeks_in(year) { (year + 1, 1) } else { (year, n) }
}
pub fn ts_of(p: &Parts, offset: i32) -> f64 {
    (days_from_civil(p.year, p.month, p.day) as f64) * 86400000.0 + ((p.hour * 3600 + p.minute * 60 + p.second) * 1000 + p.ms) as f64 - offset as f64 * 60000.0
}

// ---- formatting (Luxon's toFormat) -----------------------------------------------------------------------------------
pub struct Token { pub literal: bool, pub val: String }
/// a format split into tokens: runs of one letter, quoted literals ('' is a quote), runs of spaces as literals
pub fn split_format(fmt: &str) -> Vec<Token> {
    let (mut out, mut current, mut full, mut bracketed) = (vec![], None::<char>, String::new(), false);
    let spaces = |t: &str| !t.is_empty() && t.chars().all(char::is_whitespace);
    for c in fmt.chars() {
        if c == '\'' {
            if !full.is_empty() || bracketed { out.push(Token { literal: bracketed || spaces(&full), val: if full.is_empty() { "'".into() } else { full.clone() } }); }
            current = None; full.clear(); bracketed = !bracketed;
        } else if bracketed { full.push(c); }
        else if Some(c) == current { full.push(c); }
        else { if !full.is_empty() { out.push(Token { literal: spaces(&full), val: full.clone() }); } full = c.to_string(); current = Some(c); }
    }
    if !full.is_empty() { out.push(Token { literal: bracketed || spaces(&full), val: full }); }
    out
}
fn pad(n: i64, width: usize) -> String { if n < 0 { format!("-{:0>w$}", -n, w = width) } else { format!("{:0>w$}", n, w = width) } }
fn offset_text(minutes: i32, kind: &str) -> String {
    let sign = if minutes >= 0 { '+' } else { '-' };
    let (h, m) = ((minutes.abs() / 60) as i64, (minutes.abs() % 60) as i64);
    match kind {
        "narrow" => if m > 0 { format!("{sign}{h}:{}", pad(m, 2)) } else { format!("{sign}{h}") },
        "short" => format!("{sign}{}:{}", pad(h, 2), pad(m, 2)),
        _ => format!("{sign}{}{}", pad(h, 2), pad(m, 2)),
    }
}
fn zone_name(d: &Dt, long: bool) -> String {
    if d.offset == 0 && (d.zone == "UTC" || d.zone == "system") { return loc_of(&d.locale).utc[if long { 1 } else { 0 }].to_string(); }
    if long { format!("GMT{}", offset_text(d.offset, "short")) } else { format!("GMT{}", offset_text(d.offset, "narrow")) }
}
fn hour12(h: i64) -> i64 { if h % 12 == 0 { 12 } else { h % 12 } }
/// one token's text, or None when it is no token Luxon knows (then the token's own letters are the text)
fn token_text(d: &Dt, t: &str) -> Option<String> {
    let p = d.parts();
    let wd = d.weekday();
    let l = loc_of(&d.locale);
    let (mi, wi) = ((p.month - 1) as usize, (wd - 1) as usize);
    Some(match t {
        "S" => p.ms.to_string(), "u" | "SSS" => pad(p.ms, 3), "uu" => pad(p.ms / 10, 2), "uuu" => (p.ms / 100).to_string(),
        "s" => p.second.to_string(), "ss" => pad(p.second, 2), "m" => p.minute.to_string(), "mm" => pad(p.minute, 2),
        "h" => hour12(p.hour).to_string(), "hh" => pad(hour12(p.hour), 2), "H" => p.hour.to_string(), "HH" => pad(p.hour, 2),
        "Z" => offset_text(d.offset, "narrow"), "ZZ" => offset_text(d.offset, "short"), "ZZZ" => offset_text(d.offset, "techie"),
        "ZZZZ" => zone_name(d, false), "ZZZZZ" => zone_name(d, true),
        "z" => if d.offset == 0 { "UTC".into() } else { format!("UTC{}", offset_text(d.offset, "narrow")) },
        "a" => l.meridiems[if p.hour < 12 { 0 } else { 1 }].to_string(),
        "d" => p.day.to_string(), "dd" => pad(p.day, 2),
        "c" | "E" => wd.to_string(),
        "EEEE" => l.weekdays[0][wi].into(), "EEE" => l.weekdays[1][wi].into(), "EEEEE" => l.weekdays[2][wi].into(), "cccc" => l.weekdays[3][wi].into(), "ccc" => l.weekdays[4][wi].into(), "ccccc" => l.weekdays[5][wi].into(),
        "L" | "M" => p.month.to_string(), "LL" | "MM" => pad(p.month, 2),
        "MMMM" => l.months[0][mi].into(), "MMM" => l.months[1][mi].into(), "MMMMM" => l.months[2][mi].into(), "LLLL" => l.months[3][mi].into(), "LLL" => l.months[4][mi].into(), "LLLLL" => l.months[5][mi].into(),
        "y" => p.year.to_string(), "yy" => { let t = p.year.to_string(); let t = &t[t.len().saturating_sub(2)..]; pad(t.parse().unwrap_or(0), 2) } "yyyy" => pad(p.year, 4), "yyyyyy" => pad(p.year, 6),
        "G" => l.eras[0][if p.year > 0 { 1 } else { 0 }].into(), "GG" => l.eras[1][if p.year > 0 { 1 } else { 0 }].into(), "GGGGG" => l.eras[2][if p.year > 0 { 1 } else { 0 }].into(),
        "kk" => { let t = d.iso_week().0.to_string(); pad(t[t.len().saturating_sub(2)..].parse().unwrap_or(0), 2) } "kkkk" => pad(d.iso_week().0, 4),
        "W" => d.iso_week().1.to_string(), "WW" => pad(d.iso_week().1, 2),
        "n" => d.local_week().1.to_string(), "nn" => pad(d.local_week().1, 2),
        "ii" => { let t = d.local_week().0.to_string(); pad(t[t.len().saturating_sub(2)..].parse().unwrap_or(0), 2) } "iiii" => pad(d.local_week().0, 4),
        "o" => d.ordinal().to_string(), "ooo" => pad(d.ordinal(), 3), "q" => ((p.month + 2) / 3).to_string(), "qq" => pad((p.month + 2) / 3, 2),
        "X" => ((d.ts / 1000.0).floor() as i64).to_string(), "x" => (d.ts as i64).to_string(),
        _ => return None,
    })
}
// Luxon's macro tokens (localized presets), as the language writes them: the table's pattern (proved against Luxon)
const MACROS: &[&str] = &["D", "DD", "DDD", "DDDD", "t", "tt", "ttt", "tttt", "T", "TT", "TTT", "TTTT", "f", "ff", "fff", "ffff", "F", "FF", "FFF", "FFFF"];
fn macro_pattern(d: &Dt, t: &str) -> Option<&'static str> { loc_of(&d.locale).formats.iter().find(|(k, _)| *k == t).map(|(_, v)| *v) }
/// Luxon's toFormat: "Invalid DateTime" for an invalid date
pub fn format_dt(d: &Dt, fmt: &str) -> String {
    if !d.is_valid() { return "Invalid DateTime".into(); }
    let tokens = split_format(fmt);
    // a macro the table has no proved pattern for in this language: no text rather than a wrong one
    if tokens.iter().any(|t| !t.literal && MACROS.contains(&t.val.as_str()) && macro_pattern(d, &t.val).is_none()) { return "Invalid DateTime".into(); }
    tokens.iter().map(|t| if t.literal { t.val.clone() } else if let Some(pt) = macro_pattern(d, &t.val).filter(|_| MACROS.contains(&t.val.as_str())) { format_dt(d, pt) } else { token_text(d, &t.val).unwrap_or_else(|| t.val.clone()) }).collect()
}
/// Luxon's toISO (extended, with milliseconds and the offset)
pub fn iso(d: &Dt) -> Option<String> { if d.is_valid() { Some(format_dt(d, "yyyy-MM-dd'T'HH:mm:ss.SSSZZ")) } else { None } }

// ---- parsing (Luxon's fromFormat) ------------------------------------------------------------------------------------
// the macro tokens a parse expands to their parts, as the language writes them (Luxon's expandFormat, in the table)
fn expand_macro(t: &str) -> Option<&'static str> { parsing().expands.iter().find(|(k, _)| *k == t).map(|(_, v)| *v) }
enum Unit { Int(usize, usize, Option<fn(i64) -> i64>), Names(Vec<String>, i64), Offset(bool), Zone, Space, Literal(String), Frac(usize, usize) }
fn untruncate(y: i64) -> i64 { if y > 99 { y } else if y > 60 { 1900 + y } else { 2000 + y } }
fn unit_for(t: &Token) -> Unit {
    if t.literal { return Unit::Literal(t.val.clone()); }
    let names = |xs: Vec<String>, start| Unit::Names(xs, start);
    // the names the language reads (Luxon's Locale: MMM MMMM LLL LLLL EEE EEEE ccc cccc a G GG)
    let l = parsing();
    let list = |i: usize| l.parse[i].iter().map(|x| x.to_string()).collect::<Vec<_>>();
    match t.val.as_str() {
        "G" => names(list(9), 0), "GG" => names(list(10), 0),
        "y" => Unit::Int(1, 6, None), "yy" => Unit::Int(2, 4, Some(untruncate)), "yyyy" => Unit::Int(4, 4, None), "yyyyy" => Unit::Int(4, 6, None), "yyyyyy" => Unit::Int(6, 6, None),
        "M" | "L" | "d" | "H" | "h" | "m" | "s" | "q" | "W" => Unit::Int(1, 2, None),
        "MM" | "LL" | "dd" | "HH" | "hh" | "mm" | "ss" | "qq" | "WW" => Unit::Int(2, 2, None),
        "MMM" => names(list(0), 1), "MMMM" => names(list(1), 1), "LLL" => names(list(2), 1), "LLLL" => names(list(3), 1),
        "o" => Unit::Int(1, 3, None), "ooo" => Unit::Int(3, 3, None),
        "S" => Unit::Int(1, 3, None), "SSS" => Unit::Int(3, 3, None), "u" => Unit::Frac(1, 9), "uu" => Unit::Frac(1, 2), "uuu" => Unit::Int(1, 1, None),
        "a" => names(list(8), 0),
        "kkkk" => Unit::Int(4, 4, None), "kk" => Unit::Int(2, 4, Some(untruncate)),
        "E" | "c" => Unit::Int(1, 1, None), "EEE" => names(list(4), 1), "EEEE" => names(list(5), 1), "ccc" => names(list(6), 1), "cccc" => names(list(7), 1),
        "Z" | "ZZ" => Unit::Offset(true), "ZZZ" => Unit::Offset(false), "z" => Unit::Zone,
        " " => Unit::Space,
        v => Unit::Literal(v.to_string()),
    }
}
// a backtracking match of the units against the text (Luxon builds one anchored, case-insensitive regex)
fn match_units(units: &[(char, Unit)], text: &[char], at: usize, out: &mut Vec<(char, String)>) -> bool {
    let Some(((key, unit), rest)) = units.split_first() else { return at == text.len() };
    let digits_from = |i: usize| text[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    // literals and spaces match text but give no value
    let keeps = !matches!(unit, Unit::Literal(_) | Unit::Space);
    let try_len = |len: usize, out: &mut Vec<(char, String)>| -> bool {
        if keeps { out.push((*key, text[at..at + len].iter().collect())); }
        if match_units(rest, text, at + len, out) { return true; }
        if keeps { out.pop(); }
        false
    };
    match unit {
        Unit::Int(lo, hi, _) | Unit::Frac(lo, hi) => { let n = digits_from(at).min(*hi); for len in (*lo..=n).rev() { if try_len(len, out) { return true; } } false }
        Unit::Names(xs, _) => {
            // the regex's alternation tries the names in order
            for x in xs { let xc: Vec<char> = x.chars().collect(); if text.len() >= at + xc.len() && text[at..at + xc.len()].iter().zip(&xc).all(|(a, b)| a.to_lowercase().eq(b.to_lowercase())) && try_len(xc.len(), out) { return true; } }
            false
        }
        Unit::Offset(colon) => {
            if at >= text.len() || !matches!(text[at], '+' | '-') { return false; }
            let h = digits_from(at + 1).min(2);
            for hl in (1..=h).rev() {
                let after = at + 1 + hl;
                let mut ends = vec![];
                if *colon { if after < text.len() && text[after] == ':' && digits_from(after + 1) >= 2 { ends.push(after + 3); } } else if digits_from(after) >= 2 { ends.push(after + 2); }
                ends.push(after);
                for e in ends { if try_len(e - at, out) { return true; } }
            }
            false
        }
        Unit::Zone => { let n = text[at..].iter().take_while(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '+' | '-' | '/')).count().min(256); for len in 1..=n { if try_len(len, out) { return true; } } false }
        Unit::Space => { if at < text.len() && text[at].is_whitespace() && !matches!(text[at], '\n' | '\r') { try_len(1, out) } else { false } }
        Unit::Literal(l) => { let lc: Vec<char> = l.chars().collect(); if text.len() >= at + lc.len() && text[at..at + lc.len()].iter().zip(&lc).all(|(a, b)| a.to_lowercase().eq(b.to_lowercase())) { try_len(lc.len(), out) } else { false } }
    }
}
/// Luxon's fromFormat in a language (the system zone UTC), `now` the clock's ms for the units the text doesn't give
pub fn parse_in(text: &str, fmt: &str, now: f64, locale: &str) -> Dt {
    let was = PARSING.with(|c| c.replace(loc_of(locale)));
    let mut d = parse(text, fmt, now);
    PARSING.with(|c| c.set(was));
    if d.is_valid() { d.locale = locale.to_string(); }
    d
}
/// Luxon's fromFormat (locale en-US, the system zone UTC), `now` the clock's ms for the units the text doesn't give
pub fn parse(text: &str, fmt: &str, now: f64) -> Dt {
    // macro tokens expand to their parts first
    let mut tokens = vec![];
    for t in split_format(fmt) { match (t.literal, expand_macro(&t.val)) { (false, Some(x)) => tokens.extend(split_format(x)), _ => tokens.push(t) } }
    let units: Vec<(char, Unit)> = tokens.iter().map(|t| (t.val.chars().next().unwrap_or(' '), unit_for(t))).collect();
    let chars: Vec<char> = text.chars().collect();
    let mut found = vec![];
    let unparsable = || Dt::invalid("unparsable", &format!("the input \"{text}\" can't be parsed as format {fmt}"));
    if !match_units(&units, &chars, 0, &mut found) { return unparsable(); }
    // each unit's value, by its token's letter (a later one of the same letter wins)
    let mut vals: Vec<(char, i64)> = vec![];
    let mut zone: Option<i32> = None;
    let mut ui = units.iter().filter(|(_, u)| !matches!(u, Unit::Literal(_) | Unit::Space));
    for (key, s) in &found {
        let (_, unit) = loop { match ui.next() { Some(x) if x.0 == *key => break x, Some(_) => continue, None => return unparsable() } };
        let v = match unit {
            Unit::Int(_, _, post) => { let n: i64 = s.parse().unwrap_or(0); post.map(|f| f(n)).unwrap_or(n) }
            Unit::Frac(..) => { let f: f64 = format!("0.{s}").parse().unwrap_or(0.0); (f * 1000.0).floor() as i64 }
            Unit::Names(xs, start) => xs.iter().position(|x| x.to_lowercase() == s.to_lowercase()).map(|i| i as i64 + start).unwrap_or(0),
            Unit::Offset(_) => { let sign = if s.starts_with('-') { -1 } else { 1 }; let body = &s[1..]; let (h, m) = match body.split_once(':') { Some((h, m)) => (h, m), None if body.len() > 2 => body.split_at(body.len() - 2), None => (body, "0") }; let off = sign * (h.parse::<i32>().unwrap_or(0) * 60 + m.parse::<i32>().unwrap_or(0)); zone = Some(off); off as i64 }
            Unit::Zone => { if s.eq_ignore_ascii_case("utc") || s.eq_ignore_ascii_case("gmt") || s.eq_ignore_ascii_case("z") { if zone.is_none() { zone = Some(0); } 0 } else { return Dt::invalid("unsupported zone", &format!("the zone \"{s}\" is not supported")); } }
            _ => continue,
        };
        let k = if matches!(unit, Unit::Frac(..)) { 'S' } else { *key };
        vals.retain(|(x, _)| *x != k);
        vals.push((k, v));
    }
    let get = |k: char| vals.iter().find(|(x, _)| *x == k).map(|(_, v)| *v);
    if vals.is_empty() && zone.is_none() { return unparsable(); }
    // quarter -> month, 12-hour clock, era
    let mut month = get('M').or(get('L'));
    if let Some(q) = get('q') { month = Some((q - 1) * 3 + 1); }
    let mut hour = get('H').or(get('h'));
    if let (Some(h), Some(a)) = (get('h'), get('a')) { hour = Some(if h < 12 && a == 1 { h + 12 } else if h == 12 && a == 0 { 0 } else { h }); }
    let mut year = get('y');
    if let (Some(0), Some(y)) = (get('G'), year) { year = Some(-y); }
    let weekday = get('E').or(get('c'));
    if get('o').is_some() || get('W').is_some() || get('k').is_some() { return Dt::invalid("unsupported", "week and ordinal dates are not parsed by the Rust date engine yet"); }
    // the units before the first given one come from now (in the zone), the ones after it start at their least
    let offset = zone.unwrap_or(0);
    let now_p = Dt { ts: now, offset, zone: "UTC".into(), invalid: None, locale: "en-US".into() }.parts();
    let given = [year, month, get('d'), hour, get('m'), get('s'), get('S')];
    let nows = [now_p.year, now_p.month, now_p.day, now_p.hour, now_p.minute, now_p.second, now_p.ms];
    let least = [0, 1, 1, 0, 0, 0, 0];
    let mut v = [0i64; 7];
    let mut found_first = false;
    for i in 0..7 { v[i] = match given[i] { Some(x) => { found_first = true; x } None => if found_first { least[i] } else { nows[i] } }; }
    let names = ["year", "month", "day", "hour", "minute", "second", "millisecond"];
    let bad = |i: usize| Dt::invalid("unit out of range", &format!("you specified {} (of type number) as a {}, which is invalid", v[i], names[i]));
    if !(1..=12).contains(&v[1]) { return bad(1); }
    if v[2] < 1 || v[2] > days_in_month(v[0], v[1]) { return bad(2); }
    let midnight = v[3] == 24 && v[4] == 0 && v[5] == 0 && v[6] == 0;
    if !((0..=23).contains(&v[3]) || midnight) { return bad(3); }
    if !(0..=59).contains(&v[4]) { return bad(4); }
    if !(0..=59).contains(&v[5]) { return bad(5); }
    if !(0..=999).contains(&v[6]) { return bad(6); }
    let p = Parts { year: v[0], month: v[1], day: v[2], hour: v[3], minute: v[4], second: v[5], ms: v[6] };
    let d = Dt { ts: ts_of(&p, offset), offset: 0, zone: "UTC".into(), invalid: None, locale: "en-US".into() };
    if let Some(w) = weekday {
        let wz = Dt { ts: d.ts, offset, zone: "UTC".into(), invalid: None, locale: "en-US".into() }.weekday();
        if w != wz { return Dt::invalid("mismatched weekday", &format!("you can't specify both a weekday of {w} and a date of {}", iso(&Dt { ts: d.ts, offset, zone: "UTC".into(), invalid: None, locale: "en-US".into() }).unwrap_or_default())); }
    }
    d
}

// ---- values the translated code holds: Luxon DateTime objects ----------------------------------------------------------
fn num_of(v: &V) -> Option<f64> { match v { V::Num(x) => Some(*x), _ => None } }
/// the date a value holds (a DateTime this engine made)
pub fn of(v: &V) -> Option<Dt> {
    let V::Obj(_) = v else { return None };
    let ts = num_of(&property(v, &s("$$aoDateTs")).ok()?)?;
    let offset = num_of(&property(v, &s("$$aoDateOffset")).ok()?).unwrap_or(0.0) as i32;
    let reason = property(v, &s("invalidReason")).ok()?;
    let invalid = match reason { V::Str(r) => Some((r.to_string(), to_str(&property(v, &s("invalidExplanation")).ok()?).unwrap_or_default())), _ => None };
    let locale = property(v, &s("locale")).ok().and_then(|l| if let V::Str(l) = l { Some(l.to_string()) } else { None }).unwrap_or_else(|| "en-US".into());
    Some(Dt { ts, offset, zone: "UTC".into(), invalid, locale })
}
/// a DateTime value: Luxon's members (isValid, year ... millisecond, weekday, invalidReason) and methods
pub fn value(d: Dt) -> V {
    let p = d.parts();
    let valid = d.is_valid();
    let num = |x: i64| if valid { n(x as f64) } else { n(f64::NAN) };
    let o = obj(vec![
        ("$$aoDateTs", n(d.ts)), ("$$aoDateOffset", n(d.offset as f64)), ("isValid", V::Bool(valid)),
        ("invalidReason", d.invalid.as_ref().map(|(r, _)| s(r)).unwrap_or(V::Null)), ("invalidExplanation", d.invalid.as_ref().map(|(_, e)| s(e)).unwrap_or(V::Null)),
        ("year", num(p.year)), ("month", num(p.month)), ("day", num(p.day)), ("hour", num(p.hour)), ("minute", num(p.minute)), ("second", num(p.second)), ("millisecond", num(p.ms)),
        ("weekday", if valid { n(d.weekday() as f64) } else { n(f64::NAN) }), ("zoneName", if valid { s("UTC") } else { V::Null }), ("locale", if valid { s(&d.locale) } else { V::Null }),
    ]);
    let add = |name: &str, f: Box<dyn Fn(&Dt, &[V]) -> R>| { let d2 = d.clone(); let f = std::rc::Rc::new(f); let _ = put(&o, &s(name), native(move |a| f(&d2, a))); };
    add("toFormat", Box::new(|d, a| Ok(s(&format_dt(d, &to_str(&arg(a, 0))?)))));
    add("toMillis", Box::new(|d, _| Ok(n(d.ts))));
    add("valueOf", Box::new(|d, _| Ok(n(d.ts))));
    add("toSeconds", Box::new(|d, _| Ok(n(d.ts / 1000.0))));
    add("toUnixInteger", Box::new(|d, _| Ok(n((d.ts / 1000.0).floor()))));
    add("toISO", Box::new(|d, _| Ok(iso(d).map(|t| s(&t)).unwrap_or(V::Null))));
    add("toISODate", Box::new(|d, _| Ok(if d.is_valid() { s(&format_dt(d, "yyyy-MM-dd")) } else { V::Null })));
    add("toString", Box::new(|d, _| Ok(s(&iso(d).unwrap_or_else(|| "Invalid DateTime".into())))));
    add("toJSON", Box::new(|d, _| Ok(iso(d).map(|t| s(&t)).unwrap_or(V::Null))));
    add("setLocale", Box::new(|d, a| Ok(value(Dt { locale: to_str(&arg(a, 0)).unwrap_or_else(|_| d.locale.clone()), ..d.clone() }))));
    add("resolvedLocaleOptions", Box::new(|d, _| Ok(obj(vec![("locale", s(&d.locale)), ("numberingSystem", s("latn")), ("outputCalendar", s("gregory"))]))));
    add("equals", Box::new(|d, a| Ok(V::Bool(of(&arg(a, 0)).map(|o| o.ts == d.ts && o.is_valid() && d.is_valid()).unwrap_or(false)))));
    o
}
fn now() -> f64 { crate::adapters::js::port("Date.now", &[]).and_then(|r| r.ok()).and_then(|v| num_of(&v)).unwrap_or(0.0) }
pub fn now_value() -> V { value(Dt::utc(now())) }
/// parse by a format at the clock's now (AdapterLuxon's parse: "" is null)
pub fn parse_value(text: &str, fmt: &str) -> V { value(parse(text, fmt, now())) }
/// the same in a language
pub fn parse_value_in(text: &str, fmt: &str, locale: &str) -> V { value(parse_in(text, fmt, now(), locale)) }
// the locale an options object names (Luxon's opts.locale), en-US when none
fn locale_opt(o: &V) -> String { match property(o, &s("locale")) { Ok(V::Str(l)) => l.to_string(), _ => "en-US".into() } }

/// Luxon's ports (None: not luxon)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    let rest = id.strip_prefix("luxon.")?;
    let a = |i| arg(args, i);
    let (name, value_of) = match rest.strip_prefix("value.") { Some(x) => (x, true), None => (rest, false) };
    if value_of {
        let pid = format!("luxon.{}", name);
        return Some(Ok(match name {
            "DateTime" => obj(vec![("fromFormat", native(|a| port("luxon.DateTime.fromFormat", a).unwrap())), ("fromMillis", native(|a| port("luxon.DateTime.fromMillis", a).unwrap())), ("now", native(|a| port("luxon.DateTime.now", a).unwrap())), ("utc", native(|a| port("luxon.DateTime.utc", a).unwrap())), ("fromSeconds", native(|a| port("luxon.DateTime.fromSeconds", a).unwrap()))]),
            _ => native(move |args| port(&pid, args).unwrap_or(Ok(V::Undef))),
        }));
    }
    Some(match name {
        "DateTime.fromFormat" => Ok(parse_value_in(&to_str(&a(0)).unwrap_or_default(), &to_str(&a(1)).unwrap_or_default(), &locale_opt(&a(2)))),
        "DateTime.fromMillis" => match a(0) { V::Num(x) => Ok(value(Dt { locale: locale_opt(&a(1)), ..Dt::utc(x) })), v => Err(type_error(&format!("fromMillis requires a numerical input, but received a {} with value {}", to_str(&type_of(&v)).unwrap_or_default(), to_str(&v).unwrap_or_default()))) },
        "DateTime.fromSeconds" => match a(0) { V::Num(x) => Ok(value(Dt::utc(x * 1000.0))), _ => Err(type_error("fromSeconds requires a numerical input")) },
        "DateTime.now" | "DateTime.local" | "DateTime.utc" if args.is_empty() => Ok(now_value()),
        // a DateTime's member or method, receiver first
        m => { let recv = a(0); if of(&recv).is_some() { match property(&recv, &s(m)) { Ok(V::Func(_)) => method_call(&recv, &s(m), &args[1.min(args.len())..], false, false, m), other => other } } else { method_call(&recv, &s(m), &args[1.min(args.len())..], false, false, m) } }
    })
}
