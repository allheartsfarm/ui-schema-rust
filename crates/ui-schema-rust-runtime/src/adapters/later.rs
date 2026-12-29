//! Load-later parts (load-later step 5): data an app needs only when a feature is first used (an AI model, another
//! language, a full icon set), fetched once, kept on the device and handed to the code that asked. Abstract rule: a
//! part whose `load` is `when-used` is not in the first download; the first `want` starts it, every later call answers
//! its state, and the app shows a loading line until it is `Ready`. Lowered per target:
//!   web (wasm32, feature `later`): `fetch` through the Cache API (cache "ao-parts", keyed by the URL, which should be
//!     content-hashed), with the browser's subresource-integrity check when an `integrity` is given
//!   native: the file at the source path (shipped beside the app, or put in its data folder by a download the host
//!     made, since phones may not fetch code and a store may want to deliver the data); otherwise the host hands the
//!     bytes over with `provide` (an installer, On-Demand Resources, Play Asset Delivery, a test)
//! The engine that reads the part is code: natively it is in the binary and read from disk when first used; on the
//! web it is split off only by the wasm-split switch (step 6). This module carries no UI: callers draw the state.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum Part { NotLoaded, Loading, Ready(Rc<[u8]>), Failed(String) }

impl Part {
    pub fn bytes(&self) -> Option<Rc<[u8]>> { if let Part::Ready(b) = self { Some(b.clone()) } else { None } }
    pub fn is_loading(&self) -> bool { matches!(self, Part::Loading) }
}

/// Where a part comes from: `source` is a URL on the web and a file path natively; `integrity` an SRI hash
/// ("sha256-..."), checked by the browser on the web.
#[derive(Clone, Debug)]
pub struct Source { pub source: String, pub integrity: Option<String> }

thread_local! {
    static PARTS: RefCell<HashMap<String, Part>> = RefCell::new(HashMap::new());
}

fn set(name: &str, p: Part) { PARTS.with(|m| { m.borrow_mut().insert(name.to_string(), p); }); }

/// The part's state now; starts nothing.
pub fn part(name: &str) -> Part { PARTS.with(|m| m.borrow().get(name).cloned().unwrap_or(Part::NotLoaded)) }

/// The host hands a part over (downloaded, bundled, delivered by the store, or a test's bytes).
pub fn provide(name: &str, bytes: Vec<u8>) { set(name, Part::Ready(bytes.into())); }

/// Forget a part (a failed one is tried again on the next `want`).
pub fn forget(name: &str) { PARTS.with(|m| { m.borrow_mut().remove(name); }); }

/// The part, starting its load on the first call (and again after a failure was forgotten). `wake` is called once
/// the load ends, so a UI can redraw (egui: `move || ctx.request_repaint()`).
pub fn want(name: &str, src: &Source, wake: impl Fn() + 'static) -> Part {
    let now = part(name);
    if !matches!(now, Part::NotLoaded) { return now; }
    set(name, Part::Loading);
    start(name.to_string(), src.clone(), Box::new(wake));
    part(name)
}

fn finish(name: &str, r: Result<Vec<u8>, String>, wake: &dyn Fn()) {
    set(name, match r { Ok(b) => Part::Ready(b.into()), Err(e) => Part::Failed(e) });
    wake();
}

#[cfg(not(all(target_arch = "wasm32", feature = "later", feature = "ui-egui")))]
fn start(name: String, src: Source, wake: Box<dyn Fn()>) {
    #[cfg(target_arch = "wasm32")]
    let r: Result<Vec<u8>, String> = Err(format!("{} can't be fetched here: a web page's crate (ui-egui) fetches with its \"later\" feature; a JavaScript host hands parts over (provide)", src.source));
    #[cfg(not(target_arch = "wasm32"))]
    let r = std::fs::read(&src.source).map_err(|e| format!("{} is not on this device ({e})", src.source));
    finish(&name, r, &*wake);
}

#[cfg(all(target_arch = "wasm32", feature = "later", feature = "ui-egui"))]
fn start(name: String, src: Source, wake: Box<dyn Fn()>) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    wasm_bindgen_futures::spawn_local(async move {
        let r: Result<Vec<u8>, String> = async {
            let w = web_sys::window().ok_or("no window")?;
            let err = |e: wasm_bindgen::JsValue| e.dyn_ref::<js_sys::Error>().map(|x| String::from(x.message())).unwrap_or_else(|| format!("{e:?}"));
            // the kept copy first (a missing Cache API, as on plain http, just means no kept copy)
            let cache: Option<web_sys::Cache> = match w.caches() {
                Ok(c) => JsFuture::from(c.open("ao-parts")).await.ok().and_then(|c| c.dyn_into().ok()),
                Err(_) => None,
            };
            if let Some(c) = &cache {
                if let Ok(hit) = JsFuture::from(c.match_with_str(&src.source)).await {
                    if let Ok(resp) = hit.dyn_into::<web_sys::Response>() {
                        let ab = JsFuture::from(resp.array_buffer().map_err(err)?).await.map_err(err)?;
                        return Ok(js_sys::Uint8Array::new(&ab).to_vec());
                    }
                }
            }
            let init = web_sys::RequestInit::new();
            if let Some(i) = &src.integrity { init.set_integrity(i); }
            let resp: web_sys::Response = JsFuture::from(w.fetch_with_str_and_init(&src.source, &init)).await
                .map_err(|e| format!("{} could not be downloaded{} ({})", src.source, if src.integrity.is_some() { " or failed its integrity check" } else { "" }, err(e)))?
                .dyn_into().map_err(|_| "not a response".to_string())?;
            if !resp.ok() { return Err(format!("{} could not be downloaded ({})", src.source, resp.status())); }
            if let Some(c) = &cache { if let Ok(copy) = resp.clone() { let _ = JsFuture::from(c.put_with_str(&src.source, &copy)).await; } }
            let ab = JsFuture::from(resp.array_buffer().map_err(err)?).await.map_err(err)?;
            Ok(js_sys::Uint8Array::new(&ab).to_vec())
        }.await;
        finish(&name, r, &*wake);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_part_loads_once_and_answers_its_state() {
        let dir = std::env::temp_dir().join("ao-later-test.bin");
        std::fs::write(&dir, [1u8, 2, 3]).unwrap();
        let woke = Rc::new(RefCell::new(0));
        let w = woke.clone();
        assert!(matches!(part("m"), Part::NotLoaded));
        let p = want("m", &Source { source: dir.to_string_lossy().into(), integrity: None }, move || *w.borrow_mut() += 1);
        assert_eq!(p.bytes().as_deref(), Some(&[1u8, 2, 3][..]));
        let again = want("m", &Source { source: "elsewhere".into(), integrity: None }, || panic!("loaded twice"));
        assert_eq!(again.bytes().as_deref(), Some(&[1u8, 2, 3][..]));
        assert_eq!(*woke.borrow(), 1);
        assert!(matches!(want("gone", &Source { source: "/no/such/file".into(), integrity: None }, || {}), Part::Failed(_)));
        forget("gone");
        provide("gone", vec![9]);
        assert_eq!(part("gone").bytes().as_deref(), Some(&[9u8][..]));
    }
}
