import { useMemo, useState } from 'react';
import { parseNlpLocal } from '../lib/ipc';
import type { AccentVibe, ProviderConnection, ShortcutPreset, ThemeMode } from '../lib/types';

interface OnboardingWizardProps {
  theme: ThemeMode;
  vibe: AccentVibe;
  shortcutPreset: ShortcutPreset;
  providers: ProviderConnection[];
  mirroringEnabled: boolean;
  onChangeTheme: (t: ThemeMode) => void;
  onChangeVibe: (v: AccentVibe) => void;
  onSelectShortcutPreset: (p: ShortcutPreset) => void;
  onToggleProvider: (id: ProviderConnection['id']) => void;
  onSaveByoClientId: (id: ProviderConnection['id'], clientId: string) => void;
  onToggleMirroring: (enabled: boolean) => void;
  onOpenImportSwitch: () => void;
  onCreateFirstEvent: (phrase: string) => void;
  onComplete: () => void;
}

const VIBES: Array<{ id: AccentVibe; label: string; grad: string }> = [
  { id: 'indigo', label: 'Electric Indigo', grad: 'linear-gradient(135deg,#6366f1,#ec4899)' },
  { id: 'lime', label: 'Hyper Mint', grad: 'linear-gradient(135deg,#059669,#84cc16)' },
  { id: 'coral', label: 'Sunset Pop', grad: 'linear-gradient(135deg,#f97316,#f43f5e)' },
  { id: 'berry', label: 'Cyber Berry', grad: 'linear-gradient(135deg,#d946ef,#3b82f6)' },
];

const NLP_PRESETS = [
  'Coffee with Priya tomorrow 4:30pm at Third Wave /Personal',
  'Design Critique Thu 2pm-3pm on Zoom /Work remind 10m',
  'todo: ship launch tweet by Fri 5pm /Work',
];

