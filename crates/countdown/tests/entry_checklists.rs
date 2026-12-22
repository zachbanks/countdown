//! A checklist on an entry: apply checklist templates, add, edit and
//! tick items, through the API and the entry's checklist pages.

mod common;

use axum::http::{Method, StatusCode};
use common::Harness;
use serde_json::{Value, json};

async fn template(h: &Harness, name: &str, items: &[&str]) -> i64 {
    let body = json!({ "name": name, "items": items });
    let (status, t) = h.post("/api/v1/checklists/templates", body).await;
    assert_eq!(status, StatusCode::CREATED, "{t}");
    t["id"].as_i64().unwrap()
}

async fn apply(h: &Harness, entry: &Value, template_id: i64) -> Value {
    let path = format!("/api/v1/entries/{}/checklist/apply", entry["id"]);
    let (status, list) = h.post(&path, json!({ "template_id": template_id })).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    list
}

fn texts(list: &Value) -> Vec<String> {
    let items = list["items"].as_array().unwrap();
    items
        .iter()
        .map(|i| i["text"].as_str().unwrap().to_string())
        .collect()
}

async fn tick(h: &Harness, entry: &Value, item: &Value, done: bool) -> Value {
    let path = format!(
        "/api/v1/entries/{}/checklist/items/{}",
        entry["id"], item["id"]
    );
    let (status, list) = h.patch(&path, json!({ "done": done })).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    list
}

#[tokio::test]
async fn applying_templates_copies_their_items_without_repeats() {
    let h = Harness::new();
    let trip = h.add("Flight to Denver 7/20/2026").await;
    let travel = template(&h, "Travel", &["Passport", "Charger"]).await;
    let pets = template(&h, "Pets", &["Cat food", "passport"]).await;

    let list = apply(&h, &trip, travel).await;
    assert_eq!(texts(&list), ["Passport", "Charger"]);
    assert_eq!(list["items"][0]["template"], "Travel");
    assert_eq!(list["due_date"], "2026-07-20");
    let list = apply(&h, &trip, pets).await;
    assert_eq!(texts(&list), ["Passport", "Charger", "Cat food"]);
    assert_eq!(texts(&apply(&h, &trip, travel).await).len(), 3);

    // A copy: later changes to the template leave the checklist alone.
    let t = format!("/api/v1/checklists/templates/{travel}");
    h.patch(&t, json!({ "items": ["Sunscreen"] })).await;
    h.call(Method::DELETE, &t, None).await;
    let list = h
        .get(&format!("/api/v1/entries/{}/checklist", trip["id"]))
        .await;
    assert_eq!(texts(&list), ["Passport", "Charger", "Cat food"]);
    assert_eq!(list["items"][0]["template"], Value::Null);

    let entry = h.get(&format!("/api/v1/entries/{}", trip["id"])).await;
    let summary = json!({ "total": 3, "done": 0, "complete": false, "due_date": "2026-07-20" });
    assert_eq!(entry["checklist"], summary);
}

