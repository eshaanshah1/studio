use std::fs;

use super::{remove_empty_fat_archives, target_in_mirror};

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rune-fat-link-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn links_the_real_target_into_the_mirror() {
    let root = scratch("link");
    let ws = root.join("mirror/external");
    fs::create_dir_all(&ws).unwrap();
    let real = root.join("project/target");

    let used = target_in_mirror(&ws, &real);
    assert_eq!(used, ws.join("target"));
    assert_eq!(fs::read_link(&used).unwrap(), real);
    // Again: the link is kept.
    assert_eq!(target_in_mirror(&ws, &real), ws.join("target"));
    // Retargeted: the link moves.
    let other = root.join("project/target/dev");
    assert_eq!(target_in_mirror(&ws, &other), ws.join("target"));
    assert_eq!(fs::read_link(ws.join("target")).unwrap(), other);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn leaves_a_real_target_folder_in_the_mirror_alone() {
    let root = scratch("real");
    let ws = root.join("mirror");
    fs::create_dir_all(ws.join("target")).unwrap();
    let real = root.join("project/target");
    assert_eq!(target_in_mirror(&ws, &real), real);
    assert!(!fs::symlink_metadata(ws.join("target")).unwrap().file_type().is_symlink());
    // A target already inside the mirror is used as it is.
    assert_eq!(target_in_mirror(&ws, &ws.join("target")), ws.join("target"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn removes_only_empty_fat_archives() {
    let root = scratch("archives");
    let triple = root.join("aarch64-apple-darwin/rune-hot");
    fs::create_dir_all(&triple).unwrap();
    fs::write(triple.join("libdeps-empty.a"), b"!<arch>\n").unwrap();
    fs::write(triple.join("libdeps-full.a"), vec![1u8; 64]).unwrap();
    fs::write(triple.join("app"), b"").unwrap();
    assert_eq!(remove_empty_fat_archives(&root, "rune-hot"), 1);
    assert!(!triple.join("libdeps-empty.a").exists());
    assert!(triple.join("libdeps-full.a").exists());
    assert!(triple.join("app").exists());
    let _ = fs::remove_dir_all(&root);
}
