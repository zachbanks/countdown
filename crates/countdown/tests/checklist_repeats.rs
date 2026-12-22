//! Checklists on repeating entries: each new occurrence starts with the
//! last one's items, all unticked; the old result stays as history. The
//! harness clock starts at Wed Jul 8 2026, 10:00 New York.

mod common;

use common::{Harness, utc};
use serde_json::{Value, json};

/// Gives `entry` the items `texts` and ticks the first `ticked` of them.
async fn checklist(h: &Harness, entry: &Value, texts: &[&str], ticked: usize) {
    let path = format!("/api/v1/entries/{}/checklist", entry["id"]);
    let items: Vec<Value> = texts.iter().map(|t| json!({ "text": t })).collect();
    let (_, list) = h
        .call(
            axum::http::Method::PUT,
            &path,
            Some(json!({ "items": items })),
        )
        .await;
    for item in list["items"].as_array().unwrap().iter().take(ticked) {
        h.patch(
            &format!("{path}/items/{}", item["id"]),
            json!({ "done": true }),
        )
        .await;
    }
}

fn texts(list: &Value) -> Vec<&str> {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["text"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn the_next_occurrence_starts_with_the_same_items_unticked() {
    let h = Harness::new();
    let e = h.add("Range day 7/11/2026 *1w").await;
    checklist(&h, &e, &["Ear pro", "Eye pro", "Targets"], 2).await;

    h.tick_at(utc(2026, 7, 12, 14, 0)).await;
    let path = format!("/api/v1/entries/{}/checklist", e["id"]);
    let list = h.get(&path).await;
    assert_eq!(list["occurrence"], 1);
    assert_eq!(list["due_date"], "2026-07-18");
    assert_eq!(texts(&list), ["Ear pro", "Eye pro", "Targets"]);
    assert_eq!(list["done"], 0);
    let last = json!({ "total": 3, "done": 2, "complete": false, "due_date": "2026-07-11" });
    assert_eq!(list["last_time"], last);

    let page = h.html(&format!("/entries/{}", e["id"])).await;
    assert!(page.contains("Last time: 2 of 3 done"), "{page}");
    let page = h.html(&format!("/entries/{}/checklist", e["id"])).await;
    assert!(page.contains("Last time: 2 of 3 done"), "{page}");
}

#[tokio::test]
async fn a_jump_over_many_occurrences_copies_the_last_checklist_once() {
    let h = Harness::new();
    let e = h.add("Pills 7/9/2026 *1d").await;
    checklist(&h, &e, &["Morning"], 1).await;

    h.tick_at(utc(2026, 7, 20, 14, 0)).await;
    let list = h
        .get(&format!("/api/v1/entries/{}/checklist", e["id"]))
        .await;
    assert_eq!(list["due_date"], "2026-07-20");
    assert_eq!(
        (texts(&list), list["done"].clone()),
        (vec!["Morning"], json!(0))
    );
    let conn = rusqlite::Connection::open(h.db_path()).unwrap();
    let rows: i64 = conn
        .query_row("SELECT count(*) FROM checklists", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 2, "the first occurrence and the current one only");
}

#[tokio::test]
async fn a_one_time_entry_that_is_done_keeps_its_checklist() {
    let h = Harness::new();
    let e = h.add("Move out 7/10/2026").await;
    checklist(&h, &e, &["Keys", "Meter photo"], 1).await;

    h.tick_at(utc(2026, 7, 11, 14, 0)).await;
    let entry = h.get(&format!("/api/v1/entries/{}", e["id"])).await;
    assert_eq!(entry["state"], "done");
    let summary = json!({ "total": 2, "done": 1, "complete": false, "due_date": "2026-07-10" });
    assert_eq!(entry["checklist"], summary);
}

#[tokio::test]
async fn an_entry_without_a_checklist_rolls_without_one() {
    let h = Harness::new();
    let e = h.add("Standup 7/9/2026 9am *1d").await;
    h.tick_at(utc(2026, 7, 10, 14, 0)).await;
    let entry = h.get(&format!("/api/v1/entries/{}", e["id"])).await;
    assert_eq!(entry["checklist"], Value::Null);
}
