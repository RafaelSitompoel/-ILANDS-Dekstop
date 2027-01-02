import { describe, expect, it } from "vitest";
import { activeLine, bytes, clock } from "./format";
import * as t from "./timers";
import { sections } from "../settings/schema";
import { daysUntil, week } from "./widgets";
import { persistable } from "../stores/activity";

describe("format", () => {
  it("formats time and sizes", () => {
    expect(clock(126_000)).toBe("2:06");
    expect(clock(3_600_000)).toBe("1:00:00");
    expect(bytes(1536)).toBe("1.5 KB");
  });
  it("finds the sung lyric line", () => {
    const lines = [{ timeMs: 10, text: "a" }, { timeMs: 20, text: "b" }];
    expect([0, 10, 19, 20, 99].map((p) => activeLine(lines, p))).toEqual([-1, 0, 0, 1, 1]);
  });
});

describe("timers", () => {
  it("pauses and resumes without drift", () => {
    const paused = t.pauseTimer(t.startTimer(5000, 1000), 3000);
    expect(paused.remaining).toBe(3000);
    expect(t.timerLeft(t.resumeTimer(paused, 10_000), 11_000)).toBe(2000);
  });
  it("accumulates stopwatch laps", () => {
    let s = t.toggleStopwatch(t.zero(), 100);
    s = t.toggleStopwatch(s, 400);
    s = t.toggleStopwatch(s, 1000);
    expect(t.stopwatchValue(s, 1200)).toBe(500);
  });
});

describe("settings center", () => {
  it("has all 16 categories with unique keys", () => {
    expect(sections).toHaveLength(16);
    const keys = sections.flatMap((s) => s.fields.map((f) => f.key));
    expect(new Set(keys).size).toBe(keys.length);
  });
});

describe("privacy", () => {
  it("never writes clipboard previews to disk", () => {
    const note = (app: string) => ({ id: 1, app, title: "t", body: "b", at: 0 });
    expect(persistable([note("Clipboard"), note("ChatApp")]).map((n) => n.app)).toEqual(["ChatApp"]);
  });
});

describe("widgets", () => {
  it("builds a Monday-first week", () => {
    const days = week(new Date(2027, 0, 2));
    expect(days.map((d) => d.day)).toEqual([28, 29, 30, 31, 1, 2, 3]);
    expect(days.findIndex((d) => d.today)).toBe(5);
  });
  it("counts whole days", () => {
    expect(daysUntil("2027-01-10", new Date(2027, 0, 2, 23))).toBe(8);
    expect(daysUntil("2026-12-31", new Date(2027, 0, 2))).toBeNull();
    expect(daysUntil("", new Date())).toBeNull();
  });
});
