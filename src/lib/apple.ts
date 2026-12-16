/**
 * Typed bridge to the macOS EventKit commands in `src-tauri/src/eventkit.rs`.
 * Outside the Mac app (browser preview, tests) every call resolves to `null`
 * and the UI stays in demo mode.
 */

import { invokeTauri } from './ipc';
import { addDays, diffDays, localHour, startOfDay } from './dates';
import type { CalendarEvent, CalendarInfo, ColorToken } from './types';

export type CalendarPermission =
  | 'not_determined'
  | 'restricted'
  | 'denied'
  | 'full_access'
  | 'write_only'
  | 'unsupported';

export interface AppleCalendar {
  id: string;
  title: string;
  source: string;
  writable: boolean;
}

export interface AppleEvent {
  event_id: string;
  calendar_id: string;
  title: string;
  start_ms: number;
  end_ms: number;
  all_day: boolean;
  location: string | null;
  notes: string | null;
  url: string | null;
  timezone: string | null;
  recurring: boolean;
  status: 'none' | 'confirmed' | 'tentative' | 'canceled';
  writable: boolean;
}

export interface NewAppleEvent {
  calendar_id?: string | null;
  title: string;
  start_ms: number;
  end_ms: number;
  all_day?: boolean;
  location?: string | null;
  notes?: string | null;
  url?: string | null;
}

export interface AppleEventPatch {
  event_id: string;
  occurrence_start_ms: number;
  calendar_id?: string;
  title?: string;
  start_ms?: number;
  end_ms?: number;
  all_day?: boolean;
  location?: string;
  notes?: string;
  span?: 'this' | 'future';
}

/** Shape of `diurn_core::nlp::ParsedIntent` as returned by `parse_nlp_preview`. */
export interface RustParsedIntent {
  title: string;
  start_epoch_ms: number;
  end_epoch_ms: number;
  all_day: boolean;
  timezone: string;
  rrule: string | null;
  location: string | null;
  video_provider: string | null;
  calendar_hint: string | null;
  is_task: boolean;
}

export const appleCalendar = {
  status: () => invokeTauri<CalendarPermission>('apple_calendar_status'),
  requestAccess: () => invokeTauri<CalendarPermission>('apple_request_access'),
  listCalendars: () => invokeTauri<AppleCalendar[]>('apple_list_calendars'),
  eventsInRange: (startMs: number, endMs: number) =>
    invokeTauri<AppleEvent[]>('apple_events_in_range', { startMs, endMs }),
  createEvent: (event: NewAppleEvent) => invokeTauri<AppleEvent>('apple_create_event', { event }),
  parse: (input: string, timezone: string) =>
    invokeTauri<RustParsedIntent>('parse_nlp_preview', {
      input,
      referenceRfc3339: new Date().toISOString(),
      userTimezone: timezone,
      dayFirst: true,
      dismissedRanges: [],
    }),
  updateEvent: (patch: AppleEventPatch) => invokeTauri<AppleEvent>('apple_update_event', { patch }),
  deleteEvent: (eventId: string, occurrenceStartMs: number, span: 'this' | 'future' = 'this') =>
    invokeTauri<null>('apple_delete_event', {
      target: { event_id: eventId, occurrence_start_ms: occurrenceStartMs, span },
    }),
};

const PALETTE: Array<{ token: ColorToken; hex: string }> = [
  { token: 'cobalt', hex: '#2563EB' },
  { token: 'teal', hex: '#0D9488' },
  { token: 'vermilion', hex: '#E04F26' },
  { token: 'plum', hex: '#9333EA' },
  { token: 'amber', hex: '#CA8A04' },
  { token: 'rose', hex: '#DB2777' },
  { token: 'slate', hex: '#64748B' },
];

/** Maps macOS calendars to the UI model. Colours cycle through the Diurn palette. */
export function toCalendarInfos(cals: AppleCalendar[], hidden: ReadonlySet<string> = new Set()): CalendarInfo[] {
  return cals.map((c, i) => {
    const p = PALETTE[i % PALETTE.length]!;
    return {
      id: c.id,
      accountId: c.source,
      provider: 'eventkit',
      name: c.source && c.source !== c.title ? `${c.title} (${c.source})` : c.title,
      colorToken: p.token,
      hexColor: p.hex,
      isReadOnly: !c.writable,
      isVisible: !hidden.has(c.id),
    };
  });
}

