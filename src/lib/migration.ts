import { parseNlpLocal } from './ipc';
import type {
  CalendarEvent,
  GuardrailConfig,
  GuardrailEvaluation,
  ImportPreviewSummary,
  ParsedBookingPreview,
  TaskRecord,
} from './types';

export const SAMPLE_ICS_FANTASTICAL = `BEGIN:VCALENDAR
VERSION:2.0
PRODID:-//Fantastical//Export//EN
BEGIN:VEVENT
UID:fantastical-import-1@flexibits.com
DTSTART:20261217T100000Z
DTEND:20261217T110000Z
SUMMARY:Weekly Founder Sync (Imported)
RRULE:FREQ=WEEKLY;BYDAY=TH
LOCATION:Zoom
END:VEVENT
BEGIN:VEVENT
UID:fantastical-import-2@flexibits.com
DTSTART:20261218T110000Z
DTEND:20261218T120000Z
SUMMARY:Design System Critique (Imported)
LOCATION:Google Meet
END:VEVENT
END:VCALENDAR`;

export const SAMPLE_CSV_TODOIST = `title,type,duration_minutes
"Migrate recurring 1:1 notes from Notion",task,30
"Audit Google Calendar BYO OAuth scopes",task,45`;

function parseIcsDateToDayAndHour(raw: string): { dayOffset: number; startHour: number } {
  const clean = raw.replace(/[^0-9T]/g, '');
  const day = parseInt(clean.slice(6, 8) || '16', 10);
  const hour = parseInt(clean.slice(9, 11) || '11', 10);
  const min = parseInt(clean.slice(11, 13) || '0', 10);
  const dayOffset = day >= 14 && day <= 20 ? day - 14 : 2;
  const clampedHour = Math.max(8, Math.min(20, hour + min / 60));
  return { dayOffset, startHour: clampedHour };
}

/**
 * Dry-run `.ics` parser with zero-duplication fingerprinting (`title + day + startHour`).
 */
export function previewIcsText(
  icsText: string,
  existingEvents: CalendarEvent[],
  targetCalendarId: string,
  sourceLabel = 'ICS Archive'
): ImportPreviewSummary {
  const existingKeys = new Set(
    existingEvents.map((e) => `${e.title.toLowerCase().trim()}|${e.dayOffset}|${e.startHour}`)
  );
  const seenBatch = new Set<string>();
  const newEvents: CalendarEvent[] = [];
  let duplicatesSkipped = 0;
  let recurringCount = 0;

  const blocks = icsText.split(/BEGIN:VEVENT/i).slice(1);
  blocks.forEach((rawBlock, idx) => {
    const block = rawBlock.split(/END:VEVENT/i)[0] ?? '';
    const getProp = (name: string): string | undefined => {
      const m = block.match(new RegExp(`^${name}(?:;[^:\\r\\n]*)?:(.+)$`, 'im'));
      return m?.[1]?.trim();
    };
    const summary = getProp('SUMMARY');
    const dtstart = getProp('DTSTART');
    if (!summary || !dtstart) return;

    const dtend = getProp('DTEND');
    const rrule = getProp('RRULE');
    const location = getProp('LOCATION');
    const { dayOffset, startHour } = parseIcsDateToDayAndHour(dtstart);
    let durationHours = 1;
    if (dtend) {
      const endParsed = parseIcsDateToDayAndHour(dtend);
      if (endParsed.startHour > startHour) {
        durationHours = Math.max(0.5, Math.min(4, endParsed.startHour - startHour));
      }
    }

    const fp = `${summary.toLowerCase().trim()}|${dayOffset}|${startHour}`;
    if (existingKeys.has(fp) || seenBatch.has(fp)) {
      duplicatesSkipped += 1;
      return;
    }
    seenBatch.add(fp);
    if (rrule) recurringCount += 1;

    newEvents.push({
      id: `imp-${Date.now()}-${idx}`,
      calendarId: targetCalendarId,
      emoji: rrule ? '🔁' : '📥',
      title: summary,
      dayOffset,
      startHour,
      durationHours,
      timezone: 'Asia/Kolkata',
      isAllDay: false,
      rrule,
      location,
      notes: `Imported seamlessly from ${sourceLabel}`,
    });
  });

  return {
    sourceLabel,
    format: 'ics',
    totalDetected: newEvents.length + duplicatesSkipped,
    newEvents,
    newTasks: [],
    duplicatesSkipped,
    recurringCount,
  };
}

/**
 * Dry-run `.csv` task parser (Todoist, Notion, Google Tasks exports) with duplicate detection.
 */
