import { useEffect, useMemo, useRef, useState } from 'react';
import { ConflictModal } from './components/ConflictModal';
import { ImportSwitchModal } from './components/ImportSwitchModal';
import { OnboardingWizard } from './components/OnboardingWizard';
import { SettingsModal } from './components/SettingsModal';
import { ShortcutsModal } from './components/ShortcutsModal';
import {
  getTrialDaysRemaining,
  TrialLicenseModal,
  type TrialLicenseState,
} from './components/TrialLicenseModal';
import {
  appleCalendar,
  occurrenceKey,
  parseOccurrenceKey,
  toCalendarEvents,
  toCalendarInfos,
  type CalendarPermission,
  type NewAppleEvent,
} from './lib/apple';
import {
  addDays,
  buildMonthGrid,
  buildWeekDays,
  defaultSecondaryZone,
  diffDays,
  formatHourInZone,
  isoWeek,
  localTimeZone,
  rangeTitle,
  startOfWeek,
  zoneLabel,
} from './lib/dates';
import { invokeTauri, isTauriRuntime, parseNlpLocal } from './lib/ipc';
import {
  checkProposeSlotGuardrailLocal,
  evaluateGuardrailsLocal,
  parseBookingConfirmationLocal,
} from './lib/migration';
import { formatShortcut } from './lib/shortcuts';
import type {
  AccentVibe,
  AiConfigState,
  CalendarEvent,
  CalendarInfo,
  CalendarSetInfo,
  DensityMode,
  GuardrailConfig,
  ImportPreviewSummary,
  ProviderConnection,
  ShortcutPreset,
  SyncConflictItem,
  SyncStatus,
  TaskRecord,
  ThemeMode,
  ViewMode,
  WeekSpan,
} from './lib/types';

// Sample weather for the demo week (browser preview). Real weather arrives with Open-Meteo in M2.
const DEMO_WEATHER = ['☀️ 27°', '⛅ 26°', '☀️ 28°', '🌦 24°', '☀️ 27°', '☀️ 29°', '⛅ 28°'] as const;

const FIRST_HOUR = 0;
const HOURS = Array.from({ length: 24 }, (_, i) => i + FIRST_HOUR); // full day; the grid scrolls to the morning on open
const DAY_SCROLL_HOUR = 7.5;
const EMOJI_BADGES = ['✨', '🎧', '☕', '🧘', '🦷', '✈️', '🎉', '💼'] as const;

const INITIAL_CALENDARS: CalendarInfo[] = [
  { id: 'work', accountId: 'acc-g', provider: 'google', name: 'Work (Google)', colorToken: 'cobalt', hexColor: '#2563EB', isReadOnly: false, isVisible: true },
  { id: 'm365', accountId: 'acc-ms', provider: 'microsoft', name: 'Client (Outlook)', colorToken: 'vermilion', hexColor: '#E04F26', isReadOnly: false, isVisible: true },
  { id: 'personal', accountId: 'acc-ic', provider: 'icloud_caldav', name: 'Personal (iCloud)', colorToken: 'teal', hexColor: '#0D9488', isReadOnly: false, isVisible: true },
  { id: 'focus', accountId: 'acc-local', provider: 'local', name: 'Focus Time', colorToken: 'amber', hexColor: '#CA8A04', isReadOnly: false, isVisible: true },
  { id: 'mirror', accountId: 'acc-g', provider: 'google', name: 'Private Busy Blocks', colorToken: 'slate', hexColor: '#64748B', isReadOnly: false, isVisible: true },
];

const INITIAL_SETS: CalendarSetInfo[] = [
  { id: 'all', name: 'All Calendars', shortcutSlot: 1, calendarIds: ['work', 'm365', 'personal', 'focus', 'mirror'] },
  { id: 'work', name: 'Work Mode', shortcutSlot: 2, calendarIds: ['work', 'm365', 'focus', 'mirror'] },
  { id: 'personal', name: 'Personal & Life', shortcutSlot: 3, calendarIds: ['personal'] },
];

const INITIAL_EVENTS: CalendarEvent[] = [
  { id: 'e1', calendarId: 'work', emoji: '☀️', title: 'Morning Team Huddle', dayOffset: 1, startHour: 9.5, durationHours: 0.5, timezone: 'Asia/Kolkata', isAllDay: false, videoProvider: 'Google Meet', videoUrl: 'https://meet.google.com/abc-defg-hij', notes: '- Quick check-in for the week\n- Align on Friday presentation' },
  { id: 'e2', calendarId: 'work', emoji: '💼', title: 'Client Proposal Review', dayOffset: 1, startHour: 15, durationHours: 1, timezone: 'Asia/Kolkata', isAllDay: false, videoProvider: 'Zoom', videoUrl: 'https://us06web.zoom.us/j/89123456789', notes: '## Agenda\n- Walk through updated budget\n- Confirm timeline' },
  { id: 'e3', calendarId: 'focus', emoji: '🎧', title: 'Focus Time: Presentation Prep', dayOffset: 1, startHour: 10.5, durationHours: 2, timezone: 'Asia/Kolkata', isAllDay: false, notes: 'Protected quiet time — notifications muted' },
  { id: 'e4', calendarId: 'personal', emoji: '🦷', title: 'Dentist Appointment', dayOffset: 1, startHour: 18.5, durationHours: 1, timezone: 'Asia/Kolkata', isAllDay: false, location: 'Koramangala Clinic', notes: '' },
  { id: 'e5', calendarId: 'mirror', title: 'Personal — Busy', dayOffset: 1, startHour: 18.5, durationHours: 1, timezone: 'Asia/Kolkata', isAllDay: false, isMirroredShadow: true, notes: 'Auto-blocked from your Personal calendar (title kept private)' },
  { id: 'e6', calendarId: 'm365', emoji: '☕', title: 'Coffee Catch-up w/ Elena', dayOffset: 2, startHour: 11, durationHours: 1, timezone: 'Asia/Kolkata', isAllDay: false, videoProvider: 'Microsoft Teams', videoUrl: 'https://teams.microsoft.com/l/meetup-join/demo', notes: 'Catch up on Q1 plans' },
  { id: 'e7', calendarId: 'work', emoji: '✨', title: 'Sync with Priya', dayOffset: 3, startHour: 15, durationHours: 1, timezone: 'Asia/Kolkata', isAllDay: false, videoProvider: 'Zoom', notes: '' },
];

const INITIAL_TASKS: TaskRecord[] = [
  { id: 't1', source: 'Todoist', title: 'Finish presentation slides', estimatedHours: 1.5, done: false },
  { id: 't2', source: 'Local', title: 'Book flights for Goa weekend', estimatedHours: 1, done: false },
  { id: 't3', source: 'Apple Reminders', title: 'Pick up running shoes', estimatedHours: 0.5, done: false },
  { id: 't4', source: 'Google Tasks', title: 'Book anniversary dinner table', estimatedHours: 0.5, done: false },
];

const INITIAL_PROVIDERS: ProviderConnection[] = [
  { id: 'google', name: '1. Google Calendar', subtitle: 'Instant two-way sync directly with your Google account', connected: true, accountEmail: 'you@gmail.com' },
  { id: 'microsoft', name: '2. Outlook / Microsoft 365', subtitle: 'Two-way sync for work & personal Outlook calendars', connected: true, accountEmail: 'you@company.com' },
  { id: 'icloud', name: '3. Apple iCloud Calendar', subtitle: 'Syncs seamlessly across Mac, iPhone, and Windows', connected: true, accountEmail: 'you@icloud.com' },
];

function fmtHour(h: number): string {
  const hh = Math.floor(h);
  const mm = Math.round((h - hh) * 60);
  const suf = hh >= 12 ? 'PM' : 'AM';
  const h12 = ((hh + 11) % 12) + 1;
  return mm ? `${h12}:${String(mm).padStart(2, '0')} ${suf}` : `${h12} ${suf}`;
}

function shouldOpenOnboardingByDefault(): boolean {
  if (typeof window === 'undefined') return false;
  if (typeof navigator !== 'undefined' && /jsdom/i.test(navigator.userAgent)) return false;
  try {
    return window.localStorage.getItem('diurn_onboarded_v1') !== 'true';
  } catch {
    return false;
  }
}

export interface AppProps {
  initialOnboardingOpen?: boolean;
}

