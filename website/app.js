// Diurn Marketing & Download Website — Scroll Choreography + Live Offline NLP Simulator

(() => {
  const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  // 1. Scroll Progress Bar + Scroll-Linked 3D Hero Window Tilt
  const progressBar = document.getElementById('scrollProgress');
  const heroWindow = document.getElementById('heroWindow');

  const onScroll = () => {
    const doc = document.documentElement;
    const maxScroll = Math.max(1, doc.scrollHeight - window.innerHeight);
    const pct = Math.min(100, (window.scrollY / maxScroll) * 100);
    if (progressBar) progressBar.style.width = `${pct}%`;

    if (heroWindow && !prefersReduced) {
      const rect = heroWindow.getBoundingClientRect();
      const progress = Math.max(0, Math.min(1, 1 - rect.top / (window.innerHeight * 0.62)));
      const deg = (1 - progress) * 12;
      const scale = 0.955 + progress * 0.045;
      heroWindow.style.setProperty('--tilt-deg', `${deg.toFixed(2)}deg`);
      heroWindow.style.setProperty('--tilt-scale', `${scale.toFixed(3)}`);
    }
  };
  window.addEventListener('scroll', onScroll, { passive: true });
  onScroll();

  // 2. IntersectionObserver Staggered Scroll Reveals & Animated Counters
  const animateCounter = (el) => {
    if (el.dataset.counted === 'true') return;
    el.dataset.counted = 'true';
    const target = parseFloat(el.dataset.target || '0');
    const prefix = el.dataset.prefix || '';
    const suffix = el.dataset.suffix || '';
    const decimals = parseInt(el.dataset.decimals || '0', 10);
    const duration = prefersReduced ? 1 : 950;
    const start = performance.now();
    const tick = (now) => {
      const t = Math.min(1, (now - start) / duration);
      const eased = 1 - Math.pow(1 - t, 3);
      const val = target * eased;
      el.textContent = `${prefix}${val.toFixed(decimals)}${suffix}`;
      if (t < 1) requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  };

  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          entry.target.classList.add('in-view');
          entry.target.querySelectorAll('[data-target]').forEach(animateCounter);
        }
      }
    },
    { threshold: 0.14 }
  );
  document.querySelectorAll('.reveal').forEach((el) => observer.observe(el));

  // 3. Mouse-Tracking Radial Spotlight on Bento Cards
  document.querySelectorAll('.bento-card').forEach((card) => {
    card.addEventListener('pointermove', (e) => {
      const r = card.getBoundingClientRect();
      card.style.setProperty('--mx', `${e.clientX - r.left}px`);
      card.style.setProperty('--my', `${e.clientY - r.top}px`);
    });
  });

  // 4. Theme Toggle
  const themeToggle = document.getElementById('themeToggle');
  themeToggle?.addEventListener('click', () => {
    const cur = document.documentElement.dataset.siteTheme || 'dark';
    const next = cur === 'dark' ? 'light' : 'dark';
    document.documentElement.dataset.siteTheme = next;
    themeToggle.textContent = next === 'dark' ? '☀️ Light' : '🌙 Dark';
  });

  // 5. LIVE Interactive Offline NLP Simulator inside Hero Window
  const demoInput = document.getElementById('demoNlpInput');
  const demoTokens = document.getElementById('demoTokens');
  const demoLatency = document.getElementById('demoLatency');
  const demoAddBtn = document.getElementById('demoAddBtn');

  const dayColumns = {
    mon: document.getElementById('day-0'),
    tue: document.getElementById('day-1'),
    wed: document.getElementById('day-2'),
    thu: document.getElementById('day-3'),
    fri: document.getElementById('day-4'),
  };

  const parseQuick = (raw) => {
    const t0 = performance.now();
    let text = raw;
    const pills = [];
    let day = 'thu';
    let time = '3:00 PM';
    let cal = 'Work';
    let video = '';
    let isTask = false;

    if (/^\s*todo:/i.test(text)) {
      isTask = true;
      pills.push({ label: 'task: todo', cls: 'pink' });
      text = text.replace(/^\s*todo:\s*/i, '');
    }
    const calM = text.match(/\s\/([A-Za-z]+)/);
    if (calM) {
      cal = calM[1];
      pills.push({ label: `cal: /${cal}`, cls: '' });
      text = text.replace(calM[0], '');
    }
    const vidM = text.match(/\b(?:on\s+)?(zoom|google\s+meet|teams)\b/i);
    if (vidM) {
      video = vidM[1];
      pills.push({ label: `video: ${video}`, cls: 'mint' });
      text = text.replace(vidM[0], '');
    }
    const remM = text.match(/\bremind(?:\s+me)?\s+(\d+[mh])\b/i);
    if (remM) {
      pills.push({ label: `alert: ${remM[1]}`, cls: 'pink' });
      text = text.replace(remM[0], '');
    }
    const dayM = text.match(/\b(mon|tue|wed|thu|fri|tomorrow|tmrw|today)\b/i);
    if (dayM) {
      const k = dayM[1].toLowerCase();
      day = k === 'today' ? 'tue' : k === 'tomorrow' || k === 'tmrw' ? 'wed' : k.slice(0, 3);
      pills.push({ label: `date: ${dayM[1]}`, cls: 'amber' });
      text = text.replace(dayM[0], '');
    }
    const timeM = text.match(/\b(\d{1,2}(?::\d{2})?\s*(?:am|pm)(?:\s*-\s*\d{1,2}(?::\d{2})?\s*(?:am|pm))?|half\s+past\s+\d{1,2})\b/i);
    if (timeM) {
      time = timeM[1];
      pills.push({ label: `time: ${time}`, cls: 'amber' });
      text = text.replace(timeM[0], '');
    }
    const title = text.replace(/\b(?:at|on|by)\s*$/i, '').replace(/\s+/g, ' ').trim() || 'Untitled Event';
    const ms = Math.max(0.18, performance.now() - t0).toFixed(2);
    return { title, day, time, cal, video, isTask, pills, ms };
  };

  const renderPreview = () => {
    if (!demoInput || !demoTokens) return;
    const p = parseQuick(demoInput.value);
    demoTokens.innerHTML =
      `<span class="tok-pill">${p.isTask ? '☑' : '📅'} ${p.title}</span>` +
      p.pills.map((x) => `<span class="tok-pill ${x.cls}">${x.label}</span>`).join('');
    if (demoLatency) demoLatency.textContent = `${p.ms}ms · offline`;
    return p;
  };

  const addDemoEvent = () => {
    const p = renderPreview();
    if (!p) return;
    const col = dayColumns[p.day] || dayColumns.thu;
    if (!col) return;
    const el = document.createElement('div');
    el.className = `demo-ev ${p.cal.toLowerCase().includes('pers') ? 'teal' : p.isTask ? 'pink' : 'amber'}`;
    el.innerHTML = `<strong>${p.isTask ? '☑ ' : '✨ '}${p.title}</strong><span>${p.time}${p.video ? ' · ' + p.video : ''}</span>`;
    col.appendChild(el);
    demoInput.value = '';
    demoTokens.innerHTML = '<span class="tok-pill mint">✓ Saved privately on your device in < 1ms! Try another phrase ↑</span>';
  };

  demoInput?.addEventListener('input', renderPreview);
  demoInput?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') addDemoEvent();
  });
  demoAddBtn?.addEventListener('click', addDemoEvent);

  document.querySelectorAll('.preset-chip').forEach((btn) => {
    btn.addEventListener('click', () => {
      if (!demoInput) return;
      demoInput.value = btn.dataset.phrase || '';
      renderPreview();
      demoInput.focus();
    });
  });
  renderPreview();

  // 6. Interactive Busy Mirroring Privacy Toggle in Bento Card
  const mirrorBtn = document.getElementById('mirrorToggleBtn');
  const mirrorTarget = document.getElementById('mirrorTargetCard');
  let mirrorOn = true;
  mirrorBtn?.addEventListener('click', () => {
    mirrorOn = !mirrorOn;
    mirrorBtn.textContent = mirrorOn ? '🛡️ Mirroring ON' : '⚠️ Mirroring OFF';
    if (mirrorTarget) {
      mirrorTarget.innerHTML = mirrorOn
        ? `<div class="demo-ev mirror"><strong>🔒 Personal — Busy</strong><span>6:30 – 7:30 PM · Work (Google)</span></div>`
        : `<div style="font-size:12.5px;color:#f87171;padding:10px;">⚠️ Work calendar looks open — coworkers can double-book your dentist slot!</div>`;
    }
  });

  // 7. Interactive Optional AI Switch in Bento Card
  const aiStatus = document.getElementById('aiPrivacyStatus');
  document.querySelectorAll('[data-ai-choice]').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('[data-ai-choice]').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
      const choice = btn.dataset.aiChoice;
      if (aiStatus) {
        aiStatus.textContent =
          choice === 'Off'
            ? '🔒 Nothing leaves your device. Quick-add, search, and travel parsing all work 100% offline.'
            : choice === 'Ollama'
            ? '🦙 Runs 100% privately on your own computer via Ollama — nothing sent to the cloud.'
            : `🔑 Connects directly from your computer to ${choice} with your own key — no Diurn middleman.`;
      }
    });
  });

  // 8. Smart OS Detection for Download Hub & CLI Copy Bar
  const ua = navigator.userAgent.toLowerCase();
  const isWin = ua.includes('win');
  const isMac = ua.includes('mac');
  const heroDl = document.getElementById('heroDownloadBtn');
  if (heroDl) {
    heroDl.textContent = isWin
      ? 'Download Free for Windows →'
      : isMac
      ? 'Download Free for macOS →'
      : 'Download Free (macOS & Windows) →';
  }
  const recCard = document.getElementById(isWin ? 'dl-win' : 'dl-mac-arm');
  recCard?.classList.add('recommended');

  const cliCmds = {
    brew: 'brew install --cask diurn',
    winget: 'winget install Diurn.Diurn',
    source: 'git clone https://github.com/jokarsv1/diurn && cd diurn && pnpm install && pnpm tauri:build',
  };
  const cliOutput = document.getElementById('cliCmdText');
  const cliCopy = document.getElementById('cliCopyBtn');
  document.querySelectorAll('.cli-tab').forEach((tab) => {
    tab.addEventListener('click', () => {
      document.querySelectorAll('.cli-tab').forEach((t) => t.classList.remove('active'));
      tab.classList.add('active');
      const k = tab.dataset.cli || 'brew';
      if (cliOutput) cliOutput.textContent = cliCmds[k];
    });
  });
  cliCopy?.addEventListener('click', () => {
    if (cliOutput) navigator.clipboard?.writeText(cliOutput.textContent || '').catch(() => {});
    cliCopy.textContent = '✓ Copied!';
    setTimeout(() => {
      cliCopy.textContent = 'Copy';
    }, 1800);
  });

  // 9. FAQ Accordion
  document.querySelectorAll('.faq-q').forEach((q) => {
    q.addEventListener('click', () => {
      const item = q.closest('.faq-item');
      item?.classList.toggle('open');
    });
  });
})();
