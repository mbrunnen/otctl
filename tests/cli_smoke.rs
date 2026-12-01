use assert_cmd::Command;

#[test]
fn prints_help() {
    let mut cmd = Command::cargo_bin("otctl").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicates::str::contains("--base-url"));
}

#[test]
fn transport_error_shows_its_cause() {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut cmd = Command::cargo_bin("otctl").unwrap();
    cmd.args([
        "--base-url",
        &format!("http://127.0.0.1:{port}"),
        "node",
        "state",
    ]);
    cmd.assert()
        .failure()
        .stderr(predicates::str::contains("os error"));
}
