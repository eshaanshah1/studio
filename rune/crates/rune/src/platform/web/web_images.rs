//! Synchronizes the canvas's DOM layers to each frame without triggering JS work when nothing
//! changed: `Runtime::web_images` to `[data-rune-web-images]`, and `El::web` pages to their
//! `<iframe>`s in `[data-rune-web-views]` (`web_view::web`).

use wasm_bindgen::{JsValue, prelude::*};

#[wasm_bindgen(module = "/src/platform/web/bridge.js")]
extern "C" {
    #[wasm_bindgen(js_name = syncWebImages)]
    fn sync_web_images_js(handle: &JsValue, json: &str);
}

#[derive(Default)]
pub(super) struct WebImagesSync {
    last: Vec<crate::web_image::WebImageDraw>,
    views: crate::web_view::web::WebHost,
}

impl WebImagesSync {
    pub(super) fn sync(&mut self, handle: &JsValue, draws: &[crate::web_image::WebImageDraw]) {
        if self.last == draws {
            return;
        }
        self.last.clear();
        self.last.extend_from_slice(draws);
        let json = crate::web_image::to_json(draws);
        sync_web_images_js(handle, &json);
    }

    /// Places the pages `rt`'s last frame drew.
    pub(super) fn sync_views(&mut self, handle: &JsValue, rt: &crate::runtime::RuntimeCore) {
        self.views.sync(handle, &rt.instances, rt.env.scale, rt.page_offset(), rt.live_wake());
    }
}
