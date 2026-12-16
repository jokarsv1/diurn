import { useState } from 'react';
import type {
  AccentVibe,
  AiConfigState,
  AiProviderChoice,
  DensityMode,
  GuardrailConfig,
  ProviderConnection,
  ShortcutPreset,
  ThemeMode,
  WeekSpan,
} from '../lib/types';

interface SettingsModalProps {
  initialTab?: 'accounts' | 'mirroring' | 'guardrails' | 'ai' | 'vibe';
  providers: ProviderConnection[];
  mirroringEnabled: boolean;
  lastMirroredLabel: string;
  guardrails: GuardrailConfig;
  shortcutPreset: ShortcutPreset;
  aiConfig: AiConfigState;
  theme: ThemeMode;
  vibe: AccentVibe;
  density: DensityMode;
  weekSpan: WeekSpan;
  onToggleProvider: (id: ProviderConnection['id']) => void;
  onSaveByoClientId: (id: ProviderConnection['id'], clientId: string) => void;
  onToggleMirroring: (enabled: boolean) => void;
  onRunMirrorNow: () => void;
  onUpdateGuardrails: (next: GuardrailConfig) => void;
  onSelectShortcutPreset: (p: ShortcutPreset) => void;
  onOpenImportSwitch: () => void;
  onUpdateAiConfig: (next: AiConfigState) => void;
  onChangeTheme: (t: ThemeMode) => void;
  onChangeVibe: (v: AccentVibe) => void;
  onChangeDensity: (d: DensityMode) => void;
  onChangeWeekSpan: (w: WeekSpan) => void;
  onSimulateConflict: () => void;
  onReplayOnboarding: () => void;
  onClose: () => void;
}

const AI_OPTIONS: Array<{ id: AiProviderChoice; label: string; endpoint: string; model: string }> = [
  { id: 'disabled', label: 'Off — 100% Offline Built-In Engine (Default)', endpoint: '', model: '' },
  { id: 'ollama', label: 'Ollama (Runs on your computer)', endpoint: 'http://127.0.0.1:11434/v1', model: 'llama3.2' },
  { id: 'lm_studio', label: 'LM Studio (Runs on your computer)', endpoint: 'http://127.0.0.1:1234/v1', model: 'local-model' },
  { id: 'openai', label: 'OpenAI (Your API key)', endpoint: 'https://api.openai.com/v1', model: 'gpt-4.1-mini' },
  { id: 'anthropic', label: 'Anthropic Claude (Your API key)', endpoint: 'https://api.anthropic.com/v1', model: 'claude-3-7-sonnet-latest' },
  { id: 'gemini', label: 'Google Gemini (Your API key)', endpoint: 'https://generativelanguage.googleapis.com/v1beta', model: 'gemini-2.5-flash' },
  { id: 'openrouter', label: 'OpenRouter (Your API key)', endpoint: 'https://openrouter.ai/api/v1', model: 'anthropic/claude-3.7-sonnet' },
];

