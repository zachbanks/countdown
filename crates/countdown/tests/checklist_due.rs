//! On the date: the Today banner, the Checklists tab's due lists, the
//! due feed in the API, and the checklist count in push alerts. The
//! harness clock starts at Wed Jul 8 2026, 10:00 New York.

mod common;

use axum::http::{Method, StatusCode};
use common::{Harness, PUBLIC_URL, utc};
use serde_json::{Value, json};

/// Gives `entry` the items `texts`, ticks the first `ticked`, and
/// returns the checklist.
async fn checklist(h: &Harness, entry: &Value, texts: &[&str], ticked: usize) -> Value {
    let path = format!("/api/v1/entries/{}/checklist", entry["id"]);
    let items: Vec<Value> = texts.iter().map(|t| json!({ "text": t })).collect();
    let (_, mut list) = h
        .call(Method::PUT, &path, Some(json!({ "items": items })))
        .await;
    for item in list["items"]
        .clone()
        .as_array()
        .unwrap()
        .iter()
        .take(ticked)
    {
        let item_path = format!("{path}/items/{}", item["id"]);
        list = h.patch(&item_path, json!({ "done": true })).await.1;
    }
    list
}

/// The Today banner's HTML on `path`, or "" when it is empty.
async fn banner(h: &Harness, path: &str) -> String {
    let html = h.html(path).await;
    let start = html.find("id=\"today\"").expect("the banner's place");
    let end = html[start..]
        .find("</section>")
        .map_or(html.len(), |n| start + n);
    html[start..end].to_string()
}

#[tokio::test]
async fn the_today_banner_lists_checklists_due_today() {
    let h = Harness::new();
    let flight = h.add("Flight 7/8/2026 6pm").await;
    checklist(&h, &flight, &["Passport", "Charger"], 1).await;
    let later = h.add("Dentist 7/9/2026").await;
    checklist(&h, &later, &["Card"], 0).await;
    let archived = h.add("Old trip 7/8/2026 8pm").await;
    checklist(&h, &archived, &["Bag"], 0).await;
    h.form(&format!("/entries/{}/archive", archived["id"]), &[])
        .await;
    h.add("Plain 7/8/2026 7pm").await;

    let today = banner(&h, "/").await;
    assert!(today.contains("Flight"), "{today}");
    assert!(today.contains("1 of 2 done"), "{today}");
    assert!(today.contains(&format!("href=\"/entries/{}/checklist\"", flight["id"])));
    for absent in ["Dentist", "Old trip", "Plain"] {
        assert!(!today.contains(absent), "{absent}: {today}");
    }
    // The 60 s card refresh carries the banner too.
    let cards = h.html("/cards").await;
    assert!(cards.contains("hx-swap-oob"), "{cards}");
    assert!(cards.contains("1 of 2 done"), "{cards}");

    checklist(&h, &flight, &["Passport", "Charger"], 2).await;
    assert!(banner(&h, "/").await.contains("✓"));
}

#[tokio::test]
async fn no_banner_when_nothing_is_due() {
    let h = Harness::new();
    let e = h.add("Dentist 7/9/2026").await;
    checklist(&h, &e, &["Card"], 0).await;
    assert!(!banner(&h, "/").await.contains("due-checklists"));
}

#[tokio::test]
async fn a_timed_repeat_stays_in_the_banner_for_the_rest_of_its_day() {
    let h = Harness::new();
    let call = h.add("Call 7/8/2026 11am *1d").await;
    checklist(&h, &call, &["Notes"], 0).await;

    h.tick_at(utc(2026, 7, 8, 16, 0)).await;
    let entry = h.get(&format!("/api/v1/entries/{}", call["id"])).await;
    assert_eq!(entry["occurrence"], 1, "rolled to tomorrow");
    assert!(banner(&h, "/").await.contains("Call"));
    let due = h.get("/api/v1/checklists/due").await;
    assert_eq!(due[0]["occurrence"], 0);

    h.tick_at(utc(2026, 7, 9, 14, 0)).await;
    let due = h.get("/api/v1/checklists/due").await;
    assert_eq!(
        (due[0]["occurrence"].clone(), due[0]["due_date"].clone()),
        (json!(1), json!("2026-07-09"))
    );
}

