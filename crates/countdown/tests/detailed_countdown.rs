//! The detailed countdown: within 7 days of the target, a card shows the
//! time left in days, hours, minutes and seconds. A per-entry setting
//! turns it off.

mod common;

use common::Harness;
use serde_json::json;

/// The board card's timer blocks as (number, unit), or `None` when the
/// card shows the plain countdown.
async fn timer_blocks(h: &Harness) -> Option<Vec<(String, String)>> {
    let html = h.html("/cards").await;
    let start = html.find("<div class=\"timer card-timer\"")?;
    let end = start + html[start..].find("</a>").expect("card end");
    let blocks = html[start..end]
        .split("<span class=\"num\">")
        .skip(1)
        .map(|b| {
            let num = b[..b.find('<').unwrap()].to_string();
            let unit = b[b.find("<span class=\"unit\">").unwrap() + 19..]
                .split('<')
                .next()
                .unwrap()
                .to_string();
            (num, unit)
        })
        .collect();
    Some(blocks)
}

fn shown(blocks: &[(String, String)]) -> Vec<(&str, &str)> {
    blocks
        .iter()
        .map(|(n, u)| (n.as_str(), u.as_str()))
        .collect()
}

#[tokio::test]
async fn exactly_seven_days_away_shows_days_hours_minutes_seconds() {
    // The harness clock is Wed Jul 8 2026, 10:00 AM New York time.
    let h = Harness::new();
    h.add("Trip 7/15/2026 10am").await;
    let blocks = timer_blocks(&h).await.expect("a detailed countdown");
    assert_eq!(
        shown(&blocks),
        [
            ("7", "Days"),
            ("00", "Hours"),
            ("00", "Minutes"),
            ("00", "Seconds")
        ]
    );
    let html = h.html("/cards").await;
    assert!(
        html.contains("data-target=\"2026-07-15T14:00:00Z\""),
        "{html}"
    );
    assert!(!html.contains("class=\"count\""), "{html}");
}

#[tokio::test]
async fn more_than_seven_days_away_keeps_the_plain_countdown() {
    let h = Harness::new();
    h.add("Trip 7/15/2026 10:01am").await;
    assert_eq!(timer_blocks(&h).await, None);
    assert!(h.html("/cards").await.contains("class=\"count\""));
}

#[tokio::test]
async fn an_all_day_entry_counts_to_the_start_of_its_day() {
    let h = Harness::new();
    h.add("Trip 7/10/2026").await;
    let blocks = timer_blocks(&h).await.expect("a detailed countdown");
    let nums: Vec<&str> = blocks.iter().map(|b| b.0.as_str()).collect();
    assert_eq!(nums, ["1", "14", "00", "00"]);
}

#[tokio::test]
async fn due_today_and_past_entries_keep_the_plain_countdown() {
    let h = Harness::new();
    for line in ["Now 7/8/2026 10am", "Today 7/8/2026", "Gone 7/1/2026"] {
        h.add(line).await;
    }
    assert_eq!(timer_blocks(&h).await, None);
}

#[tokio::test]
async fn the_setting_is_on_by_default_and_can_be_turned_off_by_api() {
    let h = Harness::new();
    let trip = h.add("Trip 7/12/2026 9am").await;
    assert_eq!(trip["detailed_countdown"], true);
    let path = format!("/api/v1/entries/{}", trip["id"]);
    let (_, entry) = h.patch(&path, json!({ "detailed_countdown": false })).await;
    assert_eq!(entry["detailed_countdown"], false);
    assert_eq!(timer_blocks(&h).await, None);
}

#[tokio::test]
async fn the_edit_form_turns_it_off_and_on() {
    let h = Harness::new();
    let id = h.add("Trip 7/12/2026 9am").await["id"].to_string();
    let edit = h.html(&format!("/entries/{id}/edit")).await;
    assert!(
        edit.contains("<select name=\"detailed_countdown\">"),
        "{edit}"
    );
    assert!(edit.contains("<option value=\"on\" selected>"), "{edit}");

    let form = |value| [("title", "Trip"), ("detailed_countdown", value)];
    h.form(&format!("/entries/{id}"), &form("off")).await;
    assert_eq!(timer_blocks(&h).await, None);
    let edit = h.html(&format!("/entries/{id}/edit")).await;
    assert!(edit.contains("<option value=\"off\" selected>"), "{edit}");

    h.form(&format!("/entries/{id}"), &form("on")).await;
    assert!(timer_blocks(&h).await.is_some());
}

#[tokio::test]
async fn the_checklist_chip_stays_on_a_detailed_card() {
    let h = Harness::new();
    let id = h.add("Trip 7/12/2026 9am").await["id"].to_string();
    let body = json!({ "name": "Travel", "items": ["Passport"] });
    let (_, template) = h.post("/api/v1/checklists/templates", body).await;
    let path = format!("/api/v1/entries/{id}/checklist/apply");
    let (status, body) = h
        .post(&path, json!({ "template_id": template["id"] }))
        .await;
    assert!(status.is_success(), "{status} {body}");
    let html = h.html("/cards").await;
    assert!(timer_blocks(&h).await.is_some());
    assert!(html.contains("checklist-chip"), "{html}");
}
