// `El::web`'s DOM side in a browser: an `<iframe>` per page in an overlay over the canvas, above
// the accessibility mirror so the pointer and the wheel over a page are the page's. Rust decides
// where each frame goes (`web.rs`); this only applies it. A frame is never moved in the DOM,
// which would load its page again: only its styles change, and a new load makes a new frame.

// MCP Apps' messages, which a cross-origin page posts to its parent for what Rune can't read
// from it: how tall it is, and a link it wants opened.
const SIZE_CHANGED = 'ui/notifications/size-changed';
const OPEN_LINK = 'ui/open-link';

// The overlay for the canvas the bridge `h` drives. `heard(id, kind, value)` takes a page's
// `load` and `height`.
export function webViewsMount(h, heard) {
    const layer = document.createElement('div');
    layer.setAttribute('data-rune-web-views', '');
    const host = { h, heard, layer, pages: new Map(), onMessage: null };
    const fixed = !h.page && !(h.embedded && h.canvas.parentElement);
    layer.style.cssText = `position:${fixed ? 'fixed' : 'absolute'};left:0;top:0;width:0;height:0;overflow:visible;pointer-events:none;z-index:1;`;
    // After the mirror, at its z-index: over it and the canvas.
    if (h.a11y?.parentElement) h.a11y.after(layer);
    else document.body.append(layer);
    host.onMessage = event => heardMessage(host, event);
    globalThis.addEventListener('message', host.onMessage);
    return host;
}

export function webViewsDispose(host) {
    globalThis.removeEventListener('message', host.onMessage);
    host.layer.remove();
    host.pages.clear();
}

function pageOf(host, source) {
    if (!source) return undefined;
    for (const [id, p] of host.pages) if (p.frame?.contentWindow === source) return id;
    return undefined;
}

function heardMessage(host, event) {
    let d = event.data;
    if (typeof d === 'string') {
        try { d = JSON.parse(d); } catch { return; }
    }
    if (!d || typeof d !== 'object' || d.jsonrpc !== '2.0') return;
    const id = pageOf(host, event.source);
    if (id === undefined) return;
    if (d.method === SIZE_CHANGED) {
        const height = d.params?.height;
        if (typeof height === 'number' && Number.isFinite(height) && height > 0) host.heard(id, 'height', height);
    } else if (d.method === OPEN_LINK && (typeof d.id === 'string' || typeof d.id === 'number')) {
        const opened = openLink(d.params?.url);
        event.source.postMessage({ jsonrpc: '2.0', id: d.id, result: opened ? {} : { isError: true } }, '*');
    }
}

// Opens an http(s) `url` in a tab of its own, as a page's links open in the person's browser.
function openLink(url) {
    let target;
    try { target = new URL(String(url)); } catch { return false; }
    if (target.protocol !== 'https:' && target.protocol !== 'http:') return false;
    globalThis.open(target.href, '_blank', 'noopener,noreferrer');
    return true;
}

