// The language's Date and Intl (ECMA-262 Date, ECMA-402 Intl) for translated code: a library that keeps time or
// writes dates for people (Luxon) runs on these as it runs on the host's.
// Date: the time value (ms since 1970 UTC), its UTC and local fields (the system zone is UTC, as the engine's host is),
// setters, Date.UTC, Date.parse of ISO text, toISOString.
// Intl: DateTimeFormat (format, formatToParts, resolvedOptions), NumberFormat (latn digits), Locale (week info), from
// the host's CLDR data as the language table holds it (date_locales.rs, written by rust-js/date-locales.mjs from what
// Intl itself answers): an option set the table holds a pattern for (each preset's skeleton) is written by that
// pattern; one field asked alone, or the fields a library reads one part from (formatToParts), are written part by
// part; any other option set is refused (RangeError), never written in a made-up order.
use crate::adapters::date_locales::{self as table, Loc, LOCALES};
use crate::rt::*;
use std::cell::Cell;
use std::rc::Rc;

// ---- Date --------------------------------------------------------------------------------------------------------
/// a Date: its time value (NaN when invalid)
pub struct DateV(pub Cell<f64>);
impl Host for DateV { fn kind(&self) -> &'static str { "Date" } fn as_any(&self) -> &dyn std::any::Any { self } }
pub fn date_value(t: f64) -> V { V::Host(Rc::new(DateV(Cell::new(time_clip(t))))) }
pub fn date_of(v: &V) -> Option<&DateV> { match v { V::Host(h) => h.as_any().downcast_ref::<DateV>(), _ => None } }

const MS_DAY: f64 = 86_400_000.0;
fn time_clip(t: f64) -> f64 { if !t.is_finite() || t.abs() > 8.64e15 { f64::NAN } else { t.trunc() + 0.0 } }
/// days since 1970-01-01 of a civil date (month 1..12; any year)
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
/// the civil date of a day number: (year, month 1..12, day 1..31)
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}
/// MakeDay + MakeTime + MakeDate (month 0-based, any number of months, days, hours ... carried as JavaScript does)
pub fn make_date(y: f64, mo: f64, d: f64, h: f64, mi: f64, s: f64, ms: f64) -> f64 {
    if ![y, mo, d, h, mi, s, ms].iter().all(|x| x.is_finite()) { return f64::NAN; }
    let (y, mo) = (y.trunc(), mo.trunc());
    let ym = y + (mo / 12.0).floor();
    let mn = mo.rem_euclid(12.0);
    if ym.abs() > 400_000.0 { return f64::NAN; }
    let day = days_from_civil(ym as i64, mn as i64 + 1, 1) as f64 + d.trunc() - 1.0;
    day * MS_DAY + h.trunc() * 3_600_000.0 + mi.trunc() * 60_000.0 + s.trunc() * 1000.0 + ms.trunc()
}
/// a time value's fields: year, month 0..11, day 1..31, hours, minutes, seconds, ms, weekday 0 (Sunday) ..6
pub fn fields(t: f64) -> (i64, i64, i64, i64, i64, i64, i64, i64) {
    let day = (t / MS_DAY).floor() as i64;
    let ms_in = (t - day as f64 * MS_DAY) as i64;
    let (y, m, d) = civil_from_days(day);
    (y, m - 1, d, ms_in / 3_600_000, ms_in / 60_000 % 60, ms_in / 1000 % 60, ms_in % 1000, (day + 4).rem_euclid(7))
}
fn num_args(args: &[V]) -> Result<Vec<f64>, V> { args.iter().map(to_num).collect() }
/// new Date(...): now, a time value, a Date's, ISO text, or fields (the system zone is UTC)
pub fn construct(args: &[V]) -> R {
    Ok(date_value(match args.len() {
        0 => crate::bridge::clock_ms(),
        1 => match &args[0] {
            v if date_of(v).is_some() => date_of(v).unwrap().0.get(),
            V::Str(t) => parse(t),
            v => match v { V::Host(_) | V::Obj(_) | V::Arr(_) => { let p = to_primitive(v)?; if let V::Str(t) = &p { parse(t) } else { to_num(&p)? } } _ => to_num(v)? },
        },
        _ => { let a = num_args(args)?; let g = |i: usize, d: f64| a.get(i).copied().unwrap_or(d); let y = g(0, f64::NAN); let y = if (0.0..=99.0).contains(&y.trunc()) { 1900.0 + y.trunc() } else { y }; make_date(y, g(1, 0.0), g(2, 1.0), g(3, 0.0), g(4, 0.0), g(5, 0.0), g(6, 0.0)) }
    }))
}
fn to_primitive(v: &V) -> R { if let Some(d) = date_of(v) { return Ok(n(d.0.get())); } Ok(s(&to_str(v)?)) }
/// Date.UTC(year, month = 0, day = 1, ...)
pub fn utc(args: &[V]) -> R {
    let a = num_args(args)?; let g = |i: usize, d: f64| a.get(i).copied().unwrap_or(d);
    let y = g(0, f64::NAN); let y = if (0.0..=99.0).contains(&y.trunc()) { 1900.0 + y.trunc() } else { y };
    Ok(n(time_clip(make_date(y, g(1, 0.0), g(2, 1.0), g(3, 0.0), g(4, 0.0), g(5, 0.0), g(6, 0.0)))))
}
/// Date.parse: the date time string format (YYYY, YYYY-MM, YYYY-MM-DD, then THH:mm[:ss[.sss]] and Z or ±HH:mm; a
/// date alone is UTC, a time without an offset local, which is UTC here); ±YYYYYY years; anything else NaN
pub fn parse(t: &str) -> f64 {
    let re = regress::Regex::new(r"^([+-]\d{6}|\d{4})(?:-(\d{2})(?:-(\d{2}))?)?(?:T(\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?(Z|[+-]\d{2}:\d{2})?)?$").unwrap();
    let Some(m) = re.find(t) else { return f64::NAN };
    let g = |i: usize| m.group(i).map(|r| &t[r]);
    let num = |x: Option<&str>, d: f64| x.map(|v| v.parse::<f64>().unwrap_or(f64::NAN)).unwrap_or(d);
    let y = num(g(1), f64::NAN);
    if g(1).map(|x| x == "-000000").unwrap_or(false) { return f64::NAN; }
    let (mo, d, h, mi, sec) = (num(g(2), 1.0), num(g(3), 1.0), num(g(4), 0.0), num(g(5), 0.0), num(g(6), 0.0));
    let ms = g(7).map(|f| { let f = format!("{:0<3}", &f[..f.len().min(3)]); f.parse::<f64>().unwrap_or(0.0) }).unwrap_or(0.0);
    if !(1.0..=12.0).contains(&mo) || d < 1.0 || d > 31.0 || h > 24.0 || mi > 59.0 || sec > 59.0 || (h == 24.0 && (mi > 0.0 || sec > 0.0 || ms > 0.0)) { return f64::NAN; }
    let off = match g(8) { Some("Z") | None => 0.0, Some(o) => { let sign = if o.starts_with('-') { -1.0 } else { 1.0 }; sign * (o[1..3].parse::<f64>().unwrap_or(0.0) * 60.0 + o[4..6].parse::<f64>().unwrap_or(0.0)) } };
    time_clip(make_date(y, mo - 1.0, d, h, mi, sec, ms) - off * 60_000.0)
}
fn pad(x: i64, w: usize) -> String { format!("{:0w$}", x, w = w) }
pub fn iso_text(t: f64) -> Result<String, V> {
    if t.is_nan() { return Err(error("RangeError", "Invalid time value")); }
    let (y, mo, d, h, mi, s, ms, _) = fields(t);
    let ys = if (0..=9999).contains(&y) { pad(y, 4) } else { format!("{}{}", if y < 0 { "-" } else { "+" }, pad(y.abs(), 6)) };
    Ok(format!("{ys}-{}-{}T{}:{}:{}.{}Z", pad(mo + 1, 2), pad(d, 2), pad(h, 2), pad(mi, 2), pad(s, 2), pad(ms, 3)))
}
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// String(date): "Mon Jun 15 2026 13:07:09 GMT+0000 (Coordinated Universal Time)"
pub fn date_text(t: f64) -> String {
    if t.is_nan() { return "Invalid Date".into(); }
    let (y, mo, d, h, mi, s, _, wd) = fields(t);
    let ys = if y < 0 { format!("-{}", pad(-y, 6)) } else { pad(y, 4) };
    format!("{} {} {} {} {}:{}:{} GMT+0000 (Coordinated Universal Time)", DAYS[wd as usize], MONTHS[mo as usize], pad(d, 2), ys, pad(h, 2), pad(mi, 2), pad(s, 2))
}
/// whether a Date answers this method (local and UTC forms)
pub fn is_method(name: &str) -> bool {
    matches!(name.replace("UTC", "").as_str(), "getTime" | "valueOf" | "getFullYear" | "getMonth" | "getDate" | "getHours" | "getMinutes" | "getSeconds" | "getMilliseconds" | "getDay" | "getTimezoneOffset" | "setTime" | "setFullYear" | "setMonth" | "setDate" | "setHours" | "setMinutes" | "setSeconds" | "setMilliseconds" | "toISOString" | "toJSON" | "toString")
}
/// a Date's methods (local = UTC: the system zone is UTC)
pub fn method(d: &DateV, name: &str, args: &[V]) -> Option<R> {
    let t = d.0.get();
    let name = name.replace("UTC", "");
    let get = |f: fn((i64, i64, i64, i64, i64, i64, i64, i64)) -> i64| Some(Ok(n(if t.is_nan() { f64::NAN } else { f(fields(t)) as f64 })));
    let set = |pick: &dyn Fn(&[f64], (f64, f64, f64, f64, f64, f64, f64)) -> (f64, f64, f64, f64, f64, f64, f64), base_nan_ok: bool| -> Option<R> {
        let a = match num_args(args) { Ok(a) => a, Err(e) => return Some(Err(e)) };
        let cur = if t.is_nan() { if base_nan_ok { (f64::NAN, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0) } else { d.0.set(f64::NAN); return Some(Ok(n(f64::NAN))); } } else { let (y, mo, dd, h, mi, s, ms, _) = fields(t); (y as f64, mo as f64, dd as f64, h as f64, mi as f64, s as f64, ms as f64) };
        let (y, mo, dd, h, mi, s, ms) = pick(&a, cur);
        let v = time_clip(make_date(y, mo, dd, h, mi, s, ms));
        d.0.set(v);
        Some(Ok(n(v)))
    };
    let at = |a: &[f64], i: usize, cur: f64| a.get(i).copied().unwrap_or(cur);
    match name.as_str() {
        "getTime" | "valueOf" => Some(Ok(n(t))),
        "getFullYear" => get(|f| f.0), "getMonth" => get(|f| f.1), "getDate" => get(|f| f.2), "getHours" => get(|f| f.3),
        "getMinutes" => get(|f| f.4), "getSeconds" => get(|f| f.5), "getMilliseconds" => get(|f| f.6), "getDay" => get(|f| f.7),
        "getTimezoneOffset" => Some(Ok(n(if t.is_nan() { f64::NAN } else { 0.0 }))),
        "setTime" => { let v = match args.first().map(to_num).transpose() { Ok(x) => time_clip(x.unwrap_or(f64::NAN)), Err(e) => return Some(Err(e)) }; d.0.set(v); Some(Ok(n(v))) }
        "setFullYear" => set(&|a, c| (at(a, 0, f64::NAN), at(a, 1, c.1), at(a, 2, c.2), c.3, c.4, c.5, c.6), true),
        "setMonth" => set(&|a, c| (c.0, at(a, 0, f64::NAN), at(a, 1, c.2), c.3, c.4, c.5, c.6), false),
        "setDate" => set(&|a, c| (c.0, c.1, at(a, 0, f64::NAN), c.3, c.4, c.5, c.6), false),
        "setHours" => set(&|a, c| (c.0, c.1, c.2, at(a, 0, f64::NAN), at(a, 1, c.4), at(a, 2, c.5), at(a, 3, c.6)), false),
        "setMinutes" => set(&|a, c| (c.0, c.1, c.2, c.3, at(a, 0, f64::NAN), at(a, 1, c.5), at(a, 2, c.6)), false),
        "setSeconds" => set(&|a, c| (c.0, c.1, c.2, c.3, c.4, at(a, 0, f64::NAN), at(a, 1, c.6)), false),
        "setMilliseconds" => set(&|a, c| (c.0, c.1, c.2, c.3, c.4, c.5, at(a, 0, f64::NAN)), false),
        "toISOString" => Some(iso_text(t).map(|x| s(&x))),
        "toJSON" => Some(Ok(if t.is_nan() { V::Null } else { s(&iso_text(t).unwrap_or_default()) })),
        "toString" => Some(Ok(s(&date_text(t)))),
        _ => None,
    }
}

