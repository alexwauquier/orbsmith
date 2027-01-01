import { describe, expect, it } from "vitest";
import type { HistoryEntry } from "$lib/api";
import { formatRunTime, formatSpan, summarizeHistory } from "$lib/history";

function entry(ranSecs: number): HistoryEntry {
  return { appId: "1", appName: "Game", reason: "timer", startedAt: 0, endedAt: 0, ranSecs };
}

describe("formatRunTime", () => {
  it("shows seconds under a minute, then whole minutes", () => {
    expect(formatRunTime(0)).toBe("0 s");
    expect(formatRunTime(59)).toBe("59 s");
    expect(formatRunTime(60)).toBe("1 min");
    expect(formatRunTime(90 * 60)).toBe("1 h 30 min");
  });
});

describe("summarizeHistory", () => {
  it("counts the runs and adds up their time", () => {
    expect(summarizeHistory([entry(900)])).toBe("1 run · 15 min in total");
    // Seconds add up before rounding.
    expect(summarizeHistory([entry(90), entry(90)])).toBe("2 runs · 3 min in total");
  });
});

describe("formatSpan", () => {
  const start = new Date(2026, 10, 9, 23, 50).getTime();

  it("covers the start and the end", () => {
    const sameDay = formatSpan({ startedAt: start, endedAt: start + 5 * 60_000 }, "en-GB");
    expect(sameDay).toContain("23:50");
    expect(sameDay).toContain("23:55");
  });

  it("shows both dates past midnight", () => {
    const overnight = formatSpan({ startedAt: start, endedAt: start + 20 * 60_000 }, "en-GB");
    expect(overnight).toContain("9 Nov");
    expect(overnight).toContain("10 Nov");
  });
});