#[tokio::test]
async fn the_due_feed_covers_a_range_of_days() {
    let h = Harness::new();
    let flight = h.add("Flight 7/10/2026 6pm @1d").await;
    checklist(&h, &flight, &["Passport"], 0).await;
    let gym = h.add("Gym 7/8/2026 5pm").await;
    checklist(&h, &gym, &["Shoes"], 1).await;

    let today = h.get("/api/v1/checklists/due").await;
    assert_eq!(today.as_array().unwrap().len(), 1);
    assert_eq!(today[0]["title"], "Gym");
    assert_eq!(today[0]["complete"], true);
    assert_eq!(
        today[0]["web_url"],
        format!("{PUBLIC_URL}/entries/{}/checklist", gym["id"])
    );

    let week = h.get("/api/v1/checklists/due?date=2026-07-09&days=7").await;
    assert_eq!(week.as_array().unwrap().len(), 1);
    assert_eq!(week[0]["title"], "Flight");
    assert_eq!(week[0]["items"][0]["text"], "Passport");
    assert_eq!(
        week[0]["alerts"],
        json!(["2026-07-09T22:00:00Z", "2026-07-10T22:00:00Z"])
    );

    for bad in ["days=0", "days=32", "date=July"] {
        let (status, body) = h
            .call(Method::GET, &format!("/api/v1/checklists/due?{bad}"), None)
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {body}");
    }
}

#[tokio::test]
async fn the_checklists_tab_shows_due_today_and_coming_up() {
    let h = Harness::new();
    let gym = h.add("Gym 7/8/2026 5pm").await;
    checklist(&h, &gym, &["Shoes"], 0).await;
    let flight = h.add("Flight 7/12/2026").await;
    checklist(&h, &flight, &["Passport", "Charger"], 1).await;
    let far = h.add("Far off 8/30/2026").await;
    checklist(&h, &far, &["Plan"], 0).await;

    let html = h.html("/checklists").await;
    let (today, rest) = html.split_once("Coming Up").expect("both lists");
    assert!(
        today.contains("Due Today") && today.contains("Gym"),
        "{html}"
    );
    assert!(
        rest.contains("Flight") && rest.contains("1 of 2 done"),
        "{html}"
    );
    assert!(!html.contains("Far off"));
}

#[tokio::test]
async fn alerts_carry_the_count_and_open_the_checklist() {
    let h = Harness::new();
    let flight = h.add("Flight 7/8/2026 6pm @2h").await;
    let id = flight["id"].as_i64().unwrap();
    checklist(&h, &flight, &["Passport", "Charger"], 0).await;

    h.tick_at(utc(2026, 7, 8, 20, 0)).await;
    let sent = h.ha.messages();
    assert!(
        sent[0].body.ends_with("Checklist: 0 of 2 done"),
        "{}",
        sent[0].body
    );
    assert_eq!(
        sent[0].open_url,
        format!("{PUBLIC_URL}/entries/{id}/checklist")
    );

    checklist(&h, &flight, &["Passport", "Charger"], 2).await;
    h.tick_at(utc(2026, 7, 8, 22, 0)).await;
    let sent = h.ha.messages();
    assert!(sent[1].body.ends_with("Checklist done"), "{}", sent[1].body);
    assert_eq!(sent[1].open_url, format!("{PUBLIC_URL}/entries/{id}"));
}

#[tokio::test]
async fn alerts_without_a_checklist_are_unchanged() {
    let h = Harness::new();
    h.add("Call mom 7/8/2026 6pm @0").await;
    h.tick_at(utc(2026, 7, 8, 22, 0)).await;
    assert!(!h.ha.messages()[0].body.contains("Checklist"));
}