// ---- Intl --------------------------------------------------------------------------------------------------------
/// the Intl object: its constructors (RelativeTimeFormat and ListFormat are left out, so a library takes its own way)
pub fn intl() -> V {
    thread_local! { static INTL: V = make_intl(); }
    INTL.with(|v| v.clone())
}
fn make_intl() -> V {
    let dtf = native(|a| date_time_format(&arg(a, 0), &arg(a, 1)));
    let nf = native(|a| number_format(&arg(a, 0), &arg(a, 1)));
    let loc = native(|a| locale(&arg(a, 0)));
    let _ = put(&dtf, &s("supportedLocalesOf"), native(|a| supported(&arg(a, 0))));
    let _ = put(&nf, &s("supportedLocalesOf"), native(|a| supported(&arg(a, 0))));
    // `"getWeekInfo" in Intl.Locale.prototype`
    let _ = put(&loc, &s("prototype"), obj(vec![("getWeekInfo", native(|_| Ok(V::Undef)))]));
    obj(vec![("DateTimeFormat", dtf), ("NumberFormat", nf), ("Locale", loc)])
}
fn get(v: &V, k: &str) -> V { property(v, &s(k)).unwrap_or(V::Undef) }
fn opt(o: &V, k: &str) -> Result<Option<String>, V> { match get(o, k) { V::Undef => Ok(None), v => to_str(&v).map(Some) } }
/// a requested tag, canonical (language lower, script title, region upper), or the RangeError Intl gives
fn canonical(tag: &str) -> Result<String, V> {
    let ok = !tag.is_empty() && tag.split('-').enumerate().all(|(i, p)| !p.is_empty() && p.len() <= 8 && p.chars().all(|c| c.is_ascii_alphanumeric()) && (i > 0 || (p.len() >= 2 && p.chars().all(|c| c.is_ascii_alphabetic()))));
    if !ok { return Err(error("RangeError", &format!("Incorrect locale information provided"))); }
    let mut out = vec![]; let mut ext = false;
    for (i, p) in tag.split('-').enumerate() {
        if p.len() == 1 { ext = true; }
        out.push(if i == 0 || ext { p.to_ascii_lowercase() } else if p.len() == 4 && p.chars().all(|c| c.is_ascii_alphabetic()) { format!("{}{}", p[..1].to_ascii_uppercase(), p[1..].to_ascii_lowercase()) } else if p.len() == 2 || (p.len() == 3 && p.chars().all(|c| c.is_ascii_digit())) { p.to_ascii_uppercase() } else { p.to_ascii_lowercase() });
    }
    Ok(out.join("-"))
}
fn requested(locales: &V) -> Result<Vec<String>, V> {
    match locales { V::Undef => Ok(vec![]), V::Arr(xs) => xs.borrow().iter().map(|x| to_str(x).and_then(|t| canonical(&t))).collect(), v => Ok(vec![canonical(&to_str(v)?)?]) }
}
/// the language a request resolves to: (the tag answered, its table row, unicode extension keywords)
fn resolve(locales: &V) -> Result<(String, &'static Loc, Vec<(String, String)>), V> {
    for tag in requested(locales)? {
        let (base, ext) = match tag.find("-u-") { Some(i) => (tag[..i].to_string(), tag[i + 3..].to_string()), None => (tag.clone(), String::new()) };
        if let Some(i) = table::find(&base) {
            let words: Vec<&str> = ext.split('-').filter(|x| !x.is_empty()).collect();
            let mut kw = vec![]; let mut i2 = 0;
            while i2 < words.len() { if words[i2].len() == 2 { let v = words.get(i2 + 1).filter(|w| w.len() > 2).map(|w| w.to_string()).unwrap_or_default(); kw.push((words[i2].to_string(), v.clone())); i2 += if v.is_empty() { 1 } else { 2 }; } else { i2 += 1; } }
            let row = &LOCALES[i];
            // the tag as asked when its language is held (ICU writes a region as its language unless the table says otherwise)
            let lang = base.split('-').next().unwrap_or("");
            let answered = if row.tag.eq_ignore_ascii_case(&base) || row.tag.eq_ignore_ascii_case(lang) { base.clone() } else { row.tag.to_string() };
            return Ok((answered, row, kw));
        }
    }
    let i = table::find("en-US").unwrap_or(0);
    Ok(("en-US".into(), &LOCALES[i], vec![]))
}
fn supported(locales: &V) -> R { Ok(arr(requested(locales)?.into_iter().filter(|t| table::find(t.split("-u-").next().unwrap_or("")).is_some()).map(|t| s(&t)).collect())) }

