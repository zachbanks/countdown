# Spec: Checklists

Status: plan. No code yet. Tracked in #30.

## Problem Statement

Zach's request:

> "I want to add a feature called checklists. I can create checklist
> templates and checklists. Then I can apply them to a countdown date. On
> the date, the app presents the checklist to make sure I have done all the
> items, so I don't forget important things on the date."

Today a countdown tells me *when* a date arrives. It does not tell me
*what I must do* on that date. A flight needs a passport, a charger and a
pet sitter. A recall appointment needs the insurance card. I keep these
lists in my head or in another app, and I forget items.

## Solution

A countdown entry can carry a **checklist**. On the date, the app puts that
checklist in front of me and shows how many items are done.

- I make **checklist templates** once ("Travel", "Dentist", "Range day").
- I apply one or more templates to an entry. The app copies the items into
  the entry's checklist. I can also add, change or remove items on that
  entry only.
- On the date, the Countdowns page shows a **Today** banner with each
  checklist that is due and its count ("Flight to Denver · 2 of 6 done").
  The banner links to the checklist page.
- Every push alert for that entry says "Checklist: 2 of 6 done" and opens
  the checklist page, not the entry page.
- I tick items on the checklist page. When all items are ticked, the
  checklist is complete. The card and the banner show a check mark.
- A repeating entry starts each occurrence with a fresh copy of the same
  items, all unticked. The old occurrence keeps its result as history.

### How you use it

1. Once: open Checklists → New Template, type "Travel" and one item per
   line.
2. Per trip: open the flight entry → Checklist → Apply "Travel". Add
   "Book cat sitter" for this trip only.
3. On the day: the 2h push says "Checklist: 0 of 6 done". Tap it. The
   checklist page opens. Tick items as you pack.
4. The banner on Countdowns shows the check mark when all items are done.

## Terms

The app already has **templates** (alert templates: offsets, channels,
color, priority, repeat). Checklists must not reuse that bare word.

| Term | Meaning |
|---|---|
| Checklist template | A named, reusable list of items. Not tied to any entry. |
| Template item | One line of text in a checklist template. |
| Checklist | The items for **one occurrence of one entry**. Made by applying templates, by typing items, or both. |
| Checklist item | One line in a checklist. Has a done time or none. |
| Apply | Copy a template's items onto an entry's current checklist. |
| Due | A checklist is due on the date of its occurrence, in the home zone. |
| Complete | Every item of the checklist has a done time. |

In the UI and docs, always say "checklist template", never just
"template", when the checklist kind is meant.

## User Stories

Checklist templates

1. As the user, I want to create a checklist template with a name and a list
   of items, so that I write a common list once.
2. As the user, I want to type the items one per line in one box, so that
   making a list is as fast as typing a note.
3. As the user, I want to edit a template's name and items, so that I can
   improve the list over time.
4. As the user, I want to delete a template, so that old lists go away.
5. As the user, I want deleting a template to leave the checklists I made
   from it unchanged, so that a cleanup never wipes a trip's list.
6. As the user, I want each template to have its own page at its own URL,
   so that I can open, bookmark and link it directly.
7. As the user, I want template names to be unique (ignoring case), so that
   "Travel" always means one list.

Checklists on an entry

8. As the user, I want to apply a checklist template to an entry, so that
   the entry gets that template's items.
9. As the user, I want to apply more than one template to one entry, so
   that "Travel" and "Pet care" combine for one trip.
10. As the user, I want an item that is already on the checklist (same text,
    ignoring case) skipped when I apply another template, so that combined
    lists have no duplicates.
11. As the user, I want to add, edit, reorder and remove items on one
    entry's checklist only, so that a one-off need does not change the
    template.
12. As the user, I want a later change to a template to leave existing
    checklists unchanged, so that a list I already worked through stays
    true.
13. As the user, I want to make a checklist with no template at all, so that
    a one-off list needs no template.
