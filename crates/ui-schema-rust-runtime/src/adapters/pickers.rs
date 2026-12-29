// Material UI's date pickers (@mui/x-date-pickers) answered in Rust (crate feature "ui-native"; --ui native|egui):
// LocalizationProvider makes MuiPickersAdapterContext's { utils } as Material UI does, `new dateAdapter({ locale })`:
// the adapter is the library's own (AdapterLuxon translated with the package, over Luxon translated: --libraries), and
// every date the pickers read, write or move goes through its methods (parse, formatByString, getYear, setMonth ...);
// every picker (DatePicker, TimePicker, DateTimePicker,
// their Desktop, Mobile and Static forms, and the DateField, TimeField, DateTimeField) renders one host element,
// ao-date, that egui draws (adapters/widgets_egui.rs): a labelled field showing the value in the picker's field format,
// a calendar to pick a day and, for times, hour, minute and AM/PM choices. A person's change reaches the picker's
// onChange(value, { validationError }) as Material UI gives it: a typed whole value parsed by the field format, a
// picked day keeping the value's time (a picked time keeping its day), an emptied field as null.
// Written from Material UI's documented props and the behaviour recorded from it (convert/test/rust-ui-dates.test.mjs).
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
        // (an adapter module the package didn't translate: its date library has no Rust form here)
        n if n.starts_with("Adapter") => return Some(Err(type_error(&format!("{} is not translated: translate its date library with the package (rust.mjs --libraries)", id)))),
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

// ---- the adapter -------------------------------------------------------------------------------------------------
// a method of the adapter instance (Material UI's MuiPickersAdapter: the same names whichever date library it wraps)
fn m(u: &V, name: &str, args: &[V]) -> R { method_call(u, &s(name), args, false, false, name) }
fn valid(u: &V, v: &V) -> Result<bool, V> { Ok(!matches!(v, V::Null | V::Undef) && truthy(&m(u, "isValid", &[v.clone()])?)) }
fn int(u: &V, name: &str, v: &V) -> Result<i64, V> { Ok(to_num(&m(u, name, &[v.clone()])?)? as i64) }

fn p(props: &V, k: &str) -> V { property(props, &s(k)).unwrap_or(V::Undef) }
fn el(tag: &str, props: Vec<(&str, V)>, kids: Vec<V>) -> R { let mut a = vec![s(tag), obj(props.into_iter().filter(|(_, v)| !matches!(v, V::Undef)).collect())]; a.extend(kids); react::element(&a) }

fn localization_provider(props: &V) -> R {
    let adapter = p(props, "dateAdapter");
    if !matches!(adapter, V::Obj(_) | V::Func(_)) { return Err(type_error("MUI X: LocalizationProvider needs a dateAdapter")); }
    let locale = p(props, "adapterLocale");
    // one instance per adapter and language, as a provider keeps its utils between renders
    let key = format!("$$utils {} {}", to_str(&property(&adapter, &s("name"))?).unwrap_or_default(), to_str(&locale).unwrap_or_default());
    let utils = if let Some(u) = MADE.with(|m| m.borrow().get(&key).cloned()) { u } else {
        let opts = if matches!(locale, V::Undef | V::Null) { obj(vec![]) } else { obj(vec![("locale", locale.clone())]) };
        let u = crate::adapters::js::port("construct", &[adapter.clone(), opts]).unwrap_or_else(|| Err(type_error("dateAdapter is not a constructor")))?;
        MADE.with(|m| m.borrow_mut().insert(key, u.clone())); u
    };
    let value = obj(vec![("utils", utils), ("localeText", obj(vec![])), ("defaultDates", obj(vec![]))]);
    let provider = property(&context(), &s("Provider"))?;
    react::element(&[provider, obj(vec![("value", value)]), p(props, "children")])
}
// the pickers' LocalizationProvider's utils (Material UI refuses a picker outside one)
fn current_utils() -> R {
    let ctx = react::port("react.useContext", &[context()]).and_then(|r| r.ok()).unwrap_or(V::Undef);
    match property(&ctx, &s("utils")) { Ok(u @ V::Obj(_)) => Ok(u), _ => Err(error("Error", "MUI X: Can not find the date and time pickers localization context.")) }
}

