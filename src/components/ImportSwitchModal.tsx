import { useRef, useState } from 'react';
import {
  exportEventsToIcs,
  previewCsvText,
  previewIcsText,
  SAMPLE_CSV_TODOIST,
  SAMPLE_ICS_FANTASTICAL,
} from '../lib/migration';
import type {
  CalendarEvent,
  ImportPreviewSummary,
  ShortcutPreset,
  TaskRecord,
} from '../lib/types';

interface ImportSwitchModalProps {
  existingEvents: CalendarEvent[];
  existingTasks: TaskRecord[];
  shortcutPreset: ShortcutPreset;
  onSelectShortcutPreset: (preset: ShortcutPreset) => void;
  onCommitImport: (summary: ImportPreviewSummary) => void;
  onExportBackup: (icsContent: string) => void;
  onClose: () => void;
}

type SourceAppId = 'google' | 'fantastical' | 'apple' | 'outlook' | 'notion' | 'todoist';

const SOURCES: Array<{
  id: SourceAppId;
  name: string;
  badge: string;
  mode: 'live_or_ics' | 'csv';
  tip: string;
  recommendedKeymap: ShortcutPreset;
}> = [
  {
    id: 'fantastical',
    name: 'Fantastical',
    badge: 'Save $37+/yr',
    mode: 'live_or_ics',
    tip: 'Connect the same Google, Outlook, or iCloud accounts for instant sync — or drop an exported .ics file below.',
    recommendedKeymap: 'fantastical_apple',
  },
  {
    id: 'google',
    name: 'Google Calendar',
    badge: 'Instant Sync',
    mode: 'live_or_ics',
    tip: 'Sign in with Google for automatic two-way sync, or drop a downloaded Google Calendar .ics file below.',
    recommendedKeymap: 'google_notion',
  },
  {
    id: 'apple',
    name: 'Apple Calendar',
    badge: 'Mac & Windows',
    mode: 'live_or_ics',
    tip: 'Syncs directly with Apple iCloud — or drop any exported .ics file from Apple Calendar.',
    recommendedKeymap: 'fantastical_apple',
  },
  {
    id: 'outlook',
    name: 'Outlook / M365',
    badge: 'Work & Personal',
    mode: 'live_or_ics',
    tip: 'Connect your Microsoft 365 or Outlook account directly, or drop an exported .ics file below.',
    recommendedKeymap: 'diurn',
  },
  {
    id: 'notion',
    name: 'Notion Calendar',
    badge: 'Works Offline',
    mode: 'live_or_ics',
    tip: 'Connect your same Google or iCloud calendars — and keep your Notion keyboard shortcuts (C, 1–4)!',
    recommendedKeymap: 'google_notion',
  },
  {
    id: 'todoist',
    name: 'Todoist / CSV Tasks',
    badge: 'Tasks & Due Dates',
    mode: 'csv',
    tip: 'Drop any Todoist or Notion task CSV export to pull in your to-dos for drag-and-drop time-blocking.',
    recommendedKeymap: 'diurn',
  },
];

