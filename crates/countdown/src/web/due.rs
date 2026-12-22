//! Checklists due on the date: the Today banner on Countdowns and the
//! Due Today and Coming Up lists on the Checklists tab.

use super::entry_checklist::count_text;
use crate::app::DueChecklist;
use maud::{Markup, html};

/// The Today banner. Empty (and hidden) when nothing is due. With
/// `oob` it rides along with the card refresh and replaces itself.
pub fn today_banner(due: &[DueChecklist], oob: bool) -> Markup {
    html! {
        section #today .today-banner hx-swap-oob=[oob.then_some("true")] aria-label="Checklists Due Today" {
            @if !due.is_empty() {
                span.section-label { "Today" }
                (due_list(due))
            }
        }
    }
}

/// One line per due checklist: title and count, linked to its page.
pub fn due_list(due: &[DueChecklist]) -> Markup {
    html! {
        ul.due-checklists {
            @for d in due {
                li.complete[d.checklist.complete] {
                    a href={ "/entries/" (d.checklist.entry_id) "/checklist" } {
                        span.title { (d.title) }
                        span.count { (count_text(&d.checklist)) }
                    }
                }
            }
        }
    }
}
