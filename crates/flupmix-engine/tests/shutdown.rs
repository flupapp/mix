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

#[test]
fn shutdown_with_pending_syncs() {
    const CHILD: &str = "FLUPMIX_ISOLATED_SHUTDOWN_TEST";
    if std::env::var_os(CHILD).is_some() {
        let state = flupmix_core::MixerState::starter();
        let engine = flupmix_engine::spawn(state.clone());
        let handle = engine.handle();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !handle.shared.snapshot().connected {
            assert!(Instant::now() < deadline, "engine failed to connect");
            std::thread::sleep(Duration::from_millis(10));
        }
        for _ in 0..100 {
            handle.set_state(&state);
        }
        drop(engine);
        assert!(!handle.shared.snapshot().connected);
        return;
    }

    let runtime = std::env::temp_dir().join(format!("flupmix-pipewire-{}", std::process::id()));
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
    let deadline = Instant::now() + Duration::from_secs(10);
    while !runtime.join("pipewire-0").exists() {
        assert!(
            daemon.0.try_wait().unwrap().is_none(),
            "PipeWire exited early"
        );
        assert!(Instant::now() < deadline, "PipeWire failed to start");
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "shutdown_with_pending_syncs", "--nocapture"])
        .env(CHILD, "1")
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("PIPEWIRE_RUNTIME_DIR", &runtime)
        .spawn()
        .expect("start isolated engine test");
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("engine shutdown timed out");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    drop(daemon);
    std::fs::remove_dir_all(&runtime).unwrap();
    assert!(status.success(), "isolated shutdown test failed: {status}");
}
