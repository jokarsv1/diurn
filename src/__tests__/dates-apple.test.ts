import { describe, expect, it } from 'vitest';
import {
  addDays,
  buildMonthGrid,
  buildWeekDays,
  diffDays,
  isoWeek,
  rangeTitle,
  startOfWeek,
} from '../lib/dates';
import {
  detectVideo,
  occurrenceKey,
  parseOccurrenceKey,
  toCalendarEvents,
  toCalendarInfos,
  type AppleEvent,
} from '../lib/apple';

const at = (y: number, m: number, d: number, h = 0, min = 0) => new Date(y, m - 1, d, h, min).getTime();

function ev(partial: Partial<AppleEvent>): AppleEvent {
  return {
    event_id: 'E1',
    calendar_id: 'C1',
    title: 'Standup',
    start_ms: at(2026, 12, 16, 9, 30),
    end_ms: at(2026, 12, 16, 10),
    all_day: false,
    location: null,
    notes: null,
    url: null,
    timezone: 'Asia/Kolkata',
    recurring: false,
    status: 'confirmed',
    writable: true,
    ...partial,
  };
}

describe('dates', () => {
  it('weeks start on Monday', () => {
    expect(startOfWeek(new Date(2026, 11, 16)).getDate()).toBe(14); // Wed → Mon 14 Dec
    expect(startOfWeek(new Date(2026, 11, 20)).getDate()).toBe(14); // Sun → Mon 14 Dec
    expect(startOfWeek(new Date(2026, 11, 21)).getDate()).toBe(21); // Mon stays
  });

  it('counts calendar days across months and years', () => {
    expect(diffDays(new Date(2026, 11, 28), new Date(2027, 0, 4))).toBe(7);
    expect(diffDays(new Date(2027, 0, 4), new Date(2026, 11, 28))).toBe(-7);
    expect(addDays(new Date(2026, 11, 31), 1).getFullYear()).toBe(2027);
  });

  it('builds a week with today highlighted', () => {
    const days = buildWeekDays(new Date(2026, 11, 14), new Date(2026, 11, 16, 15));
    expect(days.map((d) => d.num)).toEqual([14, 15, 16, 17, 18, 19, 20]);
    expect(days.findIndex((d) => d.today)).toBe(2);
    expect(days[0]!.dow).toBe('Mon');
  });

  it('titles weeks that span two months', () => {
    expect(rangeTitle(new Date(2026, 11, 14), new Date(2026, 11, 20))).toBe('December 2026');
    expect(rangeTitle(new Date(2026, 11, 28), new Date(2027, 0, 3))).toBe('Dec 2026 – Jan 2027');
  });

  it('builds whole-week month grids', () => {
    const grid = buildMonthGrid(new Date(2026, 11, 16), new Date(2026, 11, 16));
    expect(grid.length % 7).toBe(0);
    expect(grid[0]!.date.getDay()).toBe(1); // Monday
    expect(grid.filter((c) => c.inMonth)).toHaveLength(31);
    expect(grid.filter((c) => c.today)).toHaveLength(1);
  });

  it('computes ISO week numbers', () => {
    expect(isoWeek(new Date(2026, 11, 16))).toBe(51);
    expect(isoWeek(new Date(2027, 0, 1))).toBe(53); // 2026 has 53 ISO weeks
  });
});

describe('apple calendar mapping', () => {
  const weekStart = new Date(2026, 11, 14);

  it('places timed events by day and hour', () => {
    const [e] = toCalendarEvents([ev({})], weekStart, 'Asia/Kolkata');
    expect(e!.dayOffset).toBe(2);
    expect(e!.startHour).toBe(9.5);
    expect(e!.durationHours).toBe(0.5);
    expect(e!.isAllDay).toBe(false);
  });

  it('splits events that cross midnight', () => {
    const out = toCalendarEvents(
      [ev({ start_ms: at(2026, 12, 16, 22), end_ms: at(2026, 12, 17, 2) })],
      weekStart,
      'UTC'
    );
    expect(out).toHaveLength(2);
    expect(out[0]).toMatchObject({ dayOffset: 2, startHour: 22, durationHours: 2 });
    expect(out[1]).toMatchObject({ dayOffset: 3, startHour: 0, durationHours: 2 });
  });

  it('spreads multi-day all-day events and drops canceled ones', () => {
    const out = toCalendarEvents(
      [
        ev({ all_day: true, start_ms: at(2026, 12, 18), end_ms: at(2026, 12, 20, 23, 59) }),
        ev({ event_id: 'X', status: 'canceled' }),
      ],
      weekStart,
      'UTC'
    );
    expect(out.map((e) => e.dayOffset)).toEqual([4, 5, 6]);
    expect(out.every((e) => e.isAllDay)).toBe(true);
  });

  it('finds video links in url, location or notes', () => {
    expect(detectVideo(null, 'Room 4', 'Join https://us06web.zoom.us/j/123 now')).toEqual({
      provider: 'Zoom',
      url: 'https://us06web.zoom.us/j/123',
    });
    expect(detectVideo('https://meet.google.com/abc-defg-hij')?.provider).toBe('Google Meet');
    expect(detectVideo('no link here')).toBeNull();
  });

  it('round-trips occurrence keys, even with @ in the id', () => {
    const key = occurrenceKey({ event_id: 'ABC@x:1', start_ms: 1765000000000 });
    expect(parseOccurrenceKey(key)).toEqual({ eventId: 'ABC@x:1', startMs: 1765000000000 });
    expect(parseOccurrenceKey('e2')).toBeNull();
  });

  it('maps calendars with palette colours and hidden state', () => {
    const cals = toCalendarInfos(
      [
        { id: 'a', title: 'Home', source: 'iCloud', writable: true },
        { id: 'b', title: 'Holidays', source: 'Subscribed', writable: false },
      ],
      new Set(['b'])
    );
    expect(cals[0]).toMatchObject({ name: 'Home (iCloud)', provider: 'eventkit', isVisible: true, isReadOnly: false });
    expect(cals[1]).toMatchObject({ isVisible: false, isReadOnly: true });
    expect(cals[0]!.colorToken).not.toBe(cals[1]!.colorToken);
  });
});
