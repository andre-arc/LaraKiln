//! Fixture test: Chirper (Laravel Bootcamp) source files, audited without PHP installed.

use std::process::Command;

use serde_json::Value;

fn laraoxide(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_laraoxide")).args(args).output().unwrap()
}

#[test]
fn audits_and_scores_chirper() {
    let out = std::env::temp_dir().join(format!("laraoxide-chirper-{}.json", std::process::id()));
    let out_s = out.to_str().unwrap();

    let audit = laraoxide(&["audit", "tests/fixtures/chirper", "--out", out_s, "--php", "false"]);
    assert!(audit.status.success(), "{}", String::from_utf8_lossy(&audit.stderr));
    let report = laraoxide(&["feasibility", out_s]);
    assert!(report.status.success());
    let report = String::from_utf8(report.stdout).unwrap();

    let inv: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    let ids = |k: &str| inv[k].as_array().unwrap().iter().map(|i| i["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let status = |k: &str, id: &str| inv[k].as_array().unwrap().iter().find(|i| i["id"] == id).unwrap()["status"].clone();

    assert_eq!(ids("models"), ["model:Chirp", "model:User"]);
    assert_eq!(inv["models"][0]["relations"][0]["related"], "User");
    assert_eq!(ids("requests").len(), 2);
    assert_eq!(status("requests", &ids("requests")[0]), "green");
    assert_eq!(ids("views").len(), 3);
    assert_eq!(status("views", "view:chirps.index"), "green");
    assert_eq!(ids("policies"), ["policy:ChirpPolicy"]);
    assert_eq!(ids("tests"), ["test:tests/Feature/ChirpTest.php"]);
    assert_eq!(status("packages", "pkg:laravel/framework"), "green");
    assert!(inv["routes"].as_array().unwrap().is_empty());
    assert!(report.contains("Re-run with a working --php"), "{report}");

    let _ = std::fs::remove_file(out);
}
