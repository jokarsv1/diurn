import type { SyncConflictItem } from '../lib/types';

interface ConflictModalProps {
  conflicts: SyncConflictItem[];
  onResolve: (conflictId: string, resolution: 'keep_local' | 'keep_remote') => void;
  onClose: () => void;
}

export function ConflictModal({ conflicts, onResolve, onClose }: ConflictModalProps) {
  const active = conflicts[0];

  return (
    <div className="backdrop" onClick={onClose}>
      <div
        className="modal-card"
        style={{ width: 620 }}
        role="dialog"
        aria-modal="true"
        aria-label="Resolve Sync Conflict"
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
            ⚡ Resolve Sync Conflict ({conflicts.length} open)
          </strong>
          <button className="btn" aria-label="Close Conflict Modal" onClick={onClose}>
            ✕
          </button>
        </div>

        <div style={{ padding: '18px 20px', display: 'flex', flexDirection: 'column', gap: 14 }}>
          {active ? (
            <>
              <div style={{ fontSize: 12.5, color: 'var(--ink-secondary)' }}>
                Two devices edited the same <strong>{active.field}</strong> while offline. Pick
                which version to keep — Diurn never silently overwrites your changes.
              </div>
              <div className="conflict-diff">
                <div className="conflict-pane">
                  <span className="chip blue" style={{ alignSelf: 'flex-start' }}>
                    This Device (Local)
                  </span>
                  <div style={{ fontWeight: 700, fontSize: 14 }}>{active.localTitle}</div>
                  <div style={{ fontSize: 12, color: 'var(--ink-secondary)' }}>{active.localMeta}</div>
                  <button
                    className="btn btn-primary"
                    style={{ marginTop: 8, justifyContent: 'center' }}
                    onClick={() => onResolve(active.id, 'keep_local')}
                  >
                    Keep Local Version
                  </button>
                </div>

                <div className="conflict-pane">
                  <span className="chip amber" style={{ alignSelf: 'flex-start' }}>
                    Cloud Provider (Remote)
                  </span>
                  <div style={{ fontWeight: 700, fontSize: 14 }}>{active.remoteTitle}</div>
                  <div style={{ fontSize: 12, color: 'var(--ink-secondary)' }}>{active.remoteMeta}</div>
                  <button
                    className="btn btn-outline"
                    style={{ marginTop: 8, justifyContent: 'center' }}
                    onClick={() => onResolve(active.id, 'keep_remote')}
                  >
                    Keep Remote Version
                  </button>
                </div>
              </div>
            </>
          ) : (
            <div style={{ color: 'var(--status-success)', fontWeight: 600 }}>
              ✓ Zero open sync conflicts. All devices are in sync!
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
