//! Checklists drawn as an aircraft checklist card: numbered lines of
//! challenge and response, one black bar per checklist template.

mod common;

use axum::http::StatusCode;
use common::Harness;
use serde_json::{Value, json};

/// A checklist template made of `items`; answers its id.
async fn template(h: &Harness, name: &str, items: &[&str]) -> Value {
    let (status, body) = h
        .post(
            "/api/v1/checklists/templates",
            json!({ "name": name, "items": items }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    body["id"].clone()
}

/// Applies template `id` to `entry`.
async fn apply(h: &Harness, entry: &Value, id: Value) {
    let path = format!("/api/v1/entries/{}/checklist/apply", entry["id"]);
    let (status, body) = h.post(&path, json!({ "template_id": id })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// How often `needle` is in `html`.
fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

#[tokio::test]
async fn an_entry_card_has_a_bar_per_template_and_numbers_run_through() {
    let h = Harness::new();
    let trip = h.add("Flight to Denver 7/20/2026").await;
    let page = format!("/entries/{}/checklist", trip["id"]);
    let travel = template(&h, "Travel", &["Passport", "Phone: Charged"]).await;
    apply(&h, &trip, travel).await;
    let pets = template(&h, "Pet Care", &["Cat sitter"]).await;
    apply(&h, &trip, pets).await;
    h.form(&format!("{page}/items"), &[("text", "Snacks")])
        .await;

    let html = h.html(&page).await;
    for bar in ["Travel", "Pet Care", "Added Items"] {
        assert!(
            html.contains(&format!("<h2 class=\"card-bar\">{bar}</h2>")),
            "{bar}: {html}"
        );
    }
    for n in 1..=4 {
        assert!(
            html.contains(&format!("<span class=\"step\">{n}</span>")),
            "{n}: {html}"
        );
    }
    assert!(html.contains("<span class=\"challenge\">Phone</span>"));
    assert!(html.contains("<span class=\"response\">Charged</span>"));
    assert_eq!(count(&html, "<span class=\"response\">Check</span>"), 3);
}

#[tokio::test]
async fn the_stamp_shows_only_when_every_item_is_done() {
    let h = Harness::new();
    let trip = h.add("Trip 7/20/2026").await;
    let page = format!("/entries/{}/checklist", trip["id"]);
    assert!(!h.html(&page).await.contains("Checklist Complete"));
    h.form(&format!("{page}/items"), &[("text", "Passport")])
        .await;
    let html = h.html(&page).await;
    assert!(!html.contains("Checklist Complete"), "{html}");
    assert!(html.contains("<h2 class=\"card-bar\">Items</h2>"), "{html}");

    let list = h.get(&format!("/api/v1{page}")).await;
    let item = format!("{page}/items/{}", list["items"][0]["id"]);
    h.form(&item, &[("done", "1")]).await;
    let html = h.html(&page).await;
    assert!(html.contains("Checklist Complete"), "{html}");
    assert!(html.contains("aria-pressed=\"true\""), "{html}");
}

#[tokio::test]
async fn ticking_keeps_the_scroll_position() {
    let h = Harness::new();
    let trip = h.add("Trip 7/20/2026").await;
    let page = format!("/entries/{}/checklist", trip["id"]);
    h.form(&format!("{page}/items"), &[("text", "Passport")])
        .await;
    let html = h.html(&page).await;
    assert!(
        html.contains("hx-swap=\"innerHTML show:none\""),
        "a boosted form scrolls to the top without it: {html}"
    );
}

#[tokio::test]
async fn a_template_is_a_blank_card_with_its_revision_date() {
    let h = Harness::new();
    let id = template(&h, "Travel", &["Passport", "Doors: Locked"]).await;
    let html = h.html(&format!("/checklists/templates/{id}")).await;
    assert!(html.contains("Rev. 8 Jul 2026"), "{html}");
    assert!(html.contains("<span class=\"response\">Locked</span>"));
    assert!(!html.contains("aria-pressed"), "a template has no ticks");

    let tab = h.html("/checklists").await;
    assert!(tab.contains("Passport"), "the tab previews items: {tab}");
}

#[tokio::test]
async fn long_lists_are_cut_in_previews() {
    let h = Harness::new();
    let trip = h.add("Trip 7/20/2026").await;
    let items = ["One", "Two", "Three", "Four", "Five", "Six", "Seven"];
    let id = template(&h, "Long", &items).await;
    apply(&h, &trip, id).await;
    let entry = h.html(&format!("/entries/{}", trip["id"])).await;
    assert!(entry.contains("Five") && !entry.contains("Six"), "{entry}");
    assert!(entry.contains("2 more"), "{entry}");
    let tab = h.html("/checklists").await;
    assert!(tab.contains("Five") && !tab.contains("Six"), "{tab}");
    assert!(tab.contains("2 more"), "{tab}");
}
