# Plan: Countdown as an iPhone app

Status: plan. Nothing here gets built until checklists (see
`docs/checklists-spec.md`) are done and Zach picks an option.

## What exists today

- The app is a Rust server on the homelab, reachable only on the tailnet
  at `countdown.anteater-loggerhead.ts.net`.
- Pages are server-rendered (maud + htmx). Every screen has its own URL.
  There is no web manifest and no service worker. The page has
  `viewport-fit=cover` and an Apple touch icon.
- Web pages need no login (the tailnet is the boundary). `/api/v1` needs a
  bearer token.
- Push alerts already reach the iPhone through Home Assistant and
  Pushover. A tap opens the entry page in Safari.

So an iPhone app does not add reminders I lack. It adds: an app icon that
opens straight into the app, notifications that open the right screen in
the app, ticking items from a notification, and (in the native option)
offline viewing, widgets and Shortcuts.

## Options

### A. Capacitor shell over the live site (recommended first)

The same pattern as Homebox Go's `native/` folder.

- A `native/` folder holds a Capacitor iOS project. `server.url` points at
  the live tailnet site, read from an env var at build time, so no host
  name is committed.
- The app shows the same pages. Every web deploy reaches the app with no
  reinstall. Same origin, so no CORS and no token in the app for pages.
- Native features come from plugins, reached from TypeScript through
  `Capacitor.Plugins.*` in one adapter module, with the browser code as
  the fallback. The web bundle gets no Capacitor import.
- Cost: small. Roughly the size of the Homebox Go shell: a few PRs.
- Limits:
  - It needs the tailnet. With Tailscale off, the app shows an error page.
    There is no service worker, so no offline cold start.
  - The UI is the web UI inside WKWebView. It feels like the site, not
    like a native app, unless we polish it (a `native-shell` class for
    system font and touch rules).
  - A free Apple ID build expires after 7 days. The paid program gives
    1-year builds and TestFlight.

### B. Native SwiftUI client on `/api/v1`

- A Swift app that talks only to the JSON API with the token in the
  Keychain.
- Gains: real native feel, offline cache (SwiftData) of entries and
  checklists, WidgetKit ("Today's checklist" on the home screen), App
  Intents for Siri and Shortcuts, interactive notifications that tick an
  item in the background, Live Activities for a timed event.
- Cost: large. A second UI to build and keep in step with every feature.
  The API also needs parity first: groups, card order, notification
  settings and appearance are page-only today.

### C. Home-screen web app (PWA) with Web Push

- Add a manifest and a service worker; iOS 16.4+ allows Web Push for a
  home-screen web app.
- Cheapest, but it duplicates HA and Pushover pushes, needs VAPID keys and
  a push subscription store, and offline needs the service worker anyway.
  It gives no native features. Not recommended.

### Recommendation

Build **A** first. It reuses every screen, ships in days, and checklist
URLs make deep links trivial. Add local notifications in the shell (below).
Move to **B** only if a real need appears that A cannot meet: offline
checklists away from the tailnet, a home-screen widget, or Siri. The API
work done now keeps B open.

## Checklist reminders on the iPhone

Server pushes (HA, Pushover) keep working in every option. Native
reminders are an extra, for interactive notifications and for reminders
that fire with no network.

1. On launch and on each return to the foreground, the app calls
   `GET /api/v1/checklists/due?days=31` (option B) or reads the same data
   from a page endpoint (option A; see "Token" below).
2. It schedules one local notification (`UNNotificationRequest`) per
   pending alert time of each due checklist, with the text
   "Flight to Denver: 0 of 6 done". iOS keeps at most 64 pending local
   notifications, so it schedules the soonest 64 and replaces them on each
   refresh.
3. A notification category gives two actions: **Open Checklist** (opens
   `/entries/{id}/checklist` in the app) and, in option B, **Mark All
   Done**.
4. Background App Refresh (`BGAppRefreshTask`) refreshes the schedule when
   iOS allows it. It is best effort, so the foreground refresh stays the
   main path.
5. Double alerts: when the app schedules a reminder, the server push for
   the same alert also arrives. Later, add a third channel, `app`, that the
   server does not send but the app schedules. Until then, the user picks
   channels per entry as today.

Token in option A: the pages need no token, but `/api/v1` does. Two ways:

- Store the API token in the Keychain through a native plugin and call
  `/api/v1` from the adapter. (Recommended: one API for all clients.)
- Or add a token-free JSON page route for the due list. Simpler, but a
  second contract to keep.

## What the current design does to make this easier

- **One URL per screen.** A notification or widget link maps one to one to
  a page: `countdown://entries/5/checklist` opens
  `{server.url}/entries/5/checklist`. No client-side router to rebuild.
- **API parity for checklists**, in the same PR as each web screen. Option
  B needs nothing new for checklists.
- **Idempotent writes.** Items are set to done or not done, never
  toggled. An offline phone can replay queued changes safely.
- **Stable ids and timestamps.** Items have ids and `done_at`; entries have
  `updated_at`. A client can cache and merge.
- **Server-side date logic.** The due feed returns due dates and alert
  times already worked out in the home zone. No client re-implements
  repeats, zones or the alert time.
- **No required JavaScript.** Pages work in any web view as they are.

## Steps (later, one PR each)

1. Shell: `native/` with Capacitor iOS, `server.url` from an env var, app
   icon from `icon.svg`, a run-on-device script. On-device checklist in
   `native/README.md`.
2. Adapter seam in `web/src` (`isNative()`, a `native-shell` class), no
   behavior change.
3. Local notifications: Keychain token plugin, due-feed fetch, schedule,
   Open Checklist action.
4. Optional: polish for the shell (safe areas, system font, tap targets).

Go/no-go for option A needs a real phone: does the app open fast on the
tailnet, and does a notification open the checklist page in the app.
