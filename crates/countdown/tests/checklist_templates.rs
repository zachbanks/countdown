//! Checklist templates: named, reusable lists of items, through the API
//! and the Checklists pages.

mod common;

use axum::http::{Method, StatusCode};
use common::Harness;
use serde_json::{Value, json};

async fn create(h: &Harness, body: Value) -> Value {
    let (status, template) = h.post("/api/v1/checklists/templates", body).await;
    assert_eq!(status, StatusCode::CREATED, "{template}");
    template
}

#[tokio::test]
async fn checklist_templates_are_created_listed_edited_and_deleted() {
    let h = Harness::new();
    let travel = create(
        &h,
        json!({ "name": " Travel ", "items": ["Passport", "  ", "Charger", "passport "] }),
    )
    .await;
    // Trimmed; blank lines and repeats (ignoring case) dropped.
    assert_eq!(travel["name"], "Travel");
    assert_eq!(travel["items"], json!(["Passport", "Charger"]));
    create(&h, json!({ "name": "Dentist" })).await;

    let names: Vec<Value> = h
        .get("/api/v1/checklists/templates")
        .await
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].clone())
        .collect();
    assert_eq!(names, [json!("Dentist"), json!("Travel")]);

    let path = format!("/api/v1/checklists/templates/{}", travel["id"]);
    let (status, edited) = h
        .patch(&path, json!({ "items": ["Passport", "Cat sitter"] }))
        .await;
    assert_eq!(status, StatusCode::OK, "{edited}");
    assert_eq!(edited["name"], "Travel");
    assert_eq!(
        h.get(&path).await["items"],
        json!(["Passport", "Cat sitter"])
    );

    let (status, _) = h.call(Method::DELETE, &path, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = h.call(Method::GET, &path, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}

#[tokio::test]
async fn checklist_templates_reject_bad_input() {
    let h = Harness::new();
    create(&h, json!({ "name": "Travel" })).await;
    let long = "x".repeat(201);
    let many: Vec<String> = (0..101).map(|i| format!("Item {i}")).collect();
    let cases = [
        (json!({ "name": "travel" }), StatusCode::CONFLICT),
        (json!({ "name": "  " }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "items": ["A"] }), StatusCode::UNPROCESSABLE_ENTITY),
        (
            json!({ "name": "x".repeat(61) }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            json!({ "name": "Long", "items": [long] }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            json!({ "name": "Many", "items": many }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            json!({ "name": "Odd", "colour": "red" }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ];
    for (body, want) in cases {
        let (status, err) = h.post("/api/v1/checklists/templates", body.clone()).await;
        assert_eq!(status, want, "{body}: {err}");
    }
}

#[tokio::test]
async fn the_checklists_tab_lists_templates_and_each_has_its_own_page() {
    let h = Harness::new();
    let html = h.html("/checklists").await;
    assert!(html.contains("href=\"/checklists\" class=\"on\""), "{html}");
    assert!(
        html.contains("href=\"/checklists/templates/new\""),
        "{html}"
    );

    let res = h
        .form(
            "/checklists/templates",
            &[("name", "Travel"), ("items", "Passport\r\nCharger\r\n")],
        )
        .await;
    assert_eq!(res.status, StatusCode::SEE_OTHER, "{}", res.body);
    let show = res.location.unwrap();
    assert!(show.starts_with("/checklists/templates/"), "{show}");

    let html = h.html(&show).await;
    assert!(html.contains("<h1"), "{html}");
    assert!(html.contains("Travel") && html.contains("Passport") && html.contains("Charger"));
    assert!(
        h.html("/checklists")
            .await
            .contains(&format!("href=\"{show}\""))
    );

    let edit = h.html(&format!("{show}/edit")).await;
    assert!(edit.contains("Passport\nCharger"), "{edit}");
    let res = h
        .form(
            &show,
            &[("name", "Trip"), ("items", "Passport\nCat sitter")],
        )
        .await;
    assert_eq!(res.location.as_deref(), Some(show.as_str()), "{}", res.body);
    let html = h.html(&show).await;
    assert!(html.contains("Trip") && html.contains("Cat sitter") && !html.contains("Charger"));

    let res = h.form(&format!("{show}/delete"), &[]).await;
    assert_eq!(res.location.as_deref(), Some("/checklists"));
    assert_eq!(h.page(&show).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_bad_template_form_comes_back_with_the_error_and_the_text_as_typed() {
    let h = Harness::new();
    let res = h
        .form(
            "/checklists/templates",
            &[("name", ""), ("items", "Keep me")],
        )
        .await;
    assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(res.body.contains("role=\"alert\""), "{}", res.body);
    assert!(res.body.contains("Keep me"), "{}", res.body);
}
