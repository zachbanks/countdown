//! Upgrading a database made before the day-of alert was implied.

mod common;

use common::{Harness, alert_statuses, pairs, to_version_5, to_version_7};
use countdown::store::Store;

/// Turns the database back into a version 1 one, as the old server left
/// it: alert lists without the implied "0", and no day-of alert rows.
fn downgrade(h: &Harness) {
    let conn = rusqlite::Connection::open(h.db_path()).unwrap();
    to_version_5(&conn);
    conn.execute_batch(
        "UPDATE entries SET offsets = '14d' WHERE offsets <> '';
         UPDATE templates SET offsets = '7d,1d' WHERE name = 'Event';
         DELETE FROM alerts WHERE offset_text = '0';
         ALTER TABLE entries ADD COLUMN repeats_yearly INTEGER;
         ALTER TABLE entries DROP COLUMN repeat;
         ALTER TABLE entries DROP COLUMN current_local;
         ALTER TABLE entries DROP COLUMN group_name;
         ALTER TABLE templates ADD COLUMN repeats_yearly INTEGER NOT NULL DEFAULT 0;
         ALTER TABLE templates DROP COLUMN repeat;
         PRAGMA user_version = 1;",
    )
    .unwrap();
}

#[tokio::test]
async fn old_alert_lists_gain_the_day_of_alert_after_an_upgrade() {
    let mut h = Harness::new();
    let gym = h.add("Gym 7/30/2026 @14d").await;
    let none = h.add("Quiet 7/21/2026 @!0").await;
    downgrade(&h);

    h.restart();
    h.tick().await;

    let gym = h.get(&format!("/api/v1/entries/{}", gym["id"])).await;
    assert_eq!(
        alert_statuses(&gym),
        pairs(&[("14d", "pending"), ("0", "pending")])
    );
    // An empty list meant "no alerts" before too; it stays that way.
    let none = h.get(&format!("/api/v1/entries/{}", none["id"])).await;
    assert_eq!(alert_statuses(&none), pairs(&[]));

    let store = Store::open(&h.db_path()).unwrap();
    let event = store.template_by_name("Event").unwrap().unwrap();
    let offsets: Vec<String> = event.offsets.iter().map(ToString::to_string).collect();
    assert_eq!(offsets, ["7d", "1d", "0"]);
}

#[tokio::test]
async fn a_version_5_database_keeps_its_data_and_gains_checklists() {
    let mut h = Harness::new();
    let gym = h.add("Gym 7/30/2026 @14d #event").await;
    let before = h.get(&format!("/api/v1/entries/{}", gym["id"])).await;
    to_version_5(&rusqlite::Connection::open(h.db_path()).unwrap());

    h.restart();
    h.tick().await;

    let after = h.get(&format!("/api/v1/entries/{}", gym["id"])).await;
    assert_eq!(after, before);
    let (status, body) = h
        .post(
            "/api/v1/checklists/templates",
            serde_json::json!({ "name": "Gym bag" }),
        )
        .await;
    assert_eq!(status, axum::http::StatusCode::CREATED, "{body}");
}

#[tokio::test]
async fn the_old_home_assistant_keys_are_removed() {
    // HA moved to a webhook; the old token must not linger in the file.
    let mut h = Harness::new();
    let conn = rusqlite::Connection::open(h.db_path()).unwrap();
    to_version_5(&conn);
    conn.execute_batch(
        "INSERT INTO settings (key, value) VALUES
             ('notify.ha_url', 'http://ha.test'),
             ('notify.ha_service', 'notify.mobile_app_phone'),
             ('notify.ha_token', 'old-ha-token'),
             ('notify.pushover_user', 'kept');
         PRAGMA user_version = 4;",
    )
    .unwrap();
    drop(conn);
    h.restart();
    let store = Store::open(&h.db_path()).unwrap();
    for key in ["notify.ha_url", "notify.ha_service", "notify.ha_token"] {
        assert_eq!(store.setting(key).unwrap(), None, "{key}");
    }
    assert_eq!(
        store.setting("notify.pushover_user").unwrap().as_deref(),
        Some("kept")
    );
}

#[tokio::test]
async fn existing_entries_get_the_detailed_countdown_on() {
    let mut h = Harness::new();
    let trip = h.add("Trip 7/12/2026 9am").await;
    to_version_7(&rusqlite::Connection::open(h.db_path()).unwrap());

    h.restart();
    let trip = h.get(&format!("/api/v1/entries/{}", trip["id"])).await;
    assert_eq!(trip["detailed_countdown"], true);
    assert!(h.html("/cards").await.contains("card-timer"));
}
