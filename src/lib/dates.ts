/**
 * Real-date helpers for the calendar grid (M1).
 *
 * The grid places events by `dayOffset` (whole days from the Monday the week
 * starts on) and `startHour` (local, fractional). Offsets can be negative or
 * larger than 6, which lets the month view reuse the same events.
 */

const DAY_MS = 24 * 60 * 60 * 1000;

export interface WeekDay {
  date: Date;
  dow: string; // "Mon"
  num: number; // 16
  monthShort: string; // "Dec"
  today: boolean;
  weekend: boolean;
}

/** Local midnight of the given date. */
export function startOfDay(d: Date): Date {
  return new Date(d.getFullYear(), d.getMonth(), d.getDate());
}

/** Adds whole calendar days (safe across daylight-saving changes). */
export function addDays(d: Date, days: number): Date {
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() + days);
}

/** Monday 00:00 of the week containing `d` (ISO weeks start on Monday). */
export function startOfWeek(d: Date): Date {
  const day = startOfDay(d);
  const isoDow = (day.getDay() + 6) % 7; // Mon=0 … Sun=6
  return addDays(day, -isoDow);
}

export function sameDay(a: Date, b: Date): boolean {
  return (
    a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate()
  );
}

/** Whole calendar days from `from` to `to` (both taken at local midnight). */
export function diffDays(from: Date, to: Date): number {
  const a = startOfDay(from);
  const b = startOfDay(to);
  // Use UTC dates so a 23h or 25h DST day still counts as one day.
  const ua = Date.UTC(a.getFullYear(), a.getMonth(), a.getDate());
  const ub = Date.UTC(b.getFullYear(), b.getMonth(), b.getDate());
  return Math.round((ub - ua) / DAY_MS);
}

export function buildWeekDays(weekStart: Date, now: Date, count = 7): WeekDay[] {
  return Array.from({ length: count }, (_, i) => {
    const date = addDays(weekStart, i);
    return {
      date,
      dow: date.toLocaleDateString('en-US', { weekday: 'short' }),
      num: date.getDate(),
      monthShort: date.toLocaleDateString('en-US', { month: 'short' }),
      today: sameDay(date, now),
      weekend: date.getDay() === 0 || date.getDay() === 6,
    };
  });
}

/** "December 2026", or "Dec 2026 – Jan 2027" when a week spans two months. */
export function rangeTitle(start: Date, endInclusive: Date): string {
  if (start.getMonth() === endInclusive.getMonth() && start.getFullYear() === endInclusive.getFullYear()) {
    return start.toLocaleDateString('en-US', { month: 'long', year: 'numeric' });
  }
  const fmt = (d: Date) => d.toLocaleDateString('en-US', { month: 'short', year: 'numeric' });
  return `${fmt(start)} – ${fmt(endInclusive)}`;
}

/** ISO-8601 week number. */
export function isoWeek(d: Date): number {
  const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()));
  const dow = t.getUTCDay() || 7;
  t.setUTCDate(t.getUTCDate() + 4 - dow);
  const yearStart = Date.UTC(t.getUTCFullYear(), 0, 1);
  return Math.ceil(((t.getTime() - yearStart) / DAY_MS + 1) / 7);
}

export interface MonthCell {
  date: Date;
  inMonth: boolean;
  today: boolean;
}

/** Monday-first grid of 5 or 6 whole weeks covering the month of `anchor`. */
export function buildMonthGrid(anchor: Date, now: Date): MonthCell[] {
  const first = new Date(anchor.getFullYear(), anchor.getMonth(), 1);
  const last = new Date(anchor.getFullYear(), anchor.getMonth() + 1, 0);
  const gridStart = startOfWeek(first);
  const weeks = Math.ceil((diffDays(gridStart, last) + 1) / 7);
  return Array.from({ length: weeks * 7 }, (_, i) => {
    const date = addDays(gridStart, i);
    return { date, inMonth: date.getMonth() === anchor.getMonth(), today: sameDay(date, now) };
  });
}

/** Fractional local hour of a timestamp, e.g. 9:30 → 9.5. */
export function localHour(ms: number): number {
  const d = new Date(ms);
  return d.getHours() + d.getMinutes() / 60;
}

export function localTimeZone(): string {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC';
  } catch {
    return 'UTC';
  }
}

/** Short zone label such as "IST" or "PST" (falls back to "GMT+5:30"). */
export function zoneLabel(timeZone: string, at: Date = new Date()): string {
  try {
    const parts = new Intl.DateTimeFormat('en-US', { timeZone, timeZoneName: 'short' }).formatToParts(at);
    return parts.find((p) => p.type === 'timeZoneName')?.value ?? timeZone;
  } catch {
    return timeZone;
  }
}

/**
 * Formats the wall-clock time in `timeZone` at local hour `hour` of `day`.
 * Uses the real offset for that date, so daylight saving is handled.
 */
export function formatHourInZone(day: Date, hour: number, timeZone: string): string {
  const at = new Date(day.getFullYear(), day.getMonth(), day.getDate(), Math.floor(hour), Math.round((hour % 1) * 60));
  try {
    return at
      .toLocaleTimeString('en-US', { timeZone, hour: 'numeric', minute: '2-digit', hour12: true })
      .replace(':00', '');
  } catch {
    return '';
  }
}

/** Picks a useful second time-zone column for the grid. */
export function defaultSecondaryZone(local: string): string {
  return local === 'America/Los_Angeles' ? 'Asia/Kolkata' : 'America/Los_Angeles';
}
