use assetguard::{collisions, scan};
use std::{fs, process::Command};
#[test]
fn component_case() {
    let files = ["Art/a".into(), "art/b".into(), "art/c".into()];
    assert_eq!(collisions(&files), ["case collision: Art vs art"]);
    assert!(collisions(&[]).is_empty());
}
#[test]
fn paths_and_unity() {
    let root = std::env::temp_dir().join(format!(
        "assetguard-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .current_dir(&root)
                .args(args)
                .status()
                .unwrap()
                .success()
        )
    };
    git(&["init", "-q"]);
    fs::create_dir(root.join("ui")).unwrap();
    fs::write(root.join("Art.png"), []).unwrap();
    fs::write(
        root.join("ui/menu.ui"),
        r#"<img src="../art.png?v=3"><img src="missing.png"><img src="https://a.com">"#,
    )
    .unwrap();
    let id = "0123456789abcdef0123456789abcdef";
    for name in ["a.meta", "b.meta"] {
        fs::write(root.join(name), format!("guid: {id}")).unwrap();
    }
    fs::write(
        root.join("scene.unity"),
        format!("guid: {id}\nguid: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
    )
    .unwrap();
    git(&["add", "."]);
    let findings = scan(&root, false).unwrap();
    assert_eq!(findings.len(), 3, "{findings:?}");
    assert!(findings.iter().any(|f| f.contains("case mismatch")));
    assert!(findings.iter().any(|f| f.contains("duplicate GUID")));
    assert_eq!(scan(&root, true).unwrap().len(), 4);
    fs::remove_dir_all(root).unwrap();
}
