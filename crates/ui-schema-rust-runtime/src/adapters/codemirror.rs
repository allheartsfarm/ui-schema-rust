// CodeMirror 6 as the translated @ui-schema/kit-codemirror and @ui-schema/material-code call it, answered by the
// code-editor adapter crate (rust/egui-code-editor, published as ui-schema-rust-code-editor) and drawn with egui.
// The ports: "@codemirror/state.*", "@codemirror/view.*", "@codemirror/language.*", "@lezer/highlight.*" and the demo's
// languages and editing extensions ("@codemirror/lang-*", "@codemirror/commands.*"). CodeMirror's values reach the
// translated code as plain objects whose methods are native functions (dispatch, of, reconfigure, annotation ...); the
// Rust value each stands for rides along in a hidden "__cm" field, read back when it is handed to CodeMirror again.
// A host element's ref (react.rs) takes the editor's dom with append(); egui.rs draws an appended editor here.
use crate::rt::*;
use code_editor::highlight::{modify, tag, HighlightStyle, TagSpec, MODIFIERS, STANDARD_TAGS};
use code_editor::lezer::Lang;
use code_editor::state::{Change, Compartment, Effect, EditorState, Extension, Prec, TransactionSpec};
use code_editor::view::{EditorView, ViewUpdate};
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use ui_schema_rust_code_editor as code_editor;

