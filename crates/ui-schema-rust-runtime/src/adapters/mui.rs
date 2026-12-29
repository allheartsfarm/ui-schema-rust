// Material UI's ports answered in Rust (crate feature "ui-native"; --ui native|egui): each component is a component of
// the Rust runtime (adapters/react.rs) that renders host elements egui draws (adapters/egui.rs's ao-* tags and plain
// HTML tags), keeping what its props mean: label, helperText, error, required, disabled, value/checked, multiline,
// select options, and onChange's event shape (target.value / target.checked, and Material UI's second argument).
// Which export is which behaviour is one table, adapters/mui.json (written into the crate as mui_table.rs); nothing
// here names a package that uses Material UI. Written from Material UI's documented props, not from its source.
use crate::adapters::mui_table as table;
use crate::adapters::react;
use crate::rt::*;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    // one value per export for good: a component's identity places its state in the tree, so it never changes
    static MADE: RefCell<crate::adapters::reads::FxMap<String, V>> = RefCell::new(Default::default());
    // the contexts Material UI's parts share: form control, radio group, accordion
    static CONTEXTS: RefCell<HashMap<&'static str, V>> = RefCell::new(HashMap::new());
}

// "<library>.value.<local>" or "<library>.<name>" (as convert/src/steps/writers/rust-js/mui-table.mjs splits it)
fn split(id: &str) -> (&str, &str, bool) {
    if let Some(i) = id.find(".value.") { return (&id[..i], &id[i + 7..], true); }
    match id.rfind('.') { Some(j) => (&id[..j], &id[j + 1..], false), None => (id, "", false) }
}
fn in_library(lib: &str, of: &str) -> bool { lib == of || (lib.starts_with(of) && lib.as_bytes().get(of.len()) == Some(&b'/')) }

/// the table row for a port: (export, kind); None when the port's library isn't one this adapter answers
fn row(id: &str) -> Option<Result<(String, String), V>> {
    let (lib, local, _) = split(id);
    if !table::LIBRARIES.iter().any(|l| in_library(lib, l)) { return None; }
    let last = lib.rsplit('/').next().unwrap_or(lib);
    if in_library(lib, table::ICON_LIBRARY) { return Some(Ok((if lib == table::ICON_LIBRARY { local } else { last }.to_string(), "icon".into()))); }
    for name in [local, last] { if let Some((e, k, _, _)) = table::EXPORTS.iter().find(|(e, ..)| *e == name) { return Some(Ok((e.to_string(), k.to_string()))); } }
    Some(Err(type_error(&format!("{} has no row in adapters/mui.json", id))))
}

/// the Material UI ports this adapter fills (None: not one of its libraries)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    let (_, _, value) = split(id);
    let (export, kind) = match row(id)? { Ok(r) => r, Err(e) => return Some(Err(e)) };
    Some(match (kind.as_str(), value) {
        ("use-theme", false) => Ok(theme()),
        ("theme-spacing", false) => method_call(&arg(args, 0), &s("spacing"), &args[1.min(args.len())..], false, false, "theme.spacing"),
        ("visually-hidden", _) => Ok(made(&export, visually_hidden)),
        ("use-theme", true) => Ok(made(&export, || native(|_| Ok(theme())))),
        ("theme-spacing", true) => Ok(made(&export, || native(|a| spacing(a)))),
        (_, true) => Ok(component(&export, &kind)),
        (_, false) => call(&component(&export, &kind), args),
    })
}

