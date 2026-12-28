//! The list pages: Countdowns (with quick add, undo and card order),
//! Trash, and the command bar's entry list.

use super::cards::{
    card, cards, grouped_cards, guide, preview as preview_line, preview_hint,
    quick_add as quick_add_form,
};
use super::due::today_banner;
use super::layout::{error_line, page, title_case};
use super::{AppState, WebError, WebResult, rerender};
use crate::app::{App, AppResult, CardSort, DueChecklist, EntryInput};
use crate::model::EntryState;
use crate::view::EntryView;
use axum::Json;
use axum::extract::{Form, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use maud::{Markup, html};
use serde::{Deserialize, Serialize};

/// How often an open Countdowns page reloads its cards, so countdowns
/// and alert chips stay current.
const REFRESH: &str = "every 60s";

#[derive(Deserialize)]
pub struct ListQuery {
    /// An entry just trashed or archived: offer to undo it.
    undone: Option<i64>,
    /// `1` shows past countdowns; they are hidden by default.
    past: Option<String>,
}

impl ListQuery {
    fn show_past(&self) -> bool {
        self.past.as_deref() == Some("1")
    }
}

#[derive(Deserialize)]
pub struct LineForm {
    #[serde(default)]
    line: String,
}

/// Active and Done cards, in the chosen sort. Past cards (dated before
/// today, home zone) are left out unless `show_past`.
struct Lists {
    active: Vec<EntryView>,
    done: Vec<EntryView>,
    show_past: bool,
    /// How many cards are past, shown or not.
    past: usize,
    sort: CardSort,
    /// The clock banner, for the full page.
    clock: Markup,
    /// Checklists due today, for the Today banner.
    due: Vec<DueChecklist>,
}

impl Lists {
    fn load(app: &App, show_past: bool) -> AppResult<Lists> {
        let now = app.now();
        let mut active = app.entries(EntryState::Active)?;
        let mut done = app.entries(EntryState::Done)?;
        let next = super::clock::soonest(&active, now);
        let clock = super::clock::banner(now, app.home_zone()?, next, app.clock_12h()?);
        let past = active
            .iter()
            .chain(&done)
            .filter(|e| e.countdown.past)
            .count();
        if !show_past {
            active.retain(|e| !e.countdown.past);
            done.retain(|e| !e.countdown.past);
        }
        Ok(Lists {
            clock,
            active,
            done,
            show_past,
            past,
            sort: app.card_sort()?,
            due: app.checklists_due(None, None)?,
        })
    }

    fn markup(&self) -> Markup {
        html! {
            @if self.active.is_empty() {
                div.empty {
                    @if self.past > 0 && !self.show_past {
                        p { "Every countdown is past." }
                    } @else {
                        p { "Nothing counting down yet." }
                    }
                    p.help { "Type a name and a date in New Countdown, or press N." }
                }
            }
            (grouped_cards(&self.active, self.sort == CardSort::Custom))
            @if !self.done.is_empty() {
                h2.section-label { "Done" }
                (cards(&self.done, false))
            }
            @if self.past > 0 {
                p.past-toggle {
                    @if self.show_past {
                        a.button.plain href="/" { "Hide Past" }
                    } @else {
                        a.button.plain href="/?past=1" { "Show Past (" (self.past) ")" }
                    }
                }
            }
        }
    }

    /// Where the periodic refresh loads the cards from.
    fn refresh_url(&self) -> &'static str {
        if self.show_past {
            "/cards?past=1"
        } else {
            "/cards"
        }
    }
}

/// The sort buttons: Soonest, Latest, Custom.
fn sort_control(current: CardSort) -> Markup {
    let label = |sort: CardSort| match sort {
        CardSort::Soonest => ("Soonest", "Soonest First"),
        CardSort::Latest => ("Latest", "Latest First"),
        CardSort::Custom => ("Custom", "Your Order: Drag Cards to Reorder"),
    };
    html! {
        form.segmented method="post" action="/cards/sort" aria-label="Sort" {
            span.section-label { "Sort" }
            @for sort in CardSort::ALL {
                @let (text, title) = label(sort);
                button type="submit" aria-pressed=(sort == current) name="sort"
                    value=(sort.as_str()) title=(title) { (text) }
            }
        }
    }
}

pub async fn countdowns(State(app): State<AppState>, Query(q): Query<ListQuery>) -> WebResult {
    let undo = q.undone.map(|id| app.entry(id)).transpose()?;
    Ok(countdowns_page(
        &Lists::load(&app, q.show_past())?,
        undo.as_ref(),
        "",
        None,
    ))
}

/// Just the cards, for the periodic htmx refresh.
pub async fn card_lists(State(app): State<AppState>, Query(q): Query<ListQuery>) -> WebResult {
    let lists = Lists::load(&app, q.show_past())?;
    Ok(html! { (lists.markup()) (today_banner(&lists.due, true)) })
}

fn countdowns_page(
    lists: &Lists,
    undo: Option<&EntryView>,
    line: &str,
    error: Option<&str>,
) -> Markup {
    page(
        "Countdowns",
        "/",
        html! {
            (lists.clock)
            (today_banner(&lists.due, false))
            div.board {
                aside.side {
                    h2.section-label { "New Countdown" kbd.hint-key { "N" } }
                    (quick_add_form(line, error))
                    (guide())
                }
                section.list {
                    @if let Some(entry) = undo { (undo_bar(entry)) }
                    div.list-head {
                        h1 { "Countdowns" span.total { (lists.active.len()) } }
                        (sort_control(lists.sort))
                    }
                    div #card-lists hx-get=(lists.refresh_url()) hx-trigger=(REFRESH) { (lists.markup()) }
                }
            }
        },
    )
}

