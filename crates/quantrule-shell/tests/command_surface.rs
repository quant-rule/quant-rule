//! The command contracts, checked byte for byte.
//!
//! RA-009 appends pack, signal, and lineage commands. The first fixture holds
//! the exact `help <command>` text for the 49 commands that existed before the
//! change, with the AUD-52 description corrections; the second pins the 33
//! commands added since. Together they preserve 82 historical help contracts;
//! commands added after that fixture set are checked by the generated registry
//! and the help tests.

mod support;

use std::collections::BTreeMap;

use support::Fixture;

fn load_fixture(name: &str) -> BTreeMap<String, String> {
    let text = match name {
        "help-49" => include_str!("../../../tests/fixtures/command-surface/help-49.json"),
        "help-new" => include_str!("../../../tests/fixtures/command-surface/help-new.json"),
        other => panic!("unknown command-surface fixture {other}"),
    };
    serde_json::from_str(text).expect("the command-surface fixture is JSON")
}

fn check(fixture: &Fixture, expected: BTreeMap<String, String>) {
    for (name, text) in expected {
        let output = fixture.run(&["help", &name]);
        assert!(
            output.status.success(),
            "help {name} failed; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let observed = String::from_utf8(output.stdout).expect("help is UTF-8");
        assert_eq!(observed, text, "the contract for '{name}' changed");
    }
}

#[test]
fn the_49_pre_change_help_contracts_are_byte_identical() {
    let fixture = Fixture::start();
    let expected = load_fixture("help-49");
    assert_eq!(expected.len(), 49);
    check(&fixture, expected);
}

#[test]
fn the_33_new_help_contracts_are_byte_identical() {
    let fixture = Fixture::start();
    let expected = load_fixture("help-new");
    assert_eq!(expected.len(), 33);
    check(&fixture, expected);
}

#[test]
fn the_two_help_fixtures_pin_82_historical_contracts() {
    let old = load_fixture("help-49");
    let new = load_fixture("help-new");
    assert_eq!(old.len() + new.len(), 82);
    assert!(
        old.keys().all(|name| !new.contains_key(name)),
        "a command is pinned in both fixtures"
    );
}
