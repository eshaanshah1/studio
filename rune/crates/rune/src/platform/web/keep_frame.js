// `App::web_keep_frame`'s bridge: when the tab goes to the background or the app ends, it writes
// its scene as static HTML to `localStorage`, so the page's own script can draw it on the next
// visit before the wasm arrives.

// Calls `save` when the tab goes to the background (a phone browser may discard a hidden tab
// without ending the app), returning a function that removes the listener. The page closing
// needs none: the app saves as it ends.
export function installKeepFrame(save) {
    const hidden = () => {
        if (globalThis.document?.visibilityState !== 'hidden') return;
        try {
            save();
        } catch {}
    };
    try {
        globalThis.document?.addEventListener('visibilitychange', hidden);
    } catch {}
    return () => {
        try {
            globalThis.document?.removeEventListener('visibilitychange', hidden);
        } catch {}
    };
}

// Writes `{css, body}` under `key`, dropping the old frame when storage refuses the new one, so
// a stale frame is never drawn over a newer app.
export function writeKeptFrame(key, css, body) {
    try {
        globalThis.localStorage?.setItem(key, JSON.stringify({ css, body }));
    } catch {
        try {
            globalThis.localStorage?.removeItem(key);
        } catch {}
    }
}
