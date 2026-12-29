// Windows a page opens (window.open: a docking library's pop-out groups) shown in egui, the concept window.popout
// lowered by what the target can do. A concept lists its answers in order, each with the capabilities it needs; the
// first answer the target has is used (choose()). For a pop-out: a real OS window (an egui viewport) where the target has
// OS windows (desktop, and the app has not asked to keep one window), else a window inside the page's own window (an
// egui::Window over everything, which is what web/WebAssembly targets get). Floating panels a library builds as
// positioned elements need nothing here: they are page boxes and the page layer paints them above the rest.
// Either way the pop-out's page keeps its elements and state; closing it fires its unload so the library re-docks the
// panels into the opener (their nodes move back with their listeners: page_dom adopt). Pointer input goes to the page
// under it by egui's own layer order; a drag that leaves its window goes on over whichever page is under it on the
// screen (page_input::set_screen_rect).
use crate::adapters::page_dom::{self as dom, with_page};
use crate::adapters::page_egui;
use crate::adapters::page_input;
use std::cell::Cell;

/// what a target can do, as concept answers name it
pub const OS_WINDOWS: &str = "os-windows";
/// the pop-out concept's answers, best first, with the capabilities each needs
pub const POPOUT: &[(&str, &[&str])] = &[("os-window", &[OS_WINDOWS]), ("in-page-window", &[])];

