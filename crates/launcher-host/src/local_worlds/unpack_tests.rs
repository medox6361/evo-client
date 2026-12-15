use super::*;
use crate::local_worlds::test_support::{build_zip, scratch};

fn archive_file(dir: &Path, files: &[(&str, &[u8])]) -> PathBuf {
    let path = dir.join("archive.zip");
    fs::write(&path, build_zip(files)).expect("archive");
    path
}

/// Parallel workers write every file into nested folders with exact contents.
#[test]
fn parallel_extraction_writes_every_file() {
    let dir = scratch();
    let files: Vec<(String, Vec<u8>)> = (0..400)
        .map(|index| {
            (
                format!("packs/p{}/sub{}/file{index}.json", index % 7, index % 13),
                index.to_string().repeat(index % 50 + 1).into_bytes(),
            )
        })
        .chain([("bedrock_server".to_owned(), b"elf".to_vec())])
        .collect();
    let listing: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(name, body)| (name.as_str(), body.as_slice()))
        .collect();
    let archive = archive_file(dir.path(), &listing);
    let root = dir.path().join("root");
    let expanded_bytes = extract_archive(&root, &archive, &BDS_LIMITS, &|| false)
        .expect("extract");
    assert_eq!(
        expanded_bytes,
        files.iter().map(|(_, body)| body.len() as u64).sum::<u64>()
    );
    for (name, body) in &files {
        assert_eq!(&fs::read(root.join(name)).expect(name), body, "{name}");
    }
}

/// Extraction progress is monotonic and reaches the validated expanded size.
#[test]
fn extraction_reports_written_bytes_monotonically() {
    let dir = scratch();
    let payload = vec![b'x'; 900_000];
    let archive = archive_file(dir.path(), &[("world/db/data.bin", payload.as_slice())]);
    let root = dir.path().join("root");
    let updates = Mutex::new(Vec::new());
    let expanded =
        extract_archive_with_progress(&root, &archive, &BDS_LIMITS, &|| false, &|done, total| {
            lock(&updates).push((done, total))
        })
        .expect("extract");
    let updates = lock(&updates);
    assert_eq!(updates.first(), Some(&(0, expanded)));
    assert_eq!(updates.last(), Some(&(expanded, expanded)));
    assert!(updates.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    assert!(updates.iter().all(|(done, total)| done <= total));
}

/// A shorter-than-declared entry cannot be accepted as a successful extraction.
#[test]
fn extraction_rejects_entries_shorter_than_their_listing() {
    let dir = scratch();
    let archive = archive_file(dir.path(), &[("data.bin", b"short")]);
    let root = dir.path().join("root");
    fs::create_dir_all(&root).expect("root");
    let mut zip = open_archive(&archive, BDS_LIMITS.label).expect("open archive");
    let (mut files, _) = plan_extraction(&root, &mut zip, &BDS_LIMITS).expect("plan");
    let mut job = files.remove(0);
    job.size += 1;
    let mut buffer = [0u8; 64];
    assert!(
        extract_file(
            &mut zip,
            &job,
            &mut buffer,
            &BDS_LIMITS,
            &Mutex::new(0),
            job.size,
            &|_, _| {},
        )
        .is_err()
    );
}

/// Limits apply to the whole listing before anything is written.
#[test]
fn listings_over_the_limits_write_nothing() {
    let limits = UnpackLimits {
        label: "archive",
        refuse_links: false,
        max_entries: 3,
        max_file_bytes: 1000,
        max_total_bytes: 1500,
        min_ratio_sample: 8,
        max_entry_ratio: 20.0,
        max_archive_ratio: 10.0,
    };
    let mut random = vec![0u8; 1001];
    getrandom::fill(&mut random).expect("random bytes");
    let squeezable = vec![b'z'; 1000];
    let one: &[u8] = b"1";
    type ArchiveCase<'a> = (&'a str, Vec<(&'a str, &'a [u8])>);
    let cases: [ArchiveCase<'_>; 6] = [
        (
            "entries",
            vec![("a", one), ("b", one), ("c", one), ("d", one)],
        ),
        ("file size", vec![("a", random.as_slice())]),
        ("total", vec![("a", &random[..900]), ("b", &random[100..])]),
        ("ratio", vec![("a", squeezable.as_slice())]),
        ("duplicate", vec![("Dir/File", one), ("dir/file", one)]),
        ("escape", vec![("../evil", one)]),
    ];
    for (case, files) in cases {
        let dir = scratch();
        let archive = archive_file(dir.path(), &files);
        let root = dir.path().join("root");
        fs::create_dir_all(&root).expect("root");
        assert!(
            extract_archive(&root, &archive, &limits, &|| false).is_err(),
            "{case} accepted"
        );
        let written = fs::read_dir(root).expect("root").count();
        assert_eq!(written, 0, "{case} wrote before rejecting");
    }
}

#[test]
fn entry_names_stay_inside_the_install() {
    let root = Path::new("/install");
    assert_eq!(
        entry_target(root, "a/./b/../c", "archive").expect("inside"),
        root.join("a").join("c")
    );
    for name in ["/etc/passwd", "../x", "a/../../x"] {
        assert!(entry_target(root, name, "archive").is_err(), "{name}");
    }
    assert!(install_dir_name("1.26.52.3") && install_dir_name("1.26.41.0.partial"));
    assert!(!install_dir_name("not-a-version") && !install_dir_name("downloads"));
}


#[test]
fn server_versions_compare_numerically() {
    assert!(super::compare_versions("1.10.0.0", "1.9.0.0").is_gt());
    assert!(super::compare_versions("1.26.52.3", "1.26.52.2").is_gt());
    assert!(super::compare_versions("1.2.0", "1.2.0.0").is_lt());
}


#[test]
fn background_pruning_keeps_requested_and_newest_server_installs() {
    let dir = scratch();
    for version in ["1.0.0.0", "1.9.0.0", "1.10.0.0"] {
        let install = dir.path().join(version);
        fs::create_dir_all(&install).expect("install");
        fs::write(install.join(INSTALL_MANIFEST), b"{}").expect("manifest");
        fs::write(install.join("bedrock_server"), b"server").expect("binary");
    }
    super::prune_old_installs(dir.path(), "1.0.0.0");
    assert!(dir.path().join("1.0.0.0").is_dir());
    assert!(dir.path().join("1.10.0.0").is_dir());
    assert!(!dir.path().join("1.9.0.0").exists());
}
