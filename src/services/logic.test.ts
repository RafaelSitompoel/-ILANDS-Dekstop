import { calculate, parseCurrency } from "./calc";
import { prayerTimes } from "./prayer";
import { dueNow, monthGrid } from "./tasks";
import { moonPhase } from "./moon";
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
  it("has all 18 categories with unique keys", () => {
    expect(sections).toHaveLength(18);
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

describe("quick math and currency", () => {
  it("evaluates arithmetic without eval", () => {
    expect(calculate("2+3*4")).toBe(14);
    expect(calculate("(2+3)*4 =")).toBe(20);
    expect(calculate("15% dari 200")).toBe(30);
    expect(calculate("-2^2")).toBe(-4);
    expect(calculate("1/0")).toBeNull();
    expect(calculate("2+")).toBeNull();
    expect(calculate("apa itu 2+2")).toBeNull();
    expect(calculate("2026")).toBeNull();
  });
  it("reads currency questions", () => {
    expect(parseCurrency("100usd to idr =")).toEqual({ amount: 100, from: "USD", to: "IDR" });
    expect(parseCurrency("2,5 eur ke jpy")).toEqual({ amount: 2.5, from: "EUR", to: "JPY" });
    expect(parseCurrency("berapa dolar hari ini")).toBeNull();
  });
});

describe("prayer times", () => {
  it("matches the published Jakarta schedule within a few minutes", () => {
    const got = prayerTimes(new Date(2027, 0, 2), -6.2088, 106.8456, "kemenag");
    const wib = got.map((p) => new Date(p.at + 7 * 3_600_000).toISOString().slice(11, 16));
    const expected = ["04:20", "11:59", "15:26", "18:13", "19:29"];
    wib.forEach((time, i) => {
      const minutes = (t: string) => Number(t.slice(0, 2)) * 60 + Number(t.slice(3));
      expect(Math.abs(minutes(time) - minutes(expected[i])), `${got[i].name} ${time}`).toBeLessThanOrEqual(5);
    });
  });
});

describe("tasks and moon", () => {
  const task = { id: 1, title: "x", date: "2027-01-02", time: "09:00", done: false, notified: false };
  it("fires a timed task once it is due", () => {
    const at = new Date(2027, 0, 2, 9, 0).getTime();
    expect(dueNow([task], at - 1)).toEqual([]);
    expect(dueNow([task, { ...task, done: true }], at)).toEqual([task]);
    expect(monthGrid(2027, 0)).toHaveLength(42);
    expect(monthGrid(2027, 0)[4]).toEqual({ date: "2027-01-01", day: 1, inMonth: true });
  });
  it("knows a full moon", () => {
    expect(moonPhase(Date.UTC(2027, 0, 22, 12, 0)).name).toBe("Purnama");
  });
});