14. As the user, I want an entry's checklist on its own page at
    `/entries/{id}/checklist`, so that a push or a bookmark opens it
    directly.
15. As the user, I want the entry page to show the checklist with its count,
    so that I see it with the countdown.
16. As the user, I want a card to show a small "2/6" checklist chip, so that
    I see progress on the board.

On the date

17. As the user, I want a Today banner on the Countdowns page that lists
    every checklist due today with its count, so that I see what to do the
    moment I open the app.
18. As the user, I want each banner line to link to that checklist page, so
    that one tap gets me to the items.
19. As the user, I want every push alert for an entry with open checklist
    items to say "Checklist: 2 of 6 done", so that the reminder tells me
    there is work to do.
20. As the user, I want tapping such a push to open the checklist page, so
    that I can tick items at once.
21. As the user, I want the push to say "Checklist done" and open the entry
    when every item is done, so that I am not nagged for finished work.
22. As the user, I want to tick items before the date too, so that I can
    pack early.
23. As the user, I want to untick an item, so that a wrong tap is easy to
    fix.
24. As the user, I want the checklist marked complete when every item is
    ticked, with a check mark on the card and the banner, so that I know I
    am done.
25. As the user, I want a timed entry's checklist to stay in the Today
    banner for the rest of that day after the time passes, so that I can
    still see what I missed.

Repeats and history

26. As the user, I want each new occurrence of a repeating entry to start
    with the same items as the last occurrence, all unticked, so that a
    weekly or yearly date gets a fresh list.
27. As the user, I want the result of a past occurrence kept ("Last time:
    5 of 6 done"), so that I can see what I skipped.
28. As the user, I want a one-time entry that moves to Done to keep its
    checklist and count, so that the result stays visible.
29. As the user, I want a trashed entry's checklist to come back when I
    restore the entry, so that undo is complete.

API and backup

30. As an API client (Raycast, Shortcuts, a future iPhone app), I want
    endpoints for templates, an entry's checklist and the checklists due on
    a date, so that every web feature can also be automated.
31. As an API client, I want to set an item to done or not done (not
    "toggle"), so that a retried or replayed request has the same effect.
32. As the user, I want checklists in the nightly backup and in a restore,
    so that I never lose them.

## Implementation Decisions

Fits the existing design

- The server renders every page with maud. htmx boosts links and forms.
  Every screen has its own URL that loads directly with a full page. No
  screen depends on a client-side fetch to show its content. Forms post and
  redirect back (post/redirect/get), so pages work with JavaScript off.
- No new TypeScript is expected. If a slice needs some (for example a
  keyboard shortcut), it goes in `crates/countdown/web/src` with a
  `node --test` test, and the rebuilt `app.js` ships in the same commit.
- All rules live in the `App` layer. The web pages and `/api/v1` both call
  the same `App` methods, as today.
- The UI reuses the existing panels, chips, section labels and forms. No
  new CSS framework. This is a deliberate exception to the default
  "React + shadcn" bar: the repo is server-rendered and that stays.

Data model and migration

- Two migration steps add four tables: version 6 (the two template
  tables, slice 1) and version 7 (the two checklist tables, slice 2).

  ```sql
  CREATE TABLE checklist_templates (
      id         INTEGER PRIMARY KEY,
      name       TEXT NOT NULL UNIQUE COLLATE NOCASE,
      created_at TEXT NOT NULL,
      updated_at TEXT NOT NULL
  );
  CREATE TABLE checklist_template_items (
      id          INTEGER PRIMARY KEY,
      template_id INTEGER NOT NULL REFERENCES checklist_templates(id) ON DELETE CASCADE,
      position    INTEGER NOT NULL,
      text        TEXT NOT NULL
  );
  CREATE TABLE checklists (
      id         INTEGER PRIMARY KEY,
      entry_id   INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
      occurrence INTEGER NOT NULL,
      due_local  TEXT NOT NULL,   -- the occurrence's wall-clock target
      UNIQUE (entry_id, occurrence)
  );
  CREATE TABLE checklist_items (
      id           INTEGER PRIMARY KEY,
      checklist_id INTEGER NOT NULL REFERENCES checklists(id) ON DELETE CASCADE,
      position     INTEGER NOT NULL,
      text         TEXT NOT NULL,
      done_at      TEXT,          -- UTC; NULL is not done
      template_id  INTEGER REFERENCES checklist_templates(id) ON DELETE SET NULL
  );
  ```

- A checklist belongs to one `(entry, occurrence)`, like alerts do. The
  entry keeps no checklist column.
- `due_local` copies the entry's `current_local` for that occurrence. An
  edit to the entry's date updates it for the current occurrence. "Due
  today" compares the date of `due_local` (read in the home zone, the same
  way as `target_in_home`) with today. So a timed repeating entry that has
  already rolled to next week still shows today's checklist until midnight.
