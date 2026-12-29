// Page changes the translator can see, as direct calls (convert/src/steps/writers/rust-js.mjs pageCalls): a property
// set, a node method or a classList change whose name is a constant in the code is written as a call here
// instead of the generic put / method_call. When the receiver is a plain page node (nothing put in place of its
// built-in members: page_dom::plain_node) the built-in member runs at once, with no lookup of overrides, no
// part object and no host chain; anything else (an object of the library's own, a node with a spy) goes through the
// generic call, so every answer and error is the one the generic call gives.
use crate::rt::*;

fn name(k: &V) -> &str { if let V::Str(t) = k { t } else { "" } }
/// (page, node) of a plain page node (page_dom::plain_node)
#[cfg(feature = "ui-page")]
fn plain_page_node(v: &V) -> Option<(usize, usize)> {
    if !crate::adapters::page_dom::plain_node(v) { return None; }
    let V::Host(h) = v else { return None };
    h.as_any().downcast_ref::<crate::adapters::page_dom::DomNode>().map(|d| (d.page.get(), d.node.get()))
}

/// `v.k = x` (k a constant)
pub fn put_node(v: &V, k: &V, x: V) -> Result<(), V> {
    #[cfg(feature = "ui-page")]
    if crate::adapters::page_dom::plain_node(v) { if let Some(r) = crate::adapters::page_dom::put_builtin(v, name(k), x.clone()) { return r; } }
    put(v, k, x)
}
/// `v.k(args)` (k a constant)
pub fn node_call(v: &V, k: &V, args: &[V], link: bool, opt_call: bool, text: &str) -> R {
    #[cfg(feature = "ui-page")]
    if crate::adapters::page_dom::plain_node(v) { if let Some(r) = crate::adapters::page_dom::builtin_method(v, name(k), args) { return r; } }
    method_call(v, k, args, link, opt_call, text)
}
/// `v.classList.op(args)` (op a constant)
pub fn class_list_call(v: &V, op: &V, args: &[V], link: bool, opt_call: bool, text: &str) -> R {
    // tokens given as text that are valid (not empty, no space): the page's class list changes at once (the list
    // object is never made; reading it has no other effect). Anything else takes the list's own method below.
    #[cfg(feature = "ui-page")]
    if let Some((p, n)) = plain_page_node(v) {
        let tokens: Option<Vec<&str>> = args.iter().map(|a| match a { V::Str(t) if !t.is_empty() && !t.contains(char::is_whitespace) => Some(&**t), _ => None }).collect();
        if let Some(ts) = tokens {
            use crate::adapters::page_dom::with_page;
            match (name(op), ts.as_slice()) {
                (k @ ("add" | "remove"), _) => { for t in &ts { with_page(p, |pg| pg.class_op(n, k, t, None)); } return Ok(V::Undef); }
                ("toggle", [t]) => return Ok(V::Bool(with_page(p, |pg| pg.class_op(n, "toggle", t, None)))),
                ("contains", [t]) => return Ok(V::Bool(with_page(p, |pg| pg.classes(n).iter().any(|x| x == t)))),
                _ => {}
            }
        }
    }
    let list = member_lit(v, "classList")?;
    #[cfg(feature = "ui-page")]
    if crate::adapters::page_dom::plain_node(v) { if let Some(r) = crate::adapters::page_dom::builtin_method(&list, name(op), args) { return r; } }
    method_call(&list, op, args, link, opt_call, text)
}
