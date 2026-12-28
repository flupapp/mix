use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Daemon(Child);

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn wait_for(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ready() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Runs `body` against a private PipeWire daemon, whose pid is in
/// `FLUPMIX_TEST_DAEMON_PID`. The test `test_name` is re-run in a child process
/// so the daemon's environment stays out of this one.
pub fn isolated(test_name: &str, body: impl FnOnce()) {
    const CHILD: &str = "FLUPMIX_ISOLATED_TEST";
    if std::env::var_os(CHILD).is_some() {
        body();
        return;
    }

    let runtime = std::env::temp_dir().join(format!(
        "flupmix-pipewire-{}-{test_name}",
        std::process::id()
    ));
    std::fs::create_dir(&runtime).expect("create isolated runtime directory");
    std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut daemon = Daemon(
        Command::new("pipewire")
            .env("XDG_RUNTIME_DIR", &runtime)
            .env("PIPEWIRE_RUNTIME_DIR", &runtime)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start isolated PipeWire daemon"),
    );
    wait_for("the PipeWire socket", || {
        assert!(
            daemon.0.try_wait().unwrap().is_none(),
            "PipeWire exited early"
        );
        runtime.join("pipewire-0").exists()
    });
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD, "1")
        .env("FLUPMIX_TEST_DAEMON_PID", daemon.0.id().to_string())
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("PIPEWIRE_RUNTIME_DIR", &runtime)
        .spawn()
        .expect("start isolated engine test");
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("isolated test timed out");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    drop(daemon);
    std::fs::remove_dir_all(&runtime).unwrap();
    assert!(status.success(), "isolated test failed: {status}");
}
