//! Configuration command output tests.

use serde_json::json;

use crate::cases::assertions::{assert_success, stdout};
use crate::support::{Fixture, config_hash};

#[test]
fn config_list_and_show_print_validity_without_inventing_a_hash() {
    let fixture = Fixture::start();
    let list = fixture.run(&["config", "list"]);
    assert_success(&list);
    assert_eq!(
        stdout(&list),
        format!(
            "configs: 2\ncfg_abc name=run origin=repository valid=true message=none hash={}\n\
             cfg_bad name=broken origin=upload valid=false message=portfolio.initial_cash must be positive hash=none\n",
            config_hash()
        )
    );

    let show = fixture.run(&["config", "show", "cfg_bad"]);
    assert_success(&show);
    assert_eq!(
        stdout(&show),
        "config_id: cfg_bad\nname: broken\norigin: upload\nvalid: false\n\
         message: portfolio.initial_cash must be positive\nconfig_hash: none\n"
    );
}

#[test]
fn config_inspect_prints_the_normalized_sections() {
    let fixture = Fixture::start();
    let output = fixture.run(&["config", "inspect", "cfg_abc"]);
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("config_id: cfg_abc"), "{text}");
    assert!(text.contains("run: {"), "{text}");
    assert!(text.contains("execution: {"), "{text}");
    assert!(text.contains("references: 0"), "{text}");
    assert_eq!(fixture.last_request().path, "/catalog/configs/cfg_abc");
}

#[test]
fn config_upload_reads_a_directory_and_sends_a_relative_map() {
    let fixture = Fixture::start();
    let directory = fixture.home().join("config-bundle");
    std::fs::create_dir_all(&directory).expect("bundle directory");
    std::fs::write(
        directory.join("run.json"),
        r#"{"schema":"quantrule.run/v4"}"#,
    )
    .expect("run file");
    let output = fixture.run(&[
        "config",
        "upload",
        directory.to_str().expect("path"),
        "--name",
        "uploaded",
    ]);
    assert_success(&output);
    assert!(stdout(&output).contains("config_id: cfg_abc"));
    let request = fixture.last_request();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/catalog/configs");
    assert_eq!(
        request.json(),
        json!({
            "name": "uploaded",
            "files": { "run.json": "{\"schema\":\"quantrule.run/v4\"}" }
        })
    );
}
