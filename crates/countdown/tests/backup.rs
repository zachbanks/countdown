//! `countdown backup -`: an online copy of the live database on stdout.

mod common;

use common::Harness;
use countdown::store::Store;
use serde_json::json;
use std::path::Path;
use std::process::Command;

/// Runs `countdown backup -` on `db` and opens the copy it wrote.
fn backup(db: &Path) -> Store {
    let output = Command::new(env!("CARGO_BIN_EXE_countdown"))
        .args(["backup", "-"])
        .env("COUNTDOWN_DB", db)
        .env_remove("COUNTDOWN_API_TOKEN")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let copy = db.with_file_name("copy.db");
    std::fs::write(&copy, &output.stdout).unwrap();
    Store::open(&copy).unwrap()
}

#[test]
fn backup_writes_a_copy_of_the_live_database_to_stdout() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("live.db");
    // Kept open, like the running server's connection.
    let store = Store::open(&db).unwrap();
    let mut template = store.templates().unwrap().remove(0);
    template.id = 0;
    template.name = "Backup check".into();
    template.is_default = false;
    store.save_template(&template).unwrap();

    let restored = backup(&db);
    assert!(restored.template_by_name("Backup check").unwrap().is_some());
}

#[tokio::test]
async fn a_backup_holds_checklist_templates_and_checklists() {
    let h = Harness::new();
    let trip = h.add("Trip 7/20/2026").await;
    let body = json!({ "name": "Travel", "items": ["Passport"] });
    let (_, travel) = h.post("/api/v1/checklists/templates", body).await;
    let path = format!("/api/v1/entries/{}/checklist/apply", trip["id"]);
    h.post(&path, json!({ "template_id": travel["id"] })).await;

    let restored = backup(&h.db_path());
    assert_eq!(
        restored.checklist_templates().unwrap()[0].items,
        ["Passport"]
    );
    let id = trip["id"].as_i64().unwrap();
    let list = restored.checklist(id, 0).unwrap().unwrap();
    assert_eq!(list.items[0].text, "Passport");
}

#[test]
fn backup_of_a_missing_database_fails_without_creating_it() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("missing.db");
    let output = Command::new(env!("CARGO_BIN_EXE_countdown"))
        .args(["backup", "-"])
        .env("COUNTDOWN_DB", &db)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!db.exists());
}
