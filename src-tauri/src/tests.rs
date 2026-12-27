use crate::tools::{needs_approval, Action};

fn action(kind: &str, target: &str, adult: bool) -> Action {
    Action { kind: kind.into(), target: target.into(), folder: "Desktop".into(), adult }
}

#[test]
fn risky_actions_need_approval() {
    assert!(needs_approval(&action("delete_file", "a.txt", false)));
    assert!(needs_approval(&action("click_button", "Delete chat", false)));
    assert!(needs_approval(&action("open_website", "https://pornhub.com", false)));
    assert!(needs_approval(&action("open_website", "https://example.com", true)));
}

#[test]
fn normal_actions_run_directly() {
    assert!(!needs_approval(&action("open_app", "notepad", false)));
    assert!(!needs_approval(&action("open_website", "https://youtube.com", false)));
}