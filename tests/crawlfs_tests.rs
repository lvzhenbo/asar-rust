use asar_rust::crawlfs::crawl;
use std::fs;

#[test]
fn test_crawl_empty_directory() {
    let dir = std::env::temp_dir().join("asar-test-crawl-empty");
    fs::create_dir_all(&dir).unwrap();

    let pattern = format!("{}/**/*", dir.display());
    let result = crawl(&pattern);
    let _ = fs::remove_dir_all(&dir);

    assert!(result.is_ok());
}

#[test]
fn test_crawl_with_files() {
    let dir = std::env::temp_dir().join("asar-test-crawl-files");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.txt"), b"hello").unwrap();
    fs::write(dir.join("b.txt"), b"world").unwrap();

    let pattern = format!("{}/**/*", dir.display());
    let (paths, metadata) = crawl(&pattern).unwrap();

    let _ = fs::remove_dir_all(&dir);

    assert_eq!(paths.len(), 2);
    assert_eq!(metadata.len(), 2);
}