/// the Rust value a CodeMirror object stands for
#[derive(Clone)]
enum Cm { Ext(Extension), Effect(Effect), Remote(bool), RemoteType, Compartment(Compartment), State(Rc<EditorState>), Tag(code_editor::highlight::Tag), View(Rc<RefCell<EditorView>>, Weak<crate::rt::Marked<Obj>>) }
struct CmH(Cm);
impl Host for CmH { fn kind(&self) -> &'static str { "codemirror" } fn as_any(&self) -> &dyn std::any::Any { self } }

const HIDDEN: &str = "__cm";
fn wrap(c: Cm) -> V { V::Host(Rc::new(CmH(c))) }
fn cm_of(v: &V) -> Option<Cm> {
    let h = match v { V::Host(h) => Some(h.clone()), V::Obj(o) => match o.borrow().get(HIDDEN) { Some(V::Host(h)) => Some(h), _ => None }, _ => None }?;
    h.as_any().downcast_ref::<CmH>().map(|c| c.0.clone())
}
fn field(v: &V, k: &str) -> V { if let V::Obj(o) = v { o.borrow().get(k).unwrap_or(V::Undef) } else { V::Undef } }
fn with_hidden(kv: Vec<(&str, V)>, c: Cm) -> V { let mut kv = kv; kv.push((HIDDEN, wrap(c))); obj(kv) }
fn ext_value(e: Extension) -> V { wrap(Cm::Ext(e)) }
fn facet(make: fn(&V) -> Result<Extension, V>) -> V { obj(vec![("of", native(move |a| Ok(ext_value(make(&arg(a, 0))?))))]) }
fn pairs(v: &V) -> Result<Vec<(String, String)>, V> {
    let V::Obj(o) = v else { return Ok(vec![]) };
    let o = o.borrow();
    o.keys.iter().zip(&o.vals).filter(|(k, _)| &***k != HIDDEN).filter(|(_, x)| !matches!(x, V::Undef | V::Null)).map(|(k, x)| Ok((k.to_string(), to_str(x)?))).collect()
}
fn int(v: &V) -> usize { match v { V::Num(x) if *x > 0.0 => *x as usize, _ => 0 } }

/// a value calling code passes where CodeMirror takes an extension, as CodeMirror's flatten reads it
fn to_ext(v: &V) -> Result<Extension, V> {
    if let Some(c) = cm_of(v) { if let Cm::Ext(e) = c { return Ok(e); } }
    Ok(match v {
        V::Arr(xs) => Extension::List(xs.borrow().iter().map(to_ext).collect::<Result<_, _>>()?),
        V::Undef | V::Null => return Err(type_error(&format!("Cannot read properties of {} (reading 'extension')", to_str(v)?))),
        V::Obj(_) => match field(v, "extension") {
            V::Undef | V::Null | V::Bool(false) => Extension::Unknown("[object Object]".into()),
            inner => Extension::Wrapped(Box::new(to_ext(&inner)?)),
        },
        _ => Extension::Unknown(to_str(v)?),
    })
}
fn to_effects(v: &V) -> Vec<Effect> {
    match v { V::Arr(xs) => xs.borrow().iter().flat_map(to_effects).collect(), _ => match cm_of(v) { Some(Cm::Effect(e)) => vec![e], _ => vec![] } }
}
fn to_changes(v: &V) -> Result<Vec<Change>, V> {
    match v {
        V::Arr(xs) => Ok(xs.borrow().iter().map(to_changes).collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect()),
        V::Obj(_) => { let to = field(v, "to"); Ok(vec![Change { from: int(&field(v, "from")), to: if matches!(to, V::Undef) { None } else { Some(int(&to)) }, insert: match field(v, "insert") { V::Undef => String::new(), x => to_str(&x)? } }]) }
        _ => Ok(vec![]),
    }
}
fn remote_of(v: &V) -> bool { match v { V::Arr(xs) => xs.borrow().iter().any(remote_of), _ => matches!(cm_of(v), Some(Cm::Remote(true))) } }

/// a document (CodeMirror's Text): length in UTF-16 units, lines, and its text where JavaScript asks for a string
/// (String(doc), `${doc}`, doc.toString())
pub struct DocH { text: String, len: usize }
impl Host for DocH { fn kind(&self) -> &'static str { "codemirror.Text" } fn as_any(&self) -> &dyn std::any::Any { self } }
pub fn host_text(h: &Rc<dyn Host>) -> Option<String> { h.as_any().downcast_ref::<DocH>().map(|d| d.text.clone()) }
pub fn host_member(h: &Rc<dyn Host>, name: &str) -> Option<R> {
    let d = h.as_any().downcast_ref::<DocH>()?;
    Some(Ok(match name { "length" => n(d.len as f64), "lines" => n(d.text.split('\n').count() as f64), _ => V::Undef }))
}
pub fn host_method(v: &V, name: &str) -> Option<R> {
    let V::Host(h) = v else { return None };
    let d = h.as_any().downcast_ref::<DocH>()?;
    Some(match name { "toString" | "valueOf" => Ok(s(&d.text)), _ => Err(type_error(&format!("doc.{} is not a function", name))) })
}

// a state as the translated code reads it: state.doc (a Text)
fn state_value(st: Rc<EditorState>) -> V {
    let doc = V::Host(Rc::new(DocH { text: st.doc.as_str().to_string(), len: st.doc.len() }));
    with_hidden(vec![("doc", doc)], Cm::State(st))
}

thread_local! {
    // an error a listener's callback threw inside dispatch: dispatch throws it once CodeMirror is done
    static THROWN: RefCell<Option<V>> = const { RefCell::new(None) };
}

/// EditorView.updateListener.of(fn): the callback hears each update as an object
fn listener(f: &V) -> Extension {
    let f = f.clone();
    Extension::listener(move |u: &ViewUpdate| {
        if THROWN.with(|t| t.borrow().is_some()) { return; }
        let txs = arr(u.transactions.iter().map(|t| { let remote = t.remote; obj(vec![("docChanged", V::Bool(t.doc_changed)), ("annotation", native(move |a| Ok(if matches!(cm_of(&arg(a, 0)), Some(Cm::RemoteType)) && remote { V::Bool(true) } else { V::Undef })))]) }).collect());
        let up = obj(vec![("docChanged", V::Bool(u.doc_changed)), ("transactions", txs), ("state", state_value(Rc::new(u.state.clone()))), ("startState", state_value(Rc::new(u.start_state.clone()))), ("view", obj(vec![("destroyed", V::Bool(u.view_destroyed))]))]);
        if let Err(e) = call(&f, &[up]) { THROWN.with(|t| *t.borrow_mut() = Some(e)); }
    })
}

/// new EditorView({state, parent}): dispatch, destroy, state, dom (what a ref's append takes), destroyed
fn new_view(config: &V) -> R {
    let st = match cm_of(&field(config, "state")) { Some(Cm::State(st)) => (*st).clone(), _ => EditorState::create("", Extension::none()).map_err(|m| error("Error", &m))? };
    let view = Rc::new(RefCell::new(EditorView::new(st.clone())));
    let o = Rc::new(crate::rt::Marked::new(Obj::default()));
    let me = V::Obj(o.clone());
    let weak = Rc::downgrade(&o);
    let (v1, w1) = (view.clone(), weak.clone());
    let dispatch = native(move |a| {
        let spec = arg(a, 0);
        let ts = TransactionSpec {
            changes: to_changes(&field(&spec, "changes"))?,
            effects: to_effects(&field(&spec, "effects")),
            remote: remote_of(&field(&spec, "annotations")),
            selection: match field(&spec, "selection") { V::Obj(_) => { let sel = field(&spec, "selection"); let head = field(&sel, "head"); Some((int(&field(&sel, "anchor")), if matches!(head, V::Undef) { None } else { Some(int(&head)) })) } _ => None },
            user_event: match field(&spec, "userEvent") { V::Undef => None, x => Some(to_str(&x)?) },
            ..Default::default()
        };
        let r = v1.borrow_mut().dispatch(ts);
        refresh(&v1, &w1);
        r.map_err(|m| error("RangeError", &m))?;
        if let Some(e) = THROWN.with(|t| t.borrow_mut().take()) { return Err(e); }
        Ok(V::Undef)
    });
    let (v2, w2) = (view.clone(), weak.clone());
    let destroy = native(move |_| { v2.borrow_mut().destroy(); refresh(&v2, &w2); Ok(V::Undef) });
    {
        let mut b = o.borrow_mut();
        b.set("dispatch", dispatch);
        b.set("destroy", destroy);
        b.set("destroyed", V::Bool(false));
        b.set("state", state_value(Rc::new(st)));
        // the editor's element: the value a container's append() takes (it names this view)
        b.set("dom", with_hidden(vec![("className", s("cm-editor"))], Cm::View(view.clone(), weak.clone())));
        b.set(HIDDEN, wrap(Cm::View(view, weak)));
    }
    Ok(me)
}
// the view object's state and destroyed, after CodeMirror changed them
fn refresh(view: &Rc<RefCell<EditorView>>, me: &Weak<crate::rt::Marked<Obj>>) {
    let Some(o) = me.upgrade() else { return };
    let v = view.borrow();
    let mut o = o.borrow_mut();
    o.set("state", state_value(Rc::new(v.state.clone())));
    o.set("destroyed", V::Bool(v.destroyed));
}

/// EditorView.theme(spec, {dark}): nested selectors joined as style-mod joins them ("&" is the parent)
fn theme(spec: &V, opts: &V) -> R {
    fn rules(sel: &str, v: &V, out: &mut Vec<(String, Vec<(String, String)>)>) -> Result<(), V> {
        let V::Obj(o) = v else { return Ok(()) };
        let (keys, vals) = { let o = o.borrow(); (o.keys.iter().map(|k| k.to_string()).collect::<Vec<String>>(), o.vals.clone()) };
        let mut props = vec![];
        for (k, x) in keys.iter().zip(&vals) {
            match x {
                V::Obj(_) => { let child = if sel.is_empty() { k.clone() } else if k.contains('&') { k.replace('&', sel) } else { format!("{} {}", sel, k) }; rules(&child, x, out)?; }
                V::Undef | V::Null => {}
                _ => props.push((k.clone(), to_str(x)?)),
            }
        }
        if !sel.is_empty() { out.push((sel.to_string(), props)); }
        Ok(())
    }
    let mut out = vec![];
    if let V::Obj(o) = spec { let (keys, vals) = { let o = o.borrow(); (o.keys.iter().map(|k| k.to_string()).collect::<Vec<String>>(), o.vals.clone()) }; for (k, x) in keys.iter().zip(&vals) { rules(k, x, &mut out)?; } }
    // a rule written before its nested rules (CodeMirror keeps the spec's order: parents first)
    let t = code_editor::theme::Theme::new(&out, truthy(&field(opts, "dark"))).map_err(|m| error("Error", &m))?;
    Ok(ext_value(Extension::Theme(Rc::new(t))))
}

/// @lezer/highlight's tags: every standard tag, and the modifiers as functions
fn tags_value() -> V {
    let mut kv: Vec<(&str, V)> = STANDARD_TAGS.iter().filter_map(|(name, _)| tag(name).map(|t| (*name, wrap(Cm::Tag(t))))).collect();
    for m in MODIFIERS { let m: &'static str = m; kv.push((m, native(move |a| modifier(m, &arg(a, 0))))); }
    obj(kv)
}
fn modifier(m: &str, t: &V) -> R { match cm_of(t) { Some(Cm::Tag(t)) => Ok(wrap(Cm::Tag(modify(m, t)))), _ => Err(type_error(&format!("tags.{} takes a tag", m))) } }
fn tags_of(v: &V) -> Vec<code_editor::highlight::Tag> {
    match v { V::Arr(xs) => xs.borrow().iter().flat_map(tags_of).collect(), _ => match cm_of(v) { Some(Cm::Tag(t)) => vec![t], _ => vec![] } }
}
/// HighlightStyle.define(specs): an object CodeMirror reads as an extension through its `extension`
fn highlight_style(specs: &V) -> R {
    let mut out = vec![];
    if let V::Arr(xs) = specs { for sp in xs.borrow().iter() { let props = pairs(sp)?.into_iter().filter(|(k, _)| k != "tag").collect(); out.push(TagSpec { tags: tags_of(&field(sp, "tag")), props }); } }
    let h = Rc::new(HighlightStyle::define(&out));
    Ok(obj(vec![("extension", ext_value(Extension::Highlight(h)))]))
}

/// extensions the demo's editor passes that are not drawn here: folding, selection drawing, drop cursor, special
/// characters, bracket matching, completion, rectangular selection and selection matches
const NOT_DRAWN: &[&str] = &[".highlightSpecialChars", ".foldGutter", ".drawSelection", ".dropCursor", ".bracketMatching", ".autocompletion", ".rectangularSelection", ".crosshairCursor", ".highlightSelectionMatches"];
/// keymaps the demo spreads into keymap.of([...]): keymap.of binds the editor's own keymap (commands::demo_keymap)
const KEYMAPS: &[&str] = &[".value.closeBracketsKeymap", ".value.defaultKeymap", ".value.searchKeymap", ".value.historyKeymap", ".value.foldKeymap", ".value.completionKeymap", ".value.lintKeymap", ".value.indentWithTab"];
fn language(name: &str, opts: &V) -> Option<Lang> {
    Some(match name {
        "@codemirror/lang-json.json" => Lang::Json,
        "@codemirror/lang-javascript.javascript" => Lang::JavaScript { jsx: truthy(&field(opts, "jsx")), typescript: truthy(&field(opts, "typescript")) },
        "@codemirror/lang-css.css" => Lang::Css,
        "@codemirror/lang-html.html" => Lang::Html,
        _ => return None,
    })
}

pub fn port(id: &str, args: &[V]) -> Option<R> {
    let a = |i| arg(args, i);
    if !(id.starts_with("@codemirror/") || id.starts_with("@lezer/highlight.")) { return None; }
    if let Some(l) = language(id, &a(0)) { return Some(Ok(ext_value(Extension::Language(l)))); }
    let prec = |p: Prec| -> R { Ok(ext_value(to_ext(&a(0))?.prec(p))) };
    Some(match id {
        "@codemirror/state.value.Transaction" => Ok(obj(vec![("remote", with_hidden(vec![("of", native(|a| Ok(wrap(Cm::Remote(truthy(&arg(a, 0)))))))], Cm::RemoteType))])),
        "@codemirror/state.value.StateEffect" => Ok(obj(vec![("appendConfig", obj(vec![("of", native(|a| Ok(wrap(Cm::Effect(Effect::AppendConfig(to_ext(&arg(a, 0))?))))))]))])),
        "@codemirror/state.value.Prec" => Ok(obj(vec![
            ("highest", native(|a| Ok(ext_value(to_ext(&arg(a, 0))?.prec(Prec::Highest))))), ("high", native(|a| Ok(ext_value(to_ext(&arg(a, 0))?.prec(Prec::High))))),
            ("default", native(|a| Ok(ext_value(to_ext(&arg(a, 0))?.prec(Prec::Default))))), ("low", native(|a| Ok(ext_value(to_ext(&arg(a, 0))?.prec(Prec::Low))))),
            ("lowest", native(|a| Ok(ext_value(to_ext(&arg(a, 0))?.prec(Prec::Lowest))))),
        ])),
        "@codemirror/state.Prec.highest" => prec(Prec::Highest),
        "@codemirror/state.Prec.high" => prec(Prec::High),
        "@codemirror/state.Prec.default" => prec(Prec::Default),
        "@codemirror/state.Prec.low" => prec(Prec::Low),
        "@codemirror/state.Prec.lowest" => prec(Prec::Lowest),
        "@codemirror/state.new.Compartment" => {
            let c = Compartment::new();
            Ok(with_hidden(vec![
                ("of", native(move |a| Ok(ext_value(c.of(to_ext(&arg(a, 0))?))))),
                ("reconfigure", native(move |a| Ok(wrap(Cm::Effect(c.reconfigure(to_ext(&arg(a, 0))?)))))),
            ], Cm::Compartment(c)))
        }
        "@codemirror/state.EditorState.create" => {
            let cfg = a(0);
            let doc = match field(&cfg, "doc") { V::Undef => String::new(), x => to_str(&x).unwrap_or_default() };
            let exts = match field(&cfg, "extensions") { V::Undef => Ok(Extension::none()), x => to_ext(&x) };
            exts.and_then(|e| EditorState::create(&doc, e).map_err(|m| error("Error", &m))).map(|st| state_value(Rc::new(st)))
        }
        "@codemirror/state.value.EditorState" => Ok(obj(vec![("create", native(|a| port("@codemirror/state.EditorState.create", a).unwrap())), ("tabSize", obj(vec![("of", native(|a| Ok(ext_value(Extension::TabSize(int(&arg(a, 0)))))))])), ("allowMultipleSelections", facet(|_| Ok(Extension::none())))])),
        "@codemirror/view.new.EditorView" => new_view(&a(0)),
        "@codemirror/view.value.EditorView" => Ok(obj(vec![
            ("updateListener", obj(vec![("of", native(|a| Ok(ext_value(listener(&arg(a, 0))))))])),
            ("editable", facet(|v| Ok(Extension::Editable(truthy(v))))),
            ("editorAttributes", facet(|v| Ok(Extension::EditorAttributes(pairs(v)?)))),
            ("contentAttributes", facet(|v| Ok(Extension::ContentAttributes(pairs(v)?)))),
            ("theme", native(|a| theme(&arg(a, 0), &arg(a, 1)))),
            // lines wrap in the egui field already
            ("lineWrapping", ext_value(Extension::none())),
        ])),
        "@codemirror/view.EditorView.theme" => theme(&a(0), &a(1)),
        // members the reader saw on CodeMirror's values (update.transactions ...): receiver first
        "@codemirror/view.transactions" | "@codemirror/view.docChanged" | "@codemirror/view.state" => Ok(field(&a(0), id.rsplit('.').next().unwrap())),
        "@codemirror/view.lineNumbers" => Ok(ext_value(Extension::LineNumbers)),
        "@codemirror/view.highlightActiveLineGutter" => Ok(ext_value(Extension::HighlightActiveLineGutter)),
        "@codemirror/view.highlightActiveLine" => Ok(ext_value(Extension::HighlightActiveLine)),
        "@codemirror/view.keymap.of" => Ok(ext_value(Extension::Keymap(Rc::new(code_editor::commands::demo_keymap())))),
        "@codemirror/view.value.keymap" => Ok(obj(vec![("of", native(|_| Ok(ext_value(Extension::Keymap(Rc::new(code_editor::commands::demo_keymap()))))))])),
        "@codemirror/commands.history" => Ok(ext_value(Extension::History)),
        "@codemirror/autocomplete.closeBrackets" => Ok(ext_value(Extension::CloseBrackets)),
        "@codemirror/language.indentOnInput" => Ok(ext_value(Extension::IndentOnInput)),
        "@codemirror/language.syntaxHighlighting" => to_ext(&a(0)).map(ext_value),
        "@codemirror/language.HighlightStyle.define" => highlight_style(&a(0)),
        "@codemirror/language.value.HighlightStyle" => Ok(obj(vec![("define", native(|a| highlight_style(&arg(a, 0))))])),
        "@lezer/highlight.value.tags" => Ok(tags_value()),
        _ if id.starts_with("@lezer/highlight.tags.") => modifier(&id["@lezer/highlight.tags.".len()..], &a(0)),
        // what the demo's editor passes that this editor doesn't draw (README: "What CodeMirror does that this doesn't"):
        // accepted and left out, as an empty extension; their keymaps are covered by the keymap the editor binds
        // CodeMirror's own highlight style, which the demo passes only as the fallback of material-code's
        "@codemirror/language.value.defaultHighlightStyle" => Ok(ext_value(Extension::none())),
        // a method or member the reader saw on one of CodeMirror's values (compartment.of(x) is "@codemirror/state.of"
        // with the compartment first): read on the value, whose methods are native functions
        _ if matches!(a(0), V::Obj(_)) && id.split_once('.').map_or(false, |(_, m)| !m.contains('.') && !matches!(field(&a(0), m), V::Undef)) => {
            let m = id.split_once('.').unwrap().1;
            match field(&a(0), m) { f @ V::Func(_) => call(&f, &args[1..]), x => Ok(x) }
        }
        _ if NOT_DRAWN.iter().any(|x| id.ends_with(x)) => Ok(if id.contains(".value.") { native(|_| Ok(ext_value(Extension::none()))) } else { ext_value(Extension::none()) }),
        _ if KEYMAPS.iter().any(|x| id.ends_with(x)) => Ok(arr(vec![])),
        _ => Err(type_error(&format!("{} is not answered by the code editor adapter", id))),
    })
}

/// the editors appended to a host element through its ref (useCodeMirror's containerRef.current.append(view.dom))
fn views_in(rf: &V) -> Vec<(Rc<RefCell<EditorView>>, Weak<crate::rt::Marked<Obj>>)> {
    let cur = field(rf, "current");
    match field(&cur, "__children") { V::Arr(xs) => xs.borrow().iter().filter_map(|x| match cm_of(x) { Some(Cm::View(v, w)) => Some((v, w)), _ => None }).collect(), _ => vec![] }
}

/// draws an appended editor; typing goes through CodeMirror's transactions, so the update listener calls onChange
#[cfg(feature = "ui-egui")]
pub fn draw(ui: &mut ::egui::Ui, rf: &V) -> Option<Result<Option<::egui::Response>, V>> {
    let views = views_in(rf);
    if views.is_empty() { return None; }
    let mut first = None;
    for (i, (v, w)) in views.iter().enumerate() {
        if v.borrow().destroyed { continue; }
        let r = { let mut view = v.borrow_mut(); code_editor::CodeEditor::new(&mut view, ("cm", i)).show(ui) };
        refresh(v, w);
        if let Some(e) = THROWN.with(|t| t.borrow_mut().take()) { return Some(Err(e)); }
        if first.is_none() { first = Some(r); }
    }
    Some(Ok(first))
}
