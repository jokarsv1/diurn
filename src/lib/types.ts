export type ViewMode = 'day' | 'week' | 'month' | 'agenda';
export type WeekSpan = 3 | 5 | 7;
export type DensityMode = 'comfortable' | 'compact';
export type ThemeMode = 'light' | 'dark';
export type AccentVibe = 'indigo' | 'lime' | 'coral' | 'berry';

export type ColorToken = 'cobalt' | 'teal' | 'vermilion' | 'amber' | 'plum' | 'rose' | 'slate';

export interface CalendarInfo {
  id: string;
  accountId: string;
  provider: 'local' | 'google' | 'microsoft' | 'icloud_caldav' | 'caldav' | 'eventkit' | 'ics';
  name: string;
  colorToken: ColorToken;
  hexColor: string;
  isReadOnly: boolean;
  isVisible: boolean;
}

export interface CalendarSetInfo {
  id: string;
  name: string;
  shortcutSlot: number;
  calendarIds: string[];
}

export interface CalendarEvent {
  id: string;
  calendarId: string;
  title: string;
  emoji?: string;
  dayOffset: number; // 0 = Mon .. 6 = Sun relative to active week
  startHour: number; // e.g. 15.5 = 3:30 PM
  durationHours: number;
  timezone: string;
  isAllDay: boolean;
  rrule?: string;
  location?: string;
  videoProvider?: string;
  videoUrl?: string;
  isMirroredShadow?: boolean;
  notes: string;
}

export interface TaskRecord {
  id: string;
  source: 'Local' | 'Apple Reminders' | 'Google Tasks' | 'Todoist';
  title: string;
  estimatedHours: number;
  done: boolean;
  scheduledEventId?: string;
}

export interface TokenSpan {
  start: number;
  end: number;
  text: string;
  kind:
    | 'task_prefix'
    | 'calendar'
    | 'alert'
    | 'video'
    | 'recurrence'
    | 'date'
    | 'time'
    | 'duration'
    | 'timezone'
    | 'location';
  alternatives: string[];
}

export interface ParsedIntentPreview {
  title: string;
  dayOffset: number;
  startHour: number;
  durationHours: number;
  calendarHint?: string;
  videoProvider?: string;
  rrule?: string;
  remindMinutes?: number;
  location?: string;
  timezone?: string;
  isTask: boolean;
  tokens: TokenSpan[];
}

export interface SyncStatus {
  offline: boolean;
  syncing: boolean;
  queuedCount: number;
  conflictCount: number;
  lastMirroredLabel: string;
}

export interface ProviderConnection {
  id: 'google' | 'microsoft' | 'icloud';
  name: string;
  subtitle: string;
  connected: boolean;
  accountEmail?: string;
  byoClientId?: string;
}

export interface SyncConflictItem {
  id: string;
  eventId: string;
  field: string;
  localTitle: string;
  remoteTitle: string;
  localMeta: string;
  remoteMeta: string;
  detectedAt: string;
}

export type AiProviderChoice =
  | 'disabled'
  | 'ollama'
  | 'lm_studio'
  | 'openai'
  | 'anthropic'
  | 'gemini'
  | 'openrouter';

export interface AiConfigState {
  provider: AiProviderChoice;
  endpoint: string;
  model: string;
  apiKeySet: boolean;
}

export type ShortcutPreset = 'diurn' | 'google_notion' | 'fantastical_apple';

export interface GuardrailConfig {
  enabled: boolean;
  maxMeetingHours: number;
  minDeepWorkHours: number;
  fridayCutoffHour: number | null;
}

export interface GuardrailEvaluation {
  status: 'ok' | 'warning' | 'breach';
  meetingHours: number;
  focusHours: number;
  messages: string[];
}

export interface ParsedBookingPreview {
  kind: 'flight' | 'hotel' | 'train' | 'restaurant';
  emoji: string;
  title: string;
  confirmationCode?: string;
  dayOffset: number;
  startHour: number;
  durationHours: number;
  location?: string;
  notes: string;
}

export interface ImportPreviewSummary {
  sourceLabel: string;
  format: 'ics' | 'csv';
  totalDetected: number;
  newEvents: CalendarEvent[];
  newTasks: TaskRecord[];
  duplicatesSkipped: number;
  recurringCount: number;
}
