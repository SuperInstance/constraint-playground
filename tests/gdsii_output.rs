//! The throttle controller example must write a GDSII file that parses.
//! This runs the example, so it uses whichever guard2mask Cargo resolves.

use std::process::Command;

#[test]
fn throttle_controller_output_parses() {
    let path = std::env::temp_dir().join(format!("playground-{}.gds", std::process::id()));
    let status = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--example", "throttle_controller"])
        .args(["--", "--gdsii"])
        .arg(&path)
        .status()
        .expect("cargo did not start");
    assert!(status.success());
    let data = std::fs::read(&path).expect("no file written");
    std::fs::remove_file(&path).ok();

    // Walk the records: each has a 4-byte header and an even length.
    let (mut at, mut kinds) = (0, Vec::new());
    while at < data.len() {
        assert!(at + 4 <= data.len(), "truncated record at {at}");
        let len = usize::from(u16::from_be_bytes([data[at], data[at + 1]]));
        assert!(
            len >= 4 && len & 1 == 0 && at + len <= data.len(),
            "bad record length {len} at {at}"
        );
        kinds.push((data[at + 2], len));
        at += len;
    }
    // HEADER, BGNLIB, LIBNAME, UNITS ... ENDLIB
    assert_eq!(kinds[0], (0x00, 6));
    assert_eq!(kinds[1], (0x01, 28));
    assert_eq!(kinds[2].0, 0x02);
    assert_eq!(kinds[3], (0x03, 20));
    assert_eq!(kinds.last(), Some(&(0x04, 4)));
    // One boundary for each of the three variables.
    assert_eq!(kinds.iter().filter(|k| k.0 == 0x08).count(), 3);
}
