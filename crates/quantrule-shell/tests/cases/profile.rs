//! Profile command output tests.

use serde_json::json;

use crate::cases::assertions::{assert_failure, assert_success, body, stderr};
use crate::support::Fixture;

#[test]
fn profile_list_marks_the_active_profile() {
    let fixture = Fixture::start();
    let output = fixture.run(&["profile", "list"]);
    assert_success(&output);
    assert_eq!(
        body(&output),
        "PROFILES\n  ID                 NAME                     DATASETS   RUNS  SIMULATIONS\n\
         \x20 alpha Alpha                           1      0            0\n\
         * default Default                         1      1            1\n\
         \x20 active: default\n"
    );
}

#[test]
fn profile_create_derives_a_slug_and_sends_the_contract_body() {
    let fixture = Fixture::start();
    let output = fixture.run(&["profile", "create", "Research Lab"]);
    assert_success(&output);
    assert_eq!(
        body(&output),
        "created: true\nprofile_id: research-lab\nname: Research Lab\n\
         datasets: 0\nruns: 0\nsimulations: 0\n"
    );
    assert_eq!(
        fixture.last_request().json(),
        json!({ "profile_id": "research-lab", "name": "Research Lab" })
    );
}

#[test]
fn profile_create_accepts_a_literal_global_flag_after_the_terminator() {
    let fixture = Fixture::start();
    let output = fixture.run(&["profile", "create", "--", "--json"]);
    assert_success(&output);
    assert_eq!(
        fixture.last_request().json(),
        json!({ "profile_id": "json", "name": "--json" })
    );
}

#[test]
fn profile_use_confirms_the_profile_and_stores_it() {
    let fixture = Fixture::start();
    let output = fixture.run(&["profile", "use", "alpha"]);
    assert_success(&output);
    assert_eq!(body(&output), "active: alpha\n");
    assert_eq!(fixture.stored_profile().as_deref(), Some("alpha"));

    fixture.clear_requests();
    let listed = fixture.run(&["dataset", "list"]);
    assert_success(&listed);
    assert_eq!(
        fixture.last_request().header("x-quantrule-profile"),
        Some("alpha")
    );
}

#[test]
fn an_explicit_profile_wins_and_is_never_stored() {
    let fixture = Fixture::start();
    fixture.store_profile("alpha");
    let output = fixture.run(&["--profile", "default", "dataset", "list"]);
    assert_success(&output);
    assert_eq!(
        fixture.last_request().header("x-quantrule-profile"),
        Some("default")
    );
    assert_eq!(fixture.stored_profile().as_deref(), Some("alpha"));
}

#[test]
fn the_profile_variable_sits_between_the_flag_and_the_stored_default() {
    let fixture = Fixture::start();
    fixture.store_profile("alpha");
    fixture.ensure_profile("beta");

    let environment = fixture.run_with_env(&["dataset", "list"], "QUANTRULE_PROFILE", "beta");
    assert_success(&environment);
    assert_eq!(
        fixture.last_request().header("x-quantrule-profile"),
        Some("beta"),
        "QUANTRULE_PROFILE must beat the stored profile"
    );
    assert_eq!(fixture.stored_profile().as_deref(), Some("alpha"));

    let flag = fixture.run_with_env(
        &["--profile", "default", "dataset", "list"],
        "QUANTRULE_PROFILE",
        "beta",
    );
    assert_success(&flag);
    assert_eq!(
        fixture.last_request().header("x-quantrule-profile"),
        Some("default"),
        "--profile must beat QUANTRULE_PROFILE"
    );

    let stored = fixture.run(&["dataset", "list"]);
    assert_success(&stored);
    assert_eq!(
        fixture.last_request().header("x-quantrule-profile"),
        Some("alpha"),
        "the stored profile must beat the default"
    );

    let mut listed = fixture.run_with_env(&["profile", "list"], "QUANTRULE_PROFILE", "beta");
    assert_success(&listed);
    assert!(body(&listed).contains("active: beta"), "{}", body(&listed));
    listed = fixture.run(&["profile", "list"]);
    assert_success(&listed);
    assert!(body(&listed).contains("active: alpha"), "{}", body(&listed));

    let other = Fixture::start();
    let default = other.run(&["dataset", "list"]);
    assert_success(&default);
    assert_eq!(
        other.last_request().header("x-quantrule-profile"),
        Some("default"),
        "with no flag, environment, or stored value the default is used"
    );
}

#[test]
fn an_invalid_profile_variable_is_refused_instead_of_falling_back() {
    let fixture = Fixture::start();
    fixture.store_profile("alpha");
    let output = fixture.run_with_env(&["dataset", "list"], "QUANTRULE_PROFILE", "Not A Profile");
    assert_failure(&output);
    assert!(
        stderr(&output).contains("QUANTRULE_PROFILE"),
        "{}",
        stderr(&output)
    );
    assert!(
        fixture.requests().is_empty(),
        "a rejected environment profile must not reach the gateway"
    );
    assert_eq!(fixture.stored_profile().as_deref(), Some("alpha"));
}

#[test]
fn profile_use_refuses_a_global_profile_and_leaves_the_default() {
    let fixture = Fixture::start();
    fixture.store_profile("alpha");
    let output = fixture.run(&["--profile", "alpha", "profile", "use", "default"]);
    assert_failure(&output);
    assert!(stderr(&output).contains("profile use cannot run with --profile"));
    assert_eq!(fixture.stored_profile().as_deref(), Some("alpha"));
}

#[test]
fn an_unknown_stored_profile_is_not_replaced_by_the_shell() {
    let fixture = Fixture::start();
    fixture.store_profile("ghost");
    let output = fixture.run(&["dataset", "list"]);
    assert_failure(&output);
    assert!(
        stderr(&output).contains("profile.not_found: profile ghost is unknown"),
        "{}",
        stderr(&output)
    );
    assert_eq!(fixture.stored_profile().as_deref(), Some("ghost"));
}

#[test]
fn a_missing_profile_is_refused_by_profile_use_without_a_write() {
    let fixture = Fixture::start();
    let output = fixture.run(&["profile", "use", "ghost"]);
    assert_failure(&output);
    assert!(stderr(&output).contains("profile.not_found"));
    assert_eq!(fixture.stored_profile(), None);
}