/** Grid id for one occurrence: repeating events share `event_id`. */
export function occurrenceKey(e: { event_id: string; start_ms: number }): string {
  return `ek:${e.event_id}@${e.start_ms}`;
}

export function parseOccurrenceKey(id: string): { eventId: string; startMs: number } | null {
  if (!id.startsWith('ek:')) return null;
  const at = id.lastIndexOf('@');
  if (at < 0) return null;
  const startMs = Number(id.slice(at + 1));
  if (!Number.isFinite(startMs)) return null;
  return { eventId: id.slice(3, at), startMs };
}

const VIDEO_PATTERNS: Array<[RegExp, string]> = [
  [/https:\/\/[\w.-]*zoom\.us\/[^\s<>"]+/i, 'Zoom'],
  [/https:\/\/meet\.google\.com\/[^\s<>"]+/i, 'Google Meet'],
  [/https:\/\/teams\.microsoft\.com\/[^\s<>"]+/i, 'Microsoft Teams'],
  [/https:\/\/[\w.-]*webex\.com\/[^\s<>"]+/i, 'Webex'],
];

export function detectVideo(...texts: Array<string | null | undefined>): { provider: string; url: string } | null {
  for (const t of texts) {
    if (!t) continue;
    for (const [re, provider] of VIDEO_PATTERNS) {
      const m = re.exec(t);
      if (m) return { provider, url: m[0] };
    }
  }
  return null;
}

/**
 * Converts EventKit occurrences into grid events relative to `weekStart`.
 * Timed events that cross midnight are split into one block per day.
 * Canceled events are dropped.
 */
export function toCalendarEvents(events: AppleEvent[], weekStart: Date, timezone: string): CalendarEvent[] {
  const out: CalendarEvent[] = [];
  for (const e of events) {
    if (e.status === 'canceled') continue;
    const video = detectVideo(e.url, e.location, e.notes);
    const base = {
      calendarId: e.calendar_id,
      title: e.title || '(No title)',
      timezone: e.timezone ?? timezone,
      location: e.location ?? undefined,
      notes: e.notes ?? '',
      videoProvider: video?.provider,
      videoUrl: video?.url,
      rrule: e.recurring ? 'RECURRING' : undefined,
    };
    const id = occurrenceKey(e);
    const startDay = startOfDay(new Date(e.start_ms));
    if (e.all_day) {
      // EventKit's all-day end is the last day at 23:59:59.
      const days = Math.max(1, diffDays(startDay, new Date(e.end_ms - 1)) + 1);
      for (let i = 0; i < days; i++) {
        out.push({
          ...base,
          id: i === 0 ? id : `${id}#${i}`,
          dayOffset: diffDays(weekStart, addDays(startDay, i)),
          startHour: 0,
          durationHours: 24,
          isAllDay: true,
        });
      }
      continue;
    }
    let cursor = e.start_ms;
    let part = 0;
    while (cursor < e.end_ms && part < 31) {
      const dayStart = startOfDay(new Date(cursor));
      const nextMidnight = addDays(dayStart, 1).getTime();
      const segEnd = Math.min(e.end_ms, nextMidnight);
      const startHour = localHour(cursor);
      out.push({
        ...base,
        id: part === 0 ? id : `${id}#${part}`,
        dayOffset: diffDays(weekStart, dayStart),
        startHour,
        durationHours: Math.max(0.25, (segEnd - cursor) / 3_600_000),
        isAllDay: false,
      });
      cursor = segEnd;
      part++;
    }
    if (e.end_ms <= e.start_ms) {
      out.push({
        ...base,
        id,
        dayOffset: diffDays(weekStart, startDay),
        startHour: localHour(e.start_ms),
        durationHours: 0.25,
        isAllDay: false,
      });
    }
  }
  return out;
}
