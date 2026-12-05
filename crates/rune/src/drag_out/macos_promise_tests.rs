use super::*;
use std::sync::{Arc, Mutex};

#[test]
fn a_provider_declares_the_promised_type_and_name() {
    let promise = FilePromise::new("Clip.mov", |_| Ok(()));
    let movie = provider(&promise);
    assert_eq!(movie.fileType().to_string(), "com.apple.quicktime-movie");
    let typed = provider(&promise.clone().uti("public.mpeg-4"));
    assert_eq!(typed.fileType().to_string(), "public.mpeg-4");
    let unknown = provider(&FilePromise::new("notes", |_| Ok(())));
    assert_eq!(unknown.fileType().to_string(), "public.data");
    let delegate = movie.delegate().expect("the provider keeps its delegate through userInfo");
    let name: Retained<NSString> = unsafe { msg_send![&*delegate, filePromiseProvider: &*movie, fileNameForType: &*movie.fileType()] };
    assert_eq!(name.to_string(), "Clip.mov");
}

#[test]
fn a_write_runs_the_writer_and_completes_with_its_error() {
    let dir = std::env::temp_dir().join(format!("rune-promise-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ok = FilePromise::new("a.txt", |dest| std::fs::write(dest, b"hi"));
    let failing = FilePromise::new("b.txt", |_| Err(std::io::Error::other("still downloading")));
    for (promise, expect_error) in [(ok, false), (failing, true)] {
        let writer = provider(&promise);
        let delegate = writer.delegate().unwrap();
        let dest = dir.join(promise.name());
        let url = NSURL::fileURLWithPath(&NSString::from_str(&dest.to_string_lossy()));
        let seen = Arc::new(Mutex::new(None));
        let record = seen.clone();
        let done = block2::RcBlock::new(move |e: *mut NSError| {
            *record.lock().unwrap() = Some(unsafe { e.as_ref() }.map(|e| e.localizedDescription().to_string()));
        });
        let _: () = unsafe { msg_send![&*delegate, filePromiseProvider: &*writer, writePromiseToURL: &*url, completionHandler: &*done] };
        let seen = seen.lock().unwrap().clone().expect("completion ran");
        assert_eq!(seen.is_some(), expect_error);
        if expect_error {
            assert_eq!(seen.as_deref(), Some("still downloading"));
        } else {
            assert_eq!(std::fs::read(&dest).unwrap(), b"hi");
        }
    }
    std::fs::remove_dir_all(&dir).ok();
}
