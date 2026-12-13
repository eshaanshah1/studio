//! `App::web_keep_frame`: writes the running app's scene to `localStorage` as static HTML when
//! the tab goes to the background and when the app ends (the page closing or reloading), for the
//! page to draw on its next visit before the wasm arrives.

use std::{cell::RefCell, rc::Weak};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};

#[wasm_bindgen(module = "/src/platform/web/keep_frame.js")]
extern "C" {
    #[wasm_bindgen(js_name = installKeepFrame)]
    fn install_keep_frame(save: &js_sys::Function) -> js_sys::Function;
    #[wasm_bindgen(js_name = writeKeptFrame)]
    fn write_kept_frame(key: &str, css: &str, body: &str);
}

/// Saves on `Running::close`, and removes the background listener when `Running` drops.
pub(super) struct Guard {
    key: String,
    dispose: js_sys::Function,
    _closure: Closure<dyn Fn()>,
}

impl Guard {
    /// Writes `rt`'s scene under the app's key.
    pub(super) fn save(&self, rt: &crate::runtime::RuntimeCore) {
        save(&self.key, rt);
    }
}

fn save(key: &str, rt: &crate::runtime::RuntimeCore) {
    let (body, css) = rt.export_page();
    write_kept_frame(key, &css, &body);
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.dispose.call0(&JsValue::UNDEFINED).ok();
    }
}

/// Saves the running app's frame under `key` each time the tab goes to the background.
pub(super) fn install(key: String, running: Weak<RefCell<Option<super::Running>>>) -> Guard {
    let hidden = key.clone();
    let closure = Closure::<dyn Fn()>::new(move || {
        let Some(cell) = running.upgrade() else { return };
        let Ok(guard) = cell.try_borrow() else { return };
        let Some(r) = guard.as_ref() else { return };
        save(&hidden, r.app.rt());
    });
    let dispose = install_keep_frame(closure.as_ref().unchecked_ref());
    Guard { key, dispose, _closure: closure }
}