export function ImportSwitchModal({
  existingEvents,
  existingTasks,
  shortcutPreset,
  onSelectShortcutPreset,
  onCommitImport,
  onExportBackup,
  onClose,
}: ImportSwitchModalProps) {
  const [sourceId, setSourceId] = useState<SourceAppId>('fantastical');
  const [preview, setPreview] = useState<ImportPreviewSummary | null>(null);
  const [dragActive, setDragActive] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);

  const activeSource = SOURCES.find((s) => s.id === sourceId) ?? SOURCES[0]!;

  const inspectPayload = (text: string, filename: string) => {
    const isCsv = filename.toLowerCase().endsWith('.csv') || activeSource.mode === 'csv';
    const summary = isCsv
      ? previewCsvText(text, existingTasks, activeSource.name)
      : previewIcsText(text, existingEvents, 'work', activeSource.name);
    setPreview(summary);
  };

  const handleFiles = (files: FileList | null) => {
    const file = files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => inspectPayload(String(reader.result ?? ''), file.name);
    reader.readAsText(file);
  };

  return (
    <div className="backdrop" onClick={onClose}>
      <div
        className="modal-card"
        style={{ width: 680 }}
        role="dialog"
        aria-modal="true"
        aria-label="Import and Switch to Diurn"
        onClick={(e) => e.stopPropagation()}
      >
        <div
          style={{
            padding: '15px 20px',
            borderBottom: '1px solid var(--border-hairline)',
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
          }}
        >
          <div>
            <strong style={{ fontFamily: 'var(--font-display)', fontSize: 16 }}>
              🚀 Switch to Diurn in 60 Seconds
            </strong>
            <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
              No duplicate events · Keep your keyboard shortcuts · One-click Undo · Export anytime
            </div>
          </div>
          <button className="btn" aria-label="Close Import Modal" onClick={onClose}>
            ✕
          </button>
        </div>

        <div style={{ padding: '16px 20px', overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 14 }}>
          {/* 1. PICK PREVIOUS APP */}
          <div>
            <div className="section-label">1. Where are you switching from?</div>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 8 }}>
              {SOURCES.map((src) => (
                <button
                  key={src.id}
                  className={`vibe-tile ${sourceId === src.id ? 'active' : ''}`}
                  style={{ alignItems: 'flex-start', padding: '10px 12px', gap: 3 }}
                  onClick={() => {
                    setSourceId(src.id);
                    setPreview(null);
                  }}
                >
                  <span style={{ fontSize: 13 }}>{src.name}</span>
                  <span style={{ fontSize: 10.5, color: 'var(--ink-muted)', fontWeight: 600 }}>
                    {src.badge}
                  </span>
                </button>
              ))}
            </div>
          </div>

          {/* 2. MUSCLE MEMORY PRESET */}
          <div className="provider-card" style={{ padding: '10px 14px' }}>
            <div>
              <div style={{ fontWeight: 700, fontSize: 12.5 }}>
                ⌨️ Keep your {activeSource.name} keyboard muscle memory
              </div>
              <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                {activeSource.tip}
              </div>
            </div>
            <button
              className={`btn ${shortcutPreset === activeSource.recommendedKeymap ? 'btn-outline' : 'btn-primary'}`}
              style={{ flexShrink: 0 }}
              onClick={() => onSelectShortcutPreset(activeSource.recommendedKeymap)}
            >
              {shortcutPreset === activeSource.recommendedKeymap
                ? '✓ Keymap Active'
                : `Use ${activeSource.recommendedKeymap === 'google_notion' ? 'Google/Notion (C, 1-4)' : activeSource.recommendedKeymap === 'fantastical_apple' ? 'Apple/Fantastical' : 'Diurn'} Keys`}
            </button>
          </div>

          {/* 3. DRAG & DROP / DRY-RUN PREVIEW */}
          <div>
            <div className="section-label">
              <span>2. Drop your {activeSource.mode === 'csv' ? '.csv' : '.ics'} export (Preview first — duplicates skipped automatically)</span>
              <button
                style={{ color: 'var(--accent-primary)', fontWeight: 700, fontSize: 11 }}
                onClick={() =>
                  inspectPayload(
                    activeSource.mode === 'csv' ? SAMPLE_CSV_TODOIST : SAMPLE_ICS_FANTASTICAL,
                    activeSource.mode === 'csv' ? 'sample-todoist.csv' : `sample-${activeSource.id}.ics`
                  )
                }
              >
                Try Sample {activeSource.name} Export ✨
              </button>
            </div>

            <div
              className={`dropzone ${dragActive ? 'active' : ''}`}
              onDragOver={(e) => {
                e.preventDefault();
                setDragActive(true);
              }}
              onDragLeave={() => setDragActive(false)}
              onDrop={(e) => {
                e.preventDefault();
                setDragActive(false);
                handleFiles(e.dataTransfer.files);
              }}
              onClick={() => fileRef.current?.click()}
            >
              <input
                ref={fileRef}
                type="file"
                accept=".ics,.csv,.txt"
                style={{ display: 'none' }}
                aria-label="Upload calendar ICS or CSV file"
                onChange={(e) => handleFiles(e.target.files)}
              />
              <div style={{ fontWeight: 700, fontSize: 13 }}>
                📥 Drop <code>.ics</code> or <code>.csv</code> file here, or click to browse
              </div>
              <div style={{ fontSize: 11.5, color: 'var(--ink-muted)' }}>
                Processed 100% locally on your device · Nothing is ever uploaded
              </div>
            </div>
          </div>

          {preview && (
            <div className="provider-card connected" style={{ flexDirection: 'column', alignItems: 'stretch', gap: 10 }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                <strong style={{ fontSize: 13 }}>Import Preview ({preview.sourceLabel})</strong>
                <span className="chip teal">0% risk · Reversible</span>
              </div>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: 7 }}>
                {preview.newEvents.length > 0 && (
                  <span className="chip blue">+{preview.newEvents.length} New Event(s)</span>
                )}
                {preview.newTasks.length > 0 && (
                  <span className="chip plum">+{preview.newTasks.length} New Task(s)</span>
                )}
                {preview.recurringCount > 0 && (
                  <span className="chip amber">🔁 {preview.recurringCount} Recurring Series</span>
                )}
                <span className="chip">
                  🛡️ {preview.duplicatesSkipped} Duplicate(s) Auto-Skipped
                </span>
              </div>
              <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8 }}>
                <button className="btn btn-outline" onClick={() => setPreview(null)}>
                  Clear
                </button>
                <button
                  className="btn btn-primary"
                  disabled={preview.newEvents.length === 0 && preview.newTasks.length === 0}
                  onClick={() => {
                    onCommitImport(preview);
                    onClose();
                  }}
                >
                  Import {preview.newEvents.length + preview.newTasks.length} Item(s) Now →
                </button>
              </div>
            </div>
          )}

          {/* 4. ZERO LOCK-IN PORTABLE EXPORT */}
          <div className="provider-card" style={{ borderStyle: 'dashed' }}>
            <div>
              <div style={{ fontWeight: 700, fontSize: 12.5 }}>📦 Zero Lock-In — Leave Anytime</div>
              <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                Export your entire Diurn calendar as a standard <code>.ics</code> file anytime.
              </div>
            </div>
            <button
              className="btn btn-outline"
              onClick={() => onExportBackup(exportEventsToIcs(existingEvents))}
            >
              Export .ics Backup
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
