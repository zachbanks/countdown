//! Past countdowns on the Countdowns page: hidden by default, shown at
//! `/?past=1`. Past means the date is before today in the home zone.
//! The harness clock starts at Wed Jul 8 2026, 10:00 New York.

mod common;

use axum::http::{Method, StatusCode};
use common::Harness;
use serde_json::json;

const SHOW: &str = "href=\"/?past=1\"";

/// The title line of a countdown card.
fn card(title: &str) -> String {
    format!("<span class=\"title\">{title}</span>")
}

#[tokio::test]
async fn past_countdowns_are_hidden_by_default() {
    let h = Harness::new();
    h.add("Moved in 7/1/2026").await;
    h.add("Dentist 7/20/2026").await;

    for path in ["/", "/cards"] {
        let html = h.html(path).await;
        assert!(html.contains(&card("Dentist")), "{path}: {html}");
        assert!(!html.contains(&card("Moved in")), "{path}: {html}");
        assert!(html.contains(SHOW), "{path}: the control: {html}");
        assert!(html.contains("Show Past (1)"), "{path}: {html}");
    }
}

#[tokio::test]
async fn todays_countdowns_stay_visible_all_day() {
    let h = Harness::new();
    // 9 AM today is over (Done), but still dated today.
    let standup = h.add("Standup 7/8/2026 9am").await;
    assert_eq!(standup["state"], "done");
    h.add("Lunch 7/8/2026").await;

    let html = h.html("/").await;
    assert!(html.contains(&card("Standup")), "{html}");
    assert!(html.contains(&card("Lunch")), "{html}");
    assert!(!html.contains(SHOW), "nothing is past: {html}");
}

#[tokio::test]
async fn repeating_countdowns_roll_on_and_stay_visible() {
    let h = Harness::new();
    h.add("Range day 7/1/2026 *1w").await;

    let html = h.html("/").await;
    assert!(html.contains(&card("Range day")), "{html}");
    assert!(!html.contains(SHOW), "{html}");
}

#[tokio::test]
async fn the_control_shows_past_countdowns_and_hides_them_again() {
    let h = Harness::new();
    h.add("Moved in 7/1/2026").await;
    h.add("Dentist 7/20/2026").await;

    let html = h.html("/?past=1").await;
    assert!(html.contains(&card("Moved in")), "{html}");
    assert!(html.contains(&card("Dentist")), "{html}");
    assert!(
        html.contains("hx-get=\"/cards?past=1\""),
        "refresh keeps it: {html}"
    );
    assert!(html.contains("href=\"/\">Hide Past"), "{html}");
    assert!(!html.contains(SHOW), "{html}");

    let fragment = h.html("/cards?past=1").await;
    assert!(fragment.contains(&card("Moved in")), "{fragment}");
}

#[tokio::test]
async fn all_past_says_so_and_offers_the_control() {
    let h = Harness::new();
    h.add("Moved in 7/1/2026").await;

    let html = h.html("/").await;
    assert!(html.contains("Every countdown is past."), "{html}");
    assert!(!html.contains("Nothing counting down yet."), "{html}");
    assert!(html.contains("Show Past (1)"), "{html}");
}

#[tokio::test]
async fn past_entries_still_open_directly_and_stay_in_the_api() {
    let h = Harness::new();
    let e = h.add("Moved in 7/1/2026").await;
    let path = format!("/api/v1/entries/{}/checklist", e["id"]);
    let items = json!({ "items": [{ "text": "Return keys" }] });
    h.call(Method::PUT, &path, Some(items)).await;

    let (status, page) = h.page(&format!("/entries/{}", e["id"])).await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("Moved in"), "{page}");
    let (status, page) = h.page(&format!("/entries/{}/checklist", e["id"])).await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("Return keys"), "{page}");

    let done = h.get("/api/v1/entries?state=done").await;
    assert_eq!(done[0]["id"], e["id"], "the API is unfiltered");
    assert_eq!(done[0]["state"], "done", "hidden, not changed");
}