#[tokio::test]
async fn an_entry_without_items_has_no_checklist() {
    let h = Harness::new();
    let e = h.add("Dentist 7/15/2026").await;
    assert_eq!(e["checklist"], Value::Null);
    let path = format!("/api/v1/entries/{}/checklist", e["id"]);
    let (status, body) = h.call(Method::GET, &path, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let empty = template(&h, "Empty", &[]).await;
    assert_eq!(apply(&h, &e, empty).await["total"], 0);
    assert_eq!(
        h.get(&format!("/api/v1/entries/{}", e["id"])).await["checklist"],
        Value::Null
    );
}

#[tokio::test]
async fn items_are_set_done_or_not_done_never_toggled() {
    let h = Harness::new();
    let trip = h.add("Trip 7/20/2026").await;
    let list = apply(
        &h,
        &trip,
        template(&h, "Travel", &["Passport", "Charger"]).await,
    )
    .await;
    let passport = &list["items"][0];

    let list = tick(&h, &trip, passport, true).await;
    assert_eq!(list["items"][0]["done"], true);
    assert!(list["items"][0]["done_at"].is_string());
    let again = tick(&h, &trip, passport, true).await;
    assert_eq!(
        (again["done"].clone(), again["complete"].clone()),
        (json!(1), json!(false))
    );

    let list = tick(&h, &trip, &list["items"][1], true).await;
    assert_eq!(list["complete"], true);
    let list = tick(&h, &trip, passport, false).await;
    assert_eq!(
        (list["done"].clone(), list["complete"].clone()),
        (json!(1), json!(false))
    );
    assert_eq!(list["items"][0]["done_at"], Value::Null);

    let path = format!(
        "/api/v1/entries/{}/checklist/items/{}",
        trip["id"], passport["id"]
    );
    let (_, list) = h.patch(&path, json!({ "text": " Passports " })).await;
    assert_eq!(texts(&list), ["Passports", "Charger"]);
    let (status, _) = h.patch(&format!("{path}9"), json!({ "done": true })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn put_replaces_the_list_and_kept_items_keep_their_state() {
    let h = Harness::new();
    let trip = h.add("Trip 7/20/2026").await;
    let list = apply(
        &h,
        &trip,
        template(&h, "Travel", &["Passport", "Charger"]).await,
    )
    .await;
    tick(&h, &trip, &list["items"][0], true).await;

    let path = format!("/api/v1/entries/{}/checklist", trip["id"]);
    let items = json!({ "items": [
        { "text": "Snacks" },
        { "id": list["items"][0]["id"], "text": "Passport" },
    ] });
    let (status, list) = h.call(Method::PUT, &path, Some(items)).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(texts(&list), ["Snacks", "Passport"]);
    assert_eq!(list["items"][1]["done"], true);
    assert_eq!(list["done"], 1);

    let too_many: Vec<Value> = (0..101)
        .map(|n| json!({ "text": format!("Item {n}") }))
        .collect();
    let (status, body) = h
        .call(Method::PUT, &path, Some(json!({ "items": too_many })))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (status, body) = h
        .post(&format!("{path}/apply"), json!({ "template_id": 99 }))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}

#[tokio::test]
async fn moving_the_date_moves_the_checklist_due_date() {
    let h = Harness::new();
    let trip = h.add("Trip 7/20/2026").await;
    apply(&h, &trip, template(&h, "Travel", &["Passport"]).await).await;
    let path = format!("/api/v1/entries/{}", trip["id"]);
    let (status, e) = h.patch(&path, json!({ "date": "7/22/2026" })).await;
    assert_eq!(status, StatusCode::OK, "{e}");
    assert_eq!(e["checklist"]["due_date"], "2026-07-22");
}

#[tokio::test]
async fn the_checklist_page_applies_adds_ticks_and_edits() {
    let h = Harness::new();
    let trip = h.add("Flight to Denver 7/20/2026").await;
    let travel = template(&h, "Travel", &["Passport", "Charger"]).await;
    let page = format!("/entries/{}/checklist", trip["id"]);
    assert!(h.html(&page).await.contains("No items yet"));

    let res = h
        .form(
            &format!("{page}/apply"),
            &[("template_id", &travel.to_string())],
        )
        .await;
    assert_eq!(res.location.as_deref(), Some(page.as_str()));
    let res = h
        .form(&format!("{page}/items"), &[("text", "Book cat sitter")])
        .await;
    assert_eq!(res.location.as_deref(), Some(page.as_str()));
    let list = h.get(&format!("/api/v1{page}")).await;
    assert_eq!(texts(&list), ["Passport", "Charger", "Book cat sitter"]);

    let item = format!("{page}/items/{}", list["items"][0]["id"]);
    h.form(&item, &[("done", "1")]).await;
    h.form(&item, &[("done", "1")]).await;
    let html = h.html(&page).await;
    assert!(html.contains("1 of 3 done"), "{html}");
    assert!(html.contains("Flight to Denver"));

    assert!(
        h.html(&format!("{page}/edit"))
            .await
            .contains("Passport\nCharger\nBook cat sitter")
    );
    let res = h.form(&page, &[("items", "Passport\nSnacks")]).await;
    assert_eq!(res.location.as_deref(), Some(page.as_str()));
    let list = h.get(&format!("/api/v1{page}")).await;
    assert_eq!(texts(&list), ["Passport", "Snacks"]);
    assert_eq!(list["items"][0]["done"], true);

    let long = "x".repeat(201);
    let res = h
        .form(&format!("{page}/items"), &[("text", long.as_str())])
        .await;
    assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(res.body.contains("at most 200 characters"), "{}", res.body);
}

#[tokio::test]
async fn the_entry_page_and_card_show_the_count() {
    let h = Harness::new();
    let trip = h.add("Flight to Denver 7/20/2026").await;
    let list = apply(
        &h,
        &trip,
        template(&h, "Travel", &["Passport", "Charger"]).await,
    )
    .await;
    tick(&h, &trip, &list["items"][0], true).await;

    let entry = h.html(&format!("/entries/{}", trip["id"])).await;
    assert!(entry.contains("1 of 2 done"), "{entry}");
    assert!(entry.contains(&format!("href=\"/entries/{}/checklist\"", trip["id"])));
    let board = h.html("/").await;
    assert!(board.contains("1/2"), "{board}");

    let plain = h.add("Dentist 7/15/2026").await;
    assert!(
        h.html(&format!("/entries/{}", plain["id"]))
            .await
            .contains("Add a Checklist")
    );
}

#[tokio::test]
async fn entry_actions_still_work_and_trash_keeps_the_checklist() {
    let h = Harness::new();
    let trip = h.add("Trip 7/20/2026").await;
    apply(&h, &trip, template(&h, "Travel", &["Passport"]).await).await;
    let path = format!("/entries/{}", trip["id"]);
    for action in ["archive", "restore", "trash", "restore"] {
        let res = h.form(&format!("{path}/{action}"), &[]).await;
        assert_eq!(res.status, StatusCode::SEE_OTHER, "{action}");
    }
    let list = h.get(&format!("/api/v1{path}/checklist")).await;
    assert_eq!(texts(&list), ["Passport"]);
}