- An entry with no checklist row, or a row with no items, has no
  checklist. The UI shows "Add a checklist" instead.
- Item text: trimmed, 1 to 200 characters, no line breaks. At most 100
  items per template or checklist. Template names: trimmed, 1 to 60
  characters, any characters (unlike alert template names, which are
  quick-add tokens).
- Purge and trash: trashing an entry keeps its checklists. Purging or
  deleting the entry removes them through `ON DELETE CASCADE`.

Applying a template: copy, not link

- Apply copies each template item into the current checklist, appended at
  the end, unticked, with `template_id` set. An item whose text already
  exists in the checklist (ignoring case and outer spaces) is skipped.
- The copy is final. A later edit to the template does not change any
  checklist. Deleting the template only clears `template_id`.
- `template_id` on an item is for display only ("from Travel"). It also
  lets a later "re-apply" add only the missing items. Re-apply is not in
  the first version.

Repeating entries

- When a repeating entry moves to its next occurrence (inside the existing
  `refresh` → `advance_occurrence` path), the app creates the new
  occurrence's checklist as a copy of the previous occurrence's items, all
  unticked, in the same order. Entry-only edits carry forward. Template
  edits do not.
- The previous occurrence's checklist stays as history. The entry page
  shows the last finished one as "Last time: 5 of 6 done".
- A jump over many occurrences (a far-past daily repeat) creates only the
  current occurrence's checklist, copied from the last one that exists.

On the date

- The Today banner sits at the top of the Countdowns page, under the clock.
  It lists every checklist due today, from active and Done entries, not
  from Archived or Trashed ones. Each line: title, "2 of 6 done" or a check
  mark, link to the checklist page. The banner is absent when nothing is
  due. It refreshes with the cards (the existing 60 s `/cards` refresh).
- Push alerts: no new alert type and no new schedule. Every alert of an
  entry whose current checklist has open items changes in two ways:
  the body ends with "Checklist: 2 of 6 done", and `open_url` points at
  `/entries/{id}/checklist`. With every item done, the body ends with
  "Checklist done" and the link stays on the entry. The existing offsets
  (for example Event: 7d, 1d, 2h, 0) already give the right moments.
- Done means every item has `done_at`. Ticking is allowed at any time, not
  only on the date.

Screens and URLs

Every screen below loads directly from its URL with a full page.

| URL | Method | Screen or action |
|---|---|---|
| `/checklists` | GET | Checklists tab: Due Today, Coming Up (next 7 days), and the template list. |
| `/checklists/templates/new` | GET | New template form. |
| `/checklists/templates` | POST | Create a template. Redirects to its page. |
| `/checklists/templates/{id}` | GET | Template page: name, items, Edit and Delete. |
| `/checklists/templates/{id}/edit` | GET | Edit form: name, items (one per line). |
| `/checklists/templates/{id}` | POST | Save the edit. |
| `/checklists/templates/{id}/delete` | POST | Delete (with a confirm). Redirects to `/checklists`. |
| `/entries/{id}/checklist` | GET | The entry's current checklist: items with tick boxes, count, Apply Template, Add Item, Edit. Push links land here. |
| `/entries/{id}/checklist/edit` | GET | Edit the entry's items (one per line, order = line order). |
| `/entries/{id}/checklist` | POST | Save that edit. Kept lines keep their done state. |
| `/entries/{id}/checklist/apply` | POST | `template_id`. Appends that template's items. |
| `/entries/{id}/checklist/items` | POST | `text`. Adds one item. |
| `/entries/{id}/checklist/items/{item}` | POST | `done=1` or `done=0`. Sets the item; never toggles. |

