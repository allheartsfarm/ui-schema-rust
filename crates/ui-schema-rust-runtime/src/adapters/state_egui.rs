// state.cell lowered to egui (rust-js/react-slices.json, slice "state", row useState, target shell:egui): a component's
// state value lives in egui's Memory under the Id of its place in the tree (its path and hook index), as egui keeps a
// widget's own state, while the component renders inside an egui frame. egui's Memory holds values that can cross
// threads, so only scalar state (a boolean, number or text) is kept there; any other value stays in the hook's slot.
// Written from egui's documented Memory API (IdTypeMap temp values), for any framework pair whose cells are scalars.
use crate::rt::*;
use std::cell::RefCell;
use std::sync::Arc;

#[derive(Clone)]
enum Scalar { Bool(bool), Num(f64), Text(Arc<str>) }

fn scalar(v: &V) -> Option<Scalar> {
    match v { V::Bool(b) => Some(Scalar::Bool(*b)), V::Num(x) => Some(Scalar::Num(*x)), V::Str(t) => Some(Scalar::Text(Arc::from(&**t))), _ => None }
}
fn value(x: Scalar) -> V { match x { Scalar::Bool(b) => V::Bool(b), Scalar::Num(x) => V::Num(x), Scalar::Text(t) => s(&t) } }

thread_local! {
    // the egui context the tree is drawn in now, and the keys of every cell kept in its Memory (to move them when a
    // new context takes over, and to drop them when their component goes)
    static CTX: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
    static KEYS: RefCell<crate::adapters::reads::FxSet<String>> = RefCell::new(Default::default());
}
fn id(key: &str) -> egui::Id { egui::Id::new(("ao.state", key)) }

/// the context a frame draws the tree in: cells kept in an earlier context move to it
pub fn attach(ctx: &egui::Context) {
    // a marker in the context's Memory tells whether it is the one the cells are in
    let mark = egui::Id::new("ao.state.owner");
    if ctx.data(|d| d.get_temp::<bool>(mark)).is_some() { return; }
    CTX.with(|c| {
        let old = c.borrow_mut().replace(ctx.clone());
        if let Some(old) = old {
            KEYS.with(|k| for key in k.borrow().iter() {
                if let Some(x) = old.data_mut(|d| d.remove_temp::<Option<Scalar>>(id(key))).flatten() { ctx.data_mut(|d| d.insert_temp(id(key), Some(x))); }
            });
            old.data_mut(|d| d.remove::<bool>(mark));
        }
    });
    ctx.data_mut(|d| d.insert_temp(mark, true));
}
/// whether cells can be kept in egui now (a context is attached)
pub fn on() -> bool { CTX.with(|c| c.borrow().is_some()) }
/// keep a new cell's value in egui's Memory: false when it isn't a scalar or no context is attached
pub fn keep(key: &str, v: &V) -> bool {
    let Some(x) = scalar(v) else { return false };
    CTX.with(|c| match &*c.borrow() {
        Some(ctx) => { ctx.data_mut(|d| d.insert_temp(id(key), Some(x))); KEYS.with(|k| k.borrow_mut().insert(key.to_owned())); true }
        None => false,
    })
}
/// a cell's value
pub fn get(key: &str) -> Option<V> {
    CTX.with(|c| c.borrow().as_ref().and_then(|ctx| ctx.data(|d| d.get_temp::<Option<Scalar>>(id(key))).flatten()).map(value))
}
/// write a cell's value: false when the value isn't a scalar (the cell then leaves egui's Memory)
pub fn put(key: &str, v: &V) -> bool {
    match scalar(v) {
        Some(x) => CTX.with(|c| match &*c.borrow() { Some(ctx) => { ctx.data_mut(|d| d.insert_temp(id(key), Some(x))); true } None => false }),
        None => { drop_cell(key); false }
    }
}
/// the values egui's Memory holds now, one per kept cell
pub fn kept() -> Vec<V> { KEYS.with(|k| k.borrow().iter().filter_map(|key| get(key)).collect()) }
/// a cell whose component is gone
pub fn drop_cell(key: &str) {
    if KEYS.with(|k| k.borrow_mut().remove(key)) {
        CTX.with(|c| { if let Some(ctx) = &*c.borrow() { ctx.data_mut(|d| d.remove::<Option<Scalar>>(id(key))); } });
    }
}