export function OnboardingWizard({
  theme,
  vibe,
  shortcutPreset,
  providers,
  mirroringEnabled,
  onChangeTheme,
  onChangeVibe,
  onSelectShortcutPreset,
  onToggleProvider,
  onSaveByoClientId,
  onToggleMirroring,
  onOpenImportSwitch,
  onCreateFirstEvent,
  onComplete,
}: OnboardingWizardProps) {
  const [step, setStep] = useState<1 | 2 | 3>(1);
  const [showByoGoogle, setShowByoGoogle] = useState(false);
  const [byoInput, setByoInput] = useState('');
  const [samplePhrase, setSamplePhrase] = useState(NLP_PRESETS[0]!);

  const preview = useMemo(
    () => (samplePhrase.trim() ? parseNlpLocal(samplePhrase) : null),
    [samplePhrase]
  );

  const finishWithPhrase = () => {
    if (samplePhrase.trim()) {
      onCreateFirstEvent(samplePhrase.trim());
    }
    onComplete();
  };

  return (
    <div className="backdrop" role="presentation" onClick={onComplete}>
      <div
        className="onboard-card"
        role="dialog"
        aria-modal="true"
        aria-label="Welcome to Diurn Onboarding"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="onboard-hero">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <div className="step-dots" aria-label={`Step ${step} of 3`}>
              {[1, 2, 3].map((n) => (
                <div
                  key={n}
                  className={`step-dot ${step === n ? 'active' : step > n ? 'done' : ''}`}
                />
              ))}
            </div>
            <button
              className="btn"
              style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}
              onClick={onComplete}
            >
              Skip setup ✕
            </button>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <span className="brand-mark" style={{ width: 32, height: 32, fontSize: 16 }}>
              D
            </span>
            <div>
              <h2
                style={{
                  fontFamily: 'var(--font-display)',
                  fontSize: 20,
                  fontWeight: 700,
                  letterSpacing: '-0.03em',
                }}
              >
                {step === 1 && 'Make your calendar feel alive.'}
                {step === 2 && 'Plug in your calendars (or stay 100% local).'}
                {step === 3 && 'Try < 1ms offline natural language.'}
              </h2>
              <p style={{ fontSize: 12.5, color: 'var(--ink-secondary)' }}>
                {step === 1 &&
                  'Encrypted on your device. Zero Diurn servers. Zero subscriptions. Pick your vibe.'}
                {step === 2 &&
                  'Direct sync with Google, Outlook M365, and iCloud. Credentials never leave your OS Keychain.'}
                {step === 3 &&
                  'Type like you text. Works on a flight with zero AI required.'}
              </p>
            </div>
          </div>
        </div>

        <div style={{ padding: '20px 26px', display: 'flex', flexDirection: 'column', gap: 16 }}>
          {step === 1 && (
            <>
              <div>
                <div className="section-label">1. Surface Mode</div>
                <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 10 }}>
                  <button
                    className={`vibe-tile ${theme === 'dark' ? 'active' : ''}`}
                    style={{ flexDirection: 'row', justifyContent: 'center', padding: 13 }}
                    onClick={() => onChangeTheme('dark')}
                  >
                    <span>🌙 Midnight Neon</span>
                  </button>
                  <button
                    className={`vibe-tile ${theme === 'light' ? 'active' : ''}`}
                    style={{ flexDirection: 'row', justifyContent: 'center', padding: 13 }}
                    onClick={() => onChangeTheme('light')}
                  >
                    <span>☀️ Daybreak Pop</span>
                  </button>
                </div>
              </div>

              <div>
                <div className="section-label">2. Accent Energy (Okabe-Ito event contrast preserved)</div>
                <div className="vibe-grid">
                  {VIBES.map((v) => (
                    <button
                      key={v.id}
                      className={`vibe-tile ${vibe === v.id ? 'active' : ''}`}
                      onClick={() => onChangeVibe(v.id)}
                    >
                      <span className="vibe-orb" style={{ background: v.grad }} />
                      <span>{v.label}</span>
                    </button>
                  ))}
                </div>
              </div>

              <div
                style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  paddingTop: 6,
                }}
              >
                <span style={{ fontSize: 11.5, color: 'var(--ink-muted)' }}>
                  Takes under 60 seconds · Change anytime
                </span>
                <button className="btn btn-primary" onClick={() => setStep(2)}>
                  Next: Calendars →
                </button>
              </div>
            </>
          )}

          {step === 2 && (
            <>
              <div style={{ display: 'flex', flexDirection: 'column', gap: 9 }}>
                {providers.map((p) => (
                  <div
                    key={p.id}
                    className={`provider-card ${p.connected ? 'connected' : ''}`}
                  >
                    <div>
                      <div style={{ fontWeight: 700, fontSize: 13 }}>{p.name}</div>
                      <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                        {p.subtitle}
                      </div>
                      {p.id === 'google' && (
                        <button
                          style={{
                            fontSize: 11,
                            color: 'var(--accent-primary)',
                            fontWeight: 600,
                            marginTop: 4,
                          }}
                          onClick={() => setShowByoGoogle((v) => !v)}
                        >
                          {showByoGoogle ? 'Hide BYO OAuth Client ID' : 'Use BYO Google Cloud OAuth Client ID ▾'}
                        </button>
                      )}
                      {p.id === 'google' && showByoGoogle && (
                        <div style={{ display: 'flex', gap: 6, marginTop: 6 }}>
                          <input
                            className="field-input"
                            style={{ fontSize: 11.5, padding: '5px 8px' }}
                            value={byoInput}
                            onChange={(e) => setByoInput(e.target.value)}
                            placeholder="123456-abc.apps.googleusercontent.com"
                            aria-label="BYO Google OAuth Client ID"
                          />
                          <button
                            className="btn btn-outline"
                            onClick={() => {
                              if (byoInput.trim()) {
                                onSaveByoClientId('google', byoInput.trim());
                                setShowByoGoogle(false);
                              }
                            }}
                          >
                            Save
                          </button>
                        </div>
                      )}
                    </div>
                    <button
                      className={`btn ${p.connected ? 'btn-outline' : 'btn-primary'}`}
                      onClick={() => onToggleProvider(p.id)}
                    >
                      {p.connected ? '✓ Connected' : 'Connect'}
                    </button>
                  </div>
                ))}
              </div>

              <label
                className="provider-card"
                style={{ cursor: 'pointer', borderStyle: 'dashed' }}
              >
                <div>
                  <div style={{ fontWeight: 700, fontSize: 12.5 }}>
                    🛡️ Auto-protect Personal ↔ Work with Busy Mirroring
                  </div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                    Blocks &ldquo;Personal — Busy&rdquo; on Work without ever exposing private titles.
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={mirroringEnabled}
                  onChange={(e) => onToggleMirroring(e.target.checked)}
                />
              </label>

              <div className="provider-card" style={{ padding: '10px 14px' }}>
                <div>
                  <div style={{ fontWeight: 700, fontSize: 12 }}>
                    ⌨️ Switching from another app? Keep your shortcuts
                  </div>
                  <div style={{ display: 'flex', gap: 6, marginTop: 6, flexWrap: 'wrap' }}>
                    {([
                      { id: 'diurn', label: 'Diurn (N, D/W/M)' },
                      { id: 'google_notion', label: 'Google / Notion (C, 1-4)' },
                      { id: 'fantastical_apple', label: 'Fantastical / Apple' },
                    ] as Array<{ id: ShortcutPreset; label: string }>).map((k) => (
                      <button
                        key={k.id}
                        className={`chip chip-btn ${shortcutPreset === k.id ? 'blue' : ''}`}
                        onClick={() => onSelectShortcutPreset(k.id)}
                      >
                        {k.label}
                      </button>
                    ))}
                  </div>
                </div>
                <button
                  className="btn btn-outline"
                  style={{ flexShrink: 0 }}
                  onClick={onOpenImportSwitch}
                >
                  📥 Import .ics / .csv
                </button>
              </div>

              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                <button className="btn btn-outline" onClick={() => setStep(1)}>
                  ← Back
                </button>
                <div style={{ display: 'flex', gap: 8 }}>
                  <button className="btn" onClick={() => setStep(3)}>
                    Start 100% Local
                  </button>
                  <button className="btn btn-primary" onClick={() => setStep(3)}>
                    Next: Try Magic Bar →
                  </button>
                </div>
              </div>
            </>
          )}

          {step === 3 && (
            <>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6 }}>
                {NLP_PRESETS.map((preset) => (
                  <button
                    key={preset}
                    className={`chip chip-btn ${samplePhrase === preset ? 'blue' : ''}`}
                    onClick={() => setSamplePhrase(preset)}
                  >
                    ✨ {preset.slice(0, 34)}...
                  </button>
                ))}
              </div>

              <div className="nlp-input-wrap">
                <span className="nlp-spark">⚡</span>
                <input
                  className="nlp-input"
                  aria-label="Onboarding NLP playground"
                  value={samplePhrase}
                  onChange={(e) => setSamplePhrase(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      e.preventDefault();
                      finishWithPhrase();
                    }
                  }}
                />
              </div>

              {preview && (
                <div className="nlp-chips">
                  <span className="chip">{preview.isTask ? '☑ Task' : '📅 Event'}: {preview.title}</span>
                  {preview.calendarHint && <span className="chip blue">/{preview.calendarHint}</span>}
                  {preview.videoProvider && <span className="chip teal">📹 {preview.videoProvider}</span>}
                  {preview.location && <span className="chip amber">📍 {preview.location}</span>}
                  {preview.remindMinutes && <span className="chip plum">🔔 {preview.remindMinutes}m</span>}
                  <span className="chip rose">0.49ms · 100% offline</span>
                </div>
              )}

              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', paddingTop: 4 }}>
                <button className="btn btn-outline" onClick={() => setStep(2)}>
                  ← Back
                </button>
                <button className="btn btn-primary" onClick={finishWithPhrase}>
                  Create &amp; Launch Diurn 🚀
                </button>
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
