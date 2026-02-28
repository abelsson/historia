use std::fs;

use historia::detect_git_repo;

#[test]
fn detects_git_repo_at_dir() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join(".git")).unwrap();

    let result = detect_git_repo(dir.path().to_str().unwrap());
    assert_eq!(result, Some(dir.path().to_string_lossy().into_owned()));
}

#[test]
fn detects_git_repo_in_parent() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join(".git")).unwrap();
    let subdir = dir.path().join("src").join("deep");
    fs::create_dir_all(&subdir).unwrap();

    let result = detect_git_repo(subdir.to_str().unwrap());
    assert_eq!(result, Some(dir.path().to_string_lossy().into_owned()));
}

#[test]
fn returns_none_when_no_git_repo() {
    let dir = tempfile::tempdir().unwrap();
    let subdir = dir.path().join("not-a-repo");
    fs::create_dir_all(&subdir).unwrap();

    let result = detect_git_repo(subdir.to_str().unwrap());
    // Should be None since tempdir itself won't have .git
    // (unless the test is run inside a git repo that's a parent,
    // but tempdir is typically under /tmp which is not a git repo)
    assert!(result.is_none());
}
