use super::*;
use crate::thumbnail::previews_as_image;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rune-thumb-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A 40×20 opaque red PNG, wider than tall.
fn wide_png(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("wide.png");
    ::image::RgbaImage::from_pixel(40, 20, ::image::Rgba([255, 0, 0, 255])).save(&path).unwrap();
    path
}

#[test]
fn image_extensions_preview_as_images() {
    for name in ["a.png", "b.JPG", "c.jpeg", "d.webp", "e.svg", "f.gif"] {
        assert!(previews_as_image(std::path::Path::new(name)), "{name}");
    }
    for name in ["a.pdf", "b.mov", "c", "d.png.zip", ".png"] {
        assert!(!previews_as_image(std::path::Path::new(name)), "{name}");
    }
}

#[test]
fn an_image_previews_as_its_content_keeping_its_aspect() {
    let dir = temp_dir("wide");
    let path = wide_png(&dir);
    let cache = ImageCache::new(Arc::new(|| {}));
    let thumb = cache.thumbnail(&path, 16.0, 2.0);
    assert!(Arc::ptr_eq(thumb.state(), cache.thumbnail(&path, 16.0, 2.0).state()), "handles are shared by path, size and scale");
    let [w, h] = thumb.wait().expect("a preview");
    std::fs::remove_dir_all(&dir).ok();
    assert!(w <= 32 && h <= 32, "fits 16 pt at 2x: {w}x{h}");
    assert!(w > h, "keeps the wide aspect instead of a square icon: {w}x{h}");
    let pixels = &thumb.decoded().unwrap().unwrap().mips[0].pixels;
    let red = pixels.as_chunks::<4>().0.iter().filter(|p| p[3] > 200 && p[0] > p[1]).count();
    assert!(red > pixels.len() / 4 / 2, "mostly the image's own red: {red} pixels");
}

#[cfg(target_os = "macos")]
#[test]
fn without_a_preview_it_is_the_icon() {
    let dir = temp_dir("folder");
    let cache = ImageCache::new(Arc::new(|| {}));
    // A plain folder has no content preview; a missing file still gets a generic icon.
    for path in [dir.clone(), dir.join("missing.nothing")] {
        let thumb = cache.thumbnail(&path, 16.0, 2.0);
        assert_eq!(thumb.wait(), Ok([32, 32]), "{}", path.display());
    }
    std::fs::remove_dir_all(&dir).ok();
}

