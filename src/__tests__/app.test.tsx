import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import App from '../App';
import { parseNlpLocal } from '../lib/ipc';

describe('Diurn Desktop UI, Onboarding & QA Edge Cases', () => {
  it('parses offline natural language with Indian English idioms, video, calendar, and alert', () => {
    const res = parseNlpLocal('Sync with Priya Thu 3pm-4pm on Zoom /Work remind 10m');
    expect(res.title).toBe('Sync with Priya');
    expect(res.dayOffset).toBe(3);
    expect(res.startHour).toBe(15);
    expect(res.durationHours).toBe(1);
    expect(res.videoProvider).toBe('Zoom');
    expect(res.calendarHint).toBe('Work');
    expect(res.remindMinutes).toBe(10);
    expect(res.isTask).toBe(false);

    const indian = parseNlpLocal('Coffee tomorrow at half past 4');
    expect(indian.startHour).toBe(16.5);
  });

  it('shows the real current week and moves between weeks with the arrows and Today', () => {
    render(<App />);
    const today = new Date();
    const thisMonth = today.toLocaleDateString('en-US', { month: 'long', year: 'numeric' });
    expect(screen.getByText('Demo data')).toBeInTheDocument();
    expect(document.querySelector('.date-num.today')?.textContent).toBe(String(today.getDate()));

    // Four weeks ahead never contains today; Today brings it back.
    const next = screen.getByLabelText('Next week');
    for (let i = 0; i < 4; i++) fireEvent.click(next);
    expect(document.querySelector('.date-num.today')).toBeNull();
    fireEvent.click(screen.getByTitle('Go to today (T)'));
    expect(document.querySelector('.date-num.today')?.textContent).toBe(String(today.getDate()));
    expect(screen.getAllByText(new RegExp(thisMonth.split(' ')[0]!.slice(0, 3))).length).toBeGreaterThan(0);

    // Keyboard: → then T.
    fireEvent.keyDown(window, { key: 'ArrowRight' });
    fireEvent.keyDown(window, { key: 't' });
    expect(document.querySelector('.date-num.today')?.textContent).toBe(String(today.getDate()));
  });

  it('completes the 3-step onboarding wizard and creates the user’s first offline event', () => {
    render(<App initialOnboardingOpen={true} />);
    expect(screen.getByRole('dialog', { name: 'Welcome to Diurn Onboarding' })).toBeInTheDocument();

    // Step 1: pick Daybreak Pop & Sunset Pop vibe
    fireEvent.click(screen.getByText(/Daybreak Pop/i));
    fireEvent.click(screen.getByText(/Sunset Pop/i));
    expect(document.documentElement.dataset.theme).toBe('light');
    expect(document.documentElement.dataset.vibe).toBe('coral');
    fireEvent.click(screen.getByText(/Next: Calendars/i));

    // Step 2: verify Top 3 providers & Busy Mirroring toggle, continue to Step 3
    expect(screen.getByText(/1\. Google Calendar/i)).toBeInTheDocument();
    expect(screen.getByText(/2\. Outlook \/ Microsoft 365/i)).toBeInTheDocument();
    expect(screen.getByText(/3\. Apple iCloud/i)).toBeInTheDocument();
    fireEvent.click(screen.getByText(/Next: Try Magic Bar/i));

    // Step 3: create first event & launch
    const playground = screen.getByLabelText('Onboarding NLP playground');
    fireEvent.change(playground, { target: { value: 'Launch Party Fri 6pm /Personal' } });
    fireEvent.click(screen.getByText(/Create & Launch Diurn/i));

    expect(screen.queryByRole('dialog', { name: 'Welcome to Diurn Onboarding' })).not.toBeInTheDocument();
    expect(screen.getAllByText(/Launch Party/i).length).toBeGreaterThan(0);
  });

  it('creates an event via live NLP bar, edits title/notes inline, deletes, and restores with Undo', () => {
    render(<App />);
    const input = screen.getByLabelText('Natural language event input');
    fireEvent.change(input, { target: { value: 'Investor Call Fri 2pm-3pm on Zoom /Work' } });
    expect(screen.getByText(/Event: Investor Call/i)).toBeInTheDocument();
    fireEvent.keyDown(input, { key: 'Enter' });

    expect(screen.getAllByText(/Investor Call/i).length).toBeGreaterThan(0);

    // Inline edit title in inspector
    const titleInput = screen.getByLabelText('Edit event title');
    fireEvent.change(titleInput, { target: { value: 'Seed Round Investor Call' } });
    expect(screen.getAllByText(/Seed Round Investor Call/i).length).toBeGreaterThan(0);

    // Delete & Undo restore
    fireEvent.click(screen.getByText('Delete Event'));
    expect(screen.getByText('Undo')).toBeInTheDocument();
    fireEvent.click(screen.getByText('Undo'));
    expect(screen.getAllByText(/Seed Round Investor Call/i).length).toBeGreaterThan(0);
  });

  it('supports one-click task time-blocking and quick task creation', () => {
    render(<App />);
    const quickTask = screen.getByLabelText('Quick add task');
    fireEvent.change(quickTask, { target: { value: 'Publish GitHub Pages site' } });
    fireEvent.keyDown(quickTask, { key: 'Enter' });
    expect(screen.getByText('Publish GitHub Pages site')).toBeInTheDocument();

    const gridBtns = screen.getAllByRole('button', { name: '+ Grid' });
    fireEvent.click(gridBtns[0]!);
    expect(screen.getByText(/✓ Blocked/i)).toBeInTheDocument();
  });

  it('opens Command Palette on Mod+K and converts PST to IST inline', () => {
    render(<App />);
    fireEvent.keyDown(window, { key: 'k', metaKey: true });
    const search = screen.getByLabelText('Command palette search');
    fireEvent.change(search, { target: { value: '3pm PST to IST' } });
    expect(screen.getByText(/4:30 AM IST/i)).toBeInTheDocument();
  });

  it('opens Settings, runs Busy Mirroring, configures Optional AI, and resolves a simulated 2-device sync conflict', () => {
    render(<App />);
    fireEvent.click(screen.getByLabelText('Settings'));
    expect(screen.getByRole('dialog', { name: 'Settings' })).toBeInTheDocument();

    // Switch to Busy Mirroring tab & run Mirror Now
    fireEvent.click(screen.getByRole('tab', { name: 'Busy Mirroring' }));
    fireEvent.click(screen.getByText('Mirror Now'));
    expect(screen.getAllByText(/Mirrored just now/i).length).toBeGreaterThanOrEqual(2);

    // Switch to Optional AI tab
    fireEvent.click(screen.getByRole('tab', { name: 'Optional AI' }));
    expect(screen.getByText(/Optional AI Assistant/i)).toBeInTheDocument();

    // Back to Accounts tab -> Simulate Conflict -> Resolve by keeping local version
    fireEvent.click(screen.getByRole('tab', { name: 'Accounts' }));
    fireEvent.click(screen.getByText('Simulate Conflict'));
    expect(screen.getByRole('dialog', { name: 'Resolve Sync Conflict' })).toBeInTheDocument();
    fireEvent.click(screen.getByText('Keep Local Version'));
    expect(screen.queryByRole('dialog', { name: 'Resolve Sync Conflict' })).not.toBeInTheDocument();
    expect(screen.getAllByText(/Mac Offline Edit/i).length).toBeGreaterThan(0);
  });

  it('supports keyboard view switching, ? shortcuts cheat sheet, offline mode, and WCAG landmarks', () => {
    render(<App />);
    expect(screen.getByRole('banner')).toBeInTheDocument();
    expect(screen.getByRole('main')).toBeInTheDocument();

    fireEvent.keyDown(window, { key: 'd' });
    expect(screen.getByRole('tab', { name: 'Day' })).toHaveAttribute('aria-selected', 'true');

    fireEvent.keyDown(window, { key: 'm' });
    expect(screen.getByRole('tab', { name: 'Month' })).toHaveAttribute('aria-selected', 'true');

    fireEvent.keyDown(window, { key: 'a' });
    expect(screen.getByRole('tab', { name: 'Agenda' })).toHaveAttribute('aria-selected', 'true');

    fireEvent.keyDown(window, { key: '?' });
    expect(screen.getByRole('dialog', { name: 'Keyboard Shortcuts' })).toBeInTheDocument();
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByRole('dialog', { name: 'Keyboard Shortcuts' })).not.toBeInTheDocument();

    const statusBtn = screen.getByTitle('Click to simulate Online / Offline local-first mode');
    fireEvent.click(statusBtn);
    expect(screen.getByText(/Offline · 0 queued locally/i)).toBeInTheDocument();
  });

  it('imports Fantastical .ics with dry-run dedupe preview, supports Undo Import, and activates Google/Notion keymap', () => {
    render(<App />);
    fireEvent.click(screen.getByRole('button', { name: /Import/i }));
    expect(screen.getByRole('dialog', { name: 'Import and Switch to Diurn' })).toBeInTheDocument();

    // Activate Google / Notion muscle-memory keymap
    fireEvent.click(screen.getByText('Google Calendar'));
    fireEvent.click(screen.getByText(/Use Google\/Notion/i));

    // Try Sample Google/Fantastical ICS export -> dry-run preview -> commit -> Undo Import
    fireEvent.click(screen.getByText(/Try Sample Google Calendar Export/i));
    expect(screen.getByText(/\+2 New Event\(s\)/i)).toBeInTheDocument();
    expect(screen.getByText(/1 Recurring Series/i)).toBeInTheDocument();
    fireEvent.click(screen.getByText(/Import 2 Item\(s\) Now/i));

    expect(screen.getAllByText(/Weekly Founder Sync \(Imported\)/i).length).toBeGreaterThan(0);
    fireEvent.click(screen.getByText('Undo Import'));
    expect(screen.queryByText(/Weekly Founder Sync \(Imported\)/i)).not.toBeInTheDocument();

    // Verify Google/Notion keymap: pressing '3' switches to Month view
    fireEvent.keyDown(window, { key: '3' });
    expect(screen.getByRole('tab', { name: 'Month' })).toHaveAttribute('aria-selected', 'true');
  });

  it('evaluates Focus Guardrails inside Today Energy card and lets users tune rules in Settings', () => {
    render(<App />);
    const guardrailPill = screen.getByText(/Guardrails OK/i);
    expect(guardrailPill).toBeInTheDocument();

    fireEvent.click(guardrailPill);
    expect(screen.getByRole('tab', { name: 'Guardrails' })).toHaveAttribute('aria-selected', 'true');
    // Lower daily meeting cap to 2.5h -> today already has 2.5h calls, test toggling 3 PM Friday cutoff
    fireEvent.click(screen.getByRole('button', { name: '3 PM' }));
    expect(screen.getByText(/Guardrails updated/i)).toBeInTheDocument();
  });

  it('parses pasted flight booking confirmations 100% offline in the Magic NLP Bar with zero Gmail API', () => {
    render(<App />);
    const input = screen.getByLabelText('Natural language event input');
    fireEvent.change(input, {
      target: { value: 'IndiGo Flight 6E 214 BLR -> DEL tomorrow 7:30am PNR: XK92PQ' },
    });
    expect(screen.getByText(/Itinerary: Flight 6E214 BLR → DEL/i)).toBeInTheDocument();
    expect(screen.getByText(/PNR: XK92PQ/i)).toBeInTheDocument();

    fireEvent.keyDown(input, { key: 'Enter' });
    expect(screen.getAllByText(/Flight 6E214 BLR → DEL/i).length).toBeGreaterThan(0);
  });

  it('starts a 15-day email free trial, exposes Polar.sh 50% off checkout, and activates a license key', () => {
    render(<App />);
    fireEvent.click(screen.getByRole('button', { name: /15-day trial|Trial/i }));
    expect(screen.getByRole('dialog', { name: 'Trial and License' })).toBeInTheDocument();

    const emailInput = screen.getByLabelText('Trial email address');
    fireEvent.change(emailInput, { target: { value: 'maya@example.com' } });
    fireEvent.click(screen.getByRole('button', { name: 'Start Trial' }));
    expect(screen.getAllByText(/maya@example\.com/i).length).toBeGreaterThan(0);

    const checkoutLink = screen.getByRole('link', { name: /Pay Securely with Polar\.sh/i });
    expect(checkoutLink).toHaveAttribute('href', expect.stringContaining('discount_code=FIRST100'));
    expect(checkoutLink).toHaveAttribute('href', expect.stringContaining('customer_email=maya%40example.com'));

    const keyInput = screen.getByLabelText('Polar license key');
    fireEvent.change(keyInput, { target: { value: 'DIURN-2026-POLAR-KEY1' } });
    fireEvent.click(screen.getByRole('button', { name: 'Activate' }));
    expect(screen.getByText(/Your Diurn license is active/i)).toBeInTheDocument();
  });
});