/// "“Dentist” moved to Trash. [Undo]" after a delete or archive.
fn undo_bar(entry: &EntryView) -> Markup {
    let moved = match entry.state {
        EntryState::Trashed => "moved to Trash",
        EntryState::Archived => "archived",
        _ => return html! {},
    };
    html! {
        div.row.undo role="status" {
            span { "“" (entry.title) "” " (moved) "." }
            form #undo method="post" action={ "/entries/" (entry.id) "/restore" } {
                button.plain.small type="submit" { "Undo" kbd { "U" } }
            }
        }
    }
}

/// Quick add: back to the list, or the list again with the error and
/// the line as typed.
pub async fn quick_add(State(app): State<AppState>, Form(form): Form<LineForm>) -> Response {
    let input = EntryInput {
        line: Some(form.line.clone()),
        ..EntryInput::default()
    };
    match app.create_entry(input) {
        Ok(_) => Redirect::to("/").into_response(),
        Err(err) => rerender(err, |message| {
            Ok(countdowns_page(
                &Lists::load(&app, false)?,
                None,
                &form.line,
                Some(message),
            ))
        }),
    }
}

/// The live preview under the quick-add field (an htmx fragment). A
/// line without a title or date yet gets a hint, not an error.
pub async fn preview(State(app): State<AppState>, Query(form): Query<LineForm>) -> Markup {
    if form.line.trim().is_empty() {
        return html! {};
    }
    match app.preview_line(&form.line) {
        Ok(parsed) => preview_line(&parsed),
        Err(err) if err.incomplete => preview_hint(),
        Err(err) => error_line(Some(&err.message)),
    }
}

#[derive(Deserialize)]
pub struct OrderForm {
    #[serde(default)]
    ids: String,
}

/// Saves the card order after a drag.
pub async fn set_order(State(app): State<AppState>, Form(form): Form<OrderForm>) -> Response {
    match app.set_card_order(&form.ids) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => WebError::from(err).into_response(),
    }
}

#[derive(Deserialize)]
pub struct SortForm {
    #[serde(default)]
    sort: String,
}

/// Chooses how the cards are sorted; the custom order is kept.
pub async fn set_sort(State(app): State<AppState>, Form(form): Form<SortForm>) -> Response {
    match form.sort.parse().and_then(|sort| app.set_card_sort(sort)) {
        Ok(()) => Redirect::to("/").into_response(),
        Err(err) => WebError::from(err).into_response(),
    }
}

/// One command-bar row for an entry.
#[derive(Serialize)]
pub struct PaletteItem {
    title: String,
    url: String,
    /// "42 Days · Tuesday, December 1, 2026".
    when: String,
}

/// The active entries, for the command bar.
pub async fn palette(State(app): State<AppState>) -> Result<Json<Vec<PaletteItem>>, WebError> {
    let items = app
        .entries(EntryState::Active)?
        .into_iter()
        .map(|e| PaletteItem {
            when: format!("{} · {}", title_case(&e.countdown.text()), e.target.when),
            url: format!("/entries/{}", e.id),
            title: e.title,
        })
        .collect();
    Ok(Json(items))
}

/// Trash (kept 30 days) and the archive.
/// Deletes everything in Trash for good, then shows the empty Trash.
pub async fn empty_trash(State(app): State<AppState>) -> Result<Redirect, WebError> {
    app.empty_trash()?;
    Ok(Redirect::to("/trash"))
}

/// A trashed card with Restore and Delete under it.
fn trash_card(entry: &EntryView) -> Markup {
    let path = format!("/entries/{}", entry.id);
    html! {
        div.trash-item {
            (card(entry))
            div.trash-actions {
                form method="post" action={ (path) "/restore" } {
                    button.secondary type="submit" { "Restore" }
                }
                form method="post" action={ (path) "/delete" }
                    data-confirm={ "Delete \"" (entry.title) "\" for good? This can't be undone." } {
                    button.danger type="submit" { "Delete" }
                }
            }
        }
    }
}

pub async fn trash(State(app): State<AppState>) -> WebResult {
    let trashed = app.entries(EntryState::Trashed)?;
    let archived = app.entries(EntryState::Archived)?;
    Ok(page(
        "Trash",
        "/trash",
        html! {
            div.list-head {
                h1 { "Trash" }
                @if !trashed.is_empty() {
                    form method="post" action="/trash/empty" hx-boost="false"
                        data-confirm={ "Delete all " (trashed.len()) " for good? This can't be undone." } {
                        button.danger type="submit" { "Empty Trash" }
                    }
                }
            }
            p.help { "Deleted entries are kept for 30 days." }
            @if trashed.is_empty() { p.help { "Trash is empty." } }
            div.cards { @for entry in &trashed { (trash_card(entry)) } }
            @if !archived.is_empty() {
                h2.section-label { "Archived" }
                (cards(&archived, false))
            }
        },
    ))
}
