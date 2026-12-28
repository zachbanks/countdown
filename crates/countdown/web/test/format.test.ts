import assert from "node:assert/strict";
import { test } from "node:test";
import {
  hoursLeftText,
  dayAndWeek,
  durationParts,
  score,
  textToIso,
  timerTexts,
  utcOffset,
  withPickedDate,
  shownText,
} from "../src/format.ts";

test("shownText joins the clock face as it reads", () => {
  assert.equal(shownText(["14:32", ":07", ""]), "14:32:07");
  assert.equal(shownText(["2:32", ":07", "PM"]), "2:32:07 PM");
  assert.equal(shownText(["  Sunday, December 6,\n 2026 "]), "Sunday, December 6, 2026");
});

test("durationParts splits seconds into days, hours, minutes, seconds", () => {
  assert.deepEqual(durationParts(0), [0, 0, 0, 0]);
  assert.deepEqual(durationParts(90061), [1, 1, 1, 1]);
  assert.deepEqual(durationParts(-61), [0, 0, 1, 1]);
});

test("timerTexts shows days, then two-digit hours, minutes and seconds", () => {
  assert.deepEqual(timerTexts(7 * 86400), ["7", "00", "00", "00"]);
  assert.deepEqual(timerTexts(6 * 86400 + 14 * 3600 + 5 * 60 + 9), ["6", "14", "05", "09"]);
  assert.deepEqual(timerTexts(0), ["0", "00", "00", "00"]);
});

test("utcOffset turns Intl offsets into UTC labels", () => {
  assert.equal(utcOffset("GMT-04:00"), "UTC−4");
  assert.equal(utcOffset("GMT+05:30"), "UTC+5:30");
  assert.equal(utcOffset("GMT"), "UTC±0");
  assert.equal(utcOffset(undefined), "UTC±0");
});

test("dayAndWeek gives the day of the year and the ISO week", () => {
  assert.deepEqual(dayAndWeek(2026, 12, 6), { day: 340, week: 49 });
  assert.deepEqual(dayAndWeek(2026, 1, 1), { day: 1, week: 1 });
  assert.deepEqual(dayAndWeek(2027, 1, 1), { day: 1, week: 53 });
  assert.deepEqual(dayAndWeek(2028, 12, 31), { day: 366, week: 52 });
});

test("textToIso reads typed dates for the picker", () => {
  assert.equal(textToIso("12/25/2026 9pm"), "2026-12-25");
  assert.equal(textToIso("2026/7/8"), "2026-07-08");
  assert.equal(textToIso("12.25.26"), "2026-12-25");
  assert.equal(textToIso("next fri"), "");
});

test("withPickedDate keeps a typed time", () => {
  assert.equal(withPickedDate("9:30pm PST", "2026-12-25"), "12/25/2026 9:30pm PST");
  assert.equal(withPickedDate("12/1 at 21:30", "2027-01-05"), "1/5/2027 at 21:30");
  assert.equal(withPickedDate("next fri", "2026-12-31"), "12/31/2026");
  assert.equal(withPickedDate("", "2026-12-31"), "12/31/2026");
});

test("score ranks prefix over substring over fuzzy", () => {
  assert.equal(score("Passport renewal", ""), 1);
  assert.equal(score("Passport renewal", "pass"), 3);
  assert.equal(score("Passport renewal", "renew"), 2);
  assert.equal(score("Passport renewal", "psrn"), 1);
  assert.equal(score("Passport renewal", "xyz"), 0);
});

test("hoursLeftText matches the card: minutes round up", () => {
  assert.equal(hoursLeftText(29 * 3600 + 30 * 60), "29h 30m left");
  assert.equal(hoursLeftText(5 * 3600 + 11 * 60 + 1), "5h 12m left");
  assert.equal(hoursLeftText(-3), "0h 0m left");
});
