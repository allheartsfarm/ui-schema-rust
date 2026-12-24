// Material UI's date pickers (@mui/x-date-pickers) answered in Rust (crate feature "ui-native"; --ui native|egui):
// LocalizationProvider with AdapterLuxon gives MuiPickersAdapterContext's { utils } (parse, formatByString, date,
// isValid ... over the Luxon engine of adapters/dates.rs), and every picker (DatePicker, TimePicker, DateTimePicker,
// their Desktop, Mobile and Static forms, and the DateField, TimeField, DateTimeField) renders one host element,
// ao-date, that egui draws (adapters/widgets_egui.rs): a labelled field showing the value in the picker's field format,
// a calendar to pick a day and, for times, hour, minute and AM/PM choices. A person's change reaches the picker's
// onChange(value, { validationError }) as Material UI gives it: a typed whole value parsed by the field format, a
// picked day keeping the value's time (a picked time keeping its day), an emptied field as null.
// Written from Material UI's documented props and the behaviour recorded from it (convert/test/rust-ui-dates.test.mjs).
use crate::adapters::dates::{self, Dt, Parts};
use crate::adapters::react;
use crate::rt::*;
use std::cell::RefCell;
use std::collections::HashMap;

pub const LIBRARY: &str = "@mui/x-date-pickers";

thread_local! {
    static MADE: RefCell<HashMap<String, V>> = RefCell::new(HashMap::new());
}
fn made(key: &str, make: impl FnOnce() -> V) -> V {
    if let Some(v) = MADE.with(|m| m.borrow().get(key).cloned()) { return v; }
    let v = make(); MADE.with(|m| m.borrow_mut().insert(key.to_string(), v.clone())); v
}

/// the pickers' ports (None: not @mui/x-date-pickers)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    if !(id.starts_with(LIBRARY) && matches!(id.as_bytes().get(LIBRARY.len()), Some(b'/') | Some(b'.'))) { return None; }
    let (lib, local, value) = match id.find(".value.") { Some(i) => (&id[..i], &id[i + 7..], true), None => match id.rfind('.') { Some(j) => (&id[..j], &id[j + 1..], false), None => (id, "", false) } };
    // a default import names the module (import DatePicker from '@mui/x-date-pickers/DatePicker')
    let name = if local == "default" { lib.rsplit('/').next().unwrap_or(local) } else { local };
    let thing = match name {
        "MuiPickersAdapterContext" => context(),
        "LocalizationProvider" => made("LocalizationProvider", || native(|a| localization_provider(&arg(a, 0)))),
        "AdapterLuxon" => made("AdapterLuxon", || obj(vec![("$$aoDateAdapter", s("luxon"))])),
        "AdapterDateFns" | "AdapterDateFnsV3" | "AdapterDayjs" | "AdapterMoment" => made(name, || obj(vec![("$$aoDateAdapter", s(name))])),
        "usePickersAdapter" | "useLocalizationContext" => made(name, || native(|_| Ok(react::port("react.useContext", &[context()]).unwrap_or(Ok(V::Undef))?))),
        _ => match picker_kind(name) {
            Some((kind, variant)) => made(name, || { let (k, v) = (kind.to_string(), variant.to_string()); native(move |a| picker(&k, &v, &arg(a, 0))) }),
            None => return Some(Err(type_error(&format!("{} has no Rust adapter yet (adapters/pickers.rs)", id)))),
        },
    };
    Some(if value || !matches!(thing, V::Func(_)) { Ok(thing) } else { call(&thing, args) })
}
fn picker_kind(name: &str) -> Option<(&'static str, &'static str)> {
    let (variant, rest) = if let Some(r) = name.strip_prefix("Desktop") { ("desktop", r) } else if let Some(r) = name.strip_prefix("Mobile") { ("mobile", r) } else if let Some(r) = name.strip_prefix("Static") { ("static", r) } else { ("desktop", name) };
    Some(match rest {
        "DatePicker" => ("date", variant), "TimePicker" => ("time", variant), "DateTimePicker" => ("date-time", variant),
        "DateField" => ("date", "field"), "TimeField" => ("time", "field"), "DateTimeField" => ("date-time", "field"),
        "DateCalendar" => ("date", "static"),
        _ => return None,
    })
}
fn context() -> V { made("$$context", || react::port("react.createContext", &[V::Null]).and_then(|r| r.ok()).unwrap_or(V::Null)) }

