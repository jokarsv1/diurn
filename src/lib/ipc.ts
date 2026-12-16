/**
 * Typed bridge between React UI and Tauri 2 Rust backend (`diurn-core`).
 * Uses `@tauri-apps/api/core` when running inside the native macOS/Windows Tauri shell,
 * and falls back cleanly to a pure deterministic local implementation for browser dev & Vitest tests.
 */

import type { ParsedIntentPreview, TokenSpan } from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function invokeTauri<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

/**
 * Instant (< 2ms) offline NLP parser used in live UI previews when running outside Tauri,
 * mirroring `crates/diurn-core/src/nlp/mod.rs` (when inside Tauri, calls Rust `parse_nlp_preview`).
 */
export function parseNlpLocal(
  rawInput: string,
  dismissedTexts: string[] = [],
  /** Day index of "today" in the visible week (Mon = 0). */
  todayOffset = 1
): ParsedIntentPreview {
  let working = rawInput;
  for (const d of dismissedTexts) {
    // Preserve literal text inside title by masking from parser detection via placeholder
    working = working.replace(d, ' '.repeat(d.length));
  }

  const tokens: TokenSpan[] = [];
  let isTask = false;
  let dayOffset = todayOffset; // Default: today
  let startHour = 15;
  let durationHours = 1;
  let calendarHint: string | undefined;
  let videoProvider: string | undefined;
  let rrule: string | undefined;
  let remindMinutes: number | undefined;
  let location: string | undefined;
  let timezone: string | undefined;

  const consume = (re: RegExp, kind: TokenSpan['kind'], onMatch: (m: RegExpExecArray) => void) => {
    const m = re.exec(working);
    if (!m) return;
    onMatch(m);
    tokens.push({
      start: m.index,
      end: m.index + m[0].length,
      text: m[0].trim(),
      kind,
      alternatives: kind === 'date' && /next\s+/i.test(m[0]) ? ['Next week (+7d)'] : [],
    });
    working = working.slice(0, m.index) + ' '.repeat(m[0].length) + working.slice(m.index + m[0].length);
  };

  consume(/^\s*(?:todo|task|reminder)\s*:\s*|^\s*remind\s+me\s+to\s+/i, 'task_prefix', () => {
    isTask = true;
  });

  consume(/(?:^|\s)[/#]([A-Za-z][A-Za-z0-9_-]{1,24})\b/, 'calendar', (m) => {
    calendarHint = m[1];
  });

  consume(/\b(?:remind(?:\s+me)?|alert)\s+(\d+)\s*(m|min|mins|h|hr|hrs)\b(?:\s+before)?/i, 'alert', (m) => {
    const n = parseInt(m[1] ?? '10', 10);
    remindMinutes = (m[2] ?? 'm').toLowerCase().startsWith('h') ? n * 60 : n;
  });

  consume(/\b(?:(?:on|via)\s+)?(zoom|google\s+meet|teams|webex|jitsi)\b/i, 'video', (m) => {
    const v = (m[1] ?? '').toLowerCase();
    videoProvider = v.includes('meet') ? 'Google Meet' : v === 'teams' ? 'Microsoft Teams' : v.charAt(0).toUpperCase() + v.slice(1);
  });

  consume(/\b(IST|PST|PDT|EST|EDT|GMT|UTC|CET|SGT)\b/, 'timezone', (m) => {
    timezone = m[1];
  });

  consume(/\bfor\s+(\d+(?:\.\d+)?)\s*(h|hr|hrs|hour|hours|m|min|mins)\b/i, 'duration', (m) => {
    const v = parseFloat(m[1] ?? '1');
    durationHours = (m[2] ?? 'h').toLowerCase().startsWith('h') ? v : Math.max(0.25, v / 60);
  });

  consume(/\bevery\s+(?:other\s+)?(day|weekday|week|mon|tue|tuesday|wed|thu|fri)\w*(?:\s+until\s+[A-Za-z0-9]+)?/i, 'recurrence', (m) => {
    rrule = m[0].trim();
  });

  const dayMap: Record<string, number> = {
    mon: 0, tue: 1, wed: 2, thu: 3, fri: 4, sat: 5, sun: 6, today: todayOffset, tomorrow: todayOffset + 1, tmrw: todayOffset + 1,
  };
  consume(/\b(?:next\s+|this\s+)?(mon(?:day)?|tue(?:sday)?|wed(?:nesday)?|thu(?:rsday)?|fri(?:day)?|sat(?:urday)?|sun(?:day)?|tomorrow|tmrw|today)\b/i, 'date', (m) => {
    const key = (m[1] ?? 'today').toLowerCase();
    dayOffset = dayMap[key] ?? dayMap[key.slice(0, 3)] ?? todayOffset;
  });

  consume(/\b(?:from\s+)?(\d{1,2})(?::(\d{2}))?\s*(am|pm)?\s*(?:-|to)\s*(\d{1,2})(?::(\d{2}))?\s*(am|pm)?\b/i, 'time', (m) => {
    let sh = parseInt(m[1] ?? '9', 10);
    const sm = parseInt(m[2] ?? '0', 10);
    const ap1 = (m[3] ?? m[6] ?? '').toLowerCase();
    if (ap1 === 'pm' && sh < 12) sh += 12;
    if (ap1 === 'am' && sh === 12) sh = 0;
    let eh = parseInt(m[4] ?? '10', 10);
    const em = parseInt(m[5] ?? '0', 10);
    const ap2 = (m[6] ?? m[3] ?? '').toLowerCase();
    if (ap2 === 'pm' && eh < 12) eh += 12;
    startHour = sh + sm / 60;
    durationHours = Math.max(0.5, eh + em / 60 - startHour);
  });

  if (!tokens.some((t) => t.kind === 'time')) {
    consume(/\b(?:at\s+)?(half\s+past|quarter\s+past|quarter\s+to)\s+(\d{1,2})\s*(am|pm)?\b/i, 'time', (m) => {
      let h = parseInt(m[2] ?? '9', 10);
      const ap = (m[3] ?? '').toLowerCase();
      if (ap === 'pm' && h < 12) h += 12;
      else if (!ap && h >= 1 && h <= 7) h += 12;
      const phrase = (m[1] ?? '').toLowerCase();
      startHour = phrase.includes('half') ? h + 0.5 : phrase.includes('past') ? h + 0.25 : h - 0.25;
    });
  }

  if (!tokens.some((t) => t.kind === 'time')) {
    consume(/\b(?:at\s+)?(\d{1,2})(?::(\d{2}))?\s*(am|pm)\b/i, 'time', (m) => {
      let h = parseInt(m[1] ?? '9', 10);
      const min = parseInt(m[2] ?? '0', 10);
      const ap = (m[3] ?? '').toLowerCase();
      if (ap === 'pm' && h < 12) h += 12;
      if (ap === 'am' && h === 12) h = 0;
      startHour = h + min / 60;
    });
  }

  consume(/\b(?:at|@)\s+([A-Z][A-Za-z0-9'\-.,&]+(?:\s+[A-Z0-9][A-Za-z0-9'\-.,&]+){0,4})/, 'location', (m) => {
    location = (m[1] ?? '').trim();
  });

  // Restore dismissed phrases back into title text
  let finalTitle = working;
  for (const d of dismissedTexts) {
    const idx = rawInput.indexOf(d);
    if (idx >= 0) {
      finalTitle = finalTitle.slice(0, idx) + d + finalTitle.slice(idx + d.length);
    }
  }
  const title = finalTitle
    .replace(/\s+/g, ' ')
    .replace(/\b(?:on|at|by|from|to|for|in)\s*$/i, '')
    .trim() || 'Untitled Event';

  return {
    title,
    dayOffset,
    startHour,
    durationHours,
    calendarHint,
    videoProvider,
    rrule,
    remindMinutes,
    location,
    timezone,
    isTask,
    tokens: tokens.sort((a, b) => a.start - b.start),
  };
}