export function previewCsvText(
  csvText: string,
  existingTasks: TaskRecord[],
  sourceLabel = 'CSV Export'
): ImportPreviewSummary {
  const lines = csvText
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);
  if (lines.length <= 1) {
    return {
      sourceLabel,
      format: 'csv',
      totalDetected: 0,
      newEvents: [],
      newTasks: [],
      duplicatesSkipped: 0,
      recurringCount: 0,
    };
  }

  const existingTitles = new Set(existingTasks.map((t) => t.title.toLowerCase().trim()));
  const seen = new Set<string>();
  const newTasks: TaskRecord[] = [];
  let duplicatesSkipped = 0;

  lines.slice(1).forEach((line, idx) => {
    const clean = line.replace(/^"([^"]*)"/, '$1');
    const parts = clean.split(',');
    const title = (parts[0] ?? '').replace(/^"|"$/g, '').trim();
    if (!title) return;
    const key = title.toLowerCase();
    if (existingTitles.has(key) || seen.has(key)) {
      duplicatesSkipped += 1;
      return;
    }
    seen.add(key);
    const mins = parseInt((parts[parts.length - 1] ?? '45').trim(), 10);
    const estimatedHours = Number.isFinite(mins) && mins > 0 ? Math.max(0.5, Math.round((mins / 60) * 2) / 2) : 1;
    newTasks.push({
      id: `imp-task-${Date.now()}-${idx}`,
      source: sourceLabel.toLowerCase().includes('todoist') ? 'Todoist' : 'Local',
      title,
      estimatedHours,
      done: false,
    });
  });

  return {
    sourceLabel,
    format: 'csv',
    totalDetected: newTasks.length + duplicatesSkipped,
    newEvents: [],
    newTasks,
    duplicatesSkipped,
    recurringCount: 0,
  };
}

/**
 * Portable RFC 5545 `.ics` export (zero vendor lock-in).
 */
export function exportEventsToIcs(events: CalendarEvent[]): string {
  const lines = [
    'BEGIN:VCALENDAR',
    'VERSION:2.0',
    'PRODID:-//Diurn//Local-First Export//EN',
  ];
  for (const ev of events) {
    if (ev.isMirroredShadow) continue;
    const day = 14 + ev.dayOffset;
    const sh = Math.floor(ev.startHour);
    const sm = Math.round((ev.startHour - sh) * 60);
    const eh = Math.floor(ev.startHour + ev.durationHours);
    const em = Math.round((ev.startHour + ev.durationHours - eh) * 60);
    const pad = (n: number) => String(n).padStart(2, '0');
    lines.push('BEGIN:VEVENT');
    lines.push(`UID:${ev.id}@diurn.local`);
    lines.push(`DTSTART:202612${pad(day)}T${pad(sh)}${pad(sm)}00Z`);
    lines.push(`DTEND:202612${pad(day)}T${pad(eh)}${pad(em)}00Z`);
    lines.push(`SUMMARY:${ev.title.replace(/\n/g, ' ')}`);
    if (ev.location) lines.push(`LOCATION:${ev.location}`);
    if (ev.rrule) lines.push(`RRULE:${ev.rrule}`);
    lines.push('END:VEVENT');
  }
  lines.push('END:VCALENDAR');
  return lines.join('\r\n');
}

/**
 * High-Impact #1 (Client mirror of `crates/diurn-core/src/guardrails.rs`):
 * Evaluates daily meeting cap, minimum deep work, and Friday cutoff offline.
 */
export function evaluateGuardrailsLocal(
  dayOffset: number,
  dayEvents: CalendarEvent[],
  config: GuardrailConfig
): GuardrailEvaluation {
  const realEvents = dayEvents.filter((e) => !e.isMirroredShadow && !e.isAllDay);
  const focusHours = realEvents
    .filter((e) => e.calendarId === 'focus' || /deep work|focus/i.test(e.title))
    .reduce((acc, e) => acc + e.durationHours, 0);
  const meetingHours = realEvents
    .filter((e) => !(e.calendarId === 'focus' || /deep work|focus/i.test(e.title)))
    .reduce((acc, e) => acc + e.durationHours, 0);

  if (!config.enabled) {
    return { status: 'ok', meetingHours, focusHours, messages: [] };
  }

  const messages: string[] = [];
  let hasBreach = false;

  if (meetingHours > config.maxMeetingHours) {
    hasBreach = true;
    messages.push(`${meetingHours.toFixed(1)}h calls exceeds ${config.maxMeetingHours}h daily cap`);
  }
  if (dayOffset === 4 && config.fridayCutoffHour !== null) {
    const lateFri = realEvents.find(
      (e) =>
        e.calendarId !== 'focus' && e.startHour >= (config.fridayCutoffHour ?? 16)
    );
    if (lateFri) {
      hasBreach = true;
      messages.push(`"${lateFri.title}" breaks Friday ${config.fridayCutoffHour}:00 cutoff`);
    }
  }
  if (focusHours < config.minDeepWorkHours) {
    messages.push(`Below ${config.minDeepWorkHours}h deep work target`);
  }

  return {
    status: hasBreach ? 'breach' : messages.length > 0 ? 'warning' : 'ok',
    meetingHours,
    focusHours,
    messages,
  };
}