/// the first answer whose needs the target has (the general rule every concept with several lowerings uses)
pub fn choose<'a>(answers: &'a [(&'a str, &'a [&'a str])], has: &[&str]) -> Option<&'a str> {
    answers.iter().find(|(_, needs)| needs.iter().all(|n| has.contains(n))).map(|(a, _)| *a)
}

thread_local! { static ONE_WINDOW: Cell<bool> = const { Cell::new(false) }; }
/// the app setting "keep everything in one window": pop-outs open inside the main window even on desktop
pub fn set_one_window(on: bool) { ONE_WINDOW.with(|c| c.set(on)); }
/// what this egui target can do now
pub fn capabilities(ctx: &egui::Context) -> Vec<&'static str> {
    let mut has = vec![];
    if !cfg!(target_arch = "wasm32") && !ctx.embed_viewports() && !ONE_WINDOW.with(|c| c.get()) { has.push(OS_WINDOWS); }
    has
}

/// a pop-out's title: its document's <title>, else the name it was opened with
/// a window's title as a browser shows it: its document's <title> (whitespace collapsed), else its address without the
/// scheme, as Chromium titles an untitled page; the window's name (window.open's target) is never shown
fn title_of(p: usize, _name: &str) -> String {
    let t = with_page(p, |pg| pg.head().and_then(|h| pg.nodes[h].children.iter().copied().find(|c| pg.nodes[*c].tag == "title")).map(|t| pg.text_content(t)));
    let t = t.map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty());
    t.unwrap_or_else(|| { let u = dom::url_of(p); u.split_once("://").map(|(_, r)| r.to_string()).unwrap_or(u) })
}

/// show page `main` filling `ui`, and every open pop-out of it as the target allows; call once a frame
pub fn show_all(ui: &mut egui::Ui, main: usize) {
    let ctx = ui.ctx().clone();
    // where the main page sits on the screen: the window's inner rect (none on some platforms: then 0, 0)
    let origin = ctx.input(|i| i.viewport().inner_rect.map(|r| r.min)).unwrap_or(egui::Pos2::ZERO);
    let rect = ui.available_rect_before_wrap();
    page_input::set_screen_rect(main, [(origin.x + rect.min.x) as f64, (origin.y + rect.min.y) as f64, rect.width() as f64, rect.height() as f64]);
    page_egui::show(ui, main);
    show_popouts(&ctx, origin);
}

/// every open pop-out, each as choose() says
pub fn show_popouts(ctx: &egui::Context, origin: egui::Pos2) {
    let has = capabilities(ctx);
    for po in dom::popouts().into_iter().filter(|x| x.open) {
        let p = po.page;
        let title = title_of(p, &po.name);
        let [x, y, w, h] = po.rect;
        match choose(POPOUT, &has) {
            Some("os-window") => {
                let id = egui::ViewportId::from_hash_of(("ao-page-popout", p));
                let builder = egui::ViewportBuilder::default().with_title(title).with_inner_size([w as f32, h as f32]).with_position([x as f32, y as f32]);
                let closed = ctx.show_viewport_immediate(id, builder, |ui, class| {
                    let vctx = ui.ctx().clone();
                    let (inner, close) = vctx.input(|i| (i.viewport().inner_rect, i.viewport().close_requested()));
                    if class == egui::ViewportClass::EmbeddedWindow {
                        // the backend has no second window after all: egui put it in a window of the main one
                        let r = ui.available_rect_before_wrap();
                        page_input::set_screen_rect(p, [(origin.x + r.min.x) as f64, (origin.y + r.min.y) as f64, r.width() as f64, r.height() as f64]);
                    } else if let Some(r) = inner {
                        // the OS window's place, so screenX/screenY and drags between windows follow it
                        if [r.min.x as f64, r.min.y as f64, r.width() as f64, r.height() as f64] != po.rect { dom::set_window_rect(p, [r.min.x as f64, r.min.y as f64, r.width() as f64, r.height() as f64]); }
                        page_input::set_screen_rect(p, [r.min.x as f64, r.min.y as f64, r.width() as f64, r.height() as f64]);
                    }
                    page_egui::show(ui, p);
                    close
                });
                if closed { close(p); }
            }
            _ => {
                let mut open = true;
                let resp = egui::Window::new(title).id(egui::Id::new(("ao-page-popout", p))).open(&mut open)
                    .default_pos([x as f32 - origin.x, y as f32 - origin.y]).default_size([w as f32, h as f32]).resizable(true).collapsible(false)
                    .frame(egui::Frame::window(&ctx.global_style()).inner_margin(0))
                    .show(ctx, |ui| {
                        // the page gets the size it opened with, as an OS window's inner size: the title bar and frame
                        // come on top, so until the content first reaches it the window grows to fit (the user resizes after)
                        let sized_id = egui::Id::new(("ao-page-popout-sized", p));
                        let want = egui::vec2(w as f32, h as f32);
                        let r = ui.available_rect_before_wrap();
                        let sized = ui.ctx().data(|d| d.get_temp::<bool>(sized_id)).unwrap_or(false);
                        if !sized {
                            if r.width() >= want.x - 0.5 && r.height() >= want.y - 0.5 { ui.ctx().data_mut(|d| d.insert_temp(sized_id, true)); }
                            else { ui.set_min_size(want); ui.ctx().request_repaint(); }
                        }
                        let r = ui.available_rect_before_wrap();
                        ui.set_min_size(r.size());
                        page_input::set_screen_rect(p, [(origin.x + r.min.x) as f64, (origin.y + r.min.y) as f64, r.width() as f64, r.height() as f64]);
                        let now = [(origin.x + r.min.x) as f64, (origin.y + r.min.y) as f64, r.width() as f64, r.height() as f64];
                        if now != po.rect { dom::set_window_rect(p, now); }
                        page_egui::show(ui, p);
                    });
                let _ = resp;
                if !open { close(p); }
            }
        }
    }
}

/// the user closed a pop-out's window: its unload fires (the library moves its panels back), and it stops being shown
pub fn close(p: usize) {
    dom::close_window(p);
    page_input::forget_screen(p);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_first_answer_the_target_can_do_is_chosen() {
        assert_eq!(choose(POPOUT, &[OS_WINDOWS]), Some("os-window"));
        assert_eq!(choose(POPOUT, &[]), Some("in-page-window"));
        assert_eq!(choose(&[("a", &["x", "y"]), ("b", &["y"])], &["y"]), Some("b"));
        assert_eq!(choose(&[("a", &["x"])], &[]), None);
    }
}