const FIELDS: [&str; 11] = ["weekday", "era", "year", "month", "day", "dayPeriod", "hour", "minute", "second", "fractionalSecondDigits", "timeZoneName"];
struct Dtf { locale: String, loc: &'static Loc, zone: String, opts: Vec<(&'static str, String)>, hour_cycle: Option<String>, asked_cycle: Option<String>, numbering: String, calendar: String }
fn zone_of(z: Option<String>) -> Result<String, V> {
    match z {
        None => Ok("UTC".into()),
        Some(z) => match z.to_ascii_uppercase().as_str() {
            "UTC" | "ETC/UTC" | "GMT" | "ETC/GMT" | "ETC/UCT" | "UCT" | "ETC/ZULU" | "ZULU" | "ETC/UNIVERSAL" | "UNIVERSAL" | "ETC/GMT0" | "GMT0" | "ETC/GMT+0" | "ETC/GMT-0" | "GREENWICH" | "ETC/GREENWICH" => Ok("UTC".into()),
            // a named zone needs the zone database, which the language table doesn't hold
            _ => Err(error("RangeError", &format!("Invalid time zone specified: {z}"))),
        },
    }
}
fn date_time_format(locales: &V, options: &V) -> R {
    let (locale, loc, kw) = resolve(locales)?;
    let zone = zone_of(opt(options, "timeZone")?)?;
    let mut opts = vec![];
    for f in FIELDS { if let Some(v) = opt(options, f)? { opts.push((f, v)); } }
    for f in ["dateStyle", "timeStyle"] { if opt(options, f)?.is_some() { return Err(error("RangeError", &format!("Intl.DateTimeFormat {f} has no pattern in the language table"))); } }
    // (asked: an hourCycle, or hour12 as its cycle, as the table keys option sets)
    let asked_cycle = match (opt(options, "hourCycle")?, get(options, "hour12")) { (Some(h), _) => Some(h), (None, V::Bool(b)) => Some(if b { "h12".to_string() } else { "h23".to_string() }), _ => None };
    let hour_cycle = match (asked_cycle.clone(), get(options, "hour12")) { (_, V::Bool(true)) => Some("h12".to_string()), (_, V::Bool(false)) => Some("h23".to_string()), (Some(h), _) => Some(h), _ => kw.iter().find(|(k, _)| k == "hc").map(|(_, v)| v.clone()) };
    let numbering = opt(options, "numberingSystem")?.or_else(|| kw.iter().find(|(k, _)| k == "nu").map(|(_, v)| v.clone())).unwrap_or_else(|| "latn".into());
    let calendar = opt(options, "calendar")?.or_else(|| kw.iter().find(|(k, _)| k == "ca").map(|(_, v)| v.clone())).unwrap_or_else(|| "gregory".into());
    // no date or time field asked: the date, numeric (Intl's default)
    if !opts.iter().any(|(k, _)| !["era", "timeZoneName"].contains(k)) { opts.extend([("year", "numeric".to_string()), ("month", "numeric".to_string()), ("day", "numeric".to_string())]); }
    let d = Rc::new(Dtf { locale, loc, zone, opts, hour_cycle, asked_cycle, numbering, calendar });
    let (d1, d2, d3) = (d.clone(), d.clone(), d.clone());
    Ok(obj(vec![
        ("format", native(move |a| { let ps = parts(&d1, &arg(a, 0), true)?; Ok(s(&ps.iter().map(|(_, v)| v.as_str()).collect::<String>())) })),
        ("formatToParts", native(move |a| Ok(arr(parts(&d2, &arg(a, 0), false)?.into_iter().map(|(t, v)| obj(vec![("type", s(t)), ("value", s(&v))])).collect())))),
        ("resolvedOptions", native(move |_| Ok(resolved(&d3)))),
    ]))
}
fn hour12_of(d: &Dtf) -> bool { match d.hour_cycle.as_deref() { Some("h11") | Some("h12") => true, Some(_) => false, None => d.loc.hour12 } }
fn resolved(d: &Dtf) -> V {
    let mut kv: Vec<(&str, V)> = vec![("locale", s(&d.locale)), ("calendar", s(&d.calendar)), ("numberingSystem", s(&d.numbering)), ("timeZone", s(&d.zone))];
    if d.opts.iter().any(|(k, _)| *k == "hour") { let h12 = hour12_of(d); kv.push(("hourCycle", s(if h12 { "h12" } else { "h23" }))); kv.push(("hour12", V::Bool(h12))); }
    for (k, v) in &d.opts { kv.push((k, s(v))); }
    obj(kv)
}
/// the canonical text of the asked fields (and an asked hourCycle), as the table keys its patterns (the zone aside)
fn skeleton(d: &Dtf) -> String {
    let mut kv: Vec<(String, String)> = d.opts.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    if let Some(h) = &d.asked_cycle { kv.push(("hourCycle".into(), h.clone())); }
    kv.sort();
    kv.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(",")
}
fn date_arg(v: &V) -> Result<f64, V> {
    let t = match v { V::Undef => crate::bridge::clock_ms(), x => match date_of(x) { Some(d) => d.0.get(), None => to_num(x)? } };
    if t.is_nan() { return Err(error("RangeError", "Invalid time value")); }
    Ok(t)
}
/// the parts a date is written in: by the table's pattern for these options, else part by part (formatToParts only,
/// or one field alone)
fn parts(d: &Dtf, date: &V, whole: bool) -> Result<Vec<(&'static str, String)>, V> {
    if d.numbering != "latn" || d.calendar != "gregory" { return Err(error("RangeError", &format!("the language table writes dates in latn digits and the gregory calendar, not {} / {}", d.numbering, d.calendar))); }
    let t = date_arg(date)?;
    let key = skeleton(d);
    // the host's own layout for these options in this language (date-locales.mjs: proved on sample dates)
    if let Some(oi) = table::OPTION_SETS.iter().position(|k| *k == key) {
        if let Some(&(_, ti)) = d.loc.intl.iter().find(|(o, _)| *o as usize == oi) {
            let (tpl, lits) = table::TEMPLATES[ti as usize];
            let ps = from_template(t, tpl);
            if !whole || lits.is_empty() { return Ok(ps); }
            if lits == "!" { return Err(error("RangeError", &format!("Intl.DateTimeFormat options {key} have no proved format() text in {}", d.loc.tag))); }
            // format() writes the same values with its own literals between them
            let l: Vec<&str> = lits.split('\u{1f}').collect();
            let mut out = vec![];
            for (i, (ty, v)) in ps.into_iter().enumerate() { if ty == "literal" { continue; } out.push(("literal", l.get(i).copied().unwrap_or("").to_string())); out.push((ty, v)); }
            out.push(("literal", l.last().copied().unwrap_or("").to_string()));
            return Ok(merge(out));
        }
    }
    let fields: Vec<(&str, &str)> = d.opts.iter().map(|(k, v)| (*k, v.as_str())).collect();
    if whole && fields.len() > 1 { return Err(error("RangeError", &format!("Intl.DateTimeFormat options {key} have no pattern in the language table"))); }
    // one part each, the date's fields in the order a date is said (formatToParts: a library reads one part by its type)
    let standalone = fields.len() == 1;
    let mut out = vec![];
    for f in ["weekday", "era", "month", "day", "year", "hour", "minute", "second", "fractionalSecondDigits", "timeZoneName"] {
        let Some((_, v)) = fields.iter().find(|(k, _)| *k == f) else { continue };
        if !out.is_empty() { out.push(("literal", " ".to_string())); }
        let tok = match (f, *v) {
            ("weekday", "long") => if standalone { "cccc" } else { "EEEE" }, ("weekday", "short") => if standalone { "ccc" } else { "EEE" }, ("weekday", _) => if standalone { "ccccc" } else { "EEEEE" },
            ("era", "long") => "GG", ("era", "narrow") => "GGGGG", ("era", _) => "G",
            ("month", "long") => if standalone { "LLLL" } else { "MMMM" }, ("month", "short") => if standalone { "LLL" } else { "MMM" }, ("month", "narrow") => if standalone { "LLLLL" } else { "MMMMM" }, ("month", "2-digit") => "MM", ("month", _) => "M",
            ("day", "2-digit") => "dd", ("day", _) => "d", ("year", "2-digit") => "yy", ("year", _) => "y",
            ("hour", "2-digit") => if hour12_of(d) { "hh" } else { "HH" }, ("hour", _) => if hour12_of(d) { "h" } else { "H" },
            ("minute", "2-digit") => "mm", ("minute", _) => "m", ("second", "2-digit") => "ss", ("second", _) => "s",
            ("fractionalSecondDigits", "1") => "S", ("fractionalSecondDigits", "2") => "SS", ("fractionalSecondDigits", _) => "SSS",
            ("timeZoneName", "long") => "ZZZZZ", _ => "ZZZZ",
        };
        out.extend(render(d, t, tok));
        if f == "hour" && hour12_of(d) { out.push(("literal", " ".to_string())); out.extend(render(d, t, "a")); }
    }
    Ok(merge(out))
}
/// a date written by one of the table's layouts: type and how per part (date-locales.mjs howOf)
fn from_template(t: f64, tpl: &str) -> Vec<(&'static str, String)> {
    let (y, mo, day, h, mi, sec, _ms, wd) = fields(t);
    let year = if y > 0 { y } else { 1 - y };
    tpl.split('\u{1f}').map(|p| {
        let (ty, how) = p.split_once('\u{1e}').unwrap_or((p, ""));
        let ty: &'static str = match ty { "weekday" => "weekday", "era" => "era", "year" => "year", "month" => "month", "day" => "day", "dayPeriod" => "dayPeriod", "hour" => "hour", "minute" => "minute", "second" => "second", "timeZoneName" => "timeZoneName", "fractionalSecond" => "fractionalSecond", _ => "literal" };
        if ty == "literal" { return (ty, how.to_string()); }
        if let Some(text) = how.strip_prefix('=') { return (ty, text.to_string()); }
        if let Some(k) = how.strip_prefix('@') {
            let i = match ty { "month" => mo as usize, "weekday" => ((wd + 6) % 7) as usize, "era" => (y > 0) as usize, _ => (h >= 12) as usize };
            return (ty, k.parse::<usize>().ok().and_then(|k| table::LISTS.get(k)).and_then(|l| l.get(i)).map(|x| x.to_string()).unwrap_or_default());
        }
        let num = match ty { "month" => mo + 1, "day" => day, "minute" => mi, "second" => sec, _ => 0 };
        let v = match how {
            "y" => year.to_string(), "yy" => pad(year.rem_euclid(100), 2), "n" => num.to_string(), "nn" => pad(num, 2),
            "H" => h.to_string(), "HH" => pad(h, 2), "h" => { let x = h % 12; (if x == 0 { 12 } else { x }).to_string() } "hh" => { let x = h % 12; pad(if x == 0 { 12 } else { x }, 2) }
            "K" => (h % 12).to_string(), "KK" => pad(h % 12, 2), "k" => (if h == 0 { 24 } else { h }).to_string(), "kk" => pad(if h == 0 { 24 } else { h }, 2),
            _ => String::new(),
        };
        (ty, v)
    }).collect()
}
fn merge(ps: Vec<(&'static str, String)>) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = vec![];
    for (t, v) in ps { if t == "literal" { if let Some(last) = out.last_mut() { if last.0 == "literal" { last.1.push_str(&v); continue; } } } if !v.is_empty() || t != "literal" { out.push((t, v)); } }
    out
}
/// a pattern of the table (LDML-style letters, 'quoted' literals) written for a time value as typed parts
fn render(d: &Dtf, t: f64, pattern: &str) -> Vec<(&'static str, String)> {
    let (y, mo, day, h, mi, sec, ms, wd) = fields(t);
    let l = d.loc;
    let h12 = { let x = h % 12; if x == 0 { 12 } else { x } };
    let mut out = vec![];
    let cs: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '\'' {
            let mut lit = String::new(); i += 1;
            while i < cs.len() { if cs[i] == '\'' { if cs.get(i + 1) == Some(&'\'') { lit.push('\''); i += 2; continue; } i += 1; break; } lit.push(cs[i]); i += 1; }
            if lit.is_empty() { lit.push('\''); }
            out.push(("literal", lit)); continue;
        }
        if !c.is_ascii_alphabetic() { out.push(("literal", c.to_string())); i += 1; continue; }
        let mut k = i; while k < cs.len() && cs[k] == c { k += 1; }
        let w = k - i; i = k;
        let wdm = ((wd + 6) % 7) as usize; // Monday first
        let named = |list: &[&'static [&'static str; 12]; 6], at: usize| list[at][mo as usize].to_string();
        out.push(match (c, w) {
            ('y', 2) => ("year", pad(y.rem_euclid(100), 2)), ('y', _) => ("year", y.to_string()),
            ('M', 1) => ("month", (mo + 1).to_string()), ('M', 2) => ("month", pad(mo + 1, 2)), ('M', 3) => ("month", named(&l.months, 1)), ('M', 4) => ("month", named(&l.months, 0)), ('M', _) => ("month", named(&l.months, 2)),
            ('L', 1) => ("month", (mo + 1).to_string()), ('L', 2) => ("month", pad(mo + 1, 2)), ('L', 3) => ("month", named(&l.months, 4)), ('L', 4) => ("month", named(&l.months, 3)), ('L', _) => ("month", named(&l.months, 5)),
            ('d', 1) => ("day", day.to_string()), ('d', _) => ("day", pad(day, 2)),
            ('E', 4) => ("weekday", l.weekdays[0][wdm].to_string()), ('E', 5) => ("weekday", l.weekdays[2][wdm].to_string()), ('E', _) => ("weekday", l.weekdays[1][wdm].to_string()),
            ('c', 4) => ("weekday", l.weekdays[3][wdm].to_string()), ('c', 5) => ("weekday", l.weekdays[5][wdm].to_string()), ('c', _) => ("weekday", l.weekdays[4][wdm].to_string()),
            ('h', 1) => ("hour", h12.to_string()), ('h', _) => ("hour", pad(h12, 2)), ('H', 1) => ("hour", h.to_string()), ('H', _) => ("hour", pad(h, 2)),
            ('m', 1) => ("minute", mi.to_string()), ('m', _) => ("minute", pad(mi, 2)), ('s', 1) => ("second", sec.to_string()), ('s', _) => ("second", pad(sec, 2)),
            ('S', w) => ("fractionalSecond", pad(ms, 3)[..w.min(3)].to_string()),
            ('a', _) => ("dayPeriod", l.meridiems[if h < 12 { 0 } else { 1 }].to_string()),
            ('G', 1) => ("era", l.eras[0][if y > 0 { 1 } else { 0 }].to_string()), ('G', 2) => ("era", l.eras[1][if y > 0 { 1 } else { 0 }].to_string()), ('G', _) => ("era", l.eras[2][if y > 0 { 1 } else { 0 }].to_string()),
            ('Z', 4) => ("timeZoneName", l.utc[0].to_string()), ('Z', _) => ("timeZoneName", l.utc[1].to_string()),
            (c, w) => ("literal", c.to_string().repeat(w)),
        });
    }
    out
}

