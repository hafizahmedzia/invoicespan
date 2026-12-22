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

#[test]
fn a_mistake_names_our_flag_and_never_what_was_typed() {
    let general = "invalid arguments; use ispan --help";
    for (args, named) in [
        ("check XX00TEST.xml --format XX00TEST", "--format"),
        ("check XX00TEST.xml --profile", "--profile"),
        ("check XX00TEST.xml --profil XX00TEST", "--profile"),
        ("check XX00TEST.xml --show-values=XX00TEST", "--show-values"),
        ("check", "<PATH>"),
        ("chek XX00TEST.xml", "check"),
        ("check a --XX00TEST", general),
        ("check a -XX00TEST", general),
        ("XX00TEST", general),
    ] {
        cargo_bin_cmd!("ispan")
            .args(args.split(' '))
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::contains(named))
            .stderr(predicate::str::contains("XX00TEST").not());
    }
}
