use super::*;

struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let directory =
            std::env::temp_dir().join(format!("gpui-pending-{test}-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("scratch directory");
        Self(directory)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_save_is_found_again_with_its_bytes_and_progress() {
    let scratch = Scratch::new("record");
    let token = create(&scratch.0, "a.txt", Some(b"hello")).expect("create");
    assert_eq!(
        std::fs::read(data(&scratch.0, &token)).expect("data"),
        b"hello"
    );

    let mut record = read(&scratch.0, &token).expect("read").expect("record");
    assert_eq!(record.state, State::Waiting);
    for state in [
        State::Chosen {
            address: "content://a/1".into(),
        },
        State::Writing {
            address: "content://a/1".into(),
            was_empty: true,
        },
        State::Writing {
            address: "content://a/1".into(),
            was_empty: false,
        },
    ] {
        record.state = state;
        write(&scratch.0, &token, &record).expect("write");
        assert_eq!(
            read(&scratch.0, &token).expect("read"),
            Some(record.clone())
        );
    }

    remove(&scratch.0, &token);
    assert_eq!(read(&scratch.0, &token).expect("read"), None);
    assert!(!data(&scratch.0, &token).exists());
}

#[test]
fn a_restored_activity_does_what_is_left() {
    let chosen = State::Chosen {
        address: "content://a/1".into(),
    };
    assert_eq!(on_restore(Some(&State::Waiting), true), Restore::Wait);
    assert_eq!(on_restore(Some(&State::Waiting), false), Restore::Wait);
    assert_eq!(on_restore(Some(&chosen), false), Restore::Resume);
    assert_eq!(on_restore(Some(&chosen), true), Restore::Finish);
    assert_eq!(on_restore(None, false), Restore::Finish);
}

#[test]
fn a_recovered_outcome_is_given_once() {
    let scratch = Scratch::new("report");
    let saved = RecoveredSave {
        suggested_name: "a.txt".into(),
        outcome: Ok(SavedFile {
            name: "b.txt".into(),
            address: "content://a/1".into(),
        }),
    };
    let failed = RecoveredSave {
        suggested_name: "c.txt".into(),
        outcome: Err("disk full".into()),
    };
    report(&scratch.0, "1", &saved).expect("report");
    report(&scratch.0, "2", &failed).expect("report");

    assert_eq!(take_reports(&scratch.0).expect("take"), [saved, failed]);
    assert!(take_reports(&scratch.0).expect("take").is_empty());
}

#[test]
fn cleaning_removes_dead_saves_only() {
    let scratch = Scratch::new("clean");
    let live = create(&scratch.0, "live", Some(b"1")).expect("create");
    let dead = create(&scratch.0, "dead", Some(b"2")).expect("create");
    let done = RecoveredSave {
        suggested_name: "d".into(),
        outcome: Err("x".into()),
    };
    report(&scratch.0, "done", &done).expect("report");
    let in_use = BTreeSet::from([live.clone()]);
    let now = SystemTime::now() + Duration::from_secs(60);

    // Written since the phone started, a minute old: it may still be open.
    clean(&scratch.0, now, Duration::from_secs(3600), &in_use).expect("clean");
    assert!(read(&scratch.0, &dead).expect("read").is_some());

    // The phone restarted since.
    clean(&scratch.0, now, Duration::from_secs(30), &in_use).expect("clean");
    assert!(read(&scratch.0, &dead).expect("read").is_none());
    assert!(!data(&scratch.0, &dead).exists());
    assert!(read(&scratch.0, &live).expect("read").is_some());
    assert_eq!(take_reports(&scratch.0).expect("take"), [done]);

    let week = now + MAX_AGE;
    clean(
        &scratch.0,
        week,
        week.duration_since(SystemTime::UNIX_EPOCH).expect("epoch"),
        &BTreeSet::new(),
    )
    .expect("clean");
    assert!(read(&scratch.0, &live).expect("read").is_none());
}
