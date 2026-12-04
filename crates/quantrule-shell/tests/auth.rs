//! The CLI account flow: request, verify, stored session, whoami, logout.

mod support;

use std::fs;
use support::Fixture;

fn text(output: &std::process::Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

#[test]
fn a_cli_session_is_stored_privately_and_cleared_on_logout() {
    let fixture = Fixture::start();

    let status = fixture.run(&["auth", "status"]);
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    assert!(text(&status).contains("mode: accounts"));

    let login = fixture.run(&["auth", "login", "alice@quantrule.test"]);
    assert!(
        login.status.success(),
        "{}",
        String::from_utf8_lossy(&login.stderr)
    );
    assert!(text(&login).contains("requested: true"));

    let verify = fixture.run(&["auth", "verify", "ABCD-EFGH"]);
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
    assert!(text(&verify).contains("signed in as alice@quantrule.test"));
    assert!(!text(&verify).contains("qrs_fixture_session"));

    let session = fixture.home().join("session.json");
    assert!(session.exists(), "the session file is written");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&session)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    let whoami = fixture.run(&["auth", "whoami"]);
    assert!(
        whoami.status.success(),
        "{}",
        String::from_utf8_lossy(&whoami.stderr)
    );
    assert!(text(&whoami).contains("alice@quantrule.test"));

    let logout = fixture.run(&["auth", "logout"]);
    assert!(
        logout.status.success(),
        "{}",
        String::from_utf8_lossy(&logout.stderr)
    );
    assert!(text(&logout).contains("signed out"));
    assert!(!session.exists(), "the session file is removed");
}
