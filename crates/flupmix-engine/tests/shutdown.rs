mod common;

use std::process::Command;
use std::time::{Duration, Instant};

use common::wait_for;

#[test]
fn shutdown_with_pending_syncs() {
    isolated_shutdown("shutdown_with_pending_syncs", false);
}

#[test]
fn shutdown_after_server_disappears() {
    isolated_shutdown("shutdown_after_server_disappears", true);
}

fn isolated_shutdown(test_name: &str, disconnect: bool) {
    common::isolated(test_name, || {
        let state = flupmix_core::MixerState::starter();
        let engine = flupmix_engine::spawn(state.clone());
        let handle = engine.handle();
        wait_for("the engine to connect", || {
            handle.shared.snapshot().connected
        });
        if disconnect {
            let pid = std::env::var("FLUPMIX_TEST_DAEMON_PID").unwrap();
            assert!(Command::new("kill").arg(pid).status().unwrap().success());
            wait_for("the connection loss to be detected", || {
                !handle.shared.snapshot().connected
            });
        } else {
            for _ in 0..100 {
                handle.set_state(&state);
            }
        }
        let started = Instant::now();
        drop(engine);
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "shutdown stalled"
        );
        assert!(!handle.shared.snapshot().connected);
    });
}