/// what draws an export's host element under --ui egui (adapters/material.rs reads them): its row's draw (an egui-material3
/// widget, "egui" or "none") and variant, as the element's data-draw and data-variant props
fn look(export: &str) -> [(&'static str, V); 2] {
    let (draw, variant) = match table::EXPORTS.iter().find(|(e, ..)| *e == export) { Some((_, _, d, v)) => (*d, *v), None => (table::ICON_DRAW, "") };
    [("data-draw", s(draw)), ("data-variant", if variant.is_empty() { V::Undef } else { s(variant) })]
}
// an element of an export's: its look first, then the props
fn drawn(export: &str, tag: &str, props: Vec<(&str, V)>, kids: Vec<V>) -> R { let mut all: Vec<(&str, V)> = look(export).into(); all.extend(props); el(tag, all, kids) }

fn made(key: &str, make: impl FnOnce() -> V) -> V {
    if let Some(v) = MADE.with(|m| m.borrow().get(key).cloned()) { return v; }
    let v = make();
    MADE.with(|m| m.borrow_mut().insert(key.to_string(), v.clone()));
    v
}
fn component(export: &str, kind: &str) -> V {
    let (e, k) = (export.to_string(), kind.to_string());
    made(&format!("component:{}", export), move || {
        // A sortable row connects its target to Paper and its source to IconButton: those come as forwardRef
        // components, so the ref React hands them (second argument) goes on the element they draw
        if matches!(k.as_str(), "button" | "block") {
            let render = native(move |args| {
                let el = forward_handlers(&arg(args, 0), render_kind(&k, &e, &arg(args, 0)))?;
                let rf = match arg(args, 1) { r @ (V::Obj(_) | V::Func(_)) => r, _ => p(&arg(args, 0), "ref") };
                if matches!(rf, V::Obj(_) | V::Func(_)) { put(&el, &s("ref"), rf)?; }
                Ok(el)
            });
            return obj(vec![("$$typeof", s("ao.forward_ref")), ("render", render)]);
        }
        native(move |args| {
            // a ref handed to the component goes on the element it draws (as MUI forwards refs to its root)
            let props = arg(args, 0);
            let el = forward_handlers(&props, render_kind(&k, &e, &props))?;
            let rf = p(&props, "ref");
            if matches!(rf, V::Obj(_) | V::Func(_)) { if let V::Obj(o) = &el { if matches!(o.borrow().get("ref"), None | Some(V::Null) | Some(V::Undef)) { o.borrow_mut().set("ref", rf); } } }
            Ok(el)
        })
    })
}
// Material UI hands the props a component doesn't use to its root element (`...other`), handlers included: a handler
// the answer above didn't place (onFocus, onBlur, onKeyDown, onMouseEnter, onContextMenu, a TextField's onClick ...)
// goes on the root element it drew, where the shell raises it (adapters/events.rs: on the root itself, or bubbling up
// from the input inside it). onChange and onInput stay where the answer put them (a control's own change, wrapped).
fn forward_handlers(props: &V, drawn: R) -> R {
    let root = drawn?;
    let (V::Obj(given), V::Obj(rp)) = (props, &p(&root, "props")) else { return Ok(root) };
    if !matches!(p(&root, "type"), V::Str(_)) { return Ok(root); }
    let hand: Vec<(String, V)> = { let g = given.borrow(); g.keys.iter().zip(&g.vals).filter(|(k, v)| k.len() > 2 && k.starts_with("on") && k.as_bytes()[2].is_ascii_uppercase() && !matches!(&k[..], "onChange" | "onInput") && matches!(v, V::Func(_))).map(|(k, v)| (k.to_string(), v.clone())).collect() };
    if hand.is_empty() { return Ok(root); }
    // a disabled component takes no pointer events (Material UI's pointer-events: none)
    let off = truthy(&p(props, "disabled"));
    let hand: Vec<(String, V)> = hand.into_iter().filter(|(k, _)| !(off && (k.starts_with("onClick") || k.starts_with("onMouse") || k.starts_with("onPointer") || k.starts_with("onDoubleClick") || k.starts_with("onContextMenu")))).collect();
    let mut rp = rp.borrow_mut();
    for (k, v) in hand { if matches!(rp.get(&k), None | Some(V::Undef)) { rp.set(&k, v); } }
    Ok(root)
}
fn context(name: &'static str) -> V {
    if let Some(v) = CONTEXTS.with(|c| c.borrow().get(name).cloned()) { return v; }
    let v = react::port("react.createContext", &[V::Undef]).and_then(|r| r.ok()).unwrap_or(V::Undef);
    CONTEXTS.with(|c| c.borrow_mut().insert(name, v.clone()));
    v
}
fn use_context(name: &'static str) -> V { react::port("react.useContext", &[context(name)]).and_then(|r| r.ok()).unwrap_or(V::Undef) }
fn provider(name: &'static str, value: V, kids: Vec<V>) -> R {
    let p = property(&context(name), &s("Provider"))?;
    let mut a = vec![p, obj(vec![("value", value)])]; a.extend(kids);
    react::element(&a)
}

// ---- props ---------------------------------------------------------------------------------------------------------
fn p(props: &V, k: &str) -> V { if let V::Obj(o) = props { o.borrow().get(k).unwrap_or(V::Undef) } else { V::Undef } }
fn given(v: &V) -> bool { !matches!(v, V::Undef) }
fn shows(v: &V) -> bool { !matches!(v, V::Undef | V::Null | V::Bool(_)) && !matches!(v, V::Str(t) if t.is_empty()) }
// a flag from the props, else from the enclosing context (FormControl's required, error, disabled ...)
fn flag(props: &V, k: &str, ctx: &V) -> bool { match p(props, k) { V::Undef => truthy(&p(ctx, k)), v => truthy(&v) } }
fn first(vs: &[V]) -> V { vs.iter().find(|v| given(v)).cloned().unwrap_or(V::Undef) }
fn el(tag: &str, props: Vec<(&str, V)>, kids: Vec<V>) -> R {
    let mut a = vec![s(tag), obj(props.into_iter().filter(|(_, v)| given(v)).collect())]; a.extend(kids);
    react::element(&a)
}
fn children(props: &V) -> V { p(props, "children") }
// the children as a flat list (arrays and iterables opened, nothing dropped but holes)
fn child_list(v: &V, out: &mut Vec<V>) {
    match v {
        V::Undef | V::Null | V::Bool(_) => {}
        V::Arr(xs) => { for x in xs.borrow().iter() { child_list(x, out); } }
        V::Host(_) => match crate::adapters::js::iterate(v) { Ok(Some(xs)) => { for x in &xs { child_list(x, out); } } _ => out.push(v.clone()) },
        _ => out.push(v.clone()),
    }
}
fn handler(f: &V) -> Option<V> { if let V::Func(_) = f { Some(f.clone()) } else { None } }
fn target(ev: &V, k: &str) -> R { property(&property(ev, &s("target"))?, &s(k)) }

/// controlled or not, as Material UI's useControlled: the prop's value when given, else the component's own state
/// (started from the default prop); answers the value and the state's setter when the state is in charge
fn controlled(props: &V, key: &str, default_key: &str, empty: V) -> Result<(V, Option<V>), V> {
    let start = match p(props, default_key) { V::Undef => empty, d => d };
    let st = react::port("react.useState", &[start]).unwrap_or(Ok(V::Undef))?;
    let (v, set) = (member(&st, &n(0.0))?, member(&st, &n(1.0))?);
    match p(props, key) { V::Undef => Ok((v, Some(set))), x => Ok((x, None)) }
}
// an onChange that keeps the component's own state (when in charge) and calls the user's handler with Material UI's
// arguments: the event, then `second(event)` (checked, value ...) when the component passes one
fn on_change(user: V, set: Option<V>, state_of: fn(&V) -> R, second: bool) -> V {
    native(move |args| {
        let ev = arg(args, 0);
        let v = state_of(&ev)?;
        if let Some(set) = &set { call(set, &[v.clone()])?; }
        match &user { V::Func(_) => call(&user, &if second { vec![ev, v] } else { vec![ev] }), _ => Ok(V::Undef) }
    })
}

// ---- components ----------------------------------------------------------------------------------------------------
fn render_kind(kind: &str, export: &str, props: &V) -> R {
    let fc = use_context("form-control");
    match kind {
        "block" | "row" | "inline" => {
            // a Box with display flex in its props or style (and no column direction): a flex row (ao-flex), its
            // children told apart by flexGrow and spaced by gap (8px steps)
            let style = p(props, "style");
            let flex = [p(props, "display"), p(&style, "display")].iter().any(|d| matches!(d, V::Str(x) if &**x == "flex"))
                && ![p(props, "flexDirection"), p(&style, "flexDirection")].iter().any(|d| matches!(d, V::Str(x) if x.starts_with("column")));
            let tag = match (kind, p(props, "component")) { (_, V::Str(t)) => t.to_string(), ("row", _) => "ao-row".into(), ("inline", _) => "span".into(), _ if matches!(p(props, "direction"), V::Str(d) if d.starts_with("row")) => "ao-row".into(), ("block", _) if flex => "ao-flex".into(), _ => "div".into() };
            let grow = match p(props, "flexGrow") { V::Undef => p(&style, "flexGrow"), g => g };
            // a column's gap is its rowGap (or gap), a row's its gap: from props, sx or style, as MUI's system reads them
            let sx = p(props, "sx");
            let gap = if tag == "ao-flex" { first(&[p(props, "gap"), p(&sx, "gap"), p(&style, "gap")]) } else { first(&[p(props, "rowGap"), p(props, "gap"), p(&sx, "rowGap"), p(&sx, "gap"), p(&style, "rowGap"), p(&style, "gap")]) };
            let box_ = drawn(export, &tag, vec![("style", style.clone()), ("role", p(props, "role")), ("variant", p(props, "variant")), ("elevation", p(props, "elevation")), ("gap", gap), ("flexGrow", grow.clone())], vec![children(props)])?;
            // its system margins above and below (mt, mb, my, m: 8px steps, as the theme's spacing), around it
            let step = |k: &str| match p(props, k) { V::Num(x) => Some(x * 8.0), _ => None };
            let (top, bottom) = (step("mt").or(step("my")).or(step("m")), step("mb").or(step("my")).or(step("m")));
            let (left, right) = (step("ml").or(step("mx")).or(step("m")), step("mr").or(step("mx")).or(step("m")));
            if top.is_none() && bottom.is_none() && left.is_none() && right.is_none() { return Ok(box_); }
            // the margin box takes the Box's place in a flex row, so it grows as the Box would
            el("ao-margin", vec![("top", n(top.unwrap_or(0.0))), ("bottom", n(bottom.unwrap_or(0.0))), ("left", n(left.unwrap_or(0.0))), ("right", n(right.unwrap_or(0.0))), ("flexGrow", grow.clone())], vec![box_])
        }
        // Grid: a container (`container`, its `spacing`) or an item (`size`: a number, or one per breakpoint), drawn by
        // the shell's 12-column grid
        "grid" => {
            let container = matches!(p(props, "container"), V::Bool(true));
            if container { drawn(export, "ao-grid", vec![("spacing", p(props, "spacing")), ("style", p(props, "style")), ("flexGrow", p(props, "flexGrow"))], vec![children(props)]) }
            else { drawn(export, "ao-grid-item", vec![("size", p(props, "size")), ("style", p(props, "style"))], vec![children(props)]) }
        }
        // TableHead, TableBody, TableFooter: their tag, and which section the cells inside are in (Material UI's
        // Tablelvl2Context: "head", "body", "footer")
        k if k.starts_with("table-section:") => {
            let tag = &k["table-section:".len()..];
            let section = match tag { "thead" => "head", "tfoot" => "footer", _ => "body" };
            provider("table-section", s(section), vec![drawn(export, tag, vec![("style", p(props, "style"))], vec![children(props)])?])
        }
        "table-cell" => table_cell(export, props, vec![children(props)]),
        k if k.starts_with("tag:") => drawn(export, &k[4..], vec![("colSpan", p(props, "colSpan")), ("style", p(props, "style")), ("size", p(props, "size"))], vec![children(props)]),
        "divider" => { let mut kids = vec![]; child_list(&children(props), &mut kids); if kids.is_empty() { drawn(export, "hr", vec![], vec![]) } else { drawn(export, "ao-row", vec![], kids) } }
        "typography" => {
            // the element it renders: its component, else Material UI's variantMapping (h1-h6 as themselves, subtitles as
            // h6, the rest a paragraph or span), so a heading is one to a screen reader
            let variant = to_str(&first(&[p(props, "variant"), s("body1")]))?;
            let tag = match p(props, "component") { V::Str(c) => c.to_string(), _ => match variant.as_str() { "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => variant.clone(), "subtitle1" | "subtitle2" => "h6".into(), "body1" | "body2" => "p".into(), _ => "span".into() } };
            drawn(export, "ao-text", vec![("variant", s(&variant)), ("tag", s(&tag)), ("color", p(props, "color")), ("align", p(props, "align")), ("id", p(props, "id")), ("gutterBottom", p(props, "gutterBottom")), ("style", p(props, "style"))], vec![children(props)])
        }
        "button" => drawn(export, "button", vec![("style", p(props, "style")), ("disabled", p(props, "disabled")), ("onClick", p(props, "onClick")), ("aria-label", p(props, "aria-label")), ("title", p(props, "title")), ("type", p(props, "type")),
                ("variant", p(props, "variant")), ("color", p(props, "color")), ("size", p(props, "size")), ("selected", p(props, "selected"))],
            vec![p(props, "startIcon"), children(props), p(props, "endIcon")]),
        "text-field" => text_field(export, props),
        "input" => {
            let (disabled, error, required) = (flag(props, "disabled", &fc), flag(props, "error", &fc), flag(props, "required", &fc));
            input(export, props, props, &p(props, "inputProps"), disabled, error, required)
        }
        "select" => select(export, props, props, flag(props, "disabled", &fc)),
        "option" => drawn(export, "ao-option", vec![("value", p(props, "value")), ("disabled", p(props, "disabled"))], vec![children(props)]),
        "checkbox" | "switch" | "radio" => check(export, kind, props, &fc),
        "radio-group" => {
            let (value, set) = controlled(props, "value", "defaultValue", V::Null)?;
            let group = obj(vec![("value", value), ("name", p(props, "name")), ("onChange", on_change(p(props, "onChange"), set, |ev| target(ev, "value"), true))]);
            provider("radio-group", group, vec![el("div", vec![("role", s("radiogroup"))], vec![children(props)])?])
        }
        "form-control" => {
            let state = obj(vec![("required", V::Bool(truthy(&p(props, "required")))), ("error", V::Bool(truthy(&p(props, "error")))), ("disabled", V::Bool(truthy(&p(props, "disabled"))))]);
            drawn(export, "ao-field", vec![("required", p(&state, "required")), ("error", p(&state, "error")), ("disabled", p(&state, "disabled")), ("variant", p(props, "variant")), ("fullWidth", p(props, "fullWidth")), ("size", p(props, "size")), ("component", p(props, "component")), ("gap", { let sx = p(props, "sx"); first(&[p(&sx, "rowGap"), p(&sx, "gap")]) })], vec![provider("form-control", state, vec![children(props)])?])
        }
        "label" => drawn(export, "ao-label", vec![("required", V::Bool(flag(props, "required", &fc))), ("error", V::Bool(flag(props, "error", &fc))), ("disabled", V::Bool(flag(props, "disabled", &fc))), ("id", p(props, "id"))], vec![children(props)]),
        "helper" => drawn(export, "ao-helper", vec![("error", V::Bool(flag(props, "error", &fc)))], vec![children(props)]),
        "control-label" => control_label(export, props, &fc),
        "tooltip" => drawn(export, "ao-tooltip", vec![("placement", p(props, "placement"))], vec![el("ao-tip", vec![], vec![p(props, "title")])?, children(props)]),
        "chip" => drawn(export, "ao-chip", vec![("size", p(props, "size")), ("onClick", p(props, "onClick")), ("onDelete", p(props, "onDelete")), ("disabled", p(props, "disabled")), ("variant", p(props, "variant")), ("color", p(props, "color")), ("style", p(props, "style"))], vec![p(props, "icon"), p(props, "label")]),
        "alert" => drawn(export, "ao-alert", vec![("severity", p(props, "severity")), ("variant", p(props, "variant"))], vec![children(props), p(props, "action")]),
        // ListItemButton: Material UI's ButtonBase as a div with role button, focusable unless disabled
        "list-item-button" => {
            let off = truthy(&p(props, "disabled"));
            drawn(export, "div", vec![("role", s("button")), ("tabIndex", if off { n(-1.0) } else { n(0.0) }), ("aria-disabled", if off { s("true") } else { V::Undef }), ("onClick", if off { V::Undef } else { p(props, "onClick") }), ("selected", p(props, "selected")), ("disabled", p(props, "disabled")), ("style", p(props, "style"))], vec![children(props)])
        }
        "list-item-text" => {
            let primary = first(&[p(props, "primary"), children(props)]);
            let secondary = p(props, "secondary");
            drawn(export, "div", vec![], vec![el("span", vec![], vec![primary])?, if shows(&secondary) { el("p", vec![], vec![secondary])? } else { V::Null }])
        }
        "pagination" => pagination(props),
        "dialog" => if truthy(&p(props, "open")) { drawn(export, "dialog", vec![("onClose", p(props, "onClose"))], vec![children(props)]) } else { Ok(V::Null) },
        "accordion" => {
            let (expanded, set) = controlled(props, "expanded", "defaultExpanded", V::Bool(false))?;
            let (user, now) = (p(props, "onChange"), truthy(&expanded));
            let toggle = native(move |args| { let next = V::Bool(!now); if let Some(set) = &set { call(set, &[next.clone()])?; } if let V::Func(_) = &user { call(&user, &[arg(args, 0), next])?; } Ok(V::Undef) });
            let mut kids = vec![]; child_list(&children(props), &mut kids);
            let summary = if kids.is_empty() { V::Null } else { kids.remove(0) };
            let state = obj(vec![("expanded", V::Bool(now)), ("toggle", toggle), ("disabled", p(props, "disabled"))]);
            // Material UI 6's Accordion puts its summary in a heading (its heading slot, an h3)
            el("div", vec![], vec![provider("accordion", state, vec![el("h3", vec![], vec![summary])?, el("ao-collapse", vec![("in", V::Bool(now))], vec![arr(kids)])?, el("ao-rule", vec![], vec![])?])?])
        }
        "accordion-summary" => {
            let acc = use_context("accordion");
            let (toggle, own) = (p(&acc, "toggle"), p(props, "onClick"));
            let click = native(move |args| { if let V::Func(_) = &own { call(&own, args)?; } if let V::Func(_) = &toggle { call(&toggle, args)?; } Ok(V::Undef) });
            el("ao-summary", vec![("expanded", V::Bool(truthy(&p(&acc, "expanded")))), ("disabled", p(&acc, "disabled")), ("onClick", click)], vec![children(props), p(props, "expandIcon")])
        }
        "slider" => {
            let (value, set) = controlled(props, "value", "defaultValue", n(0.0))?;
            let user = p(props, "onChange");
            let change = native(move |args| { let ev = arg(args, 0); let v = target(&ev, "value")?; if let Some(set) = &set { call(set, &[v.clone()])?; } if let V::Func(_) = &user { call(&user, &[ev, v, n(0.0)])?; } Ok(V::Undef) });
            // what each thumb says its value is (getAriaValueText(value, index), else aria-valuetext)
            let say = p(props, "getAriaValueText");
            let said = |x: &V, i: usize| -> R { if let V::Func(_) = &say { call(&say, &[x.clone(), n(i as f64)]) } else { Ok(p(props, "aria-valuetext")) } };
            let valuetext = match &value { V::Arr(xs) => { let xs = xs.borrow().clone(); arr(xs.iter().enumerate().map(|(i, x)| said(x, i)).collect::<Result<Vec<_>, _>>()?) } x => said(x, 0)? };
            drawn(export, "ao-slider", vec![("value", value), ("min", p(props, "min")), ("max", p(props, "max")), ("step", match p(props, "step") { V::Undef => n(1.0), st => st }), ("disabled", p(props, "disabled")), ("name", p(props, "name")),
                ("aria-labelledby", p(props, "aria-labelledby")), ("aria-label", p(props, "aria-label")), ("aria-valuetext", valuetext), ("onChange", change),
                ("marks", p(props, "marks")), ("valueLabelDisplay", p(props, "valueLabelDisplay")), ("track", p(props, "track")), ("size", p(props, "size")), ("color", p(props, "color"))], vec![])
        }
        "icon" => {
            let glyph = table::GLYPHS.iter().find(|(e, _)| *e == export).map(|(_, g)| *g).unwrap_or("•");
            drawn(export, "ao-icon", vec![("name", s(export)), ("glyph", s(glyph)), ("color", p(props, "color")), ("fontSize", p(props, "fontSize")), ("style", p(props, "style"))], vec![])
        }
        _ => Err(type_error(&format!("adapters/mui.json gives {} the kind {:?}, which adapters/mui.rs doesn't know", export, kind))),
    }
}

// TextField: a FormControl of its own with InputLabel, the input (or a Select when `select`), FormHelperText
fn text_field(export: &str, props: &V) -> R {
    let (required, error, disabled) = (truthy(&p(props, "required")), truthy(&p(props, "error")), truthy(&p(props, "disabled")));
    let slots = p(props, "slotProps");
    let control = if truthy(&p(props, "select")) {
        select("Select", props, &first(&[p(&slots, "select"), p(props, "SelectProps")]), disabled)?
    } else {
        let input_props = first(&[p(&slots, "input"), p(props, "InputProps")]);
        let html = first(&[p(&slots, "htmlInput"), p(props, "inputProps"), p(&input_props, "inputProps")]);
        input(export, props, &input_props, &html, disabled, error, required)?
    };
    let (label, helper) = (p(props, "label"), p(props, "helperText"));
    let mut parts = vec![];
    if shows(&label) { parts.push(el("ao-label", vec![("required", V::Bool(required)), ("error", V::Bool(error)), ("disabled", V::Bool(disabled))], vec![label])?); }
    parts.push(control);
    if truthy(&helper) { parts.push(el("ao-helper", vec![("error", V::Bool(error))], vec![helper])?); }
    drawn(export, "ao-field", vec![("required", V::Bool(required)), ("error", V::Bool(error)), ("disabled", V::Bool(disabled)), ("variant", p(props, "variant")), ("fullWidth", p(props, "fullWidth")), ("size", p(props, "size"))], parts)
}

// an input or textarea (multiline); adornments (from `adorn`: the props, or TextField's InputProps) beside it
fn input(export: &str, props: &V, adorn: &V, html: &V, disabled: bool, error: bool, required: bool) -> R {
    let (value, set) = controlled(props, "value", "defaultValue", s(""))?;
    let multiline = truthy(&p(props, "multiline"));
    let rows = first(&[p(props, "rows"), p(props, "minRows")]);
    let field = drawn(export, if multiline { "textarea" } else { "input" }, vec![
        ("type", if multiline { V::Undef } else { first(&[p(props, "type"), s("text")]) }),
        ("value", if matches!(value, V::Null) { s("") } else { value }), ("disabled", V::Bool(disabled)), ("required", V::Bool(required)), ("aria-invalid", V::Bool(error)),
        ("readOnly", first(&[p(adorn, "readOnly"), p(html, "readOnly"), p(props, "readOnly")])), ("name", p(props, "name")), ("id", first(&[p(html, "id"), p(props, "id")])), ("placeholder", p(props, "placeholder")),
        ("aria-label", first(&[p(html, "aria-label"), p(props, "aria-label")])), ("aria-labelledby", first(&[p(html, "aria-labelledby"), p(props, "aria-labelledby")])),
        ("aria-describedby", first(&[p(html, "aria-describedby"), p(props, "aria-describedby")])), ("rows", rows),
        // the native constraints its inputProps give (a number's bounds and step, a text's lengths)
        ("style", p(html, "style")), ("min", p(html, "min")), ("max", p(html, "max")), ("step", p(html, "step")), ("minLength", p(html, "minLength")), ("maxLength", p(html, "maxLength")),
        ("onChange", on_change(p(props, "onChange"), set, |ev| target(ev, "value"), false)),
    ], vec![])?;
    let (start, end) = (p(adorn, "startAdornment"), p(adorn, "endAdornment"));
    if shows(&start) || shows(&end) { drawn(export, "span", vec![], vec![start, field, end]) } else { Ok(field) }
}

// Select: the chosen option's text (or renderValue's), its MenuItems as options; onChange(event, child) with
// event.target {value, name}
fn select(export: &str, props: &V, sel: &V, disabled: bool) -> R {
    let multiple = truthy(&first(&[p(sel, "multiple"), p(props, "multiple")]));
    let (value, set) = controlled(props, "value", "defaultValue", if multiple { arr(vec![]) } else { s("") })?;
    let render_value = first(&[p(sel, "renderValue"), p(props, "renderValue")]);
    let filled = match &value { V::Undef | V::Null => false, V::Str(t) => !t.is_empty(), V::Arr(a) => !a.borrow().is_empty(), _ => true };
    let mut kids = vec![];
    if let Some(f) = handler(&render_value) { if filled || truthy(&first(&[p(sel, "displayEmpty"), p(props, "displayEmpty")])) { kids.push(el("ao-display", vec![], vec![call(&f, &[value.clone()])?])?); } }
    child_list(&children(props), &mut kids);
    let user = p(props, "onChange");
    let change = native(move |args| { let ev = arg(args, 0); let v = target(&ev, "value")?; if let Some(set) = &set { call(set, &[v])?; } if let V::Func(_) = &user { call(&user, &[ev, V::Undef])?; } Ok(V::Undef) });
    // the id of the shown text (Select hands its own id on as SelectDisplayProps.id; else one made from its name): a
    // select's name is read from it where the look's facts say so (material.rs, named-by-label-and-shown-text)
    let display_id = first(&[p(&p(sel, "SelectDisplayProps"), "id"), p(&p(props, "SelectDisplayProps"), "id"), p(sel, "id"), p(props, "id")]);
    let display_id = if given(&display_id) { display_id } else { match p(props, "name") { V::Str(n) if !n.is_empty() => s(&format!("mui-component-select-{n}")), _ => V::Undef } };
    drawn(export, "ao-select", vec![("value", value), ("multiple", V::Bool(multiple)), ("disabled", V::Bool(disabled)), ("name", p(props, "name")), ("display-id", display_id), ("variant", p(props, "variant")), ("size", p(props, "size")), ("aria-label", first(&[p(props, "aria-label"), p(&p(props, "inputProps"), "aria-label"), p(&p(sel, "inputProps"), "aria-label")])), ("onChange", change)], kids)
}

// Checkbox, Switch, Radio: onChange(event, checked); a Radio in a RadioGroup is checked by the group's value and
// tells the group (onChange(event, value))
fn check(export: &str, kind: &str, props: &V, fc: &V) -> R {
    let (own, set) = controlled(props, "checked", "defaultChecked", V::Bool(false))?;
    let group = if kind == "radio" { use_context("radio-group") } else { V::Undef };
    let value = p(props, "value");
    let checked = if kind == "radio" && !given(&p(props, "checked")) && given(&group) { V::Bool(given(&value) && to_str(&p(&group, "value")).ok() == to_str(&value).ok()) } else { own };
    let user = p(props, "onChange");
    let tell = if kind == "radio" { p(&group, "onChange") } else { V::Undef };
    let change = native(move |args| {
        let ev = arg(args, 0); let on = target(&ev, "checked")?;
        if let Some(set) = &set { call(set, &[on.clone()])?; }
        if let V::Func(_) = &user { call(&user, &[ev.clone(), on])?; }
        if let V::Func(_) = &tell { call(&tell, &[ev.clone(), target(&ev, "value")?])?; }
        Ok(V::Undef)
    });
    let html = p(props, "inputProps");
    drawn(export, "ao-check", vec![("kind", s(kind)), ("checked", checked), ("indeterminate", p(props, "indeterminate")), ("disabled", V::Bool(flag(props, "disabled", fc))),
        ("required", V::Bool(truthy(&p(props, "required")))), ("aria-invalid", p(&html, "aria-invalid")),
        ("name", first(&[p(props, "name"), p(&group, "name")])), ("value", if given(&value) { s(&to_str(&value)?) } else { V::Undef }),
        ("aria-label", first(&[p(&html, "aria-label"), p(props, "aria-label")])), ("size", p(props, "size")), ("onChange", change)], vec![])
}

// FormControlLabel: its control with the label beside it; checked, name, onChange, value, inputRef and disabled
// given here reach the control when it doesn't set them itself
fn control_label(export: &str, props: &V, fc: &V) -> R {
    let control = p(props, "control");
    let cprops = p(&control, "props");
    let mut merged = Obj::default();
    if let V::Obj(o) = &cprops { let o = o.borrow(); for (k, v) in o.keys.iter().zip(&o.vals) { merged.set(k, v.clone()); } }
    for k in ["checked", "name", "onChange", "value", "inputRef"] { if !given(&p(&cprops, k)) && given(&p(props, k)) { merged.set(k, p(props, k)); } }
    let disabled = match (p(props, "disabled"), p(&cprops, "disabled")) { (V::Undef, V::Undef) => truthy(&p(fc, "disabled")), (V::Undef, c) => truthy(&c), (d, _) => truthy(&d) };
    if disabled { merged.set("disabled", V::Bool(true)); }
    let ty = p(&control, "type");
    let cloned = if given(&ty) { react::element(&[ty, V::Obj(std::rc::Rc::new(crate::rt::Marked::new(merged)))])? } else { V::Null };
    // required: its own, else its control's (Material UI's FormControlLabel doesn't take it from the FormControl)
    let required = match p(props, "required") { V::Undef => truthy(&p(&cprops, "required")), r => truthy(&r) };
    drawn(export, "ao-control-label", vec![("disabled", V::Bool(disabled)), ("required", V::Bool(required)), ("labelPlacement", p(props, "labelPlacement"))], vec![cloned, el("span", vec![], vec![p(props, "label")])?])
}

// TableCell: th with scope="col" in a table's head (or with variant "head"), else td; its own component and scope win
fn table_cell(export: &str, props: &V, kids: Vec<V>) -> R {
    let head = match p(props, "variant") { V::Str(v) => &*v == "head", _ => matches!(use_context("table-section"), V::Str(x) if &*x == "head") };
    let own = p(props, "component");
    let tag = match &own { V::Str(c) => c.to_string(), _ => (if head { "th" } else { "td" }).to_string() };
    let scope = if !given(&own) && head { s("col") } else { p(props, "scope") };
    // its own padding from sx (a design's dense cells: "0px 4px"), else Material UI's
    let pad = p(&p(props, "sx"), "padding");
    drawn(export, &tag, vec![("colSpan", p(props, "colSpan")), ("scope", scope), ("style", p(props, "style")), ("align", p(props, "align")), ("padding", pad)], kids)
}
// TablePagination: rows per page, "from–to of count", and the page buttons (its ActionsComponent when given)
fn pagination(props: &V) -> R {
    let num = |k: &str, d: f64| match p(props, k) { V::Num(x) => x, _ => d };
    let (count, page, per) = (num("count", 0.0), num("page", 0.0), num("rowsPerPage", 10.0));
    let from = if count == 0.0 { 0.0 } else { page * per + 1.0 };
    let to = if count == -1.0 { (page + 1.0) * per } else if per == -1.0 { count } else { count.min((page + 1.0) * per) };
    let shown = match handler(&p(props, "labelDisplayedRows")) {
        Some(f) => call(&f, &[obj(vec![("from", n(from)), ("to", n(to)), ("count", n(count)), ("page", n(page))])])?,
        None => s(&format!("{}–{} of {}", num_text(from), num_text(to), if count != -1.0 { num_text(count) } else { format!("more than {}", num_text(to)) })),
    };
    let options = match p(props, "rowsPerPageOptions") { V::Arr(a) => a.borrow().clone(), _ => vec![n(10.0), n(25.0), n(50.0), n(100.0)] };
    let mut kids = vec![];
    if options.len() > 1 {
        // the select is labelled by the "Rows per page:" text (Material UI's labelId, from useId)
        let label_id = react::port("react.useId", &[]).and_then(|r| r.ok()).unwrap_or(V::Undef);
        let mut pick = vec![el("p", vec![("id", label_id.clone())], vec![first(&[p(props, "labelRowsPerPage"), s("Rows per page:")])])?];
        let opts: Vec<V> = options.iter().map(|o| { let (v, label) = match o { V::Obj(_) => (p(o, "value"), p(o, "label")), _ => (o.clone(), o.clone()) }; el("ao-option", vec![("value", v)], vec![label]) }).collect::<Result<_, _>>()?;
        let user = p(props, "onRowsPerPageChange");
        // its own id (SelectProps.id, else useId) and the aria-label its inputProps give: Material UI names the select by
        // the label and the shown text's own name (material.rs, named-by-label-and-shown-text)
        let sp = first(&[p(&p(props, "slotProps"), "select"), p(props, "SelectProps")]);
        let select_id = first(&[p(&sp, "id"), react::port("react.useId", &[]).and_then(|r| r.ok()).unwrap_or(V::Undef)]);
        let aria = first(&[p(&p(&sp, "inputProps"), "aria-label"), p(&sp, "aria-label")]);
        pick.push(drawn("Select", "ao-select", vec![("value", n(per)), ("variant", s("standard")), ("aria-labelledby", label_id), ("display-id", select_id), ("aria-label", aria), ("onChange", native(move |args| if let V::Func(_) = &user { call(&user, args) } else { Ok(V::Undef) }))], opts)?);
        // the label and its select 8px apart, the row's parts 16px apart with 8px at its sides (the Material 3 design's
        // table pages, adapters/design/material3)
        kids.push(el("ao-row", vec![("justify", s("start")), ("gap", n(8.0))], pick)?);
    }
    kids.push(el("p", vec![], vec![shown])?);
    let on_page = p(props, "onPageChange");
    match p(props, "ActionsComponent") {
        V::Undef => {
            let last = if per <= 0.0 { 0.0 } else { (count / per).ceil() - 1.0 };
            for (label, glyph, to_page, off) in [("Go to previous page", "⏴", page - 1.0, page <= 0.0), ("Go to next page", "⏵", page + 1.0, count != -1.0 && page >= last)] {
                let f = on_page.clone();
                kids.push(drawn("IconButton", "button", vec![("aria-label", s(label)), ("disabled", V::Bool(off)), ("onClick", native(move |args| if let V::Func(_) = &f { call(&f, &[arg(args, 0), n(to_page)]) } else { Ok(V::Undef) }))],
                    vec![el("ao-icon", vec![("name", s(if to_page < page { "KeyboardArrowLeft" } else { "KeyboardArrowRight" })), ("glyph", s(glyph))], vec![])?])?);
            }
        }
        actions => kids.push(react::element(&[actions, obj(vec![("count", n(count)), ("page", n(page)), ("rowsPerPage", n(per)), ("onPageChange", on_page), ("showFirstButton", p(props, "showFirstButton")), ("showLastButton", p(props, "showLastButton")), ("getItemAriaLabel", p(props, "getItemAriaLabel")), ("slotProps", p(props, "slotProps"))])])?),
    }
    // its root is a TableCell (its component prop, else TableCell), the parts in a row inside it
    let row = el("ao-row", vec![("justify", s("end")), ("gap", n(16.0)), ("pad", n(8.0))], kids)?;
    match p(props, "component") { V::Undef => table_cell("TableCell", &obj(vec![("colSpan", p(props, "colSpan"))]), vec![row]), c => el(&to_str(&c)?, vec![("colSpan", p(props, "colSpan"))], vec![row]) }
}

// ---- theme -----------------------------------------------------------------------------------------------------------
// the default theme's parts a component reads: spacing (8px a unit), palette, breakpoints, direction
fn theme() -> V {
    made("theme", || {
        // Material UI's default light palette: main, light and dark of each colour
        let colour = |main: &str, light: &str, dark: &str| obj(vec![("main", s(main)), ("light", s(light)), ("dark", s(dark))]);
        obj(vec![
            ("spacing", native(spacing)),
            ("shape", obj(vec![("borderRadius", n(4.0))])),
            ("direction", s("ltr")),
            ("palette", obj(vec![("mode", s("light")), ("primary", colour("#1976d2", "#42a5f5", "#1565c0")), ("secondary", colour("#9c27b0", "#ba68c8", "#7b1fa2")), ("error", colour("#d32f2f", "#ef5350", "#c62828")), ("warning", colour("#ed6c02", "#ff9800", "#e65100")), ("info", colour("#0288d1", "#03a9f4", "#01579b")), ("success", colour("#2e7d32", "#4caf50", "#1b5e20")),
                ("background", obj(vec![("paper", s("#fff")), ("default", s("#fff"))])),
                ("text", obj(vec![("primary", s("rgba(0, 0, 0, 0.87)")), ("secondary", s("rgba(0, 0, 0, 0.6)")), ("disabled", s("rgba(0, 0, 0, 0.38)"))])), ("divider", s("rgba(0, 0, 0, 0.12)")),
                // @mui/material/colors grey (createPalette puts it on every theme) and common
                ("grey", obj([("50", "#fafafa"), ("100", "#f5f5f5"), ("200", "#eeeeee"), ("300", "#e0e0e0"), ("400", "#bdbdbd"), ("500", "#9e9e9e"), ("600", "#757575"), ("700", "#616161"), ("800", "#424242"), ("900", "#212121"), ("A100", "#f5f5f5"), ("A200", "#eeeeee"), ("A400", "#bdbdbd"), ("A700", "#616161")].into_iter().map(|(k, x)| (k, s(x))).collect())),
                ("common", obj(vec![("black", s("#000")), ("white", s("#fff"))]))])),
            ("breakpoints", obj(vec![("up", native(|a| Ok(s(&format!("@media (min-width:{}px)", bp(&arg(a, 0))))))), ("down", native(|a| Ok(s(&format!("@media (max-width:{}px)", bp(&arg(a, 0)) - 0.05)))))])),
        ])
    })
}
fn bp(k: &V) -> f64 { match k { V::Num(x) => *x, V::Str(t) => match &**t { "sm" => 600.0, "md" => 900.0, "lg" => 1200.0, "xl" => 1536.0, _ => 0.0 }, _ => 0.0 } }
fn spacing(args: &[V]) -> R {
    if args.is_empty() { return Ok(s("8px")); }
    let parts: Result<Vec<String>, V> = args.iter().map(|a| match a { V::Num(x) => Ok(format!("{}px", num_text(x * 8.0))), _ => to_str(a) }).collect();
    Ok(s(&parts?.join(" ")))
}
fn visually_hidden() -> V {
    obj(vec![("border", n(0.0)), ("clip", s("rect(0 0 0 0)")), ("height", s("1px")), ("margin", s("-1px")), ("overflow", s("hidden")), ("padding", n(0.0)), ("position", s("absolute")), ("whiteSpace", s("nowrap")), ("width", s("1px"))])
}