// ---- the adapter's utils -------------------------------------------------------------------------------------------
/// AdapterLuxon's utils over the Rust date engine (locale en-US)
fn utils() -> V {
    made("$$utils", || {
        let u = obj(vec![("lib", s("luxon")), ("locale", s("en-US"))]);
        let add = |name: &str, f: fn(&[V]) -> R| { let _ = put(&u, &s(name), native(f)); };
        add("parse", |a| { let t = to_str(&arg(a, 0)).unwrap_or_default(); if t.is_empty() { return Ok(V::Null); } Ok(dates::parse_value(&t, &to_str(&arg(a, 1)).unwrap_or_default())) });
        add("formatByString", |a| Ok(s(&dates::format_dt(&date_of(&arg(a, 0))?, &to_str(&arg(a, 1)).unwrap_or_default()))));
        add("isValid", |a| Ok(V::Bool(dates::of(&arg(a, 0)).map(|d| d.is_valid()).unwrap_or(false))));
        add("date", |a| Ok(match arg(a, 0) { V::Null => V::Null, V::Undef => dates::now_value(), V::Str(t) => dates::parse_value(&t, "yyyy-MM-dd'T'HH:mm:ss.SSSZZ"), v => v }));
        add("getCurrentLocaleCode", |_| Ok(s("en-US")));
        add("is12HourCycleInCurrentLocale", |_| Ok(V::Bool(true)));
        add("toJsDate", |a| Ok(n(date_of(&arg(a, 0))?.ts)));
        add("isEqual", |a| Ok(V::Bool(match (dates::of(&arg(a, 0)), dates::of(&arg(a, 1))) { (None, None) => matches!((arg(a, 0), arg(a, 1)), (V::Null, V::Null)), (Some(x), Some(y)) => x.ts == y.ts, _ => false })));
        let _ = put(&u, &s("formats"), obj(vec![("keyboardDate", s("D")), ("fullTime12h", s("hh:mm a")), ("fullTime24h", s("HH:mm")), ("year", s("yyyy")), ("month", s("LLLL")), ("dayOfMonth", s("d"))]));
        u
    })
}
fn date_of(v: &V) -> Result<Dt, V> { dates::of(v).ok_or_else(|| type_error("value.setLocale is not a function")) }

fn p(props: &V, k: &str) -> V { property(props, &s(k)).unwrap_or(V::Undef) }
fn el(tag: &str, props: Vec<(&str, V)>, kids: Vec<V>) -> R { let mut a = vec![s(tag), obj(props.into_iter().filter(|(_, v)| !matches!(v, V::Undef)).collect())]; a.extend(kids); react::element(&a) }

fn localization_provider(props: &V) -> R {
    let adapter = p(props, "dateAdapter");
    let which = to_str(&property(&adapter, &s("$$aoDateAdapter"))?).unwrap_or_default();
    if which != "luxon" { return Err(type_error(&format!("the Rust date pickers answer AdapterLuxon only, not {}", if which.is_empty() { "this adapter".to_string() } else { which }))); }
    let locale = p(props, "adapterLocale");
    if !matches!(locale, V::Undef | V::Null) && !matches!(&locale, V::Str(t) if t.starts_with("en")) { return Err(type_error(&format!("the Rust date engine answers the locale en-US only, not {}", to_str(&locale)?))); }
    let value = obj(vec![("utils", utils()), ("localeText", obj(vec![])), ("defaultDates", obj(vec![]))]);
    let provider = property(&context(), &s("Provider"))?;
    react::element(&[provider, obj(vec![("value", value)]), p(props, "children")])
}

// ---- pickers -------------------------------------------------------------------------------------------------------
/// the field's format, as Material UI's field writes the value for en-US (the `format` prop wins)
pub fn field_format(kind: &str, ampm: bool, views: &[String], given: &str) -> String {
    if !given.is_empty() { return given.to_string(); }
    let secs = views.iter().any(|v| v == "seconds");
    let time = match (ampm, secs) { (true, false) => "hh:mm a", (true, true) => "hh:mm:ss a", (false, false) => "HH:mm", (false, true) => "HH:mm:ss" };
    match kind { "time" => time.to_string(), "date" => "MM/dd/yyyy".to_string(), _ => format!("MM/dd/yyyy {}", time) }
}
/// Material UI's placeholder for a field format: each section's letters as it shows them (MM/DD/YYYY, hh:mm aa)
pub fn placeholder(fmt: &str) -> String {
    dates::split_format(fmt).iter().map(|t| if t.literal { t.val.clone() } else { match t.val.as_str() { "yyyy" | "y" => "YYYY".into(), "yy" => "YY".into(), "MM" | "M" | "LL" => "MM".into(), "MMM" | "MMMM" | "LLLL" => "MMMM".into(), "dd" | "d" => "DD".into(), "HH" | "H" | "hh" | "h" => "hh".into(), "mm" | "m" => "mm".into(), "ss" | "s" => "ss".into(), "a" => "aa".into(), x => x.to_string() } }).collect()
}
fn views_of(v: &V) -> Vec<String> { match v { V::Arr(xs) => xs.borrow().iter().filter_map(|x| to_str(x).ok()).collect(), _ => vec![] } }
// the slot props a picker hands its text field (slotProps.textField, or the older renderInput's are not read)
fn text_field_props(props: &V) -> V { property(&p(props, "slotProps"), &s("textField")).unwrap_or(V::Undef) }

