//! The gateway refuses a misspelled secret variable before it serves.
//!
//! The child process has no exact token variable, so a name that was silently
//! ignored would leave every route unauthenticated.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn a_misspelled_token_variable_stops_the_gateway() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_qr-gateway"))
        .env_clear()
        .env("QR_BEARER_TOKEN_FIL", "/run/secrets/bearer_token")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the gateway binary starts");
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = child.try_wait().expect("the gateway status") {
            let mut stderr = String::new();
            child
                .stderr
                .take()
                .expect("the stderr pipe")
                .read_to_string(&mut stderr)
                .expect("the gateway stderr");
            assert!(
                !status.success(),
                "the gateway served with a misspelled token variable"
            );
            assert!(stderr.contains("QR_BEARER_TOKEN_FIL"), "{stderr}");
            assert!(stderr.contains("near miss is refused"), "{stderr}");
            return;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            panic!("the gateway did not stop on a misspelled token variable");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
