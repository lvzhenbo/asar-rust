use asar_rust::disk::AsarError;
use asar_rust::filesystem::{DirectoryEntry, FileEntry, Filesystem, FilesystemEntry, LinkEntry};
use indexmap::IndexMap;
use std::path::Path;

fn make_filesystem_with_header(header: FilesystemEntry) -> Filesystem {
    let mut fs = Filesystem::new(Path::new("/tmp/fake-asar"));
    fs.set_header(header, 0);
    fs
}

#[test]
fn test_detect_circular_symlink_a_b_a() {
    let header = FilesystemEntry::Directory(DirectoryEntry {
        files: {
            let mut m = IndexMap::new();
            m.insert(
                "dirA".into(),
                FilesystemEntry::Directory(DirectoryEntry {
                    files: {
                        let mut m2 = IndexMap::new();
                        m2.insert(
                            "fileA".into(),
                            FilesystemEntry::Link(LinkEntry {
                                link: "dirB/fileB".into(),
                                unpacked: false,
                            }),
                        );
                        m2
                    },
                    unpacked: false,
                }),
            );
            m.insert(
                "dirB".into(),
                FilesystemEntry::Directory(DirectoryEntry {
                    files: {
                        let mut m2 = IndexMap::new();
                        m2.insert(
                            "fileB".into(),
                            FilesystemEntry::Link(LinkEntry {
                                link: "dirA/fileA".into(),
                                unpacked: false,
                            }),
                        );
                        m2
                    },
                    unpacked: false,
                }),
            );
            m
        },
        unpacked: false,
    });

    let filesystem = make_filesystem_with_header(header);
    let result = filesystem.get_file("dirA/fileA", true);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), AsarError::CircularSymlink(_)));
}

#[test]
fn test_self_referencing_symlink() {
    let header = FilesystemEntry::Directory(DirectoryEntry {
        files: {
            let mut m = IndexMap::new();
            m.insert(
                "dir".into(),
                FilesystemEntry::Directory(DirectoryEntry {
                    files: {
                        let mut m2 = IndexMap::new();
                        m2.insert(
                            "file".into(),
                            FilesystemEntry::Link(LinkEntry {
                                link: "dir/file".into(),
                                unpacked: false,
                            }),
                        );
                        m2
                    },
                    unpacked: false,
                }),
            );
            m
        },
        unpacked: false,
    });

    let filesystem = make_filesystem_with_header(header);
    let result = filesystem.get_file("dir/file", true);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), AsarError::CircularSymlink(_)));
}

#[test]
fn test_symlink_depth_limit() {
    // Build chain of 50 symlinks: file0→file1→...→file50 (real file)
    let mut files = IndexMap::new();
    for i in 0..50 {
        files.insert(
            format!("file{}", i),
            FilesystemEntry::Link(LinkEntry {
                link: format!("file{}", i + 1),
                unpacked: false,
            }),
        );
    }
    files.insert(
        "file50".into(),
        FilesystemEntry::File(FileEntry {
            offset: "0".into(),
            size: 10,
            executable: false,
            unpacked: false,
            integrity: None,
        }),
    );

    let header = FilesystemEntry::Directory(DirectoryEntry {
        files,
        unpacked: false,
    });

    let filesystem = make_filesystem_with_header(header);
    let result = filesystem.get_file("file0", true);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), AsarError::SymlinkDepth));
}

#[test]
fn test_symlink_within_depth_limit() {
    // Build chain of 5 symlinks: file0→file1→...→file5 (real file)
    let mut files = IndexMap::new();
    for i in 0..5 {
        files.insert(
            format!("file{}", i),
            FilesystemEntry::Link(LinkEntry {
                link: format!("file{}", i + 1),
                unpacked: false,
            }),
        );
    }
    files.insert(
        "file5".into(),
        FilesystemEntry::File(FileEntry {
            offset: "0".into(),
            size: 10,
            executable: false,
            unpacked: false,
            integrity: None,
        }),
    );

    let header = FilesystemEntry::Directory(DirectoryEntry {
        files,
        unpacked: false,
    });

    let filesystem = make_filesystem_with_header(header);
    let result = filesystem.get_file("file0", true);
    assert!(result.is_ok());
}

#[test]
fn test_no_follow_links_when_false() {
    let header = FilesystemEntry::Directory(DirectoryEntry {
        files: {
            let mut m = IndexMap::new();
            m.insert(
                "dirA".into(),
                FilesystemEntry::Directory(DirectoryEntry {
                    files: {
                        let mut m2 = IndexMap::new();
                        m2.insert(
                            "fileA".into(),
                            FilesystemEntry::Link(LinkEntry {
                                link: "dirB/fileB".into(),
                                unpacked: false,
                            }),
                        );
                        m2
                    },
                    unpacked: false,
                }),
            );
            m.insert(
                "dirB".into(),
                FilesystemEntry::Directory(DirectoryEntry {
                    files: {
                        let mut m2 = IndexMap::new();
                        m2.insert(
                            "fileB".into(),
                            FilesystemEntry::Link(LinkEntry {
                                link: "dirA/fileA".into(),
                                unpacked: false,
                            }),
                        );
                        m2
                    },
                    unpacked: false,
                }),
            );
            m
        },
        unpacked: false,
    });

    let filesystem = make_filesystem_with_header(header);
    // Should NOT throw since followLinks=false
    let result = filesystem.get_file("dirA/fileA", false);
    assert!(result.is_ok());
}