fn picker(kind: &str, variant: &str, props: &V) -> R {
    let value = p(props, "value");
    let ampm = match p(props, "ampm") { V::Undef | V::Null => true, v => truthy(&v) };
    let given = to_str(&p(props, "format")).ok().filter(|_| !matches!(p(props, "format"), V::Undef | V::Null)).unwrap_or_default();
    let fmt = field_format(kind, ampm, &views_of(&p(props, "views")), &given);
    let default_format = given.is_empty();
    let shown = match dates::of(&value) { Some(d) if d.is_valid() => dates::format_dt(&d, &fmt), _ => String::new() };
    let user = p(props, "onChange");
    let tf = text_field_props(props);
    // a change from the field or a choice: the new value to the picker's onChange, as Material UI calls it
    let (k2, value2, user2, fmt2) = (kind.to_string(), value.clone(), user.clone(), fmt.clone());
    let commit = native(move |a| {
        let next = resolve(&k2, &value2, &fmt2, default_format, &arg(a, 0))?;
        if let Some(next) = next { if let V::Func(_) = &user2 { call(&user2, &[next, obj(vec![("validationError", V::Null)])])?; } }
        Ok(V::Undef)
    });
    let label = p(props, "label");
    let kids = if matches!(label, V::Undef | V::Null) { vec![] } else { vec![el("ao-label", vec![("required", p(&tf, "required"))], vec![label])?] };
    let d = dates::of(&value).filter(|d| d.is_valid());
    let parts = d.as_ref().map(|d| d.parts());
    let num = |f: fn(&Parts) -> i64| parts.as_ref().map(|x| n(f(x) as f64)).unwrap_or(V::Null);
    el("ao-date", vec![
        ("kind", s(kind)), ("variant", s(variant)), ("text", s(&shown)), ("format", s(&fmt)), ("read", s(&read_format(&fmt, default_format))), ("placeholder", s(&placeholder(&fmt))), ("ampm", V::Bool(ampm)),
        ("year", num(|x| x.year)), ("month", num(|x| x.month)), ("day", num(|x| x.day)), ("hour", num(|x| x.hour)), ("minute", num(|x| x.minute)),
        ("disabled", p(props, "disabled")), ("readOnly", p(props, "readOnly")), ("error", p(&tf, "error")), ("helperText", p(&tf, "helperText")), ("required", p(&tf, "required")),
        ("onCommit", commit),
    ], kids)
}

/// what a change makes the value: Some(new value) to give onChange, None for nothing to give.
/// A change is {text} (the field's whole text), {day: [y, m, d]} (a picked day) or {time: [h, m]} (a picked time)
/// the format typed text is read with: the default formats as Material UI's AdapterLuxon reads them, the date part
/// with Luxon's "D" macro (M/d/yyyy in en-US, so 6/2/2026 is accepted though the field shows 06/02/2026)
pub fn read_format(fmt: &str, default_format: bool) -> String { if default_format { fmt.replacen("MM/dd/yyyy", "D", 1) } else { fmt.to_string() } }
fn resolve(kind: &str, value: &V, fmt: &str, default_format: bool, change: &V) -> Result<Option<V>, V> {
    let now = dates::of(&dates::now_value()).unwrap_or_else(|| Dt::utc(0.0));
    let base = dates::of(value).filter(|d| d.is_valid());
    if let V::Str(t) = property(change, &s("text"))? {
        if t.is_empty() { return Ok(if base.is_some() { Some(V::Null) } else { None }); }
        let parsed = dates::parse(&t, &read_format(fmt, default_format), now.ts);
        if !parsed.is_valid() { return Ok(Some(V::Null)); }
        // a date field keeps the value's time (and a time field its day), as Material UI merges a typed section set
        let mut pp = parsed.parts();
        if let Some(b) = &base { let bp = b.parts(); if kind == "date" { pp.hour = bp.hour; pp.minute = bp.minute; pp.second = bp.second; pp.ms = bp.ms; } if kind == "time" { pp.year = bp.year; pp.month = bp.month; pp.day = bp.day; } }
        else if kind == "date" { pp.hour = 0; pp.minute = 0; pp.second = 0; pp.ms = 0; }
        return Ok(Some(dates::value(Dt::utc(dates::ts_of(&pp, 0)))));
    }
    let nums = |k: &str| -> Result<Option<Vec<i64>>, V> { Ok(match property(change, &s(k))? { V::Arr(xs) => Some(xs.borrow().iter().map(|x| to_num(x).map(|f| f as i64)).collect::<Result<Vec<_>, V>>()?), _ => None }) };
    let mut pp = base.as_ref().map(|b| b.parts()).unwrap_or_else(|| { let mut x = now.parts(); x.hour = 0; x.minute = 0; x.second = 0; x.ms = 0; x });
    if let Some(d) = nums("day")? { pp.year = d[0]; pp.month = d[1]; pp.day = d[2].min(dates::days_in_month(d[0], d[1])); }
    else if let Some(t) = nums("time")? { pp.hour = t[0]; pp.minute = t[1]; if base.is_none() { let x = now.parts(); pp.year = x.year; pp.month = x.month; pp.day = x.day; } }
    else { return Ok(None); }
    Ok(Some(dates::value(Dt::utc(dates::ts_of(&pp, 0)))))
}