- New tab "Checklists" between Templates and Trash, key G then L.
- The entry page gets a Checklist panel (count, first items, link to the
  full page). The card gets a chip.
- `/entries/{id}/checklist` is a static path segment. It wins over the
  existing `POST /entries/{id}/{action}` route; a test proves that the
  archive, trash and restore actions still work.
- The edit textarea matches kept lines to items by exact text. A changed
  line becomes a new, unticked item.

API (`/api/v1`, bearer token, same error shape)

| Endpoint | Purpose |
|---|---|
| `GET /checklists/templates` | List templates with items. |
| `POST /checklists/templates` | `{name, items: [text]}`. 201. |
| `GET /checklists/templates/{id}` | One template. |
| `PATCH /checklists/templates/{id}` | `{name?, items?}`. `items` replaces the list. |
| `DELETE /checklists/templates/{id}` | 204. |
| `GET /entries/{id}/checklist` | Current checklist: `{id, entry_id, occurrence, due_date, total, done, complete, items: [{id, text, done, done_at, template}]}`. 404 when none. |
| `PUT /entries/{id}/checklist` | `{items: [{id?, text}]}`. Replaces the list; items sent with an `id` keep their done state. |
| `POST /entries/{id}/checklist/apply` | `{template_id}`. Returns the checklist. |
| `PATCH /entries/{id}/checklist/items/{item}` | `{done: bool}` or `{text}`. Idempotent. |
| `GET /checklists/due?date=YYYY-MM-DD&days=N` | Checklists due from `date` (default today, home zone) for `N` days (default 1, max 31). Each: the checklist plus `title`, `web_url`, and the entry's pending alert times. |

- `EntryView` (entry list and entry endpoints) gains
  `checklist: {total, done, complete, due_date} | null`, so the board and
  clients get the count without a second call.
- `GET /checklists/due` selects checklists by due date, so it includes the
  occurrence a timed repeating entry just rolled past today. It does not
  invent future occurrences: those get their checklist when they become
  current.

Backup and restore

- `countdown backup -` copies the whole SQLite file with the online backup
  API. The new tables are in it with no change. Restore stays the
  documented file copy. A test proves a backup holds a checklist.
- The upgrade test downgrades a database to version 5, reopens it, and
  checks that entries and alerts are unchanged and the new tables exist.

## Testing Decisions

- Test through the highest seam: the in-process router with a temp SQLite
  file, the fake clock and the recording senders (`tests/common`). Tests
  call pages and `/api/v1` and check what the user sees: page text, JSON,
  push messages. No tests of private functions or SQL.
- Seams and prior art:
  1. Template CRUD over the API and pages. Prior art: `tests/templates.rs`.
  2. Entry checklist pages and API (apply, dedupe, edit, tick). Prior art:
     `tests/entries.rs`, `tests/pages.rs`.
  3. Push text and link. Prior art: `tests/alerts.rs` (recording sender).
  4. Repeat roll copies the items unticked. Prior art: `tests/repeat.rs`
     (fake clock moves past the date).
  5. Today banner and due feed on the date, including a timed entry after
     its time. Prior art: `tests/ui.rs`, `tests/calendar.rs`.
  6. Migration from version 5 and backup content. Prior art:
     `tests/upgrade.rs`, `tests/backup.rs`.
- No new seam is needed.
- Edge cases to cover: apply to an entry with no checklist yet; apply the
  same template twice; an empty template; deleting a template that a
  checklist used; trash then restore; an entry date edit moves
  `due_local`; the 100-item limit; a home-zone date change at midnight.
