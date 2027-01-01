import type { EndReason, HistoryEntry } from "$lib/api";
import { formatDuration } from "$lib/time";

const REASONS: Record<EndReason, string> = {
  timer: "Finished",
  stopped: "Stopped",
  paused: "Paused",
  exited: "Exited"
};

export function describeEnd(reason: EndReason): string {
  return REASONS[reason];
}

/** `15 min`, `1 h 30 min`, or `42 s` under a minute. */
export function formatRunTime(secs: number): string {
  return secs < 60 ? `${secs} s` : formatDuration(secs);
}

/** `3 runs · 1 h 30 min in total`. */
export function summarizeHistory(entries: HistoryEntry[]): string {
  const total = entries.reduce((sum, entry) => sum + entry.ranSecs, 0);
  const runs = `${entries.length} ${entries.length === 1 ? "run" : "runs"}`;
  return `${runs} · ${formatRunTime(total)} in total`;
}

/** When a run started and ended, with the dates: `Nov 9, 2026, 2:32 – 2:47 PM`. */
export function formatSpan(
  entry: Pick<HistoryEntry, "startedAt" | "endedAt">,
  locale?: string
): string {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: "medium",
    timeStyle: "short"
  }).formatRange(entry.startedAt, entry.endedAt);
}