/// Intl.NumberFormat: latn digits, a minimum of integer digits, grouping off (the options a library pads numbers with)
fn number_format(locales: &V, options: &V) -> R {
    let (locale, _, kw) = resolve(locales)?;
    let numbering = opt(options, "numberingSystem")?.or_else(|| kw.iter().find(|(k, _)| k == "nu").map(|(_, v)| v.clone())).unwrap_or_else(|| "latn".into());
    let min_int = match get(options, "minimumIntegerDigits") { V::Undef => 1, v => to_num(&v)? as usize };
    let grouping = !matches!(get(options, "useGrouping"), V::Bool(false));
    let max_frac = match get(options, "maximumFractionDigits") { V::Undef => None, v => Some(to_num(&v)? as usize) };
    let (l2, n2) = (locale.clone(), numbering.clone());
    Ok(obj(vec![
        ("format", native(move |a| {
            let x = to_num(&arg(a, 0))?;
            if numbering != "latn" { return Err(error("RangeError", &format!("the language table writes numbers in latn digits, not {numbering}"))); }
            if grouping && x.abs() >= 1000.0 && !locale.starts_with("en") { return Err(error("RangeError", &format!("the language table has no digit grouping for {locale}"))); }
            if !x.is_finite() { return Ok(s(&to_str(&n(x))?)); }
            let x = match max_frac { Some(f) => { let p = 10f64.powi(f as i32); (x * p).round() / p } None => (x * 1000.0).round() / 1000.0 };
            let t = to_str(&n(x.abs()))?;
            let (int, frac) = match t.split_once('.') { Some((i, f)) => (i.to_string(), Some(f.to_string())), None => (t.clone(), None) };
            let mut int = format!("{:0>w$}", int, w = min_int);
            if grouping && int.len() > 3 { let b: Vec<char> = int.chars().collect(); let mut g = String::new(); for (i, ch) in b.iter().enumerate() { if i > 0 && (b.len() - i) % 3 == 0 { g.push(','); } g.push(*ch); } int = g; }
            Ok(s(&format!("{}{}{}", if x < 0.0 { "-" } else { "" }, int, frac.map(|f| format!(".{f}")).unwrap_or_default())))
        })),
        ("resolvedOptions", native(move |_| Ok(obj(vec![("locale", s(&l2)), ("numberingSystem", s(&n2))])))),
    ]))
}
/// Intl.Locale: the tag, and its week (first day 1 Monday .. 7 Sunday, the days its first week needs, the weekend)
fn locale(tag: &V) -> R {
    let (answered, loc, _) = resolve(tag)?;
    let asked = canonical(&to_str(tag)?)?;
    let (first, min) = loc.week;
    let week = move || obj(vec![("firstDay", n(first as f64)), ("minimalDays", n(min as f64)), ("weekend", arr(loc.weekend.iter().map(|d| n(*d as f64)).collect()))]);
    let w2 = week.clone();
    Ok(obj(vec![
        ("baseName", s(asked.split("-u-").next().unwrap_or(&asked))), ("language", s(asked.split('-').next().unwrap_or(""))),
        ("getWeekInfo", native(move |_| Ok(week()))), ("weekInfo", w2()), ("toString", native(move |_| Ok(s(&answered)))),
    ]))
}
