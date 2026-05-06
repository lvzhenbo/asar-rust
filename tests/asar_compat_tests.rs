use asar_rust::asar::*;
use asar_rust::pickle::Pickle;
use std::fs;
use std::path::Path;

fn setup_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("asar-js-{}", name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn create_fixture(dir: &Path, files: &[(&str, &[u8])]) {
    for (name, content) in files {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, content).unwrap();
    }
}

// === empty and degenerate inputs ===

#[test]
fn test_empty_directory() {
    let dir = setup_dir("empty-dir");
    let src = dir.join("src");
    fs::create_dir_all(&src).unwrap();
    let dest = dir.join("empty.asar");
    create_package(&src, &dest).unwrap();
    assert!(dest.exists());
    let files = list_package(&dest, None).unwrap();
    assert!(files.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_single_empty_file() {
    let dir = setup_dir("single-empty");
    let src = dir.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("empty.txt"), b"").unwrap();
    let dest = dir.join("empty.asar");
    create_package(&src, &dest).unwrap();
    let content = extract_file(&dest, "empty.txt", true).unwrap();
    assert!(content.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_whitespace_only_files() {
    let dir = setup_dir("whitespace");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            ("spaces.txt", b"   "),
            ("newlines.txt", b"\n\n\n"),
            ("tabs.txt", b"\t\t"),
            ("mixed.txt", b" \n\t\r\n "),
        ],
    );
    let dest = dir.join("whitespace.asar");
    create_package(&src, &dest).unwrap();
    assert_eq!(extract_file(&dest, "spaces.txt", true).unwrap(), b"   ");
    assert_eq!(
        extract_file(&dest, "newlines.txt", true).unwrap(),
        b"\n\n\n"
    );
    assert_eq!(extract_file(&dest, "tabs.txt", true).unwrap(), b"\t\t");
    assert_eq!(
        extract_file(&dest, "mixed.txt", true).unwrap(),
        b" \n\t\r\n "
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_deeply_nested_empty_dirs() {
    let dir = setup_dir("deep-empty");
    let src = dir.join("src");
    fs::create_dir_all(src.join("a/b/c/d/e/f")).unwrap();
    let dest = dir.join("deep.asar");
    create_package(&src, &dest).unwrap();
    let files = list_package(&dest, None).unwrap();
    assert!(files.iter().any(|f| f.contains("f")));
    let _ = fs::remove_dir_all(&dir);
}

// === roundtrip integrity ===

#[test]
fn test_preserve_content_through_roundtrip() {
    let dir = setup_dir("roundtrip");
    let src = dir.join("src");
    let text = "Hello, world! 🌍 女の子 Ñoño";
    create_fixture(
        &src,
        &[
            ("binary.bin", &(0..=255).collect::<Vec<u8>>()),
            ("text.txt", text.as_bytes()),
            ("subdir/nested.dat", b"nested data"),
        ],
    );
    let dest = dir.join("roundtrip.asar");
    create_package(&src, &dest).unwrap();

    let out = dir.join("out");
    extract_all(&dest, &out).unwrap();

    assert_eq!(
        fs::read(out.join("binary.bin")).unwrap(),
        (0..=255).collect::<Vec<u8>>()
    );
    assert_eq!(fs::read_to_string(out.join("text.txt")).unwrap(), text);
    assert_eq!(
        fs::read(out.join("subdir/nested.dat")).unwrap(),
        b"nested data"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_produce_equivalent_archives() {
    let dir = setup_dir("deterministic");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            ("a.txt", b"aaa"),
            ("b.txt", b"bbb"),
            ("dir/c.txt", b"ccc"),
        ],
    );
    let dest1 = dir.join("d1.asar");
    let dest2 = dir.join("d2.asar");
    create_package(&src, &dest1).unwrap();
    create_package(&src, &dest2).unwrap();

    // Archives should be byte-identical with IndexMap preserving insertion order
    let buf1 = fs::read(&dest1).unwrap();
    let buf2 = fs::read(&dest2).unwrap();
    assert_eq!(buf1, buf2);

    // Both archives should have the same files with correct content
    assert_eq!(extract_file(&dest1, "a.txt", true).unwrap(), b"aaa");
    assert_eq!(extract_file(&dest1, "b.txt", true).unwrap(), b"bbb");
    assert_eq!(extract_file(&dest1, "dir/c.txt", true).unwrap(), b"ccc");
    let files = list_package(&dest1, None).unwrap();
    assert_eq!(files.len(), 4); // a.txt, b.txt, dir, dir/c.txt
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_many_small_files() {
    let dir = setup_dir("many-files");
    let src = dir.join("src");
    let mut expected: Vec<(String, String)> = Vec::new();
    for i in 0..200 {
        let name = format!("dir{}/file{}.txt", i % 10, i);
        let content = format!("content-{}", i);
        fs::create_dir_all(src.join(format!("dir{}", i % 10))).unwrap();
        fs::write(src.join(&name), content.as_bytes()).unwrap();
        expected.push((name, content));
    }
    let dest = dir.join("many.asar");
    create_package(&src, &dest).unwrap();

    let out = dir.join("out");
    extract_all(&dest, &out).unwrap();

    for (name, content) in &expected {
        assert_eq!(fs::read_to_string(out.join(name)).unwrap(), *content);
    }
    let _ = fs::remove_dir_all(&dir);
}

// === special filenames ===

#[test]
fn test_spaces_in_names() {
    let dir = setup_dir("spaces");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            ("file with spaces.txt", b"content"),
            ("dir with spaces/nested file.txt", b"nested"),
        ],
    );
    let dest = dir.join("spaces.asar");
    create_package(&src, &dest).unwrap();
    assert_eq!(
        extract_file(&dest, "file with spaces.txt", true).unwrap(),
        b"content"
    );
    assert_eq!(
        extract_file(&dest, "dir with spaces/nested file.txt", true).unwrap(),
        b"nested"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_special_characters() {
    let dir = setup_dir("special-chars");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            ("file-with-dashes.txt", b"dashes"),
            ("file_with_underscores.txt", b"underscores"),
            ("file.multiple.dots.txt", b"dots"),
            ("file'with'quotes.txt", b"quotes"),
        ],
    );
    let dest = dir.join("special.asar");
    create_package(&src, &dest).unwrap();
    assert_eq!(
        extract_file(&dest, "file-with-dashes.txt", true).unwrap(),
        b"dashes"
    );
    assert_eq!(
        extract_file(&dest, "file.multiple.dots.txt", true).unwrap(),
        b"dots"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_unicode_names() {
    let dir = setup_dir("unicode-names");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            ("日本語.txt", b"japanese"),
            ("Ñoño.txt", b"spanish"),
        ],
    );
    let dest = dir.join("unicode.asar");
    create_package(&src, &dest).unwrap();
    assert_eq!(
        extract_file(&dest, "日本語.txt", true).unwrap(),
        b"japanese"
    );
    assert_eq!(
        extract_file(&dest, "Ñoño.txt", true).unwrap(),
        b"spanish"
    );
    let _ = fs::remove_dir_all(&dir);
}

// === file sizes ===

#[test]
fn test_mixed_sizes() {
    let dir = setup_dir("mixed-sizes");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            ("empty1.txt", b""),
            ("small.txt", b"x"),
            ("empty2.txt", b""),
            ("medium.txt", &vec![b'y'; 1000]),
            ("empty3.txt", b""),
        ],
    );
    let dest = dir.join("mixed.asar");
    create_package(&src, &dest).unwrap();
    assert!(extract_file(&dest, "empty1.txt", true).unwrap().is_empty());
    assert_eq!(extract_file(&dest, "small.txt", true).unwrap(), b"x");
    assert!(extract_file(&dest, "empty2.txt", true).unwrap().is_empty());
    assert_eq!(
        extract_file(&dest, "medium.txt", true).unwrap(),
        vec![b'y'; 1000]
    );
    assert!(extract_file(&dest, "empty3.txt", true).unwrap().is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_one_byte_file() {
    let dir = setup_dir("one-byte");
    let src = dir.join("src");
    create_fixture(&src, &[("one.bin", &[0x42])]);
    let dest = dir.join("one.asar");
    create_package(&src, &dest).unwrap();
    let data = extract_file(&dest, "one.bin", true).unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0], 0x42);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_null_bytes() {
    let dir = setup_dir("null-bytes");
    let src = dir.join("src");
    let content = vec![0x00, 0x01, 0x00, 0xFF, 0x00];
    create_fixture(&src, &[("nulls.bin", &content)]);
    let dest = dir.join("null.asar");
    create_package(&src, &dest).unwrap();
    assert_eq!(extract_file(&dest, "nulls.bin", true).unwrap(), content);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_large_file_beyond_buffer_threshold() {
    let dir = setup_dir("large-file");
    let src = dir.join("src");
    let content = vec![0xABu8; 3 * 1024 * 1024]; // 3MB
    create_fixture(&src, &[("large.bin", &content)]);
    let dest = dir.join("large.asar");
    create_package(&src, &dest).unwrap();

    let out = dir.join("out");
    extract_all(&dest, &out).unwrap();
    assert_eq!(fs::read(out.join("large.bin")).unwrap(), content);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_exact_4mb_block_boundary() {
    let dir = setup_dir("block-boundary");
    let src = dir.join("src");
    let content = vec![0xCCu8; 4 * 1024 * 1024];
    create_fixture(&src, &[("exact4mb.bin", &content)]);
    let dest = dir.join("block.asar");
    create_package(&src, &dest).unwrap();

    let out = dir.join("out");
    extract_all(&dest, &out).unwrap();
    assert_eq!(fs::read(out.join("exact4mb.bin")).unwrap(), content);
    let _ = fs::remove_dir_all(&dir);
}

// === error handling ===

#[test]
fn test_extract_nonexistent_file() {
    let dir = setup_dir("error-nonexist");
    let src = dir.join("src");
    create_fixture(&src, &[("exists.txt", b"yes")]);
    let dest = dir.join("err.asar");
    create_package(&src, &dest).unwrap();
    let result = extract_file(&dest, "does-not-exist.txt", true);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("was not found"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_extract_nonexistent_archive() {
    let result = extract_file(Path::new("nonexistent.asar"), "file.txt", true);
    assert!(result.is_err());
}

#[test]
fn test_list_nonexistent_archive() {
    let result = list_package(Path::new("nonexistent.asar"), None);
    assert!(result.is_err());
}

#[test]
fn test_stat_nonexistent_file() {
    let dir = setup_dir("stat-error");
    let src = dir.join("src");
    create_fixture(&src, &[("exists.txt", b"yes")]);
    let dest = dir.join("stat.asar");
    create_package(&src, &dest).unwrap();
    let result = stat_file(&dest, "missing.txt", true);
    assert!(result.is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_extract_directory_as_file() {
    let dir = setup_dir("dir-as-file");
    let src = dir.join("src");
    create_fixture(&src, &[("subdir/file.txt", b"content")]);
    let dest = dir.join("dir.asar");
    create_package(&src, &dest).unwrap();
    let result = extract_file(&dest, "subdir", true);
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("directory") || err_msg.contains("link"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_corrupted_archive() {
    let dir = setup_dir("corrupted");
    let corrupt = dir.join("corrupt.asar");
    // Create a valid pickle size header that claims a large header size,
    // but the file has no actual header data, causing a read error.
    let mut size_pickle = Pickle::new();
    size_pickle.write_u32(1000);
    let size_buf = size_pickle.into_buffer();
    fs::write(&corrupt, &size_buf).unwrap();
    let result = get_raw_header(&corrupt);
    assert!(result.is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_truncated_archive() {
    let dir = setup_dir("truncated");
    let trunc = dir.join("trunc.asar");
    // 4 bytes is too short, read_exact for 8-byte size header fails
    fs::write(&trunc, &[0u8; 4]).unwrap();
    let result = get_raw_header(&trunc);
    assert!(result.is_err());
    let _ = fs::remove_dir_all(&dir);
}

// === binary content ===

#[test]
fn test_all_byte_values() {
    let dir = setup_dir("all-bytes");
    let src = dir.join("src");
    let all_bytes: Vec<u8> = (0..=255).collect();
    create_fixture(&src, &[("allbytes.bin", &all_bytes)]);
    let dest = dir.join("all.asar");
    create_package(&src, &dest).unwrap();
    assert_eq!(
        extract_file(&dest, "allbytes.bin", true).unwrap(),
        all_bytes
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_json_like_files() {
    let dir = setup_dir("json-like");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            (
                "object.txt",
                b"{\"files\": {\"fake\": \"header\"}}",
            ),
            ("array.txt", b"[1, 2, 3]"),
            ("string.txt", b"\"just a string\""),
        ],
    );
    let dest = dir.join("json.asar");
    create_package(&src, &dest).unwrap();
    assert_eq!(
        extract_file(&dest, "object.txt", true).unwrap(),
        b"{\"files\": {\"fake\": \"header\"}}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// === same names in different dirs ===

#[test]
fn test_same_names_different_dirs() {
    let dir = setup_dir("same-names");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            ("a/config.json", b"{\"env\": \"a\"}"),
            ("b/config.json", b"{\"env\": \"b\"}"),
            ("c/config.json", b"{\"env\": \"c\"}"),
        ],
    );
    let dest = dir.join("same.asar");
    create_package(&src, &dest).unwrap();
    assert_eq!(
        extract_file(&dest, "a/config.json", true).unwrap(),
        b"{\"env\": \"a\"}"
    );
    assert_eq!(
        extract_file(&dest, "b/config.json", true).unwrap(),
        b"{\"env\": \"b\"}"
    );
    assert_eq!(
        extract_file(&dest, "c/config.json", true).unwrap(),
        b"{\"env\": \"c\"}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// === rapid cycle ===

#[test]
fn test_rapid_pack_extract_pack_cycle() {
    let dir = setup_dir("cycle");
    let src = dir.join("src");
    create_fixture(&src, &[("data.txt", b"original")]);
    let archive = dir.join("cycle.asar");
    create_package(&src, &archive).unwrap();

    let out = dir.join("out");
    extract_all(&archive, &out).unwrap();
    fs::write(out.join("data.txt"), b"modified").unwrap();

    let archive2 = dir.join("cycle2.asar");
    create_package(&out, &archive2).unwrap();
    assert_eq!(
        extract_file(&archive2, "data.txt", true).unwrap(),
        b"modified"
    );
    let _ = fs::remove_dir_all(&dir);
}

// === dotfiles ===

#[test]
fn test_hidden_files_with_dot_true() {
    let dir = setup_dir("hidden-dot");
    let src = dir.join("src");
    create_fixture(
        &src,
        &[
            (".gitignore", b"node_modules"),
            (".env", b"SECRET=123"),
            (".config/settings.json", b"{}"),
        ],
    );
    let dest = dir.join("hidden.asar");
    let opts = CreateOptions {
        dot: true,
        ..Default::default()
    };
    create_package_with_options(&src, &dest, opts).unwrap();
    assert_eq!(
        extract_file(&dest, ".gitignore", true).unwrap(),
        b"node_modules"
    );
    assert_eq!(
        extract_file(&dest, ".env", true).unwrap(),
        b"SECRET=123"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_hidden_files_with_dot_false() {
    let dir = setup_dir("hidden-nodot");
    let src = dir.join("src");
    create_fixture(&src, &[(".hidden1", b"h1"), (".hidden2", b"h2")]);
    let dest = dir.join("nodot.asar");
    let opts = CreateOptions {
        dot: false,
        ..Default::default()
    };
    create_package_with_options(&src, &dest, opts).unwrap();
    let files = list_package(&dest, None).unwrap();
    assert!(files.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

// === ordering ===

#[test]
fn test_ordering_missing_files() {
    let dir = setup_dir("ordering-missing");
    let src = dir.join("src");
    create_fixture(&src, &[("exists.txt", b"here")]);
    let order_file = dir.join("order.txt");
    fs::write(
        &order_file,
        b"nonexistent.txt\nexists.txt\nalso-missing.txt\n",
    )
    .unwrap();

    let dest = dir.join("ord.asar");
    let opts = CreateOptions {
        ordering: Some(order_file),
        ..Default::default()
    };
    create_package_with_options(&src, &dest, opts).unwrap();
    assert_eq!(
        extract_file(&dest, "exists.txt", true).unwrap(),
        b"here"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_ordering_empty_lines() {
    let dir = setup_dir("ordering-empty");
    let src = dir.join("src");
    create_fixture(&src, &[("a.txt", b"a"), ("b.txt", b"b")]);
    let order_file = dir.join("order.txt");
    fs::write(&order_file, b"\n\na.txt\n\nb.txt\n\n").unwrap();

    let dest = dir.join("ord.asar");
    let opts = CreateOptions {
        ordering: Some(order_file),
        ..Default::default()
    };
    create_package_with_options(&src, &dest, opts).unwrap();
    assert_eq!(extract_file(&dest, "a.txt", true).unwrap(), b"a");
    assert_eq!(extract_file(&dest, "b.txt", true).unwrap(), b"b");
    let _ = fs::remove_dir_all(&dir);
}

// === stress ===

#[test]
fn test_many_directories_few_files() {
    let dir = setup_dir("many-dirs");
    let src = dir.join("src");
    for i in 0..100 {
        fs::create_dir_all(src.join(format!("dir{}/subdir{}", i, i))).unwrap();
    }
    fs::create_dir_all(src.join("dir50/subdir50")).unwrap();
    fs::write(src.join("dir50/subdir50/file.txt"), b"deep").unwrap();

    let dest = dir.join("many.asar");
    create_package(&src, &dest).unwrap();

    let out = dir.join("out");
    extract_all(&dest, &out).unwrap();
    assert_eq!(
        fs::read_to_string(out.join("dir50/subdir50/file.txt")).unwrap(),
        "deep"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_interleaved_pack_unpack() {
    let dir = setup_dir("interleaved");
    let src = dir.join("src");
    fs::create_dir_all(&src).unwrap();
    for i in 0..20 {
        let ext = if i % 2 == 0 { ".txt" } else { ".node" };
        let name = format!("file{}{}", i, ext);
        let content = format!("content-{}", i);
        fs::write(src.join(&name), content.as_bytes()).unwrap();
    }
    let dest = dir.join("inter.asar");
    let opts = CreateOptions {
        unpack: Some("*.node".to_string()),
        ..Default::default()
    };
    create_package_with_options(&src, &dest, opts).unwrap();

    // All files should be extractable
    for i in 0..20 {
        let ext = if i % 2 == 0 { ".txt" } else { ".node" };
        let name = format!("file{}{}", i, ext);
        assert_eq!(
            extract_file(&dest, &name, true).unwrap(),
            format!("content-{}", i).as_bytes()
        );
    }

    // Verify .node files are unpacked (exist in .unpacked dir)
    let unpacked_dir = format!("{}.unpacked", dest.display());
    for i in 0..20 {
        if i % 2 != 0 {
            let name = format!("file{}.node", i);
            assert!(Path::new(&unpacked_dir).join(&name).exists());
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

// === overwrite on re-extract ===

#[test]
fn test_overwrite_on_reextract() {
    let dir = setup_dir("overwrite");
    let src = dir.join("src");
    create_fixture(&src, &[("file.txt", b"original")]);
    let dest = dir.join("ow.asar");
    create_package(&src, &dest).unwrap();

    let out = dir.join("out");
    extract_all(&dest, &out).unwrap();
    assert_eq!(
        fs::read_to_string(out.join("file.txt")).unwrap(),
        "original"
    );

    // re-extract should work
    extract_all(&dest, &out).unwrap();
    assert_eq!(
        fs::read_to_string(out.join("file.txt")).unwrap(),
        "original"
    );
    let _ = fs::remove_dir_all(&dir);
}
