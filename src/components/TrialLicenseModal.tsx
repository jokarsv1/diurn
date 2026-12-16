import { useState } from 'react';

export interface TrialLicenseState {
  email: string;
  trialStartedAt: number | null;
  licenseKey: string | null;
  status: 'unstarted' | 'trial' | 'licensed';
}

interface TrialLicenseModalProps {
  state: TrialLicenseState;
  onStartTrial: (email: string) => void;
  onActivateLicense: (key: string) => void;
  onClose: () => void;
}

const POLAR_CHECKOUT_BASE = 'https://polar.sh/checkout/';
const LAUNCH_DISCOUNT_CODE = 'FIRST100';

export function getTrialDaysRemaining(startedAt: number | null): number {
  if (!startedAt) return 15;
  const elapsedDays = Math.floor((Date.now() - startedAt) / (1000 * 60 * 60 * 24));
  return Math.max(0, 15 - elapsedDays);
}

export function TrialLicenseModal({
  state,
  onStartTrial,
  onActivateLicense,
  onClose,
}: TrialLicenseModalProps) {
  const [emailDraft, setEmailDraft] = useState(state.email);
  const [keyDraft, setKeyDraft] = useState('');
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const daysLeft = getTrialDaysRemaining(state.trialStartedAt);
  const effectiveEmail = emailDraft.trim() || state.email;
  const checkoutUrl = `${POLAR_CHECKOUT_BASE}?discount_code=${LAUNCH_DISCOUNT_CODE}${
    effectiveEmail ? `&customer_email=${encodeURIComponent(effectiveEmail)}` : ''
  }`;

  const handleStartTrial = () => {
    const clean = emailDraft.trim();
    if (!clean || !clean.includes('@')) {
      setErrorMsg('Please enter a valid email address to link your 15-day free trial.');
      return;
    }
    setErrorMsg(null);
    onStartTrial(clean);
  };

  const handleActivate = () => {
    const clean = keyDraft.trim().toUpperCase();
    if (!clean || clean.length < 8) {
      setErrorMsg('Paste the license key emailed to you by Polar.sh (e.g., DIURN-2026-DEMO-KEY1).');
      return;
    }
    setErrorMsg(null);
    onActivateLicense(clean);
  };

  return (
    <div className="backdrop" onClick={onClose}>
      <div
        className="modal-card"
        style={{ maxWidth: 500 }}
        role="dialog"
        aria-modal="true"
        aria-label="Trial and License"
        onClick={(e) => e.stopPropagation()}
      >
        <div
          style={{
            padding: '16px 20px',
            borderBottom: '1px solid var(--border-hairline)',
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <span className="brand-mark">D</span>
            <div>
              <strong style={{ fontFamily: 'var(--font-display)', fontSize: 16 }}>
                {state.status === 'licensed' ? 'Diurn Annual Plan Active' : '15-Day Free Trial · $5/year'}
              </strong>
              <div style={{ fontSize: 11.5, color: 'var(--ink-secondary)' }}>
                First 100 users get 50% off ($2.50/year) via Polar.sh
              </div>
            </div>
          </div>
          <button className="btn" aria-label="Close Trial Modal" onClick={onClose}>
            ✕
          </button>
        </div>

        <div style={{ padding: '18px 20px', display: 'flex', flexDirection: 'column', gap: 14 }}>
          {state.status === 'licensed' ? (
            <div className="provider-card connected" style={{ flexDirection: 'column', alignItems: 'flex-start', gap: 6 }}>
              <strong style={{ fontSize: 14, color: 'var(--status-success)' }}>
                ✓ Thank you! Your Diurn license is active.
              </strong>
              <div style={{ fontSize: 12, color: 'var(--ink-secondary)' }}>
                Linked email: <strong>{state.email || 'Your Polar account'}</strong> · Key:{' '}
                <code>{state.licenseKey}</code>
              </div>
              <div style={{ fontSize: 11.5, color: 'var(--ink-muted)' }}>
                Works on both Mac and Windows. Manage billing or receipts anytime in the Polar Customer Portal.
              </div>
            </div>
          ) : (
            <>
              {/* 1. EMAIL-LINKED 15-DAY FREE TRIAL */}
              <div className="provider-card" style={{ flexDirection: 'column', alignItems: 'stretch', gap: 8 }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <strong style={{ fontSize: 13 }}>1. 15-Day Free Trial (Linked to Email)</strong>
                  <span className="chip teal">
                    {state.status === 'trial' ? `${daysLeft} days left` : 'No card needed'}
                  </span>
                </div>
                {state.status === 'trial' ? (
                  <div style={{ fontSize: 12, color: 'var(--ink-secondary)' }}>
                    Active for <strong>{state.email}</strong> — enjoy every feature free for{' '}
                    <strong>{daysLeft} more day(s)</strong>.
                  </div>
                ) : (
                  <div style={{ display: 'flex', gap: 8 }}>
                    <input
                      type="email"
                      className="field-input"
                      value={emailDraft}
                      onChange={(e) => setEmailDraft(e.target.value)}
                      placeholder="you@example.com"
                      aria-label="Trial email address"
                    />
                    <button className="btn btn-primary" onClick={handleStartTrial}>
                      Start Trial
                    </button>
                  </div>
                )}
              </div>

              {/* 2. FIRST 100 USERS 50% OFF POLAR CHECKOUT */}
              <div
                className="provider-card connected"
                style={{ flexDirection: 'column', alignItems: 'stretch', gap: 10 }}
              >
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <strong style={{ fontSize: 13 }}>2. Launch Offer — First 100 Users (50% Off)</strong>
                  <span className="chip rose">Code: {LAUNCH_DISCOUNT_CODE}</span>
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'baseline' }}>
                  <span style={{ fontSize: 12.5, color: 'var(--ink-secondary)' }}>
                    Full app for Mac &amp; Windows
                  </span>
                  <div>
                    <span
                      style={{
                        textDecoration: 'line-through',
                        color: 'var(--ink-muted)',
                        fontSize: 12,
                        marginRight: 6,
                      }}
                    >
                      $5.00/yr
                    </span>
                    <strong style={{ fontSize: 18, color: 'var(--status-success)' }}>$2.50/yr</strong>
                  </div>
                </div>
                <a
                  href={checkoutUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="btn btn-primary"
                  style={{ justifyContent: 'center', textDecoration: 'none' }}
                >
                  Pay Securely with Polar.sh ($2.50/yr) →
                </a>
                <div style={{ fontSize: 11, color: 'var(--ink-muted)', textAlign: 'center' }}>
                  Cards, Apple Pay &amp; receipts handled by Polar.sh · Cancel anytime
                </div>
              </div>

              {/* 3. PASTE POLAR LICENSE KEY */}
              <div className="provider-card" style={{ flexDirection: 'column', alignItems: 'stretch', gap: 8 }}>
                <strong style={{ fontSize: 12.5 }}>Already paid? Paste your Polar license key</strong>
                <div style={{ display: 'flex', gap: 8 }}>
                  <input
                    className="field-input"
                    value={keyDraft}
                    onChange={(e) => setKeyDraft(e.target.value)}
                    placeholder="DIURN-XXXX-XXXX-XXXX"
                    aria-label="Polar license key"
                  />
                  <button className="btn btn-outline" onClick={handleActivate}>
                    Activate
                  </button>
                </div>
              </div>
            </>
          )}

          {errorMsg && (
            <div style={{ fontSize: 12, color: 'var(--status-danger)', fontWeight: 600 }}>
              {errorMsg}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
