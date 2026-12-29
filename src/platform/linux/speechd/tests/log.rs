//! The module as a process: what the server's log of it does to its speech.

#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::process::{Command, Stdio};

/// Speech Dispatcher's log is on a disk that can be full: a line that cannot
/// be written costs no message, let alone the module (ISSUES.md I-311). At the
/// log level Speech Dispatcher is shipped with, every setting is such a line.
#[test]
fn a_log_that_cannot_be_written_costs_no_message() {
    let config = std::env::temp_dir().join(format!("laprdus_speechd_log_{}", std::process::id()));
    let full = std::fs::OpenOptions::new().write(true).open("/dev/full").expect("/dev/full");
    let mut module = Command::new(env!("CARGO_BIN_EXE_sd_laprdus"))
        // Not the settings of whoever runs the test
        .env("XDG_CONFIG_HOME", &config)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(full)
        .spawn()
        .expect("the module runs");
    let (mut server, mut answers) = (module.stdin.take().unwrap(), module.stdout.take().unwrap());
    let settings = "LOGLEVEL\nlog_level=3\n.\nSET\nlanguage=hr\nvoice=male1\nsynthesis_voice=nobody\nrate=20\n.\n";
    // (its input ends without a QUIT, which would stop the message)
    server.write_all(format!("INIT\n{settings}SPEAK\n<speak>Dobar dan.</speak>\n.\n").as_bytes()).unwrap();
    drop(server);
    let mut written = Vec::new();
    answers.read_to_end(&mut written).unwrap();
    let _ = module.wait();
    let _ = std::fs::remove_dir_all(&config);
    let answered = |line: &[u8]| written.split(|&byte| byte == b'\n').any(|written| written == line);
    assert!(answered(b"203 OK SETTINGS RECEIVED"), "{}", String::from_utf8_lossy(&written[..written.len().min(400)]));
    assert!(answered(b"701 BEGIN") && answered(b"702 END"));
}