// ---- pickers -------------------------------------------------------------------------------------------------------
/// a format's tokens: runs of one letter, 'quoted' text and other characters as literals (the LDML-style formats the
/// adapters write)
pub fn tokens(fmt: &str) -> Vec<(bool, String)> {
    let cs: Vec<char> = fmt.chars().collect();
    let mut out: Vec<(bool, String)> = vec![];
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '\'' { let mut k = i + 1; while k < cs.len() && cs[k] != '\'' { k += 1; } out.push((true, cs[i..(k + 1).min(cs.len())].iter().collect())); i = k + 1; continue; }
        let mut k = i; while k < cs.len() && cs[k] == c { k += 1; }
        if c.is_ascii_alphabetic() { out.push((false, cs[i..k].iter().collect())); } else { match out.last_mut() { Some((true, t)) if !t.starts_with('\'') => t.push_str(&cs[i..k].iter().collect::<String>()), _ => out.push((true, cs[i..k].iter().collect())) } }
        i = k;
    }
    out
}
/// the field's date part: the adapter's keyboardDate expanded in its language (expandFormat), each number section two
/// digits wide as Material UI's field shows it (en-US: MM/dd/yyyy, de: dd.MM.yyyy)
pub fn field_date(u: &V) -> Result<String, V> {
    let d = to_str(&m(u, "expandFormat", &[property(&property(u, &s("formats"))?, &s("keyboardDate"))?])?)?;
    Ok(tokens(&d).iter().map(|(lit, t)| if *lit { t.clone() } else { match t.as_str() { "M" | "L" => "MM".into(), "d" => "dd".into(), "y" | "yyyyy" => "yyyy".into(), x => x.to_string() } }).collect())
}
/// the field's format, as Material UI's field writes the value in the language (the `format` prop wins)
pub fn field_format(kind: &str, ampm: bool, views: &[String], given: &str, u: &V) -> Result<String, V> {
    if !given.is_empty() { return Ok(given.to_string()); }
    let secs = views.iter().any(|v| v == "seconds");
    let time = match (ampm, secs) { (true, false) => "hh:mm a", (true, true) => "hh:mm:ss a", (false, false) => "HH:mm", (false, true) => "HH:mm:ss" };
    Ok(match kind { "time" => time.to_string(), "date" => field_date(u)?, _ => format!("{} {}", field_date(u)?, time) })
}
/// Material UI's placeholder for a field format: each section's letters as it shows them (MM/DD/YYYY, hh:mm aa)
pub fn placeholder(fmt: &str) -> String {
    tokens(fmt).iter().map(|(lit, t)| if *lit { t.trim_matches('\'').to_string() } else { match t.as_str() { "yyyy" | "y" => "YYYY".into(), "yy" => "YY".into(), "MM" | "M" | "LL" => "MM".into(), "MMM" | "MMMM" | "LLLL" => "MMMM".into(), "dd" | "d" => "DD".into(), "HH" | "H" | "hh" | "h" => "hh".into(), "mm" | "m" => "mm".into(), "ss" | "s" => "ss".into(), "a" => "aa".into(), x => x.to_string() } }).collect()
}
fn views_of(v: &V) -> Vec<String> { match v { V::Arr(xs) => xs.borrow().iter().filter_map(|x| to_str(x).ok()).collect(), _ => vec![] } }
// the slot props a picker hands its text field (slotProps.textField, or the older renderInput's are not read)
fn text_field_props(props: &V) -> V { property(&p(props, "slotProps"), &s("textField")).unwrap_or(V::Undef) }
/// a date of these fields, made by the adapter (its date() of ISO text) in its language
fn made_date(u: &V, y: i64, mo: i64, d: i64, h: i64, mi: i64) -> R { m(u, "date", &[s(&format!("{:04}-{:02}-{:02}T{:02}:{:02}:00.000", y, mo, d, h, mi))]) }