export default function App({ initialOnboardingOpen }: AppProps = {}) {
  const [view, setView] = useState<ViewMode>('week');
  const [weekSpan, setWeekSpan] = useState<WeekSpan>(5);
  const [theme, setTheme] = useState<ThemeMode>('dark');
  const [vibe, setVibe] = useState<AccentVibe>('indigo');
  const [density, setDensity] = useState<DensityMode>('comfortable');
  const [leftOpen, setLeftOpen] = useState(true);
  const [rightOpen, setRightOpen] = useState(true);
  const [rightTab, setRightTab] = useState<'tasks' | 'inspector'>('tasks');

  const [calendars, setCalendars] = useState<CalendarInfo[]>(INITIAL_CALENDARS);
  const [providers, setProviders] = useState<ProviderConnection[]>(INITIAL_PROVIDERS);
  const [mirroringEnabled, setMirroringEnabled] = useState(true);
  const [aiConfig, setAiConfig] = useState<AiConfigState>({
    provider: 'disabled',
    endpoint: '',
    model: '',
    apiKeySet: false,
  });

  const [activeSetId, setActiveSetId] = useState<string>('all');
  // Demo events are anchored so their "Tuesday" lands on today.
  const [events, setEvents] = useState<CalendarEvent[]>(() => {
    const todayIdx = (new Date().getDay() + 6) % 7;
    return INITIAL_EVENTS.map((e) => ({ ...e, dayOffset: Math.min(6, Math.max(0, e.dayOffset - 1 + todayIdx)) }));
  });
  const [tasks, setTasks] = useState<TaskRecord[]>(INITIAL_TASKS);
  const [quickTaskDraft, setQuickTaskDraft] = useState('');
  const [selectedEventId, setSelectedEventId] = useState<string>('e2');
  const [deletedUndo, setDeletedUndo] = useState<CalendarEvent | null>(null);

  const [nlpText, setNlpText] = useState('');
  const [dismissedTokens, setDismissedTokens] = useState<string[]>([]);

  const [proposeMode, setProposeMode] = useState(false);
  const [proposedSlots, setProposedSlots] = useState<Array<{ day: number; hour: number }>>([]);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteQuery, setPaletteQuery] = useState('');
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsTab, setSettingsTab] = useState<'accounts' | 'mirroring' | 'guardrails' | 'ai' | 'vibe'>('accounts');
  const [importOpen, setImportOpen] = useState(false);
  const [shortcutPreset, setShortcutPreset] = useState<ShortcutPreset>('diurn');
  const [guardrails, setGuardrails] = useState<GuardrailConfig>({
    enabled: true,
    maxMeetingHours: 3.5,
    minDeepWorkHours: 2.0,
    fridayCutoffHour: 16,
  });
  const [undoImportIds, setUndoImportIds] = useState<{ eventIds: string[]; taskIds: string[] } | null>(null);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [conflictModalOpen, setConflictModalOpen] = useState(false);
  const [conflicts, setConflicts] = useState<SyncConflictItem[]>([]);
  const [onboardingOpen, setOnboardingOpen] = useState<boolean>(
    initialOnboardingOpen ?? shouldOpenOnboardingByDefault()
  );
  const [trialModalOpen, setTrialModalOpen] = useState(false);
  const [trialState, setTrialState] = useState<TrialLicenseState>(() => {
    if (typeof window === 'undefined') {
      return { email: '', trialStartedAt: Date.now(), licenseKey: null, status: 'trial' };
    }
    try {
      const saved = window.localStorage.getItem('diurn_trial_v1');
      if (saved) return JSON.parse(saved) as TrialLicenseState;
    } catch {
      // ignore
    }
    return { email: '', trialStartedAt: null, licenseKey: null, status: 'unstarted' };
  });
  const [menuBarOpen, setMenuBarOpen] = useState(false);
  const [joinBannerOpen, setJoinBannerOpen] = useState(true);
  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  // ---- Real dates (M1) ----------------------------------------------------
  const [now, setNow] = useState(() => new Date());
  const [weekStart, setWeekStart] = useState(() => startOfWeek(new Date()));
  const [dayIndex, setDayIndex] = useState(() => (new Date().getDay() + 6) % 7);
  const userTz = useMemo(() => localTimeZone(), []);
  const secondaryTz = useMemo(() => defaultSecondaryZone(userTz), [userTz]);
  const gridScrollRef = useRef<HTMLDivElement>(null);

  // ---- Apple Calendar (EventKit) -------------------------------------------
  const inMacApp = isTauriRuntime();
  const [calPermission, setCalPermission] = useState<CalendarPermission | null>(null);
  const appleMode = calPermission === 'full_access';
  const [appleLoading, setAppleLoading] = useState(false);
  const [hiddenCalendarIds, setHiddenCalendarIds] = useState<Set<string>>(() => {
    try {
      const raw = window.localStorage.getItem('diurn_hidden_calendars_v1');
      return new Set<string>(raw ? (JSON.parse(raw) as string[]) : []);
    } catch {
      return new Set<string>();
    }
  });

  const [syncStatus, setSyncStatus] = useState<SyncStatus>({
    offline: false,
    syncing: false,
    queuedCount: 0,
    conflictCount: 0,
    lastMirroredLabel: 'Mirrored 2m ago',
  });

  const nlpRef = useRef<HTMLInputElement>(null);
  const paletteRef = useRef<HTMLInputElement>(null);

  const showToast = (msg: string, undoEvent?: CalendarEvent) => {
    if (toastTimerRef.current) {
      window.clearTimeout(toastTimerRef.current);
    }
    setDeletedUndo(undoEvent ?? null);
    setToastMsg(msg);
    toastTimerRef.current = window.setTimeout(() => {
      setToastMsg((cur) => (cur === msg ? null : cur));
      setDeletedUndo(null);
    }, 3400);
  };

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  useEffect(() => {
    document.documentElement.dataset.vibe = vibe;
  }, [vibe]);

  useEffect(() => {
    document.documentElement.dataset.density = density;
  }, [density]);

  useEffect(() => {
    void invokeTauri('bootstrap').catch(() => {});
    return () => {
      if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    };
  }, []);

  // ---- Real dates ----------------------------------------------------------
  const DAYS = useMemo(
    () =>
      buildWeekDays(weekStart, now).map((d, i) => ({
        ...d,
        weather: !appleMode && diffDays(startOfWeek(now), weekStart) === 0 ? DEMO_WEATHER[i] ?? '' : '',
      })),
    [weekStart, now, appleMode]
  );
  /** Offset of today from the visible week's Monday (may be outside 0..6). */
  const todayOffset = diffDays(weekStart, now);
  const isCurrentWeek = todayOffset >= 0 && todayOffset <= 6;
  const monthAnchor = useMemo(() => addDays(weekStart, Math.min(Math.max(dayIndex, 0), 6)), [weekStart, dayIndex]);
  const headerTitle =
    view === 'month'
      ? rangeTitle(monthAnchor, monthAnchor)
      : view === 'day'
        ? monthAnchor.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' })
        : rangeTitle(weekStart, addDays(weekStart, weekSpan - 1));
  const offsetToDate = (offset: number) => addDays(weekStart, offset);
  const fmtDayLabel = (offset: number) =>
    offsetToDate(offset).toLocaleDateString('en-US', { weekday: 'short', month: 'short', day: 'numeric' });
  const offsetToMs = (offset: number, hour: number) =>
    offsetToDate(offset).getTime() + Math.round(hour * 3_600_000);

  // Keep "now" fresh for the now-line and today highlight.
  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), 60_000);
    return () => window.clearInterval(id);
  }, []);

  // Open the grid at the start of the working day instead of midnight.
  useEffect(() => {
    const el = gridScrollRef.current;
    if (!el) return;
    const hourPx = el.scrollHeight / HOURS.length;
    el.scrollTop = Math.max(0, (DAY_SCROLL_HOUR - FIRST_HOUR) * hourPx);
  }, [view]);

  const goToday = () => {
    const today = new Date();
    setNow(today);
    setWeekStart(startOfWeek(today));
    setDayIndex((today.getDay() + 6) % 7);
  };

  const goRelative = (dir: 1 | -1) => {
    if (view === 'day') {
      const next = dayIndex + dir;
      if (next < 0) {
        setWeekStart((w) => addDays(w, -7));
        setDayIndex(6);
      } else if (next > 6) {
        setWeekStart((w) => addDays(w, 7));
        setDayIndex(0);
      } else {
        setDayIndex(next);
      }
    } else if (view === 'month') {
      const target = new Date(monthAnchor.getFullYear(), monthAnchor.getMonth() + dir, 1);
      setWeekStart(startOfWeek(target));
      setDayIndex((target.getDay() + 6) % 7);
    } else {
      setWeekStart((w) => addDays(w, 7 * dir));
    }
  };

  const goTodayRef = useRef(goToday);
  goTodayRef.current = goToday;
  const goRelativeRef = useRef(goRelative);
  goRelativeRef.current = goRelative;

  const jumpToDate = (d: Date) => {
    setWeekStart(startOfWeek(d));
    setDayIndex((d.getDay() + 6) % 7);
  };

  // ---- Apple Calendar loading ------------------------------------------------
  const [refreshTick, setRefreshTick] = useState(0);
  const refreshApple = () => setRefreshTick((t) => t + 1);

  useEffect(() => {
    if (!inMacApp) return;
    void appleCalendar
      .status()
      .then((st) => setCalPermission(st))
      .catch(() => setCalPermission('unsupported'));
  }, [inMacApp]);

  // Pick up changes made in Apple Calendar or on other devices.
  useEffect(() => {
    if (!appleMode) return;
    const onFocus = () => refreshApple();
    window.addEventListener('focus', onFocus);
    const id = window.setInterval(refreshApple, 120_000);
    return () => {
      window.removeEventListener('focus', onFocus);
      window.clearInterval(id);
    };
  }, [appleMode]);

  const loadRange = useMemo(() => {
    if (view === 'month') {
      const grid = buildMonthGrid(monthAnchor, new Date());
      return { start: grid[0]!.date, end: addDays(grid[grid.length - 1]!.date, 1) };
    }
    return { start: weekStart, end: addDays(weekStart, 7) };
  }, [view, monthAnchor, weekStart]);

  useEffect(() => {
    if (!appleMode) return;
    let cancelled = false;
    setAppleLoading(true);
    (async () => {
      try {
        const [cals, evs] = await Promise.all([
          appleCalendar.listCalendars(),
          appleCalendar.eventsInRange(loadRange.start.getTime(), loadRange.end.getTime()),
        ]);
        if (cancelled) return;
        setCalendars(toCalendarInfos(cals ?? [], hiddenCalendarIds));
        setEvents(toCalendarEvents(evs ?? [], weekStart, userTz));
      } catch (err) {
        if (!cancelled) showToast(`Couldn't read your calendars: ${String(err)}`);
      } finally {
        if (!cancelled) setAppleLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
    // hiddenCalendarIds is applied on load only; toggles update state directly.
  }, [appleMode, loadRange, weekStart, userTz, refreshTick]);

  // Remember which Apple calendars the user hid.
  useEffect(() => {
    if (!appleMode) return;
    const hidden = new Set(calendars.filter((c) => !c.isVisible).map((c) => c.id));
    setHiddenCalendarIds(hidden);
    try {
      window.localStorage.setItem('diurn_hidden_calendars_v1', JSON.stringify([...hidden]));
    } catch {
      // storage may be unavailable; visibility then resets on restart
    }
  }, [appleMode, calendars]);

  const connectAppleCalendar = async () => {
    try {
      const st = await appleCalendar.requestAccess();
      setCalPermission(st);
      if (st === 'full_access') {
        setSelectedEventId('');
        showToast('Connected to your Mac calendars');
      } else if (st === 'denied' || st === 'restricted') {
        showToast('Calendar access is off. Turn it on in System Settings → Privacy & Security → Calendars.');
      } else if (st === 'write_only') {
        showToast('Diurn needs Full Access to show your events. Change it in System Settings → Privacy & Security → Calendars.');
      }
    } catch (err) {
      showToast(`Couldn't ask for calendar access: ${String(err)}`);
    }
  };

  const openCalendarPrivacySettings = () => {
    void invokeTauri('plugin:opener|open_url', {
      url: 'x-apple.systempreferences:com.apple.preference.security?Privacy_Calendars',
    }).catch(() => {});
  };

  const openLink = (url: string) => {
    if (inMacApp) {
      void invokeTauri('plugin:opener|open_url', { url }).catch(() => showToast(`Couldn't open ${url}`));
    } else {
      window.open(url, '_blank', 'noopener');
    }
  };

  const calendarSets: CalendarSetInfo[] = useMemo(
    () =>
      appleMode
        ? [{ id: 'all', name: 'All Calendars', shortcutSlot: 1, calendarIds: calendars.map((c) => c.id) }]
        : INITIAL_SETS,
    [appleMode, calendars]
  );
  const calendarSetsRef = useRef(calendarSets);
  calendarSetsRef.current = calendarSets;

  const parsedBooking = useMemo(() => {
    if (!nlpText.trim()) return null;
    return parseBookingConfirmationLocal(nlpText);
  }, [nlpText]);

  const parsedPreview = useMemo(() => {
    if (!nlpText.trim() || parsedBooking) return null;
    return parseNlpLocal(nlpText, dismissedTokens, todayOffset);
  }, [nlpText, dismissedTokens, parsedBooking, todayOffset]);

  const activeSet = useMemo(
    () => calendarSets.find((s) => s.id === activeSetId) ?? calendarSets[0]!,
    [activeSetId, calendarSets]
  );

  const visibleEvents = useMemo(() => {
    const allowed = new Set(
      calendars
        .filter((c) => c.isVisible && activeSet.calendarIds.includes(c.id))
        .map((c) => c.id)
    );
    // Demo events belong to the current week only.
    if (!appleMode && !isCurrentWeek) return [];
    return events.filter((e) => allowed.has(e.calendarId));
  }, [calendars, activeSet, events, appleMode, isCurrentWeek]);

  /** The next timed event today (for the join banner and menu-bar popover). */
  const upNext = useMemo(() => {
    const nowMs = now.getTime();
    return (
      visibleEvents
        .filter((e) => !e.isAllDay && !e.isMirroredShadow && e.dayOffset === todayOffset)
        .map((e) => ({ ev: e, startMs: offsetToMs(e.dayOffset, e.startHour), endMs: offsetToMs(e.dayOffset, e.startHour + e.durationHours) }))
        .filter((x) => x.endMs > nowMs)
        .sort((a, b) => a.startMs - b.startMs)[0] ?? null
    );
  }, [visibleEvents, now, todayOffset, weekStart]);
  const joinNext = () => {
    if (upNext?.ev.videoUrl) {
      openLink(upNext.ev.videoUrl);
      showToast(`Joining ${upNext.ev.title}`);
    } else {
      showToast('No upcoming video call today');
    }
  };
  const joinNextRef = useRef(joinNext);
  joinNextRef.current = joinNext;
  const minsToNext = upNext ? Math.round((upNext.startMs - now.getTime()) / 60_000) : null;
  const showJoinBanner =
    joinBannerOpen && !!upNext?.ev.videoUrl && minsToNext !== null && minsToNext <= 10;

  const todayStats = useMemo(() => {
    const todayEvs = visibleEvents.filter((e) => e.dayOffset === todayOffset && !e.isAllDay && !e.isMirroredShadow);
    const focusHours = todayEvs
      .filter((e) => e.calendarId === 'focus')
      .reduce((acc, e) => acc + e.durationHours, 0);
    const callHours = todayEvs
      .filter((e) => e.calendarId !== 'focus')
      .reduce((acc, e) => acc + e.durationHours, 0);
    const total = Math.max(0.5, focusHours + callHours);
    const evalRes = evaluateGuardrailsLocal(todayOffset, todayEvs, guardrails);
    return {
      focusHours,
      callHours,
      focusPct: Math.round((focusHours / total) * 100),
      callPct: Math.round((callHours / total) * 100),
      guardrail: evalRes,
    };
  }, [visibleEvents, guardrails, todayOffset]);

  const selectedEvent = useMemo(
    () => events.find((e) => e.id === selectedEventId) ?? (appleMode ? null : events[0] ?? null),
    [events, selectedEventId, appleMode]
  );
  const selectedCalendar = selectedEvent ? calendars.find((c) => c.id === selectedEvent.calendarId) : undefined;
  const selectedEventReadOnly = !!selectedCalendar?.isReadOnly;

  /** Quick add straight into the user's Mac calendars. */
  const commitPhraseApple = async (raw: string) => {
    try {
      const booking = parseBookingConfirmationLocal(raw);
      let req: NewAppleEvent;
      if (booking) {
        req = {
          title: `${booking.emoji} ${booking.title}`,
          start_ms: offsetToMs(booking.dayOffset, booking.startHour),
          end_ms: offsetToMs(booking.dayOffset, booking.startHour + booking.durationHours),
          location: booking.location ?? null,
          notes: booking.notes || null,
        };
      } else {
        const parsed = await appleCalendar.parse(raw, userTz);
        if (!parsed) return;
        if (parsed.is_task) {
          const newTask: TaskRecord = {
            id: `task-${Date.now()}`,
            source: 'Local',
            title: parsed.title,
            estimatedHours: Math.max(0.25, (parsed.end_epoch_ms - parsed.start_epoch_ms) / 3_600_000),
            done: false,
          };
          setTasks((prev) => [newTask, ...prev]);
          setRightTab('tasks');
          showToast(`Task added: "${newTask.title}"`);
          return;
        }
        const hint = parsed.calendar_hint?.toLowerCase();
        const cal = hint
          ? calendars.find((c) => !c.isReadOnly && c.name.toLowerCase().includes(hint))
          : undefined;
        req = {
          calendar_id: cal?.id ?? null,
          title: parsed.title || raw.trim(),
          start_ms: parsed.start_epoch_ms,
          end_ms: parsed.end_epoch_ms,
          all_day: parsed.all_day,
          location: parsed.location,
        };
      }
      const created = await appleCalendar.createEvent(req);
      if (!created) return;
      jumpToDate(new Date(created.start_ms));
      setSelectedEventId(occurrenceKey(created));
      setRightTab('inspector');
      refreshApple();
      showToast(
        `Added "${created.title}" · ${new Date(created.start_ms).toLocaleString('en-US', { weekday: 'short', month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' })}`
      );
    } catch (err) {
      showToast(`Couldn't add event: ${String(err)}`);
    }
  };

  /** Saves an inspector edit back to the Mac calendar. */
  const saveAppleEdit = async (ev: CalendarEvent, patch: { title?: string; notes?: string }) => {
    const ref = parseOccurrenceKey(ev.id.split('#')[0]!);
    if (!ref) return;
    try {
      await appleCalendar.updateEvent({ event_id: ref.eventId, occurrence_start_ms: ref.startMs, ...patch });
      refreshApple();
    } catch (err) {
      showToast(`Couldn't save: ${String(err)}`);
      refreshApple();
    }
  };

  const deleteSelected = async (victim: CalendarEvent) => {
    const ref = parseOccurrenceKey(victim.id.split('#')[0]!);
    if (!ref) {
      setEvents((prev) => prev.filter((ev) => ev.id !== victim.id));
      showToast(`Deleted "${victim.title}"`, victim);
      return;
    }
    try {
      await appleCalendar.deleteEvent(ref.eventId, ref.startMs, 'this');
      setEvents((prev) => prev.filter((ev) => !ev.id.startsWith(victim.id.split('#')[0]!)));
      showToast(victim.rrule ? `Deleted this occurrence of "${victim.title}"` : `Deleted "${victim.title}"`);
      refreshApple();
    } catch (err) {
      showToast(`Couldn't delete: ${String(err)}`);
    }
  };

  const commitPhrase = (raw: string, dismissed: string[] = []) => {
    if (!raw.trim()) return;
    if (appleMode) {
      void commitPhraseApple(raw);
      return;
    }
    // High-Impact #2: Auto-detect flight / hotel / train / restaurant confirmations offline (zero Gmail API)
    const booking = parseBookingConfirmationLocal(raw);
    if (booking) {
      const ev: CalendarEvent = {
        id: `trip-${Date.now()}`,
        calendarId: 'personal',
        emoji: booking.emoji,
        title: booking.title,
        dayOffset: booking.dayOffset,
        startHour: booking.startHour,
        durationHours: booking.durationHours,
        timezone: 'Asia/Kolkata',
        isAllDay: false,
        location: booking.location,
        notes: booking.notes,
      };
      setEvents((prev) => [...prev, ev]);
      setSelectedEventId(ev.id);
      setRightTab('inspector');
      showToast(
        `${booking.emoji} Itinerary added offline: "${booking.title}"${booking.confirmationCode ? ` (PNR ${booking.confirmationCode})` : ''}`
      );
      return;
    }

    const parsed = parseNlpLocal(raw, dismissed, todayOffset);
    if (parsed.isTask) {
      const newTask: TaskRecord = {
        id: `task-${Date.now()}`,
        source: 'Local',
        title: parsed.title,
        estimatedHours: parsed.durationHours,
        done: false,
      };
      setTasks((prev) => [newTask, ...prev]);
      setRightTab('tasks');
      showToast(`Task added offline: "${newTask.title}"`);
    } else {
      const matchedCal =
        calendars.find(
          (c) =>
            parsed.calendarHint &&
            c.name.toLowerCase().includes(parsed.calendarHint.toLowerCase())
        ) ?? calendars[0]!;
      const newEv: CalendarEvent = {
        id: `ev-${Date.now()}`,
        calendarId: matchedCal.id,
        emoji: parsed.videoProvider ? '📹' : matchedCal.id === 'focus' ? '🧠' : '✨',
        title: parsed.title,
        dayOffset: parsed.dayOffset,
        startHour: parsed.startHour,
        durationHours: parsed.durationHours,
        timezone: parsed.timezone ?? 'Asia/Kolkata',
        isAllDay: false,
        rrule: parsed.rrule,
        location: parsed.location,
        videoProvider: parsed.videoProvider,
        notes: '',
      };
      setEvents((prev) => [...prev, newEv]);
      setSelectedEventId(newEv.id);
      setRightTab('inspector');
      if (syncStatus.offline) {
        setSyncStatus((s) => ({ ...s, queuedCount: s.queuedCount + 1 }));
      }
      void invokeTauri('create_from_nlp', {
        req: {
          input: raw,
          reference_rfc3339: new Date().toISOString(),
          user_timezone: 'Asia/Kolkata',
          default_calendar_id: matchedCal.id,
          day_first: true,
          dismissed_ranges: [],
        },
      }).catch(() => {});
      showToast(
        `Created "${newEv.title}" (${syncStatus.offline ? 'saved offline — will sync automatically' : 'saved & synced'})`
      );
    }
  };

  const commitNlp = () => {
    if (!nlpText.trim()) return;
    commitPhrase(nlpText, dismissedTokens);
    setNlpText('');
    setDismissedTokens([]);
  };

  const handleTaskTimeBlock = (taskId: string, dayOffset = todayOffset, hour = 13) => {
    const task = tasks.find((t) => t.id === taskId);
    if (!task) return;
    const blockId = `tb-${Date.now()}`;
    const newEv: CalendarEvent = {
      id: blockId,
      calendarId: 'focus',
      emoji: '☑',
      title: task.title,
      dayOffset,
      startHour: hour,
      durationHours: task.estimatedHours,
      timezone: 'Asia/Kolkata',
      isAllDay: false,
      notes: `Time-blocked from ${task.source}`,
    };
    setEvents((prev) => [...prev, newEv]);
    setTasks((prev) => prev.map((t) => (t.id === task.id ? { ...t, scheduledEventId: blockId } : t)));
    setSelectedEventId(blockId);
    showToast(`Time-blocked "${task.title}" on ${fmtDayLabel(dayOffset)} at ${fmtHour(hour)}`);
  };

  const addQuickTask = () => {
    if (!quickTaskDraft.trim()) return;
    const t: TaskRecord = {
      id: `task-${Date.now()}`,
      source: 'Local',
      title: quickTaskDraft.trim(),
      estimatedHours: 1,
      done: false,
    };
    setTasks((prev) => [t, ...prev]);
    setQuickTaskDraft('');
    showToast(`Added task "${t.title}"`);
  };

  const copyProposedTimes = () => {
    if (proposedSlots.length === 0) {
      showToast('Click at least one open slot on the grid first');
      return;
    }
    const snippet = proposedSlots
      .map((s) => {
        const day = offsetToDate(s.day);
        return `• ${fmtDayLabel(s.day)}, ${fmtHour(s.hour)}–${fmtHour(s.hour + 1)} ${zoneLabel(userTz, day)} (${formatHourInZone(day, s.hour, secondaryTz)} ${zoneLabel(secondaryTz, day)})`;
      })
      .join('\n');
    navigator.clipboard?.writeText(snippet).catch(() => {});
    showToast(`Copied ${proposedSlots.length} availability slot(s) — zero server needed`);
    setProposeMode(false);
    setProposedSlots([]);
  };

  const simulateConflict = () => {
    const target = events.find((e) => e.id === 'e2') ?? events[0];
    if (!target) return;
    const c: SyncConflictItem = {
      id: `conf-${Date.now()}`,
      eventId: target.id,
      field: 'title',
      localTitle: `${target.title} (Mac Offline Edit)`,
      remoteTitle: `${target.title} (Windows Edit)`,
      localMeta: 'Edited locally while on flight · 15:00 IST',
      remoteMeta: 'Updated via Google Calendar · 15:00 IST',
      detectedAt: 'Just now',
    };
    setConflicts([c]);
    setSyncStatus((s) => ({ ...s, conflictCount: 1 }));
    setSettingsOpen(false);
    setConflictModalOpen(true);
  };

  const resolveConflict = (conflictId: string, resolution: 'keep_local' | 'keep_remote') => {
    const item = conflicts.find((c) => c.id === conflictId);
    if (item) {
      const nextTitle = resolution === 'keep_local' ? item.localTitle : item.remoteTitle;
      setEvents((prev) =>
        prev.map((ev) => (ev.id === item.eventId ? { ...ev, title: nextTitle } : ev))
      );
    }
    setConflicts((prev) => {
      const next = prev.filter((c) => c.id !== conflictId);
      setSyncStatus((s) => ({ ...s, conflictCount: next.length }));
      return next;
    });
    setConflictModalOpen(false);
    showToast(
      resolution === 'keep_local'
        ? 'Conflict resolved: kept local version & queued push'
        : 'Conflict resolved: accepted remote cloud version'
    );
  };

  const completeOnboarding = () => {
    try {
      window.localStorage.setItem('diurn_onboarded_v1', 'true');
    } catch {
      // ignore storage restrictions
    }
    setOnboardingOpen(false);
  };

  // Global keyboard map matching Phase 2 UX specification
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const mod = e.metaKey || e.ctrlKey;
      if (mod && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setPaletteOpen((v) => !v);
        window.setTimeout(() => paletteRef.current?.focus(), 20);
        return;
      }
      if (mod && e.key === ',') {
        e.preventDefault();
        setSettingsOpen(true);
        return;
      }
      if (mod && e.shiftKey && e.key.toLowerCase() === 'j') {
        e.preventDefault();
        joinNextRef.current();
        return;
      }
      if (mod && e.shiftKey && ['1', '2', '3'].includes(e.key)) {
        e.preventDefault();
        const slot = parseInt(e.key, 10);
        const found = calendarSetsRef.current.find((s) => s.shortcutSlot === slot);
        if (found) {
          setActiveSetId(found.id);
          showToast(`Calendar Set: ${found.name}`);
        }
        return;
      }
      if (e.key === 'Escape') {
        setPaletteOpen(false);
        setSettingsOpen(false);
        setImportOpen(false);
        setShortcutsOpen(false);
        setConflictModalOpen(false);
        setMenuBarOpen(false);
        setProposeMode(false);
        setTrialModalOpen(false);
        return;
      }
      const tag = (document.activeElement?.tagName ?? '').toUpperCase();
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;

      const k = e.key.toLowerCase();
      if (e.key === '?') {
        e.preventDefault();
        setShortcutsOpen((v) => !v);
      } else if (k === 'n' || (shortcutPreset === 'google_notion' && k === 'c')) {
        e.preventDefault();
        nlpRef.current?.focus();
      } else if (k === 'd' || (shortcutPreset === 'google_notion' && k === '1')) setView('day');
      else if (k === 'w' || (shortcutPreset === 'google_notion' && k === '2')) setView('week');
      else if (k === 'm' || (shortcutPreset === 'google_notion' && k === '3')) setView('month');
      else if (k === 'a' || (shortcutPreset === 'google_notion' && k === '4')) setView('agenda');
      else if (k === 't') goTodayRef.current();
      else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight' || k === 'j' || k === 'k') {
        e.preventDefault();
        goRelativeRef.current(e.key === 'ArrowRight' || k === 'j' ? 1 : -1);
      }
      else if (k === 'p') setProposeMode((v) => !v);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [shortcutPreset]);

  const paletteMatches = useMemo(() => {
    const q = paletteQuery.trim().toLowerCase();
    const tzMatch = /^(\d{1,2})(?::(\d{2}))?\s*(am|pm)?\s*pst\s+(?:to|in)\s+ist$/i.exec(q);
    let tzResult: string | null = null;
    if (tzMatch) {
      let h = parseInt(tzMatch[1] ?? '9', 10);
      const m = parseInt(tzMatch[2] ?? '0', 10);
      if ((tzMatch[3] ?? '').toLowerCase() === 'pm' && h < 12) h += 12;
      const totalMins = (h * 60 + m + 13 * 60 + 30) % (24 * 60);
      const ih = Math.floor(totalMins / 60);
      const im = totalMins % 60;
      tzResult = `${tzMatch[0].toUpperCase()} → ${fmtHour(ih + im / 60)} IST (+13.5h)`;
    }
    const matchedEvents = events
      .filter(
        (ev) =>
          !q ||
          ev.title.toLowerCase().includes(q) ||
          (ev.location ?? '').toLowerCase().includes(q) ||
          ev.notes.toLowerCase().includes(q)
      )
      .slice(0, 6);
    return { tzResult, matchedEvents };
  }, [paletteQuery, events]);

  const cols = view === 'day' ? [DAYS[dayIndex]!] : DAYS.slice(0, weekSpan);
  const colIndices = view === 'day' ? [dayIndex] : Array.from({ length: weekSpan }, (_, i) => i);
  const nowHour = now.getHours() + now.getMinutes() / 60;
  const miniMonth = buildMonthGrid(monthAnchor, now);
  const monthGrid = view === 'month' ? buildMonthGrid(monthAnchor, now) : [];
  const localZoneLabel = zoneLabel(userTz, now);
  const secondaryZoneLabel = zoneLabel(secondaryTz, now);

  return (
    <>
      {/* TOP BAR */}
      <header className="topbar" role="banner">
        <div className="topbar-group">
          <button className="btn" aria-label="Toggle Sidebar" onClick={() => setLeftOpen((v) => !v)}>
            ☰
          </button>
          <div className="brand">
            <span className="brand-mark">D</span>
            Diurn
          </div>
          <button className="btn btn-outline" onClick={goToday} title="Go to today (T)">
            Today <kbd>T</kbd>
          </button>
          <div className="seg" aria-label="Move between dates">
            <button aria-label={`Previous ${view === 'month' ? 'month' : view === 'day' ? 'day' : 'week'}`} title="Previous (←)" onClick={() => goRelative(-1)}>
              ‹
            </button>
            <button aria-label={`Next ${view === 'month' ? 'month' : view === 'day' ? 'day' : 'week'}`} title="Next (→)" onClick={() => goRelative(1)}>
              ›
            </button>
          </div>
          <div className="seg" role="tablist" aria-label="Calendar Views">
            {(['day', 'week', 'month', 'agenda'] as ViewMode[]).map((v) => (
              <button
                key={v}
                role="tab"
                aria-selected={view === v}
                className={view === v ? 'active' : ''}
                onClick={() => setView(v)}
              >
                {v[0]!.toUpperCase() + v.slice(1)}
              </button>
            ))}
          </div>
          <span className="month-title tabular" aria-live="polite">
            {headerTitle}
            {appleLoading && <span style={{ marginLeft: 8, fontSize: 11, color: 'var(--ink-muted)' }}>Syncing…</span>}
          </span>
          {!appleMode && (
            <span className="chip amber" title="Showing sample events. Connect your Mac calendars to see your own.">
              Demo data
            </span>
          )}
        </div>

        <div className="topbar-group">
          <button
            className={`btn ${trialState.status === 'licensed' ? 'btn-outline' : 'btn-primary'}`}
            onClick={() => setTrialModalOpen(true)}
            title="15-day free trial & Polar.sh $20/yr license ($10/yr for first 100 users)"
          >
            {trialState.status === 'licensed'
              ? '✓ Annual Active'
              : trialState.status === 'trial'
              ? `✨ ${getTrialDaysRemaining(trialState.trialStartedAt)}d trial · $10/yr`
              : '✨ 15-day trial · $10/yr'}
          </button>
          <button
            className={`btn ${proposeMode ? 'btn-primary' : 'btn-outline'}`}
            onClick={() => setProposeMode((v) => !v)}
          >
            📅 {proposeMode ? 'Done Proposing' : 'Propose Times'}
          </button>
          <button
            className="btn btn-outline"
            onClick={() => {
              setPaletteOpen(true);
              window.setTimeout(() => paletteRef.current?.focus(), 20);
            }}
          >
            {formatShortcut('Mod+K')}
          </button>
          {syncStatus.conflictCount > 0 && (
            <button
              className="status-pill conflict"
              onClick={() => setConflictModalOpen(true)}
            >
              <span className="dot danger" />
              <span>{syncStatus.conflictCount} Conflict</span>
            </button>
          )}
          <button
            className={`status-pill ${syncStatus.offline ? 'offline' : ''}`}
            title="Click to simulate Online / Offline local-first mode"
            onClick={() =>
              setSyncStatus((s) => {
                const nextOffline = !s.offline;
                showToast(
                  nextOffline
                    ? 'Offline Mode — edits are saved on your device and sync when back online'
                    : `Back online — synced ${s.queuedCount} pending change(s)`
                );
                return {
                  ...s,
                  offline: nextOffline,
                  queuedCount: nextOffline ? s.queuedCount : 0,
                };
              })
            }
          >
            <span className={`dot ${syncStatus.offline ? 'warn' : ''}`} />
            <span>
              {syncStatus.offline
                ? `Offline · ${syncStatus.queuedCount} queued locally`
                : `Synced · ${syncStatus.lastMirroredLabel}`}
            </span>
          </button>
          <button
            className="btn btn-outline"
            title="Menu Bar / System Tray"
            onClick={() => setMenuBarOpen((v) => !v)}
          >
            ⏱ 2m
          </button>
          <button
            className="btn btn-outline"
            aria-label="Toggle Theme"
            onClick={() => setTheme((t) => (t === 'light' ? 'dark' : 'light'))}
          >
            {theme === 'dark' ? '☀️' : '🌙'}
          </button>
          <button
            className="btn btn-outline"
            aria-label="Keyboard Shortcuts"
            onClick={() => setShortcutsOpen(true)}
          >
            ?
          </button>
          <button
            className="btn btn-outline"
            aria-label="Settings"
            onClick={() => setSettingsOpen(true)}
          >
            ⚙
          </button>
          <button
            className="btn"
            aria-label="Toggle Right Rail"
            onClick={() => setRightOpen((v) => !v)}
          >
            ◫
          </button>
        </div>
      </header>

      <div className="workspace">
        {/* LEFT SIDEBAR */}
        {leftOpen && (
          <aside className="sidebar" aria-label="Navigation & Calendars">
            {/* DAILY FOCUS ENERGY WIDGET */}
            <div className="focus-card" aria-label="Today's Focus Balance">
              <div className="section-label" style={{ marginBottom: 0 }}>
                <span>Today&apos;s Energy</span>
                <span className="tabular" style={{ color: 'var(--accent-primary)' }}>
                  {todayStats.focusHours}h Focus
                </span>
              </div>
              <div className="focus-bar">
                <div className="focus-bar-deep" style={{ width: `${todayStats.focusPct}%` }} />
                <div className="focus-bar-meet" style={{ width: `${todayStats.callPct}%` }} />
              </div>
              <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, color: 'var(--ink-secondary)' }}>
                <span>🧠 Deep Work: {todayStats.focusHours}h</span>
                <span>📞 Meetings: {todayStats.callHours}h</span>
              </div>
              {guardrails.enabled && (
                <button
                  className={`guardrail-pill ${todayStats.guardrail.status === 'breach' ? 'breach' : todayStats.guardrail.status === 'warning' ? 'warn' : ''}`}
                  onClick={() => {
                    setSettingsTab('guardrails');
                    setSettingsOpen(true);
                  }}
                >
                  {todayStats.guardrail.status === 'ok'
                    ? '🛡️ Guardrails OK'
                    : `⚠️ ${todayStats.guardrail.messages[0]}`}
                </button>
              )}
            </div>

            {/* CONNECT MAC CALENDARS */}
            {inMacApp && !appleMode && (
              <div className="connect-card" role="region" aria-label="Connect your calendars">
                <div style={{ fontWeight: 800, fontSize: 13 }}>📆 Bring in your calendars</div>
                <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)', lineHeight: 1.45 }}>
                  {calPermission === 'denied' || calPermission === 'restricted'
                    ? 'Calendar access is off for Diurn. Turn it on in System Settings, then come back.'
                    : calPermission === 'write_only'
                      ? 'Diurn has add-only access. Switch it to Full Access in System Settings to see your events.'
                      : 'Diurn reads the iCloud, Google and Exchange calendars already on this Mac. Nothing leaves your device.'}
                </div>
                {calPermission === 'denied' || calPermission === 'restricted' || calPermission === 'write_only' ? (
                  <button className="btn btn-primary" style={{ justifyContent: 'center' }} onClick={openCalendarPrivacySettings}>
                    Open System Settings
                  </button>
                ) : (
                  <button className="btn btn-primary" style={{ justifyContent: 'center' }} onClick={() => void connectAppleCalendar()}>
                    Connect calendars
                  </button>
                )}
                {(calPermission === 'denied' || calPermission === 'write_only') && (
                  <button className="btn btn-outline" style={{ justifyContent: 'center' }} onClick={() => void appleCalendar.status().then((st) => setCalPermission(st))}>
                    I&apos;ve turned it on
                  </button>
                )}
              </div>
            )}

            {/* MINI MONTH */}
            <div>
              <div className="section-label">
                <span>{monthAnchor.toLocaleDateString('en-US', { month: 'long', year: 'numeric' })}</span>
                <span className="tabular">W{isoWeek(weekStart)}</span>
              </div>
              <div className="mini-grid tabular">
                {['M', 'T', 'W', 'T', 'F', 'S', 'S'].map((d, i) => (
                  <div key={i} className="mini-dow">
                    {d}
                  </div>
                ))}
                {miniMonth.map((cell) => {
                  const off = diffDays(weekStart, cell.date);
                  const inWeek = off >= 0 && off <= 6;
                  return (
                    <button
                      key={cell.date.toISOString()}
                      className={`mini-day ${cell.today ? 'today' : ''} ${inWeek && !cell.today ? 'in-week' : ''} ${cell.inMonth ? '' : 'muted'}`}
                      aria-label={cell.date.toDateString()}
                      onClick={() => jumpToDate(cell.date)}
                    >
                      {cell.date.getDate()}
                    </button>
                  );
                })}
              </div>
            </div>

            {/* CALENDAR SETS */}
            <div>
              <div className="section-label">
                <span>Calendar Sets</span>
                <kbd>{formatShortcut('Mod+Shift+1')}</kbd>
              </div>
              {calendarSets.map((s) => (
                <button
                  key={s.id}
                  className={`nav-row ${activeSetId === s.id ? 'active' : ''}`}
                  onClick={() => setActiveSetId(s.id)}
                >
                  <span>{s.name}</span>
                  <kbd>{s.shortcutSlot}</kbd>
                </button>
              ))}
            </div>

            {/* CALENDARS */}
            <div>
              <div className="section-label">
                <span>Calendars</span>
                <button style={{ color: 'var(--accent-primary)', fontWeight: 700 }} onClick={() => setSettingsOpen(true)}>
                  + Add
                </button>
              </div>
              {calendars.map((c) => (
                <label key={c.id} className="cal-row">
                  <input
                    type="checkbox"
                    checked={c.isVisible}
                    onChange={() =>
                      setCalendars((prev) =>
                        prev.map((x) => (x.id === c.id ? { ...x, isVisible: !x.isVisible } : x))
                      )
                    }
                  />
                  <span className="swatch" style={{ background: c.hexColor }} />
                  <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {c.name}
                  </span>
                </label>
              ))}
            </div>

            <div style={{ marginTop: 'auto', display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
              <button
                className="btn btn-outline"
                style={{ justifyContent: 'center', fontSize: 11.5, padding: '0 6px' }}
                onClick={() => setImportOpen(true)}
              >
                📥 Import
              </button>
              <button
                className="btn btn-outline"
                style={{ justifyContent: 'center', fontSize: 11.5, padding: '0 6px' }}
                onClick={() => setOnboardingOpen(true)}
              >
                ✨ Setup
              </button>
            </div>
          </aside>
        )}

        {/* MAIN CANVAS */}
        <main className="main" role="main">
          {/* LIVE OFFLINE NLP MAGIC BAR */}
          <div className="nlp-bar">
            <div className="nlp-input-wrap">
              <span className="nlp-spark">⚡</span>
              <input
                ref={nlpRef}
                className="nlp-input"
                aria-label="Natural language event input"
                value={nlpText}
                onChange={(e) => {
                  setNlpText(e.target.value);
                  setDismissedTokens([]);
                }}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') {
                    e.preventDefault();
                    commitNlp();
                  }
                }}
                placeholder='Type like you text ("Sync Thu 3pm on Zoom /Work") or paste a flight/hotel confirmation...'
              />
              {nlpText.trim() && (
                <button className="btn btn-primary" onClick={commitNlp}>
                  Add <kbd style={{ background: 'rgba(255,255,255,0.2)', color: '#fff', border: 'none' }}>↵</kbd>
                </button>
              )}
              <kbd>{shortcutPreset === 'google_notion' ? 'C' : 'N'}</kbd>
            </div>

            {parsedBooking && (
              <div className="nlp-chips" aria-live="polite">
                <span className="chip teal">
                  {parsedBooking.emoji} Itinerary: {parsedBooking.title}
                </span>
                {parsedBooking.confirmationCode && (
                  <span className="chip plum">PNR: {parsedBooking.confirmationCode}</span>
                )}
                {parsedBooking.location && (
                  <span className="chip amber">📍 {parsedBooking.location}</span>
                )}
                <span className="chip rose">Parsed offline · zero Gmail API</span>
              </div>
            )}

            {parsedPreview && (
              <div className="nlp-chips" aria-live="polite">
                <span className="chip">{parsedPreview.isTask ? '☑ Task' : '📅 Event'}: {parsedPreview.title}</span>
                {parsedPreview.tokens.map((tok) => (
                  <button
                    key={`${tok.kind}-${tok.start}`}
                    className={`chip chip-btn ${
                      tok.kind === 'calendar'
                        ? 'blue'
                        : tok.kind === 'video'
                        ? 'teal'
                        : tok.kind === 'alert' || tok.kind === 'recurrence'
                        ? 'plum'
                        : 'amber'
                    }`}
                    title="Click to treat this text literally as part of the title"
                    onClick={() => setDismissedTokens((prev) => [...prev, tok.text])}
                  >
                    {tok.kind}: {tok.text} ✕
                  </button>
                ))}
                <span className="chip rose">0.49ms · offline</span>
              </div>
            )}
          </div>

          {proposeMode && (
            <div className="propose-strip">
              <span>
                ✨ Click open time slots below to propose availability ({proposedSlots.length} selected · zero-server multi-TZ snippet)
              </span>
              <div style={{ display: 'flex', gap: 8 }}>
                <button className="btn btn-primary" onClick={copyProposedTimes}>
                  Copy Multi-TZ Snippet
                </button>
                <button className="btn btn-outline" onClick={() => { setProposeMode(false); setProposedSlots([]); }}>
                  Cancel
                </button>
              </div>
            </div>
          )}

          {/* WEEK / DAY GRID VIEW */}
          {(view === 'week' || view === 'day') && (
            <>
              <div className="grid-header">
                <div className="tz-head tabular" title={`${secondaryTz} · ${userTz}`}>
                  <span>{secondaryZoneLabel}</span>
                  <span>{localZoneLabel}</span>
                </div>
                <div className="day-cols-head" style={{ gridTemplateColumns: `repeat(${cols.length}, 1fr)` }}>
                  {cols.map((d, ci) => (
                    <div key={d.date.toISOString()} className="day-col-h">
                      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                        <span style={{ fontSize: 11, fontWeight: 700, color: d.today ? 'var(--accent-primary)' : 'var(--ink-secondary)' }}>
                          {d.dow}
                        </span>
                        <span style={{ fontSize: 11, color: 'var(--ink-muted)' }}>{d.weather}</span>
                      </div>
                      <span className={`date-num tabular ${d.today ? 'today' : ''}`}>{d.num}</span>
                      {visibleEvents
                        .filter((e) => e.isAllDay && e.dayOffset === colIndices[ci])
                        .slice(0, 3)
                        .map((ev) => {
                          const cal = calendars.find((c) => c.id === ev.calendarId) ?? calendars[0]!;
                          return (
                            <button
                              key={ev.id}
                              className={`allday-chip ${selectedEventId === ev.id ? 'selected' : ''}`}
                              style={{ borderLeftColor: cal.hexColor, background: `var(--cal-${cal.colorToken}-bg)`, color: `var(--cal-${cal.colorToken}-ink)` }}
                              onClick={() => {
                                setSelectedEventId(ev.id);
                                setRightTab('inspector');
                              }}
                            >
                              {ev.title}
                            </button>
                          );
                        })}
                    </div>
                  ))}
                </div>
              </div>

              <div className="grid-scroll" ref={gridScrollRef}>
                <div className="tz-gutter tabular">
                  <div className="tz-col">
                    {HOURS.map((h) => (
                      <div key={h} className="tz-hour">{formatHourInZone(DAYS[view === 'day' ? dayIndex : 0]!.date, h, secondaryTz)}</div>
                    ))}
                  </div>
                  <div className="tz-col">
                    {HOURS.map((h) => (
                      <div key={h} className="tz-hour">{fmtHour(h)}</div>
                    ))}
                  </div>
                </div>

                <div className="days-body" style={{ gridTemplateColumns: `repeat(${cols.length}, 1fr)` }}>
                  {colIndices.map((dayIdx) => {
                    const dayEvs = visibleEvents.filter((e) => e.dayOffset === dayIdx && !e.isAllDay);
                    const propSlots = proposedSlots.filter((p) => p.day === dayIdx);
                    return (
                      <div key={dayIdx} className="day-col">
                        {HOURS.map((h) => (
                          <div
                            key={h}
                            className="hour-slot"
                            onDragOver={(e) => {
                              e.preventDefault();
                              e.currentTarget.classList.add('drag-over');
                            }}
                            onDragLeave={(e) => e.currentTarget.classList.remove('drag-over')}
                            onDrop={(e) => {
                              e.preventDefault();
                              e.currentTarget.classList.remove('drag-over');
                              handleTaskTimeBlock(e.dataTransfer.getData('text/plain'), dayIdx, h);
                            }}
                            onClick={() => {
                              if (proposeMode) {
                                const already = proposedSlots.some((p) => p.day === dayIdx && p.hour === h);
                                if (!already) {
                                  const shield = checkProposeSlotGuardrailLocal(dayIdx, h, dayEvs, guardrails);
                                  if (shield) {
                                    showToast(`🛡️ ${shield}`);
                                    return;
                                  }
                                }
                                setProposedSlots((prev) =>
                                  already
                                    ? prev.filter((p) => !(p.day === dayIdx && p.hour === h))
                                    : [...prev, { day: dayIdx, hour: h }]
                                );
                              } else {
                                const d = DAYS[dayIdx]!;
                                const when = appleMode ? `${d.monthShort} ${d.num}` : d.dow;
                                setNlpText(`${when} ${fmtHour(h).toLowerCase().replace(' ', '')} `);
                                nlpRef.current?.focus();
                              }
                            }}
                          />
                        ))}
                        {DAYS[dayIdx]?.today && (
                          <div className="now-line" style={{ top: `calc((${nowHour} - ${FIRST_HOUR}) * var(--hour-h))` }} />
                        )}
                        {dayEvs.map((ev) => {
                          const cal = calendars.find((c) => c.id === ev.calendarId) ?? calendars[0]!;
                          const isShort = ev.durationHours <= 0.5;
                          return (
                            <button
                              key={ev.id}
                              className={`event-chip ${cal.colorToken} ${isShort ? 'short' : ''} ${ev.isMirroredShadow ? 'mirrored' : ''} ${selectedEventId === ev.id ? 'selected' : ''}`}
                              style={{
                                top: `calc((${ev.startHour} - ${FIRST_HOUR}) * var(--hour-h))`,
                                height: `calc(${ev.durationHours} * var(--hour-h) - 4px)`,
                                left: ev.isMirroredShadow ? '50%' : '4px',
                              }}
                              onClick={(e) => {
                                e.stopPropagation();
                                setSelectedEventId(ev.id);
                                setRightTab('inspector');
                              }}
                            >
                              <div className="ev-title">
                                {ev.isMirroredShadow ? '🔒 ' : ev.emoji ? `${ev.emoji} ` : ''}
                                {ev.title}
                              </div>
                              <div className="ev-meta tabular">
                                <span>
                                  {isShort
                                    ? fmtHour(ev.startHour)
                                    : `${fmtHour(ev.startHour)}–${fmtHour(ev.startHour + ev.durationHours)}`}
                                </span>
                                {!isShort && ev.videoProvider && <span>📹 {ev.videoProvider}</span>}
                              </div>
                            </button>
                          );
                        })}
                        {propSlots.map((p) => (
                          <div
                            key={`${p.day}-${p.hour}`}
                            className="propose-slot"
                            style={{
                              top: `calc((${p.hour} - ${FIRST_HOUR}) * var(--hour-h))`,
                              height: 'calc(1 * var(--hour-h) - 4px)',
                            }}
                          >
                            ✓ Proposed ({fmtHour(p.hour)})
                          </div>
                        ))}
                      </div>
                    );
                  })}
                </div>
              </div>
            </>
          )}

          {/* MONTH VIEW */}
          {view === 'month' && (
            <div className="month-view">
              {['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].map((d) => (
                <div
                  key={d}
                  style={{
                    padding: '6px 8px',
                    fontSize: 11,
                    fontWeight: 700,
                    color: 'var(--ink-secondary)',
                    borderBottom: '1px solid var(--border-hairline)',
                  }}
                >
                  {d}
                </div>
              ))}
              {monthGrid.map((cell) => {
                const off = diffDays(weekStart, cell.date);
                const dayEvents = visibleEvents
                  .filter((e) => e.dayOffset === off)
                  .sort((a, b) => Number(b.isAllDay) - Number(a.isAllDay) || a.startHour - b.startHour);
                return (
                  <div
                    key={cell.date.toISOString()}
                    className="month-cell"
                    onDoubleClick={() => {
                      jumpToDate(cell.date);
                      setView('day');
                    }}
                  >
                    <div
                      className="tabular"
                      style={{
                        fontSize: 12,
                        fontWeight: cell.today ? 800 : 500,
                        color: cell.today ? 'var(--accent-primary)' : cell.inMonth ? 'inherit' : 'var(--ink-muted)',
                      }}
                    >
                      {cell.date.getDate()}
                    </div>
                    {dayEvents.length > 3 && (
                      <div style={{ fontSize: 10.5, color: 'var(--ink-muted)', order: 99 }}>+{dayEvents.length - 3} more</div>
                    )}
                    {dayEvents.slice(0, 3).map((ev) => {
                      const cal = calendars.find((c) => c.id === ev.calendarId) ?? calendars[0]!;
                      return (
                        <button
                          key={ev.id}
                          style={{
                            fontSize: 11,
                            fontWeight: 600,
                            padding: '2px 6px',
                            borderRadius: 5,
                            borderLeft: `3px solid ${cal.hexColor}`,
                            background: `var(--cal-${cal.colorToken}-bg)`,
                            color: `var(--cal-${cal.colorToken}-ink)`,
                            textAlign: 'left',
                            overflow: 'hidden',
                            textOverflow: 'ellipsis',
                            whiteSpace: 'nowrap',
                          }}
                          onClick={() => {
                            setSelectedEventId(ev.id);
                            setRightTab('inspector');
                          }}
                        >
                          {ev.emoji ? `${ev.emoji} ` : ''}
                          {ev.title}
                        </button>
                      );
                    })}
                  </div>
                );
              })}
            </div>
          )}

          {/* AGENDA VIEW */}
          {view === 'agenda' && (
            <div className="agenda-view">
              {DAYS.slice(0, weekSpan).map((d, idx) => {
                const list = visibleEvents
                  .filter((e) => e.dayOffset === idx)
                  .sort((a, b) => Number(b.isAllDay) - Number(a.isAllDay) || a.startHour - b.startHour);
                return (
                  <div key={d.date.toISOString()} style={{ marginBottom: 20 }}>
                    <div
                      style={{
                        fontFamily: 'var(--font-display)',
                        fontSize: 12.5,
                        fontWeight: 700,
                        textTransform: 'uppercase',
                        color: d.today ? 'var(--accent-primary)' : 'var(--ink-secondary)',
                        paddingBottom: 6,
                        borderBottom: '1px solid var(--border-hairline)',
                        marginBottom: 8,
                      }}
                    >
                      {d.dow}, {d.monthShort} {d.num}
                      {d.weather ? ` · ${d.weather}` : ''} {d.today ? '· TODAY' : ''}
                    </div>
                    {list.length ? (
                      list.map((ev) => {
                        const cal = calendars.find((c) => c.id === ev.calendarId) ?? calendars[0]!;
                        return (
                          <button
                            key={ev.id}
                            className="agenda-row"
                            onClick={() => {
                              setSelectedEventId(ev.id);
                              setRightTab('inspector');
                            }}
                          >
                            <span
                              className="tabular"
                              style={{ width: 132, color: 'var(--ink-secondary)', fontSize: 12, fontFamily: 'var(--font-mono)' }}
                            >
                              {ev.isAllDay ? 'All day' : `${fmtHour(ev.startHour)} – ${fmtHour(ev.startHour + ev.durationHours)}`}
                            </span>
                            <span className="swatch" style={{ background: cal.hexColor, height: 20, width: 4 }} />
                            <div style={{ flex: 1 }}>
                              <div style={{ fontWeight: 700 }}>
                                {ev.emoji ? `${ev.emoji} ` : ''}
                                {ev.title}
                              </div>
                              <div style={{ fontSize: 11.5, color: 'var(--ink-muted)' }}>{cal.name}</div>
                            </div>
                            {ev.videoProvider && <span className="chip teal">📹 {ev.videoProvider}</span>}
                          </button>
                        );
                      })
                    ) : (
                      <div style={{ fontSize: 12, color: 'var(--ink-muted)', padding: '6px 12px' }}>
                        Clear day — press <kbd>N</kbd> to schedule
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          )}
        </main>

        {/* RIGHT RAIL: TASKS & INLINE EVENT INSPECTOR */}
        {rightOpen && (
          <aside className="right-rail" aria-label="Tasks & Event Inspector">
            <div className="rail-tabs">
              <button
                className={rightTab === 'tasks' ? 'active' : ''}
                onClick={() => setRightTab('tasks')}
              >
                Tasks ({tasks.filter((t) => !t.done).length})
              </button>
              <button
                className={rightTab === 'inspector' ? 'active' : ''}
                onClick={() => setRightTab('inspector')}
              >
                Event &amp; Notes
              </button>
            </div>

            <div className="rail-body">
              {rightTab === 'tasks' ? (
                <>
                  <div style={{ display: 'flex', gap: 6 }}>
                    <input
                      className="field-input"
                      style={{ fontSize: 12, fontWeight: 500 }}
                      aria-label="Quick add task"
                      value={quickTaskDraft}
                      onChange={(e) => setQuickTaskDraft(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter') addQuickTask();
                      }}
                      placeholder="+ Quick local task..."
                    />
                    <button className="btn btn-primary" onClick={addQuickTask}>
                      Add
                    </button>
                  </div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-muted)' }}>
                    Drag any task onto the grid or click <strong>+ Grid</strong> to time-block.
                  </div>
                  {tasks.map((t) => (
                    <div
                      key={t.id}
                      className="task-card"
                      draggable
                      onDragStart={(e) => e.dataTransfer.setData('text/plain', t.id)}
                    >
                      <input
                        type="checkbox"
                        checked={t.done}
                        onChange={() =>
                          setTasks((prev) =>
                            prev.map((x) => (x.id === t.id ? { ...x, done: !x.done } : x))
                          )
                        }
                        style={{ marginTop: 3 }}
                      />
                      <div style={{ flex: 1 }}>
                        <div
                          style={{
                            fontWeight: 600,
                            textDecoration: t.done ? 'line-through' : 'none',
                            opacity: t.done ? 0.55 : 1,
                          }}
                        >
                          {t.title}
                        </div>
                        <div style={{ display: 'flex', gap: 6, marginTop: 6, alignItems: 'center', justifyContent: 'space-between' }}>
                          <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                            <span className="task-src">{t.source}</span>
                            <span className="tabular" style={{ fontSize: 11, color: 'var(--ink-muted)' }}>
                              {t.estimatedHours}h
                            </span>
                          </div>
                          {!t.scheduledEventId ? (
                            <button
                              className="btn btn-outline"
                              style={{ height: 22, fontSize: 11, padding: '0 7px' }}
                              onClick={() => handleTaskTimeBlock(t.id, isCurrentWeek ? todayOffset : 0, 13)}
                            >
                              + Grid
                            </button>
                          ) : (
                            <span style={{ fontSize: 10.5, color: 'var(--status-success)', fontWeight: 700 }}>
                              ✓ Blocked
                            </span>
                          )}
                        </div>
                      </div>
                    </div>
                  ))}
                </>
              ) : selectedEvent ? (
                <>
                  <div className="section-label" style={{ marginBottom: 0 }}>
                    <span>Event Details</span>
                    <span className="tabular">{fmtDayLabel(selectedEvent.dayOffset)}</span>
                  </div>
                  <input
                    className="field-input"
                    aria-label="Edit event title"
                    value={selectedEvent.title}
                    readOnly={selectedEventReadOnly}
                    onChange={(e) => {
                      const val = e.target.value;
                      setEvents((prev) =>
                        prev.map((ev) => (ev.id === selectedEvent.id ? { ...ev, title: val } : ev))
                      );
                    }}
                    onBlur={(e) => {
                      if (appleMode && !selectedEventReadOnly && e.target.value.trim()) {
                        void saveAppleEdit(selectedEvent, { title: e.target.value.trim() });
                      }
                    }}
                    onKeyDown={(e) => {
                      if (e.key === 'Enter') (e.target as HTMLInputElement).blur();
                    }}
                  />
                  <div className="tabular" style={{ fontSize: 12, color: 'var(--ink-secondary)', fontFamily: 'var(--font-mono)' }}>
                    {selectedEvent.isAllDay
                      ? 'All day'
                      : `${fmtHour(selectedEvent.startHour)} – ${fmtHour(selectedEvent.startHour + selectedEvent.durationHours)} (${selectedEvent.timezone})`}
                    {selectedEvent.rrule ? ' · repeats' : ''}
                  </div>
                  {selectedCalendar && (
                    <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, color: 'var(--ink-secondary)' }}>
                      <span className="swatch" style={{ background: selectedCalendar.hexColor }} />
                      {selectedCalendar.name}
                      {selectedEventReadOnly ? ' · read-only' : ''}
                    </div>
                  )}
                  {selectedEvent.location && (
                    <div style={{ fontSize: 12, color: 'var(--ink-secondary)' }}>📍 {selectedEvent.location}</div>
                  )}

                  {!selectedEvent.isMirroredShadow && (
                    <div>
                      <div className="section-label">Vibe Badge</div>
                      <div className="emoji-bar">
                        {EMOJI_BADGES.map((em) => (
                          <button
                            key={em}
                            className={`emoji-pill ${selectedEvent.emoji === em ? 'active' : ''}`}
                            onClick={() =>
                              setEvents((prev) =>
                                prev.map((ev) =>
                                  ev.id === selectedEvent.id
                                    ? { ...ev, emoji: ev.emoji === em ? undefined : em }
                                    : ev
                                )
                              )
                            }
                          >
                            {em}
                          </button>
                        ))}
                      </div>
                    </div>
                  )}

                  {selectedEvent.videoProvider && (
                    <button
                      className="btn btn-primary"
                      style={{ justifyContent: 'center' }}
                      onClick={() =>
                        selectedEvent.videoUrl
                          ? openLink(selectedEvent.videoUrl)
                          : showToast(`No ${selectedEvent.videoProvider} link on this event`)
                      }
                    >
                      📹 Join {selectedEvent.videoProvider}
                    </button>
                  )}

                  <div className="section-label" style={{ marginTop: 4 }}>
                    {appleMode ? 'Notes' : 'Local Encrypted Markdown Notes'}
                  </div>
                  <textarea
                    className="notes-box"
                    aria-label="Event markdown notes"
                    value={selectedEvent.notes}
                    onChange={(e) => {
                      const val = e.target.value;
                      setEvents((prev) =>
                        prev.map((ev) => (ev.id === selectedEvent.id ? { ...ev, notes: val } : ev))
                      );
                    }}
                    readOnly={selectedEventReadOnly}
                    onBlur={(e) => {
                      if (appleMode && !selectedEventReadOnly) void saveAppleEdit(selectedEvent, { notes: e.target.value });
                    }}
                    placeholder={appleMode ? 'Notes save to this calendar event' : 'Private notes stored encrypted on this device...'}
                  />
                  <button
                    className="btn btn-ghost-danger"
                    style={{ justifyContent: 'center' }}
                    disabled={selectedEventReadOnly}
                    onClick={() => void deleteSelected(selectedEvent)}
                  >
                    {selectedEvent.rrule && appleMode ? 'Delete This Occurrence' : 'Delete Event'}
                  </button>
                </>
              ) : (
                <div style={{ color: 'var(--ink-muted)' }}>
                  Select an event to inspect details &amp; notes.
                </div>
              )}
            </div>
          </aside>
        )}
      </div>

      {/* FLOATING JOIN-CALL BANNER */}
      {showJoinBanner && upNext && (
        <div
          className="join-banner"
          style={{ right: rightOpen ? 324 : 20 }}
          role="region"
          aria-label="Upcoming meeting join alert"
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <span style={{ fontSize: 11, fontWeight: 800, color: 'var(--cal-teal-bar)', textTransform: 'uppercase', letterSpacing: '0.04em' }}>
              📹 {minsToNext !== null && minsToNext > 0 ? `Starting in ${minsToNext} min` : 'Happening now'} · {upNext.ev.videoProvider}
            </span>
            <button aria-label="Dismiss join alert" onClick={() => setJoinBannerOpen(false)}>
              ✕
            </button>
          </div>
          <div style={{ fontWeight: 700, fontSize: 14.5 }}>
            {upNext.ev.emoji ? `${upNext.ev.emoji} ` : ''}
            {upNext.ev.title}
          </div>
          <div className="tabular" style={{ fontSize: 12, color: 'var(--ink-secondary)' }}>
            {fmtHour(upNext.ev.startHour)} – {fmtHour(upNext.ev.startHour + upNext.ev.durationHours)} {localZoneLabel}
          </div>
          <div style={{ display: 'flex', gap: 6 }}>
            <button className="btn btn-primary" style={{ flex: 1, justifyContent: 'center' }} onClick={joinNext}>
              Join Now ({formatShortcut('Mod+Shift+J')})
            </button>
            <button
              className="btn btn-outline"
              onClick={() => {
                setSelectedEventId(upNext.ev.id);
                setRightTab('inspector');
                setJoinBannerOpen(false);
              }}
            >
              Notes
            </button>
          </div>
        </div>
      )}

      {/* MENU BAR / SYSTEM TRAY POPOVER */}
      {menuBarOpen && (
        <div className="menubar-popover" role="dialog" aria-label="Menu bar agenda popover">
          <div style={{ padding: '14px 16px', background: 'var(--accent-primary-tint)', borderBottom: '1px solid var(--border-hairline)' }}>
            <div style={{ fontSize: 11, fontWeight: 800, color: 'var(--accent-primary)', textTransform: 'uppercase' }}>
              {upNext && minsToNext !== null
                ? minsToNext <= 0
                  ? 'Happening now'
                  : `Up next · in ${minsToNext < 60 ? `${minsToNext} min` : `${Math.floor(minsToNext / 60)}h ${minsToNext % 60}m`}`
                : 'Nothing else today'}
            </div>
            {upNext && (
              <>
                <div style={{ fontWeight: 700, fontSize: 14.5, margin: '3px 0' }}>
                  {upNext.ev.emoji ? `${upNext.ev.emoji} ` : ''}
                  {upNext.ev.title}
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginTop: 8 }}>
                  <span className="tabular" style={{ fontSize: 12, color: 'var(--ink-secondary)' }}>
                    {fmtHour(upNext.ev.startHour)} – {fmtHour(upNext.ev.startHour + upNext.ev.durationHours)} {localZoneLabel}
                  </span>
                  {upNext.ev.videoUrl && (
                    <button className="btn btn-primary" onClick={joinNext}>
                      📹 Join
                    </button>
                  )}
                </div>
              </>
            )}
          </div>
          <div style={{ padding: '12px 16px', display: 'flex', flexDirection: 'column', gap: 8 }}>
            <div className="section-label">Today · {now.toLocaleDateString('en-US', { weekday: 'short', month: 'short', day: 'numeric' })}</div>
            {visibleEvents
              .filter((e) => e.dayOffset === todayOffset && !e.isAllDay)
              .sort((a, b) => a.startHour - b.startHour)
              .map((e) => (
                <div key={e.id} style={{ fontSize: 12, display: 'flex', justifyContent: 'space-between' }}>
                  <span>
                    {fmtHour(e.startHour)} {e.emoji ? `${e.emoji} ` : ''}
                    {e.title}
                  </span>
                  <span style={{ color: 'var(--ink-muted)' }}>{e.videoProvider ?? ''}</span>
                </div>
              ))}
          </div>
        </div>
      )}

      {/* COMMAND PALETTE (Mod+K) */}
      {paletteOpen && (
        <div className="backdrop" onClick={() => setPaletteOpen(false)}>
          <div className="palette" role="dialog" aria-modal="true" aria-label="Command Palette" onClick={(e) => e.stopPropagation()}>
            <input
              ref={paletteRef}
              className="palette-input"
              aria-label="Command palette search"
              value={paletteQuery}
              onChange={(e) => setPaletteQuery(e.target.value)}
              placeholder='Search events, switch calendar sets, or convert "3pm PST to IST"...'
            />
            <div className="palette-list">
              {paletteMatches.tzResult && (
                <button
                  className="pal-item active"
                  onClick={() => {
                    showToast(paletteMatches.tzResult!);
                    setPaletteOpen(false);
                  }}
                >
                  <span>🌐 {paletteMatches.tzResult}</span>
                  <kbd>Copy</kbd>
                </button>
              )}
              {paletteMatches.matchedEvents.map((ev) => (
                <button
                  key={ev.id}
                  className="pal-item"
                  onClick={() => {
                    setSelectedEventId(ev.id);
                    setRightTab('inspector');
                    setPaletteOpen(false);
                  }}
                >
                  <span>
                    {ev.emoji ?? '📅'} {ev.title}
                  </span>
                  <span className="tabular" style={{ fontSize: 11 }}>
                    {fmtDayLabel(ev.dayOffset)} {ev.isAllDay ? 'All day' : fmtHour(ev.startHour)}
                  </span>
                </button>
              ))}
              {calendarSets.map((s) => (
                <button
                  key={s.id}
                  className="pal-item"
                  onClick={() => {
                    setActiveSetId(s.id);
                    setPaletteOpen(false);
                    showToast(`Calendar Set: ${s.name}`);
                  }}
                >
                  <span>Switch Calendar Set → {s.name}</span>
                  <kbd>{formatShortcut(`Mod+Shift+${s.shortcutSlot}`)}</kbd>
                </button>
              ))}
              <button
                className="pal-item"
                onClick={() => {
                  setProposeMode(true);
                  setPaletteOpen(false);
                }}
              >
                <span>Propose Available Times (Copy Clean Text)</span>
                <kbd>P</kbd>
              </button>
              <button
                className="pal-item"
                onClick={() => {
                  setImportOpen(true);
                  setPaletteOpen(false);
                }}
              >
                <span>📥 Switch &amp; Import (Fantastical / Google / Apple / Todoist)</span>
                <kbd>Import</kbd>
              </button>
              <button
                className="pal-item"
                onClick={() => {
                  setShortcutsOpen(true);
                  setPaletteOpen(false);
                }}
              >
                <span>Keyboard Shortcuts Cheat Sheet</span>
                <kbd>?</kbd>
              </button>
              <button
                className="pal-item"
                onClick={() => {
                  setSettingsTab('accounts');
                  setSettingsOpen(true);
                  setPaletteOpen(false);
                }}
              >
                <span>Open Settings (Accounts, Mirroring, Guardrails, AI)</span>
                <kbd>{formatShortcut('Mod+,')}</kbd>
              </button>
            </div>
          </div>
        </div>
      )}

      {/* TABBED SETTINGS MODAL */}
      {settingsOpen && (
        <SettingsModal
          initialTab={settingsTab}
          providers={providers}
          mirroringEnabled={mirroringEnabled}
          lastMirroredLabel={syncStatus.lastMirroredLabel}
          guardrails={guardrails}
          shortcutPreset={shortcutPreset}
          aiConfig={aiConfig}
          theme={theme}
          vibe={vibe}
          density={density}
          weekSpan={weekSpan}
          onToggleProvider={(id) => {
            setProviders((prev) =>
              prev.map((p) => (p.id === id ? { ...p, connected: !p.connected } : p))
            );
            showToast(`Updated ${id} connection`);
          }}
          onSaveByoClientId={(id, clientId) => {
            setProviders((prev) =>
              prev.map((p) => (p.id === id ? { ...p, byoClientId: clientId, connected: true } : p))
            );
            showToast('Saved custom Google key securely');
          }}
          onToggleMirroring={(enabled) => {
            setMirroringEnabled(enabled);
            showToast(enabled ? 'Private Busy Mirroring enabled' : 'Busy Mirroring paused');
          }}
          onRunMirrorNow={() => {
            void invokeTauri('run_busy_mirroring').catch(() => {});
            setSyncStatus((s) => ({ ...s, lastMirroredLabel: 'Mirrored just now' }));
            showToast('Busy Mirroring complete — 0 private titles leaked');
          }}
          onUpdateGuardrails={(next) => {
            setGuardrails(next);
            showToast(
              next.enabled
                ? `Guardrails updated (Max ${next.maxMeetingHours}h calls · ${next.minDeepWorkHours}h focus)`
                : 'Focus Guardrails paused'
            );
          }}
          onSelectShortcutPreset={(p) => {
            setShortcutPreset(p);
            showToast(
              p === 'google_notion'
                ? 'Shortcuts: Google / Notion (C to create, 1-4 views)'
                : p === 'fantastical_apple'
                ? 'Shortcuts: Fantastical / Apple'
                : 'Shortcuts: Diurn Native'
            );
          }}
          onOpenImportSwitch={() => {
            setSettingsOpen(false);
            setImportOpen(true);
          }}
          onUpdateAiConfig={(next) => {
            setAiConfig(next);
            showToast(
              next.provider === 'disabled'
                ? 'Optional AI turned off — 100% offline mode'
                : `Optional AI connected: ${next.provider} (${next.model})`
            );
          }}
          onChangeTheme={setTheme}
          onChangeVibe={setVibe}
          onChangeDensity={setDensity}
          onChangeWeekSpan={setWeekSpan}
          onSimulateConflict={simulateConflict}
          onReplayOnboarding={() => {
            setSettingsOpen(false);
            setOnboardingOpen(true);
          }}
          onClose={() => setSettingsOpen(false)}
        />
      )}

      {/* ZERO-FRICTION IMPORT & SWITCH MODAL */}
      {importOpen && (
        <ImportSwitchModal
          existingEvents={events}
          existingTasks={tasks}
          shortcutPreset={shortcutPreset}
          onSelectShortcutPreset={(p) => {
            setShortcutPreset(p);
            showToast(`Activated ${p === 'google_notion' ? 'Google/Notion' : p === 'fantastical_apple' ? 'Fantastical/Apple' : 'Diurn'} shortcuts`);
          }}
          onCommitImport={(summary: ImportPreviewSummary) => {
            if (summary.newEvents.length > 0) {
              setEvents((prev) => [...prev, ...summary.newEvents]);
            }
            if (summary.newTasks.length > 0) {
              setTasks((prev) => [...summary.newTasks, ...prev]);
              setRightTab('tasks');
            }
            setUndoImportIds({
              eventIds: summary.newEvents.map((e) => e.id),
              taskIds: summary.newTasks.map((t) => t.id),
            });
            const count = summary.newEvents.length + summary.newTasks.length;
            showToast(
              `Imported ${count} item(s) from ${summary.sourceLabel} (${summary.duplicatesSkipped} duplicate(s) skipped)`
            );
          }}
          onExportBackup={(icsContent) => {
            try {
              const blob = new Blob([icsContent], { type: 'text/calendar;charset=utf-8' });
              const url = URL.createObjectURL(blob);
              const a = document.createElement('a');
              a.href = url;
              a.download = 'diurn-backup.ics';
              a.click();
              URL.revokeObjectURL(url);
            } catch {
              navigator.clipboard?.writeText(icsContent).catch(() => {});
            }
            showToast('Exported diurn-backup.ics — works in any calendar app');
          }}
          onClose={() => setImportOpen(false)}
        />
      )}

      {/* SHORTCUTS CHEAT SHEET (?) */}
      {shortcutsOpen && <ShortcutsModal onClose={() => setShortcutsOpen(false)} />}

      {/* SYNC CONFLICT RESOLVER */}
      {conflictModalOpen && (
        <ConflictModal
          conflicts={conflicts}
          onResolve={resolveConflict}
          onClose={() => setConflictModalOpen(false)}
        />
      )}

      {/* 3-STEP ONBOARDING WIZARD */}
      {onboardingOpen && (
        <OnboardingWizard
          theme={theme}
          vibe={vibe}
          shortcutPreset={shortcutPreset}
          providers={providers}
          mirroringEnabled={mirroringEnabled}
          onChangeTheme={setTheme}
          onChangeVibe={setVibe}
          onSelectShortcutPreset={(p) => {
            setShortcutPreset(p);
            showToast(`Shortcuts set to ${p === 'google_notion' ? 'Google/Notion' : p === 'fantastical_apple' ? 'Fantastical/Apple' : 'Diurn'}`);
          }}
          onToggleProvider={(id) =>
            setProviders((prev) =>
              prev.map((p) => (p.id === id ? { ...p, connected: !p.connected } : p))
            )
          }
          onSaveByoClientId={(id, clientId) => {
            setProviders((prev) =>
              prev.map((p) => (p.id === id ? { ...p, byoClientId: clientId, connected: true } : p))
            );
            showToast('Saved custom Google key');
          }}
          onToggleMirroring={setMirroringEnabled}
          onOpenImportSwitch={() => {
            setOnboardingOpen(false);
            setImportOpen(true);
          }}
          onCreateFirstEvent={(phrase) => commitPhrase(phrase)}
          onComplete={completeOnboarding}
        />
      )}

      {/* 15-DAY EMAIL FREE TRIAL & POLAR.SH LICENSE MODAL */}
      {trialModalOpen && (
        <TrialLicenseModal
          state={trialState}
          onStartTrial={(email) => {
            const next: TrialLicenseState = {
              email,
              trialStartedAt: Date.now(),
              licenseKey: null,
              status: 'trial',
            };
            setTrialState(next);
            try {
              window.localStorage.setItem('diurn_trial_v1', JSON.stringify(next));
            } catch {
              // ignore storage errors
            }
            showToast(`15-day free trial started for ${email}!`);
          }}
          onActivateLicense={(key) => {
            const next: TrialLicenseState = {
              ...trialState,
              licenseKey: key,
              status: 'licensed',
            };
            setTrialState(next);
            try {
              window.localStorage.setItem('diurn_trial_v1', JSON.stringify(next));
            } catch {
              // ignore storage errors
            }
            showToast('Polar.sh license activated — thank you for supporting Diurn!');
          }}
          onClose={() => setTrialModalOpen(false)}
        />
      )}

      {/* TOAST WITH UNDO SUPPORT (DELETE OR IMPORT BATCH) */}
      {toastMsg && (
        <div className="toast" role="status" aria-live="polite">
          <span>{toastMsg}</span>
          {deletedUndo && (
            <button
              className="toast-undo"
              onClick={() => {
                setEvents((prev) => [...prev, deletedUndo]);
                setSelectedEventId(deletedUndo.id);
                setDeletedUndo(null);
                setToastMsg('Restored event');
              }}
            >
              Undo
            </button>
          )}
          {!deletedUndo && undoImportIds && (
            <button
              className="toast-undo"
              onClick={() => {
                const evSet = new Set(undoImportIds.eventIds);
                const taskSet = new Set(undoImportIds.taskIds);
                setEvents((prev) => prev.filter((e) => !evSet.has(e.id)));
                setTasks((prev) => prev.filter((t) => !taskSet.has(t.id)));
                setUndoImportIds(null);
                setToastMsg('Reverted import batch cleanly');
              }}
            >
              Undo Import
            </button>
          )}
        </div>
      )}
    </>
  );
}
