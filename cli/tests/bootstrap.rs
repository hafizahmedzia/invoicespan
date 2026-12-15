use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;

#[test]
fn version_agrees_with_core() {
    cargo_bin_cmd!("ispan")
        .arg("--version")
        .assert()
        .success()
        .stdout(format!("ispan {}\n", invoicespan_core::VERSION))
        .stderr("");
}

#[test]
fn no_input_cannot_report_validation_success() {
    cargo_bin_cmd!("ispan").assert().code(2).stdout("");
}

#[test]
fn missing_pack_neither_echoes_nor_writes() {
    let dir = tempfile::tempdir().unwrap();
    cargo_bin_cmd!("ispan")
        .current_dir(dir.path())
        .env("ISPAN_RULES_DIR", dir.path())
        .args(["check", "private-test.xml", "--profile", "peppol"])
        .assert()
        .code(5)
        .stdout("")
        .stderr(predicate::str::contains("private-test").not());
    assert_eq!(dir.path().read_dir().unwrap().count(), 0);
}
