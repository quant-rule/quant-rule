//! The CLI account flow: request, verify, stored session, whoami, logout.

mod support;

use std::fs;
use support::Fixture;

const TOKEN: &str = "qr_test_token_0123456789abcdef0123456789abcdef";

fn text(output: &std::process::Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn corrupt_session(fixture: &Fixture) {
    fs::create_dir_all(fixture.home()).expect("home directory");
    fs::write(fixture.home().join("session.json"), "{").expect("corrupt session");
}

fn corrupt_profile(fixture: &Fixture) {
    fs::create_dir_all(fixture.home()).expect("home directory");
    fs::write(fixture.home().join("profile"), "Not A Profile\n").expect("corrupt profile");
}

#[test]
fn a_token_list_shows_the_last_use() {
    let fixture = Fixture::start();
    let login = fixture.run(&["auth", "login", "alice@quantrule.test"]);
    assert!(
        login.status.success(),
        "{}",
        String::from_utf8_lossy(&login.stderr)
    );
    let verify = fixture.run(&["auth", "verify", "ABCD-EFGH"]);
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
    let list = fixture.run(&["auth", "token", "list"]);
    assert!(
        list.status.success(),
        "{}",
        String::from_utf8_lossy(&list.stderr)
    );
    let printed = text(&list);
    assert!(printed.contains("agent-seed"), "{printed}");
    assert!(
        printed.contains("last used 2026-12-04T01:00:00Z"),
        "{printed}"
    );
}

#[test]
fn a_logout_revokes_the_stored_session_not_an_environment_token() {
    let fixture = Fixture::start();
    fixture.run(&["auth", "login", "alice@quantrule.test"]);
    let verify = fixture.run(&["auth", "verify", "ABCD-EFGH"]);
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
    let logout = fixture.run_with_env(
        &["auth", "logout"],
        "QUANTRULE_TOKEN",
        "qr_env_token_0123456789abcdef",
    );
    assert!(
        logout.status.success(),
        "{}",
        String::from_utf8_lossy(&logout.stderr)
    );
    let request = fixture
        .requests()
        .into_iter()
        .rev()
        .find(|request| request.method == "POST" && request.path == "/auth/logout")
        .expect("the logout request");
    assert_eq!(
        request.header("authorization"),
        Some("Bearer qrs_fixture_session_0123456789abcdef")
    );
    assert!(!fixture.home().join("session.json").exists());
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
    assert!(text(&verify).contains("owned profile: default (Default)"));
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

#[test]
fn a_session_list_shows_every_kind_and_a_revoke_reaches_the_gateway() {
    let fixture = Fixture::start();
    let list = fixture.run(&["auth", "session", "list"]);
    assert!(
        list.status.success(),
        "{}",
        String::from_utf8_lossy(&list.stderr)
    );
    let printed = text(&list);
    assert!(printed.contains("session-browser"), "{printed}");
    assert!(printed.contains("session-cli"), "{printed}");
    assert!(printed.contains("agent-seed"), "{printed}");

    let revoke = fixture.run(&["auth", "session", "revoke", "session-cli"]);
    assert!(
        revoke.status.success(),
        "{}",
        String::from_utf8_lossy(&revoke.stderr)
    );
    assert!(text(&revoke).contains("revoked: session-cli"));
    let request = fixture
        .requests()
        .into_iter()
        .rev()
        .find(|request| request.method == "DELETE" && request.path == "/auth/sessions/session-cli")
        .expect("the session revoke request");
    assert_eq!(request.path, "/auth/sessions/session-cli");
}

#[test]
fn a_token_expiry_above_365_is_refused_before_the_gateway() {
    let fixture = Fixture::start();
    let invalid = fixture.run(&["auth", "token", "create", "agent", "--expires-days", "366"]);
    assert!(!invalid.status.success());
    let printed = String::from_utf8_lossy(&invalid.stderr);
    assert!(printed.contains("between 1 and 365"), "{printed}");
    assert!(
        fixture.requests().is_empty(),
        "an invalid expiry reached the gateway"
    );

    let valid = fixture.run(&["auth", "token", "create", "agent", "--expires-days", "30"]);
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    let request = fixture
        .requests()
        .into_iter()
        .rev()
        .find(|request| request.method == "POST" && request.path == "/auth/tokens")
        .expect("the token create request");
    assert_eq!(request.json()["expires_in_days"], 30);
}

#[test]
fn account_show_lists_the_owned_profiles() {
    let fixture = Fixture::start();
    let show = fixture.run(&["account", "show"]);
    assert!(
        show.status.success(),
        "{}",
        String::from_utf8_lossy(&show.stderr)
    );
    let rendered = text(&show);
    assert!(rendered.contains("ACCOUNT"), "{rendered}");
    assert!(rendered.contains("PROFILES"), "{rendered}");
    assert!(rendered.contains("default"), "{rendered}");
    assert!(rendered.contains("Default"), "{rendered}");
    assert!(rendered.contains("run_succeeded"), "{rendered}");
}

#[test]
fn auth_verify_sends_the_code_email_and_cli_client() {
    let fixture = Fixture::start();
    fixture.run(&["auth", "login", "alice@quantrule.test"]);
    let verify = fixture.run(&["auth", "verify", "ABCD-EFGH"]);
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
    let request = fixture.last_request();
    assert_eq!(request.path, "/auth/verify");
    assert_eq!(
        request.json(),
        serde_json::json!({
            "token": null,
            "code": "ABCD-EFGH",
            "email": "alice@quantrule.test",
            "client": "cli"
        })
    );
}

#[test]
fn a_corrupt_session_does_not_block_an_explicit_token() {
    let fixture = Fixture::start();
    corrupt_session(&fixture);
    fixture.require_token(TOKEN);
    let output = fixture.run(&["--token", TOKEN, "dataset", "list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let expected = format!("Bearer {TOKEN}");
    assert_eq!(
        fixture.last_request().header("authorization"),
        Some(expected.as_str())
    );
}

#[test]
fn a_corrupt_session_does_not_block_the_environment_token() {
    let fixture = Fixture::start();
    corrupt_session(&fixture);
    fixture.require_token(TOKEN);
    let output = fixture.run_with_env(&["dataset", "list"], "QUANTRULE_TOKEN", TOKEN);
    assert!(output.status.success(), "{}", stderr(&output));
    let expected = format!("Bearer {TOKEN}");
    assert_eq!(
        fixture.last_request().header("authorization"),
        Some(expected.as_str())
    );
}

#[test]
fn a_corrupt_session_does_not_block_auth_status_login_verify_or_logout() {
    let fixture = Fixture::start();
    corrupt_session(&fixture);

    let status = fixture.run(&["auth", "status"]);
    assert!(status.status.success(), "{}", stderr(&status));
    assert!(
        text(&status).contains("mode: accounts"),
        "{}",
        text(&status)
    );

    let login = fixture.run(&["auth", "login", "alice@quantrule.test"]);
    assert!(login.status.success(), "{}", stderr(&login));
    assert!(text(&login).contains("requested: true"), "{}", text(&login));

    let verify = fixture.run(&["auth", "verify", "ABCD-EFGH"]);
    assert!(verify.status.success(), "{}", stderr(&verify));
    assert!(
        text(&verify).contains("signed in as alice@quantrule.test"),
        "{}",
        text(&verify)
    );
    let stored =
        fs::read_to_string(fixture.home().join("session.json")).expect("the session is replaced");
    assert!(stored.contains("qrs_fixture_session"), "{stored}");

    corrupt_session(&fixture);
    let logout = fixture.run(&["auth", "logout"]);
    assert!(logout.status.success(), "{}", stderr(&logout));
    assert!(!fixture.home().join("session.json").exists());
}

#[test]
fn a_corrupt_profile_does_not_block_auth_status_login_verify_or_logout() {
    let fixture = Fixture::start();
    corrupt_profile(&fixture);

    let status = fixture.run(&["auth", "status"]);
    assert!(status.status.success(), "{}", stderr(&status));
    assert!(
        text(&status).contains("mode: accounts"),
        "{}",
        text(&status)
    );

    let login = fixture.run(&["auth", "login", "alice@quantrule.test"]);
    assert!(login.status.success(), "{}", stderr(&login));
    assert!(text(&login).contains("requested: true"), "{}", text(&login));

    let verify = fixture.run(&["auth", "verify", "ABCD-EFGH"]);
    assert!(verify.status.success(), "{}", stderr(&verify));
    assert!(
        text(&verify).contains("signed in as alice@quantrule.test"),
        "{}",
        text(&verify)
    );
    assert_eq!(fixture.stored_profile().as_deref(), Some("default"));

    corrupt_profile(&fixture);
    let logout = fixture.run(&["auth", "logout"]);
    assert!(logout.status.success(), "{}", stderr(&logout));
    assert!(!fixture.home().join("session.json").exists());
    assert!(
        !fixture.home().join("profile").exists(),
        "logout clears the malformed stored profile"
    );
}

#[test]
fn a_corrupt_profile_still_fails_ordinary_commands() {
    let fixture = Fixture::start();
    corrupt_profile(&fixture);
    let output = fixture.run(&["health"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("stored profile"),
        "{}",
        stderr(&output)
    );
    assert!(
        fixture.requests().is_empty(),
        "a malformed stored profile must not reach the gateway"
    );
}

#[test]
fn a_corrupt_session_without_a_token_reports_the_session_error() {
    let fixture = Fixture::start();
    corrupt_session(&fixture);
    let output = fixture.run(&["health"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("stored session"),
        "{}",
        stderr(&output)
    );
    assert!(
        fixture.requests().is_empty(),
        "a malformed stored session reached the gateway"
    );
}
