//! Fixture test: Chirper (Laravel Bootcamp) source files, audited without PHP installed.

use std::process::Command;

use serde_json::Value;

fn larakiln(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_larakiln")).args(args).output().unwrap()
}

#[test]
fn audits_and_scores_chirper() {
    let out = std::env::temp_dir().join(format!("larakiln-chirper-{}.json", std::process::id()));
    let out_s = out.to_str().unwrap();

    let audit = larakiln(&["audit", "tests/fixtures/chirper", "--out", out_s, "--php", "false"]);
    assert!(audit.status.success(), "{}", String::from_utf8_lossy(&audit.stderr));
    let report = larakiln(&["feasibility", out_s]);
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

    let plan = out.with_extension("md");
    let manifest = larakiln(&["manifest", out_s, "--out", plan.to_str().unwrap()]);
    assert!(manifest.status.success(), "{}", String::from_utf8_lossy(&manifest.stderr));
    let md = std::fs::read_to_string(&plan).unwrap();
    assert!(md.find("`model:User`").unwrap() < md.find("`model:Chirp`").unwrap(), "{md}");
    assert!(md.contains("`policy:ChirpPolicy`") && md.contains("## 7. Tests"));

    let inside = larakiln(&["manifest", out_s, "--out", "tests/fixtures/chirper/PORTING.md"]);
    assert!(!inside.status.success(), "must refuse to write into the PHP app");
    assert!(!std::path::Path::new("tests/fixtures/chirper/PORTING.md").exists());

    // The fixture was audited without PHP, so there are no routes to compare: a clear error, not a pass.
    let parity = larakiln(&["route-parity", out_s, "--rust-routes", "Cargo.toml"]);
    assert!(!parity.status.success());
    assert!(String::from_utf8_lossy(&parity.stderr).contains("no PHP routes"));

    // Codegen into a stand-in Rust app (Cargo.toml + src/). CI's `codegen-compile` job builds the
    // generated code inside Laravel's real Rust skeleton (.github/scripts/codegen-compile.sh).
    let rust = std::env::temp_dir().join(format!("larakiln-chirper-rs-{}", std::process::id()));
    let not_rust = larakiln(&["codegen", out_s, "--rust", std::env::temp_dir().to_str().unwrap()]);
    assert!(!not_rust.status.success(), "must refuse a directory that isn't a Rust app");
    std::fs::create_dir_all(rust.join("src/models")).unwrap();
    std::fs::write(rust.join("Cargo.toml"), "").unwrap();
    std::fs::write(rust.join("src/models/user.rs"), "// mine\n").unwrap();
    let generated = larakiln(&["codegen", out_s, "--rust", rust.to_str().unwrap()]);
    assert!(generated.status.success(), "{}", String::from_utf8_lossy(&generated.stderr));
    let read = |f: &str| std::fs::read_to_string(rust.join(f)).unwrap_or_else(|_| panic!("{f} not written"));
    let chirp = read("src/models/chirp.rs");
    assert!(chirp.contains("pub id: u64,") && chirp.contains("pub message: String,") && chirp.contains("BelongsTo<User>"), "{chirp}");
    assert_eq!(read("src/models/user.rs"), "// mine\n", "existing files are never overwritten");
    assert!(read("resources/views/chirps/index.html").contains("{% for chirp in chirps %}"));
    let report = read("larakiln-codegen.md");
    assert!(report.contains("pub use chirp::Chirp;") && !report.contains("pub use user::User;"), "{report}");
    assert!(!report.contains("handlers/mod.rs"), "no routes, so no handler wiring: {report}");

    let _ = std::fs::remove_dir_all(rust);
    let _ = std::fs::remove_file(out);
    let _ = std::fs::remove_file(plan);
}