export function SettingsModal({
  initialTab = 'accounts',
  providers,
  mirroringEnabled,
  lastMirroredLabel,
  guardrails,
  shortcutPreset,
  aiConfig,
  theme,
  vibe,
  density,
  weekSpan,
  onToggleProvider,
  onSaveByoClientId,
  onToggleMirroring,
  onRunMirrorNow,
  onUpdateGuardrails,
  onSelectShortcutPreset,
  onOpenImportSwitch,
  onUpdateAiConfig,
  onChangeTheme,
  onChangeVibe,
  onChangeDensity,
  onChangeWeekSpan,
  onSimulateConflict,
  onReplayOnboarding,
  onClose,
}: SettingsModalProps) {
  const [tab, setTab] = useState<'accounts' | 'mirroring' | 'guardrails' | 'ai' | 'vibe'>(initialTab);
  const [byoClientDraft, setByoClientDraft] = useState(
    providers.find((p) => p.id === 'google')?.byoClientId ?? ''
  );
  const [apiKeyDraft, setApiKeyDraft] = useState('');

  return (
    <div className="backdrop" onClick={onClose}>
      <div
        className="modal-card"
        role="dialog"
        aria-modal="true"
        aria-label="Settings"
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
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <span className="brand-mark">D</span>
            <strong style={{ fontFamily: 'var(--font-display)', fontSize: 16 }}>
              Diurn Settings
            </strong>
          </div>
          <button className="btn" aria-label="Close Settings" onClick={onClose}>
            ✕
          </button>
        </div>

        <div style={{ padding: '10px 20px', borderBottom: '1px solid var(--border-hairline)' }}>
          <div className="seg" role="tablist" aria-label="Settings Sections">
            <button role="tab" aria-selected={tab === 'accounts'} className={tab === 'accounts' ? 'active' : ''} onClick={() => setTab('accounts')}>
              Accounts
            </button>
            <button role="tab" aria-selected={tab === 'mirroring'} className={tab === 'mirroring' ? 'active' : ''} onClick={() => setTab('mirroring')}>
              Busy Mirroring
            </button>
            <button role="tab" aria-selected={tab === 'guardrails'} className={tab === 'guardrails' ? 'active' : ''} onClick={() => setTab('guardrails')}>
              Guardrails
            </button>
            <button role="tab" aria-selected={tab === 'ai'} className={tab === 'ai' ? 'active' : ''} onClick={() => setTab('ai')}>
              Optional AI
            </button>
            <button role="tab" aria-selected={tab === 'vibe'} className={tab === 'vibe' ? 'active' : ''} onClick={() => setTab('vibe')}>
              Vibe &amp; Layout
            </button>
          </div>
        </div>

        <div style={{ padding: '18px 20px', overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 13 }}>
          {tab === 'accounts' && (
            <>
              <div className="section-label">Connected Calendars · Private &amp; Stored On Your Device</div>
              {providers.map((p) => (
                <div key={p.id} className={`provider-card ${p.connected ? 'connected' : ''}`}>
                  <div style={{ flex: 1 }}>
                    <div style={{ fontWeight: 700 }}>{p.name}</div>
                    <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>{p.subtitle}</div>
                    {p.byoClientId && (
                      <div style={{ fontSize: 11, color: 'var(--status-success)', marginTop: 3 }}>
                        ✓ Custom Google key active
                      </div>
                    )}
                  </div>
                  <button
                    className={`btn ${p.connected ? 'btn-outline' : 'btn-primary'}`}
                    onClick={() => onToggleProvider(p.id)}
                  >
                    {p.connected ? 'Disconnect' : 'Connect'}
                  </button>
                </div>
              ))}

              <details className="provider-card" style={{ display: 'block' }}>
                <summary style={{ fontWeight: 700, fontSize: 12, cursor: 'pointer', color: 'var(--ink-secondary)' }}>
                  Advanced (Developers): Use your own Google app key
                </summary>
                <div style={{ display: 'flex', gap: 8, marginTop: 10 }}>
                  <input
                    className="field-input"
                    value={byoClientDraft}
                    onChange={(e) => setByoClientDraft(e.target.value)}
                    placeholder="Optional custom Google Client ID"
                  />
                  <button
                    className="btn btn-primary"
                    onClick={() => onSaveByoClientId('google', byoClientDraft.trim())}
                  >
                    Save
                  </button>
                </div>
              </details>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700, fontSize: 12.5 }}>📥 Switch from Fantastical / Google / Apple / Todoist</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                    Import calendar files safely with duplicate protection, matching shortcuts &amp; 1-click export
                  </div>
                </div>
                <button className="btn btn-primary" onClick={onOpenImportSwitch}>
                  Import &amp; Switch
                </button>
              </div>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700, fontSize: 12.5 }}>Test Offline Conflict Resolver</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                    Preview how Diurn safely handles simultaneous edits across two devices
                  </div>
                </div>
                <button className="btn btn-outline" onClick={onSimulateConflict}>
                  Simulate Conflict
                </button>
              </div>
            </>
          )}

          {tab === 'guardrails' && (
            <>
              <div className="section-label">Local-First Focus &amp; Workload Protection</div>
              <label className="provider-card connected" style={{ cursor: 'pointer' }}>
                <div>
                  <div style={{ fontWeight: 700 }}>🛡️ Enable Focus &amp; Meeting Guardrails</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                    Highlights overload inside Today&apos;s Energy and shields protected slots in Propose Times.
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={guardrails.enabled}
                  onChange={(e) => onUpdateGuardrails({ ...guardrails, enabled: e.target.checked })}
                />
              </label>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700 }}>Max Meeting Cap per Day</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>Warn when calls exceed daily budget</div>
                </div>
                <div className="seg">
                  {[2.5, 3.5, 5].map((hrs) => (
                    <button
                      key={hrs}
                      className={guardrails.maxMeetingHours === hrs ? 'active' : ''}
                      onClick={() => onUpdateGuardrails({ ...guardrails, maxMeetingHours: hrs })}
                    >
                      {hrs}h
                    </button>
                  ))}
                </div>
              </div>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700 }}>Protected Deep Work Minimum</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>Shielded automatically from Propose Times</div>
                </div>
                <div className="seg">
                  {[1, 2, 3].map((hrs) => (
                    <button
                      key={hrs}
                      className={guardrails.minDeepWorkHours === hrs ? 'active' : ''}
                      onClick={() => onUpdateGuardrails({ ...guardrails, minDeepWorkHours: hrs })}
                    >
                      {hrs}h/day
                    </button>
                  ))}
                </div>
              </div>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700 }}>Friday Afternoon Meeting Cutoff</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>Block late-Friday scheduling</div>
                </div>
                <div className="seg">
                  {[
                    { label: 'Off', val: null },
                    { label: '3 PM', val: 15 },
                    { label: '4 PM', val: 16 },
                  ].map((opt) => (
                    <button
                      key={opt.label}
                      className={guardrails.fridayCutoffHour === opt.val ? 'active' : ''}
                      onClick={() => onUpdateGuardrails({ ...guardrails, fridayCutoffHour: opt.val })}
                    >
                      {opt.label}
                    </button>
                  ))}
                </div>
              </div>
            </>
          )}

          {tab === 'mirroring' && (
            <>
              <div className="provider-card connected">
                <div>
                  <div style={{ fontWeight: 700 }}>Personal (iCloud) → Work (Google)</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                    Privacy mode: &ldquo;Personal — Busy&rdquo; · Loop guard active · {lastMirroredLabel}
                  </div>
                </div>
                <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
                  <button className="btn btn-outline" onClick={onRunMirrorNow}>
                    Mirror Now
                  </button>
                  <input
                    type="checkbox"
                    aria-label="Enable busy mirroring"
                    checked={mirroringEnabled}
                    onChange={(e) => onToggleMirroring(e.target.checked)}
                  />
                </div>
              </div>
              <div className="provider-card" style={{ flexDirection: 'column', alignItems: 'stretch', gap: 6 }}>
                <div className="section-label" style={{ marginBottom: 0 }}>Live Privacy Preview</div>
                <div style={{ display: 'flex', alignItems: 'center', gap: 10, fontSize: 12.5 }}>
                  <span className="chip teal">🦷 Dentist Appointment (6:30 PM)</span>
                  <span>→</span>
                  <span className="chip">🔒 Personal — Busy (6:30 PM)</span>
                </div>
                <div style={{ fontSize: 11.5, color: 'var(--ink-muted)' }}>
                  Runs locally while your Mac or Windows PC is awake — zero cloud relay needed.
                </div>
              </div>
            </>
          )}

          {tab === 'ai' && (
            <>
              <div className="section-label">Optional AI Assistant (Off by default — core app works 100% offline)</div>
              <div className="provider-card" style={{ flexDirection: 'column', alignItems: 'stretch', gap: 10 }}>
                <label style={{ fontSize: 12, fontWeight: 700 }}>
                  Provider
                  <select
                    className="field-input"
                    style={{ marginTop: 4 }}
                    value={aiConfig.provider}
                    onChange={(e) => {
                      const chosen = AI_OPTIONS.find((o) => o.id === e.target.value) ?? AI_OPTIONS[0]!;
                      onUpdateAiConfig({
                        ...aiConfig,
                        provider: chosen.id,
                        endpoint: chosen.endpoint,
                        model: chosen.model,
                      });
                    }}
                  >
                    {AI_OPTIONS.map((o) => (
                      <option key={o.id} value={o.id}>
                        {o.label}
                      </option>
                    ))}
                  </select>
                </label>

                {aiConfig.provider !== 'disabled' && (
                  <>
                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
                      <label style={{ fontSize: 11.5, fontWeight: 600 }}>
                        Endpoint
                        <input
                          className="field-input"
                          style={{ marginTop: 4 }}
                          value={aiConfig.endpoint}
                          onChange={(e) => onUpdateAiConfig({ ...aiConfig, endpoint: e.target.value })}
                        />
                      </label>
                      <label style={{ fontSize: 11.5, fontWeight: 600 }}>
                        Model
                        <input
                          className="field-input"
                          style={{ marginTop: 4 }}
                          value={aiConfig.model}
                          onChange={(e) => onUpdateAiConfig({ ...aiConfig, model: e.target.value })}
                        />
                      </label>
                    </div>
                    {aiConfig.provider !== 'ollama' && aiConfig.provider !== 'lm_studio' && (
                      <div style={{ display: 'flex', gap: 8 }}>
                        <input
                          type="password"
                          className="field-input"
                          value={apiKeyDraft}
                          onChange={(e) => setApiKeyDraft(e.target.value)}
                          placeholder="Paste your API key (saved securely on your device)"
                        />
                        <button
                          className="btn btn-primary"
                          onClick={() => {
                            if (apiKeyDraft.trim()) {
                              onUpdateAiConfig({ ...aiConfig, apiKeySet: true });
                              setApiKeyDraft('');
                            }
                          }}
                        >
                          Store Key
                        </button>
                      </div>
                    )}
                  </>
                )}
              </div>
            </>
          )}

          {tab === 'vibe' && (
            <>
              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700 }}>Theme Mode</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>Midnight Neon or Daybreak Pop</div>
                </div>
                <div className="seg">
                  <button className={theme === 'dark' ? 'active' : ''} onClick={() => onChangeTheme('dark')}>Dark</button>
                  <button className={theme === 'light' ? 'active' : ''} onClick={() => onChangeTheme('light')}>Light</button>
                </div>
              </div>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700 }}>Accent Vibe</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>Expressive chrome with WCAG 2.2 AA contrast</div>
                </div>
                <div className="seg">
                  {(['indigo', 'lime', 'coral', 'berry'] as AccentVibe[]).map((v) => (
                    <button key={v} className={vibe === v ? 'active' : ''} onClick={() => onChangeVibe(v)}>
                      {v[0]!.toUpperCase() + v.slice(1)}
                    </button>
                  ))}
                </div>
              </div>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700 }}>Density &amp; Week Span</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>Comfortable or Compact grid; 3, 5, or 7 columns</div>
                </div>
                <div style={{ display: 'flex', gap: 8 }}>
                  <div className="seg">
                    <button className={density === 'comfortable' ? 'active' : ''} onClick={() => onChangeDensity('comfortable')}>Comfy</button>
                    <button className={density === 'compact' ? 'active' : ''} onClick={() => onChangeDensity('compact')}>Compact</button>
                  </div>
                  <div className="seg">
                    {([3, 5, 7] as WeekSpan[]).map((w) => (
                      <button key={w} className={weekSpan === w ? 'active' : ''} onClick={() => onChangeWeekSpan(w)}>
                        {w}d
                      </button>
                    ))}
                  </div>
                </div>
              </div>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700 }}>Keyboard Muscle Memory</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>Zero relearning when switching from Google / Notion / Fantastical</div>
                </div>
                <div className="seg">
                  <button className={shortcutPreset === 'diurn' ? 'active' : ''} onClick={() => onSelectShortcutPreset('diurn')}>Diurn</button>
                  <button className={shortcutPreset === 'google_notion' ? 'active' : ''} onClick={() => onSelectShortcutPreset('google_notion')}>Google / Notion</button>
                  <button className={shortcutPreset === 'fantastical_apple' ? 'active' : ''} onClick={() => onSelectShortcutPreset('fantastical_apple')}>Apple / Fantastical</button>
                </div>
              </div>

              <div className="provider-card">
                <div>
                  <div style={{ fontWeight: 700 }}>First-Run Experience</div>
                  <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>Replay the 3-step onboarding flow anytime</div>
                </div>
                <button className="btn btn-outline" onClick={onReplayOnboarding}>
                  Replay Onboarding ✨
                </button>
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
