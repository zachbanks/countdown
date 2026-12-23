//! The look of an old aircraft checklist: a laminated paper card with a
//! black bar per section and numbered lines of challenge and response,
//! joined by dot leaders and ticked with a grease pencil. Its CSS is
//! `assets/checklist.css`.

use super::entry_checklist::count_text;
use crate::app::{ChecklistItemView, ChecklistTemplateView, DueChecklist};
use maud::{Markup, html};

/// The response of an item that names none.
const DEFAULT_RESPONSE: &str = "Check";
/// How many items a preview shows before "and N more".
const PREVIEW_ITEMS: usize = 5;

/// Splits "Doors: Locked" into its challenge and response. An item with
/// no ": " (or nothing on one side) is all challenge, answered "Check".
fn challenge_response(text: &str) -> (&str, &str) {
    match text.split_once(": ") {
        Some((challenge, response))
            if !challenge.trim().is_empty() && !response.trim().is_empty() =>
        {
            (challenge.trim(), response.trim())
        }
        _ => (text, DEFAULT_RESPONSE),
    }
}

/// One printed line. `done` is `None` on a card that has no ticks.
fn line(step: usize, text: &str, done: Option<bool>) -> Markup {
    let (challenge, response) = challenge_response(text);
    html! {
        span.step { (step) }
        span.challenge { (challenge) }
        span.leader aria-hidden="true" {}
        span.response { (response) }
        @if let Some(done) = done {
            span.box aria-hidden="true" { @if done { (pencil_tick()) } }
        }
    }
}

/// A tick drawn by hand in grease pencil.
fn pencil_tick() -> Markup {
    html! {
        svg.pencil viewBox="0 0 32 32" focusable="false" {
            path d="M4 17c3 2 5 5 7 10C15 17 21 8 30 2" {}
        }
    }
}

/// A black section bar.
fn bar(title: &str) -> Markup {
    html! { h2.card-bar { (title) } }
}

/// The card: `kind` in small print over the title, then `body`.
pub fn card(kind: &str, title: &str, body: Markup) -> Markup {
    html! {
        section.check-card {
            header.card-head {
                p.card-kind { (kind) }
                h1.card-title { (title) }
            }
            (body)
        }
    }
}

/// An entry's items as lines to tick, one bar per run of items from the
/// same checklist template. `action` is the form URL of the items.
pub fn item_sections(items: &[ChecklistItemView], action: &str) -> Markup {
    let runs: Vec<&[ChecklistItemView]> = items.chunk_by(|a, b| a.template == b.template).collect();
    let plain = if runs.len() > 1 {
        "Added Items"
    } else {
        "Items"
    };
    let mut step = 0;
    html! {
        @for run in runs {
            (bar(run[0].template.as_deref().unwrap_or(plain)))
            ul.card-lines {
                @for item in run {
                    li { (tick_form(item, action, { step += 1; step })) }
                }
            }
        }
    }
}

/// One line as a button that sets the item done or not done.
fn tick_form(item: &ChecklistItemView, action: &str, step: usize) -> Markup {
    html! {
        // A boosted form scrolls to the top of the page; a tick must not.
        form method="post" action={ (action) "/" (item.id) } hx-swap="innerHTML show:none" {
            input type="hidden" name="done" value=(if item.done { "0" } else { "1" });
            // The id lets htmx give the focus back after the swap.
            button.card-line id={ "item-" (item.id) } type="submit" aria-pressed=(item.done) {
                (line(step, &item.text, Some(item.done)))
            }
        }
    }
}

/// The first items of an entry's checklist, not tickable.
pub fn item_preview(items: &[ChecklistItemView]) -> Markup {
    let shown = items.iter().map(|i| (i.text.as_str(), Some(i.done)));
    preview(shown, items.len())
}

/// The first `PREVIEW_ITEMS` of `total` lines, then how many are left.
fn preview<'a>(lines: impl Iterator<Item = (&'a str, Option<bool>)>, total: usize) -> Markup {
    html! {
        ul.card-lines {
            @for (n, (text, done)) in lines.take(PREVIEW_ITEMS).enumerate() {
                li.card-line {
                    (line(n + 1, text, done))
                    @if done == Some(true) { span.sr { "Done" } }
                }
            }
        }
        @if total > PREVIEW_ITEMS { p.card-more { "and " (total - PREVIEW_ITEMS) " more" } }
    }
}

/// Every item of a checklist template: a blank card.
pub fn template_lines(template: &ChecklistTemplateView) -> Markup {
    html! {
        (bar("Items"))
        ul.card-lines {
            @for (n, text) in template.items.iter().enumerate() {
                li.card-line { (line(n + 1, text, None)) }
            }
        }
    }
}

/// A checklist template as a small card that links to its page.
pub fn template_tile(template: &ChecklistTemplateView, href: &str) -> Markup {
    let lines = template.items.iter().map(|i| (i.as_str(), None));
    html! {
        a.check-card.tile href=(href) {
            h3.card-bar { (template.name) }
            @if template.items.is_empty() {
                p.card-more { "No items yet." }
            } @else {
                (preview(lines, template.items.len()))
            }
        }
    }
}

/// Due checklists as a card: one line each, linked to its page, with the
/// count as the response. `dated` prints each one's date.
pub fn due_card(title: &str, due: &[DueChecklist], empty: &str, dated: bool) -> Markup {
    html! {
        section.check-card.due-card {
            (bar(title))
            @if due.is_empty() { p.card-more { (empty) } }
            ul.card-lines {
                @for d in due {
                    li {
                        a.card-line href={ "/entries/" (d.checklist.entry_id) "/checklist" } {
                            @if dated {
                                span.step { (d.checklist.due_date.format("%-d %b")) }
                            }
                            span.challenge { (d.title) }
                            span.leader aria-hidden="true" {}
                            span.response { (count_text(&d.checklist)) }
                        }
                    }
                }
            }
        }
    }
}

/// The rubber stamp on a finished card.
pub fn stamp() -> Markup {
    html! { p.card-stamp { "Checklist Complete" } }
}

#[cfg(test)]
mod tests {
    use super::challenge_response;

    #[test]
    fn a_colon_and_space_splits_the_response() {
        for (text, want) in [
            ("Passport", ("Passport", "Check")),
            ("Doors: Locked", ("Doors", "Locked")),
            ("Leave: Gate: B4", ("Leave", "Gate: B4")),
            ("Be there at 5:30", ("Be there at 5:30", "Check")),
            ("See https://a.test", ("See https://a.test", "Check")),
            ("Doors: ", ("Doors: ", "Check")),
            (": Locked", (": Locked", "Check")),
            ("", ("", "Check")),
        ] {
            assert_eq!(challenge_response(text), want, "{text:?}");
        }
    }
}