// Places every page with a frame: `[{ id, u, n, z, d?, b?, r?, c?, k?, o?, s? }]` (see
// `web.rs::placement`). A page left out loses its frame.
export function webViewsSync(host, json) {
    const { h, layer } = host;
    if (h.embedded && !h.page && h.canvas.parentElement) {
        layer.style.left = `${h.canvas.offsetLeft || 0}px`;
        layer.style.top = `${h.canvas.offsetTop || 0}px`;
    }
    const shift = h.keyboardShiftY > 0 ? `translate3d(0,${-h.keyboardShiftY}px,0)` : '';
    if (layer.style.transform !== shift) layer.style.transform = shift;
    const seen = new Set();
    for (const it of JSON.parse(json)) {
        seen.add(it.id);
        let p = host.pages.get(it.id);
        if (!p) {
            const wrap = document.createElement('div');
            wrap.setAttribute('data-rune-web-view', String(it.id));
            layer.append(wrap);
            p = { wrap, frame: null, n: -1, r: [0, 0, 0, 0], c: [0, 0, 0, 0] };
            host.pages.set(it.id, p);
        }
        if (p.n !== it.n) {
            p.n = it.n;
            p.frame?.remove();
            p.frame = makeFrame(host, it.id, it.u);
            p.wrap.append(p.frame);
        }
        if (it.r) { p.r = it.r; p.c = it.c; }
        const [cx, cy, cw, ch] = p.c;
        let wrapCss = `position:absolute;left:${cx}px;top:${cy}px;width:${cw}px;height:${ch}px;overflow:hidden;pointer-events:none;z-index:${it.z};`;
        wrapCss += `visibility:${it.s ? 'visible' : 'hidden'};`;
        if (it.o !== undefined) wrapCss += `opacity:${it.o};`;
        // What Rune paints over the page is cut out of it: there it shows, and takes the pointer.
        if (it.k) wrapCss += `clip-path:${it.k};`;
        if (p.wrap.style.cssText !== wrapCss) p.wrap.style.cssText = wrapCss;
        const [x, y, w, hh] = p.r;
        const scheme = it.d === true ? 'dark' : it.d === false ? 'light' : 'normal';
        const frameCss = `position:absolute;left:${x - cx}px;top:${y - cy}px;width:${w}px;height:${hh}px;margin:0;padding:0;border:0;display:block;`
            + `pointer-events:auto;color-scheme:${scheme};background:${it.b ?? 'transparent'};`;
        if (p.frame.style.cssText !== frameCss) p.frame.style.cssText = frameCss;
    }
    for (const [id, p] of host.pages) {
        if (seen.has(id)) continue;
        p.wrap.remove();
        host.pages.delete(id);
    }
}

function makeFrame(host, id, url) {
    const frame = document.createElement('iframe');
    frame.setAttribute('data-rune-web-view-frame', '');
    frame.addEventListener('load', () => {
        if (host.pages.get(id)?.frame !== frame) return;
        // The empty document a frame starts with is not its page.
        if (url !== 'about:blank' && sameOrigin(frame)?.location.href === 'about:blank') return;
        host.heard(id, 'load', 0);
        const win = sameOrigin(frame);
        if (win) watchSameOrigin(host, id, win);
    });
    frame.src = url;
    return frame;
}

// The frame's window when its page is same-origin, which Rune can read and script.
function sameOrigin(frame) {
    try {
        return frame.contentDocument ? frame.contentWindow : null;
    } catch {
        return null;
    }
}

// What a cross-origin page has to post, Rune reads itself from a same-origin one: its height
// (the document's own, so a page shorter than its frame says what it needs), and the links
// that leave it, which open in a tab of their own.
function watchSameOrigin(host, id, win) {
    const doc = win.document;
    let last = -1;
    const measure = () => {
        const r = doc.documentElement;
        if (!r) return;
        const v = Math.ceil(r.scrollHeight > r.clientHeight ? r.scrollHeight : r.getBoundingClientRect().height);
        if (v === last || !(v > 0)) return;
        last = v;
        host.heard(id, 'height', v);
    };
    if (win.ResizeObserver) {
        const o = new win.ResizeObserver(measure);
        o.observe(doc.documentElement);
        if (doc.body) o.observe(doc.body);
    }
    measure();
    doc.addEventListener('click', event => {
        if (event.defaultPrevented || event.button !== 0) return;
        const a = event.composedPath().find(t => t && t.matches && t.matches('a[href]'));
        if (!a) return;
        let url;
        try { url = new URL(a.getAttribute('href'), doc.baseURI); } catch { return; }
        if (url.href.split('#')[0] === win.location.href.split('#')[0]) return;
        event.preventDefault();
        openLink(url.href);
    });
}

// Runs `script` in page `id`'s frame, when its page is same-origin; a browser keeps a
// cross-origin page's scripts its own.
export function webViewsRun(host, id, script) {
    const win = sameOrigin(host.pages.get(id)?.frame);
    if (!win) return;
    try { new win.Function(script)(); } catch (e) { console.error(e); }
}

// Posts `json` (parsed, or the text when it isn't JSON) to page `id`'s window.
export function webViewsPost(host, id, json) {
    const win = host.pages.get(id)?.frame?.contentWindow;
    if (!win) return;
    let message;
    try { message = JSON.parse(json); } catch { message = json; }
    win.postMessage(message, '*');
}
