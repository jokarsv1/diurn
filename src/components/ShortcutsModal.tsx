import { formatShortcut } from '../lib/shortcuts';

interface ShortcutsModalProps {
  onClose: () => void;
}

const SHORTCUTS: Array<{ action: string; keys: string }> = [
  { action: 'Command Palette & TZ Converter', keys: 'Mod+K' },
  { action: 'Focus Natural-Language Magic Bar', keys: 'N' },
  { action: 'Jump to Today', keys: 'T' },
  { action: 'Day / Week / Month / Agenda View', keys: 'D / W / M / A' },
  { action: 'Switch Calendar Set 1 / 2 / 3', keys: 'Mod+Shift+1' },
  { action: 'Join Next Video Call Immediately', keys: 'Mod+Shift+J' },
  { action: 'Toggle Propose Times Mode', keys: 'P' },
  { action: 'Open Settings', keys: 'Mod+,' },
  { action: 'Keyboard Shortcuts Cheat Sheet', keys: '?' },
  { action: 'Dismiss Active Modal / Popover', keys: 'Esc' },
];

export function ShortcutsModal({ onClose }: ShortcutsModalProps) {
  return (
    <div className="backdrop" onClick={onClose}>
      <div
        className="modal-card"
        style={{ width: 620 }}
        role="dialog"
        aria-modal="true"
        aria-label="Keyboard Shortcuts"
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
          <strong style={{ fontFamily: 'var(--font-display)', fontSize: 16 }}>
            ⌨️ Keyboard-First Command Map
          </strong>
          <button className="btn" aria-label="Close Shortcuts" onClick={onClose}>
            ✕
          </button>
        </div>
        <div style={{ padding: '18px 20px' }}>
          <div className="shortcuts-grid">
            {SHORTCUTS.map((s) => (
              <div key={s.action} className="shortcut-row">
                <span>{s.action}</span>
                <kbd>{s.keys.includes('Mod') ? formatShortcut(s.keys) : s.keys}</kbd>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