- Each PR passes the gate in the deploy skill: `cargo fmt --check`,
  `clippy -D warnings`, the full workspace tests, the size check, lines
  ≤ 120, and the README section updated.

## Open Decisions

Each one changes the design. The spec above assumes the recommendation.

1. **When a template changes later, do applied checklists change?**
   Options: (a) copy at apply time, no later change; (b) live link, the
   checklist follows the template. Recommend (a): a worked list stays
   true, and per-entry edits stay simple.
2. **Where does a repeating entry's next checklist come from?**
   Options: (a) the previous occurrence's items, unticked; (b) the
   templates again, fresh. Recommend (a): entry-only items carry forward.
   Template edits reach the entry only by a manual apply.
3. **How does the app present the checklist on the date?**
   Options: (a) Today banner + checklist page + existing alerts link to it
   and show the count; (b) also a separate checklist push at a fixed time;
   (c) also an end-of-day nag when items are open. Recommend (a) now,
   (c) later. (a) needs no new schedule.
4. **Days-before items in the first version?** Options: (a) later; (b) now,
   as an optional lead per item. Recommend (a): the entry's 1d and 2h
   alerts already carry the checklist, and leads add a scheduling rule.
5. **Can one entry take several templates?** Options: (a) yes, appended,
   duplicate text skipped; (b) one template per entry. Recommend (a).
6. **Naming.** The Templates tab already means alert templates. Options:
   (a) new Checklists tab, with checklist templates inside it
   (`/checklists/templates/...`); (b) rename the old tab to Alert
   Templates and add Checklist Templates beside it. Recommend (a): no
   change to existing URLs.
7. **iPhone app path.** Options: (a) Capacitor shell over the live site;
   (b) native SwiftUI client on the API; (c) PWA with Web Push. Recommend
   (a) first, (b) only if offline, widgets or Siri become real needs. See
   `docs/iphone-plan.md`.

## Out of Scope (first version)

Later extras, in rough order of value:

1. **Days-before items.** An item gets an optional lead ("1d: pack the
   bag"). It shows as due from that day, and the alert at that offset
   names it.
2. **End-of-day nag.** One push at a set time (for example 8 PM) on the
   date when items are still open.
3. **Checklist on alert templates.** An alert template (Event, Renewal)
   names a checklist template, so quick add `#trip` also applies it.
4. **Quick-add token** such as `+travel` to apply a checklist template from
   the quick-add line.
5. **Re-apply** a changed template: add only its missing items.
6. **History page** per occurrence at `/entries/{id}/checklist/{n}`.
7. Checklist items in the calendar feed event description.
8. Raycast and `dcalc` commands for checklists.
9. Item notes, links, or quantities.

## Further Notes

Build order (one PR each, "Part of #30" in each commit body):

1. **Checklist templates.** Migration (template tables), `App`
   operations, API, the Checklists tab with list, new, show, edit and
   delete pages. Upgrade test. Usable alone: I can write my lists.
2. **Checklist on an entry.** Migration (checklist tables), apply with
   dedupe, add, edit, tick, the `/entries/{id}/checklist` page, the entry
   panel, the card chip, `EntryView.checklist`, entry checklist API.
   Trash/restore test. Backup test.
3. **Repeats.** Copy items unticked to the next occurrence; "Last time"
   line on the entry page. Must land before any repeating entry gets a
   checklist in real use.
4. **On the date.** Today banner, Due Today and Coming Up on
   `/checklists`, push body and link change, `GET /checklists/due`.
   This slice delivers the core request; deploy after it.

Slices 1–4 are the first version. Each slice is small enough for one
review. The iPhone work is in `docs/iphone-plan.md` and starts only after
slice 4.

Found while reading the code, not in scope: alert templates have no page
of their own (`/templates/{id}` is POST only). That breaks the "every
detail view has its own URL" rule. Worth a separate small issue.
