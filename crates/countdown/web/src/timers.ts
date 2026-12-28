/** The live timers: countdown timers and the clock banner. */
import { $, $$ } from "./dom.ts";
import { dayAndWeek, hoursLeftText, timerTexts, utcOffset } from "./format.ts";

let timers: ReturnType<typeof setInterval> | undefined;
let clockTimer: ReturnType<typeof setTimeout> | undefined;

/**
 * Ticks every timer on the page (days, hours, minutes, seconds): the
 * entry page's, and detailed countdown cards. Card timers stop at zero;
 * the next board refresh shows the card's plain countdown.
 */
export function startTimers(): void {
  clearInterval(timers);
  const all = $$(".timer[data-target]");
  if (!all.length) return;
  const tick = (): void => all.forEach(renderTimer);
  tick();
  timers = setInterval(tick, 1000);
}

function renderTimer(timer: HTMLElement): void {
  const left = Math.round((Date.parse(timer.dataset["target"] ?? "") - Date.now()) / 1000);
  const diff = timer.hasAttribute("data-stop-at-zero") ? Math.max(0, left) : left;
  timer.classList.toggle("past", diff < 0);
  const blocks = $$(".block .num", timer);
  timerTexts(diff).forEach((text, i) => {
    const block = blocks[i];
    if (block) block.textContent = text;
  });
}

/** Ticks the clock banner, waking just after each whole second. */
export function startClock(): void {
  clearTimeout(clockTimer);
  const clock = $(".clock[data-zone]");
  if (!clock) return;
  const tick = (): void => {
    if (!document.body.contains(clock)) return;
    renderClock(clock);
    clockTimer = setTimeout(tick, 1000 - (Date.now() % 1000) + 15);
  };
  tick();
}

type Parts = Partial<Record<Intl.DateTimeFormatPartTypes, string>>;

function zoneParts(zone: string, now: Date, twelveHour: boolean): Parts {
  const format = new Intl.DateTimeFormat("en-US", {
    timeZone: zone,
    hourCycle: twelveHour ? "h12" : "h23",
    year: "numeric",
    month: "numeric",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    timeZoneName: "short",
  });
  return Object.fromEntries(format.formatToParts(now).map((p) => [p.type, p.value]));
}

function zoneOffset(zone: string, now: Date): string | undefined {
  return new Intl.DateTimeFormat("en-US", { timeZone: zone, timeZoneName: "longOffset" })
    .formatToParts(now)
    .find((p) => p.type === "timeZoneName")?.value;
}

function renderClock(clock: HTMLElement): void {
  const zone = clock.dataset["zone"] ?? "UTC";
  const twelveHour = clock.dataset["hours"] === "12";
  const now = new Date();
  const parts = zoneParts(zone, now, twelveHour);
  const set = (selector: string, text: string): void => {
    const el = $(selector, clock);
    if (el) el.textContent = text;
  };
  const hour = twelveHour ? String(Number(parts.hour)) : (parts.hour ?? "");
  set(".clock-hm", `${hour}:${parts.minute ?? ""}`);
  set(".clock-sec", `:${parts.second ?? ""}`);
  set(".clock-ampm", twelveHour ? (parts.dayPeriod ?? "") : "");
  set(".clock-date", new Intl.DateTimeFormat("en-US", { timeZone: zone, dateStyle: "full" }).format(now));
  set(".clock-abbr", parts.timeZoneName ?? "");
  set(".clock-offset", utcOffset(zoneOffset(zone, now)));
  set(".clock-zulu", `${now.toISOString().slice(11, 19)}Z`);
  const { day, week } = dayAndWeek(Number(parts.year), Number(parts.month), Number(parts.day));
  set(".clock-doy", `Day ${day}`);
  set(".clock-week", `Week ${week}`);
  clock.classList.toggle("h12", twelveHour);
  const next = $(".clock-next[data-target]", clock);
  if (next) {
    const left = (Date.parse(next.dataset["target"] ?? "") - now.getTime()) / 1000;
    set(".clock-next-left", hoursLeftText(left));
  }
}