export function checkProposeSlotGuardrailLocal(
  dayOffset: number,
  hour: number,
  dayEvents: CalendarEvent[],
  config: GuardrailConfig
): string | null {
  if (!config.enabled) return null;
  if (dayOffset === 4 && config.fridayCutoffHour !== null && hour >= config.fridayCutoffHour) {
    return `Shielded by guardrail: No Friday meetings after ${config.fridayCutoffHour}:00`;
  }
  const overlappingFocus = dayEvents.find(
    (e) =>
      (e.calendarId === 'focus' || /deep work/i.test(e.title)) &&
      hour < e.startHour + e.durationHours &&
      hour + 1 > e.startHour
  );
  if (overlappingFocus) {
    return `Shielded: Overlaps protected "${overlappingFocus.title}"`;
  }
  return null;
}

/**
 * High-Impact #2 (Client mirror of `crates/diurn-core/src/travel.rs`):
 * Zero-Gmail-API offline parser for pasted flight/hotel/train/restaurant confirmations.
 */
export function parseBookingConfirmationLocal(raw: string): ParsedBookingPreview | null {
  const trimmed = raw.trim();
  if (trimmed.length < 10) return null;

  const flightM = /\b((?:6E|AI|UK|SG|QP|UA|DL|AA|BA|LH|EK|SQ|QR)\s*-?\s*\d{2,4})\b/i.exec(trimmed);
  const routeM = /\b([A-Z]{3})\s*(?:->|→|to|-|–)\s*([A-Z]{3})\b/.exec(trimmed);
  const pnrM = /\b(?:PNR|Booking\s*(?:Ref|ID|Code)|Confirmation(?:\s*#|\s*Code)?)\s*[:#-]?\s*([A-Z0-9]{5,10})\b/i.exec(trimmed);
  const isFlight = Boolean(flightM || routeM || /\b(?:flight|boarding)\b/i.test(trimmed));
  const isTrain = !isFlight && /\b(?:irctc|vande\s+bharat|rajdhani|amtrak|eurostar|train\s+#?\d+)\b/i.test(trimmed);
  const isHotel = !isFlight && !isTrain && /\b(?:check-?in|hotel|marriott|hilton|hyatt|taj|airbnb)\b/i.test(trimmed);
  const isRestaurant = !isFlight && !isTrain && !isHotel && /\b(?:table\s+for|reservation\s+at|zomato|opentable|resy)\b/i.test(trimmed);

  if (!isFlight && !isTrain && !isHotel && !isRestaurant) return null;

  const nlp = parseNlpLocal(trimmed);
  const code = pnrM?.[1]?.toUpperCase();

  if (isFlight) {
    const num = flightM?.[1]?.replace(/\s+/g, '').toUpperCase() ?? 'Flight';
    const route = routeM ? ` ${routeM[1]} → ${routeM[2]}` : '';
    return {
      kind: 'flight',
      emoji: '✈️',
      title: `Flight ${num}${route}`,
      confirmationCode: code,
      dayOffset: nlp.dayOffset,
      startHour: Math.max(8, Math.min(20, nlp.startHour)),
      durationHours: 2.5,
      location: routeM ? `${routeM[1]} Airport` : nlp.location,
      notes: `## ✈️ Flight ${num}${route}\n${code ? `- **PNR:** \`${code}\`\n` : ''}- _Parsed 100% offline (zero Gmail API access)_`,
    };
  }
  if (isTrain) {
    return {
      kind: 'train',
      emoji: '🚆',
      title: 'Train Journey',
      confirmationCode: code,
      dayOffset: nlp.dayOffset,
      startHour: Math.max(8, Math.min(20, nlp.startHour)),
      durationHours: 2,
      location: nlp.location ?? 'Railway Station',
      notes: `## 🚆 Train Journey\n${code ? `- **PNR:** \`${code}\`\n` : ''}- _Parsed 100% offline_`,
    };
  }
  if (isHotel) {
    const title = nlp.location ? `Hotel Check-in: ${nlp.location}` : 'Hotel Check-in';
    return {
      kind: 'hotel',
      emoji: '🏨',
      title,
      confirmationCode: code,
      dayOffset: nlp.dayOffset,
      startHour: Math.max(8, Math.min(20, nlp.startHour)),
      durationHours: 1,
      location: nlp.location,
      notes: `## 🏨 ${title}\n${code ? `- **Booking Ref:** \`${code}\`\n` : ''}- _Parsed 100% offline_`,
    };
  }
  const partyM = /\b(?:table\s+for|party\s+of)\s+(\d{1,2})\b/i.exec(trimmed);
  const suffix = partyM ? ` (Party of ${partyM[1]})` : '';
  const title = nlp.location ? `Dinner at ${nlp.location}${suffix}` : `Restaurant Reservation${suffix}`;
  return {
    kind: 'restaurant',
    emoji: '🍽️',
    title,
    confirmationCode: code,
    dayOffset: nlp.dayOffset,
    startHour: Math.max(8, Math.min(20, nlp.startHour)),
    durationHours: 1.5,
    location: nlp.location,
    notes: `## 🍽️ ${title}\n${code ? `- **Ref:** \`${code}\`\n` : ''}- _Parsed 100% offline_`,
  };
}