fn picker(kind: &str, variant: &str, props: &V) -> R {
    let u = current_utils()?;
    let value = p(props, "value");
    let locale = to_str(&m(&u, "getCurrentLocaleCode", &[])?)?;
    // no ampm: the language's clock (Material UI asks utils.is12HourCycleInCurrentLocale)
    let ampm = match p(props, "ampm") { V::Undef | V::Null => truthy(&m(&u, "is12HourCycleInCurrentLocale", &[])?), v => truthy(&v) };
    let given = to_str(&p(props, "format")).ok().filter(|_| !matches!(p(props, "format"), V::Undef | V::Null)).unwrap_or_default();
    let fmt = field_format(kind, ampm, &views_of(&p(props, "views")), &given, &u)?;
    let default_format = given.is_empty();
    // typed text is read with the adapter's keyboardDate (Luxon's "D": 6/2/2026 is accepted though the field shows 06/02/2026)
    let read = if default_format { fmt.replacen(&field_date(&u)?, &to_str(&property(&property(&u, &s("formats"))?, &s("keyboardDate"))?)?, 1) } else { fmt.clone() };
    let ok = valid(&u, &value)?;
    let shown = if ok { to_str(&m(&u, "formatByString", &[value.clone(), s(&fmt)])?)? } else { String::new() };
    let user = p(props, "onChange");
    let tf = text_field_props(props);
    // a change from the field or a choice: the new value to the picker's onChange, as Material UI calls it
    let (k2, value2, user2, read2, u2) = (kind.to_string(), value.clone(), user.clone(), read.clone(), u.clone());
    let commit = native(move |a| {
        let next = resolve(&u2, &k2, &value2, &read2, &arg(a, 0))?;
        if let Some(next) = next { if let V::Func(_) = &user2 { call(&user2, &[next, obj(vec![("validationError", V::Null)])])?; } }
        Ok(V::Undef)
    });
    // what the drawing asks of the adapter: whether typed text reads as a date, and a day written in a format
    let (u3, read3, u4) = (u.clone(), read.clone(), u.clone());
    let check = native(move |a| { let t = to_str(&arg(a, 0))?; if t.is_empty() { return Ok(V::Bool(true)); } let d = m(&u3, "parse", &[s(&t), s(&read3)])?; Ok(V::Bool(valid(&u3, &d)?)) });
    let write = native(move |a| { let x: Vec<i64> = (0..5).map(|i| to_num(&arg(a, i)).map(|f| f as i64)).collect::<Result<_, V>>()?; let d = made_date(&u4, x[0], x[1], x[2], x[3], x[4])?; m(&u4, "formatByString", &[d, arg(a, 5)]) });
    let today = m(&u, "date", &[])?;
    let label = p(props, "label");
    let kids = if matches!(label, V::Undef | V::Null) { vec![] } else { vec![el("ao-label", vec![("required", p(&tf, "required"))], vec![label])?] };
    let num = |name: &str, plus: i64| -> R { Ok(if ok { n((int(&u, name, &value)? + plus) as f64) } else { V::Null }) };
    el("ao-date", vec![
        ("kind", s(kind)), ("variant", s(variant)), ("text", s(&shown)), ("format", s(&fmt)), ("read", s(&read)), ("placeholder", s(&placeholder(&fmt))), ("ampm", V::Bool(ampm)), ("locale", s(&locale)),
        ("year", num("getYear", 0)?), ("month", num("getMonth", 1)?), ("day", num("getDate", 0)?), ("hour", num("getHours", 0)?), ("minute", num("getMinutes", 0)?),
        ("todayYear", n(int(&u, "getYear", &today)? as f64)), ("todayMonth", n((int(&u, "getMonth", &today)? + 1) as f64)),
        ("disabled", p(props, "disabled")), ("readOnly", p(props, "readOnly")), ("error", p(&tf, "error")), ("helperText", p(&tf, "helperText")), ("required", p(&tf, "required")),
        ("onCommit", commit), ("check", check), ("write", write),
    ], kids)
}

/// what a change makes the value: Some(new value) to give onChange, None for nothing to give.
/// A change is {text} (the field's whole text), {day: [y, m, d]} (a picked day) or {time: [h, m]} (a picked time);
/// typed text is read with `read`, every date made and moved by the adapter
fn resolve(u: &V, kind: &str, value: &V, read: &str, change: &V) -> Result<Option<V>, V> {
    let base = if valid(u, value)? { Some(value.clone()) } else { None };
    let set = |d: V, name: &str, x: i64| m(u, name, &[d, n(x as f64)]);
    if let V::Str(t) = property(change, &s("text"))? {
        if t.is_empty() { return Ok(if base.is_some() { Some(V::Null) } else { None }); }
        let parsed = m(u, "parse", &[s(&t), s(read)])?;
        if !valid(u, &parsed)? { return Ok(Some(V::Null)); }
        // a date field keeps the value's time (and a time field its day), as Material UI merges a typed section set
        let out = match (&base, kind) {
            (Some(b), "date") => { let d = set(parsed, "setHours", int(u, "getHours", b)?)?; let d = set(d, "setMinutes", int(u, "getMinutes", b)?)?; let d = set(d, "setSeconds", int(u, "getSeconds", b)?)?; set(d, "setMilliseconds", int(u, "getMilliseconds", b)?)? }
            (Some(b), "time") => { let d = set(parsed, "setYear", int(u, "getYear", b)?)?; let d = set(d, "setMonth", int(u, "getMonth", b)?)?; set(d, "setDate", int(u, "getDate", b)?)? }
            (None, "date") => m(u, "startOfDay", &[parsed])?,
            _ => parsed,
        };
        return Ok(Some(out));
    }
    let nums = |k: &str| -> Result<Option<Vec<i64>>, V> { Ok(match property(change, &s(k))? { V::Arr(xs) => Some(xs.borrow().iter().map(|x| to_num(x).map(|f| f as i64)).collect::<Result<Vec<_>, V>>()?), _ => None }) };
    let start = match &base { Some(b) => b.clone(), None => m(u, "startOfDay", &[m(u, "date", &[])?])? };
    if let Some(d) = nums("day")? {
        // the year, then the month (the day kept within it), then the day within the month
        let x = set(start, "setYear", d[0])?; let x = set(x, "setMonth", d[1] - 1)?;
        let last = int(u, "getDaysInMonth", &x)?;
        return Ok(Some(set(x, "setDate", d[2].min(last))?));
    }
    if let Some(t) = nums("time")? { let x = set(start, "setHours", t[0])?; return Ok(Some(set(x, "setMinutes", t[1])?)); }
    Ok(None)
}
