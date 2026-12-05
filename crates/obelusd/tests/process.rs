use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use obelusd::test_support::TestDaemon;

const EXIT_DEADLINE: Duration = Duration::from_secs(10);

#[test]
fn obelusd_exits_successfully_when_another_instance_holds_the_home() {
    let daemon = TestDaemon::start();

    let output = run_obelusd_until_exit(
        Command::new(env!("CARGO_BIN_EXE_obelusd"))
            .env("OBELUS_HOME", daemon.home().root())
            .env("OBELUS_LOG", "info"),
    );

    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("already running"),
        "{output:?}"
    );
    assert!(daemon.home().socket().exists());
}

fn run_obelusd_until_exit(command: &mut Command) -> Output {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > EXIT_DEADLINE {
            child.kill().unwrap();
            panic!(
                "obelusd still running after {EXIT_DEADLINE:?}: {:?}",
                child.wait_with_output()
            );
        }
        thread::sleep(Duration::from_millis(20));
    }
    child.wait_with_output().unwrap()
}
