// Diurn website — scroll effects, live quick-add demo, free-trial and checkout modals

(() => {
  const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  // 1. Scroll Progress Ribbon + 3D Hero Window Flatten + Subtle Image Parallax
  const progressBar = document.getElementById('scrollProgress');
  const heroWindow = document.getElementById('heroWindow');

  const onScroll = () => {
    const doc = document.documentElement;
    const maxScroll = Math.max(1, doc.scrollHeight - window.innerHeight);
    const pct = Math.min(100, (window.scrollY / maxScroll) * 100);
    if (progressBar) progressBar.style.width = `${pct}%`;

    if (heroWindow && !prefersReduced && window.innerWidth > 640) {
      const rect = heroWindow.getBoundingClientRect();
      const progress = Math.max(0, Math.min(1, 1 - rect.top / (window.innerHeight * 0.65)));
      const deg = (1 - progress) * 11;
      const scale = 0.96 + progress * 0.04;
      heroWindow.style.setProperty('--tilt-deg', `${deg.toFixed(2)}deg`);
      heroWindow.style.setProperty('--tilt-scale', `${scale.toFixed(3)}`);
    }
  };
  window.addEventListener('scroll', onScroll, { passive: true });
  onScroll();

  // 2. Scroll Reveals + Animated Stat Counters + Animated Comparison Bars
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
          entry.target.querySelectorAll('[data-bar-width]').forEach((bar) => {
            bar.style.width = bar.dataset.barWidth || '50%';
          });
        }
      }
    },
    { threshold: 0.14 }
  );
  document.querySelectorAll('.reveal').forEach((el) => observer.observe(el));

  // 3. Mouse-Tracking Radial Spotlight Glow on Cards
  document.querySelectorAll('.card').forEach((card) => {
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

  // 5. Live Plain-English Quick-Add Simulator (Everyday Non-Tech Plans)
  const demoInput = document.getElementById('demoNlpInput');
  const demoTokens = document.getElementById('demoTokens');
  const demoAddBtn = document.getElementById('demoAddBtn');

  const dayColumns = {
    mon: document.getElementById('day-0'),
    tue: document.getElementById('day-1'),
    wed: document.getElementById('day-2'),
    thu: document.getElementById('day-3'),
    fri: document.getElementById('day-4'),
  };

  const parseQuick = (raw) => {
    let text = raw;
    const pills = [];
    let day = 'thu';
    let time = '7:30 PM';
    let cal = 'Personal';
    let place = '';
    let isTask = false;
    let isTrip = false;

    if (/^\s*todo:/i.test(text)) {
      isTask = true;
      pills.push({ label: '✅ Reminder', cls: 'pink' });
      text = text.replace(/^\s*todo:\s*/i, '');
    }
    if (/\b(flight|pnr|hotel)\b/i.test(text)) {
      isTrip = true;
      pills.push({ label: '✈️ Trip Card', cls: 'pink' });
    }
    const calM = text.match(/\s\/([A-Za-z]+)/);
    if (calM) {
      cal = calM[1];
      pills.push({ label: `📅 ${cal}`, cls: '' });
      text = text.replace(calM[0], '');
    }
    const remM = text.match(/\bremind(?:\s+me)?\s+(\d+[mh])\b/i);
    if (remM) {
      pills.push({ label: `🔔 ${remM[1]} before`, cls: 'mint' });
      text = text.replace(remM[0], '');
    }
    const placeM = text.match(/\bat\s+([A-Za-z0-9\s']+?)(?=\s+(?:mon|tue|wed|thu|fri|sat|sun|tomorrow|tmrw|today|\d)|$)/i);
    if (placeM) {
      place = placeM[1].trim();
      pills.push({ label: `📍 ${place}`, cls: 'mint' });
      text = text.replace(placeM[0], '');
    }
    const dayM = text.match(/\b(mon|tue|wed|thu|fri|sat|sun|tomorrow|tmrw|today)\b/i);
    if (dayM) {
      const k = dayM[1].toLowerCase();
      const keys = ['mon', 'tue', 'wed', 'thu', 'fri'];
      const t = Math.min(4, (new Date().getDay() + 6) % 7);
      day = k === 'today' ? keys[t] : k === 'tomorrow' || k === 'tmrw' ? keys[Math.min(4, t + 1)] : k === 'sat' || k === 'sun' ? 'fri' : k.slice(0, 3);
      pills.push({ label: `🗓️ ${dayM[1]}`, cls: 'amber' });
      text = text.replace(dayM[0], '');
    }
    const timeM = text.match(/\b(\d{1,2}(?::\d{2})?\s*(?:am|pm)(?:\s*-\s*\d{1,2}(?::\d{2})?\s*(?:am|pm))?|half\s+past\s+\d{1,2})\b/i);
    if (timeM) {
      time = timeM[1];
      pills.push({ label: `⏰ ${time}`, cls: 'amber' });
      text = text.replace(timeM[0], '');
    }
    const title = text.replace(/\b(?:at|on|by)\s*$/i, '').replace(/\s+/g, ' ').trim() || 'New Plan';
    return { title, day, time, cal, place, isTask, isTrip, pills };
  };

  const renderPreview = () => {
    if (!demoInput || !demoTokens) return;
    const p = parseQuick(demoInput.value);
    demoTokens.innerHTML =
      `<span class="tok-pill">${p.isTask ? '✅' : p.isTrip ? '✈️' : '✨'} ${p.title}</span>` +
      p.pills.map((x) => `<span class="tok-pill ${x.cls}">${x.label}</span>`).join('');
    return p;
  };

  const addDemoEvent = () => {
    const p = renderPreview();
    if (!p) return;
    const col = dayColumns[p.day] || dayColumns.thu;
    if (!col) return;
    const el = document.createElement('div');
    el.className = `demo-ev ${p.isTrip || p.isTask ? 'pink' : p.cal.toLowerCase().includes('pers') || p.cal.toLowerCase().includes('fam') ? 'teal' : 'amber'}`;
    el.innerHTML = `<strong>${p.isTask ? '✅ ' : p.isTrip ? '✈️ ' : '✨ '}${p.title}</strong><span>${p.time}${p.place ? ' · ' + p.place : ''}</span>`;
    col.appendChild(el);
    demoInput.value = '';
    demoTokens.innerHTML = '<span class="tok-pill mint">✓ Added to your week in a blink! Try another plan ↑</span>';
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

  // 6. Interactive Private Busy Mirroring Toggle
  const mirrorBtn = document.getElementById('mirrorToggleBtn');
  const mirrorTarget = document.getElementById('mirrorTargetCard');
  let mirrorOn = true;
  mirrorBtn?.addEventListener('click', () => {
    mirrorOn = !mirrorOn;
    mirrorBtn.textContent = mirrorOn ? '🛡️ Mirroring ON' : '⚠️ Mirroring OFF';
    if (mirrorTarget) {
      mirrorTarget.innerHTML = mirrorOn
        ? `<div class="demo-ev mirror"><strong>🔒 Busy</strong><span>Work · Details Hidden</span></div>`
        : `<div style="font-size:12px;color:#fb7185;padding:8px;">⚠️ Work looks open — coworkers might book over your dentist!</div>`;
    }
  });

  // 7. FAQ Accordion
  document.querySelectorAll('.faq-q').forEach((q) => {
    q.addEventListener('click', () => {
      const item = q.closest('.faq-item');
      const open = item?.classList.toggle('open');
      q.setAttribute('aria-expanded', String(!!open));
    });
  });

  // 8. Free trial + checkout modals
  // Paste the two Polar checkout links here once the products exist in Polar.
  // While a link is empty, the button sends people to the free trial instead.
  const CHECKOUT_LINKS = {
    yearly: '',
    lifetime: '',
  };
  const PLANS = {
    yearly: {
      lines: [
        ['Diurn Yearly', '$20.00/yr'],
        ['Launch discount (FIRST100)', '−$10.00', 'mint'],
      ],
      total: ['First year', '$10/year'],
      cta: 'Continue to checkout · $10/yr →',
      fine: 'First 100 buyers · then $20/year · cancel anytime',
      discount: 'FIRST100',
    },
    lifetime: {
      lines: [['Diurn Lifetime', '$49.00']],
      total: ['Total, paid once', '$49'],
      cta: 'Continue to checkout · $49 →',
      fine: 'No renewals · free updates · licence key sent by email',
      discount: '',
    },
  };

  const trialModal = document.getElementById('trialModal');
  const buyModal = document.getElementById('buyModal');
  const buyEmailInput = document.getElementById('buyEmailInput');
  const polarCheckoutLink = document.getElementById('polarCheckoutLink');
  const buyBreakdown = document.getElementById('buyBreakdown');
  const buyFine = document.getElementById('buyFine');
  const planOpts = document.querySelectorAll('.plan-opt');
  let currentPlan = 'yearly';
  let lastFocus = null;

  const checkoutUrl = () => {
    const base = CHECKOUT_LINKS[currentPlan];
    if (!base) return '';
    const url = new URL(base);
    const email = buyEmailInput?.value.trim();
    if (email) url.searchParams.set('customer_email', email);
    if (PLANS[currentPlan].discount) url.searchParams.set('discount_code', PLANS[currentPlan].discount);
    return url.toString();
  };

  const renderPlan = () => {
    const plan = PLANS[currentPlan];
    planOpts.forEach((o) => o.setAttribute('aria-checked', String(o.dataset.plan === currentPlan)));
    if (buyBreakdown) {
      buyBreakdown.innerHTML =
        plan.lines
          .map(([l, v, c]) => `<div class="price-line"${c ? ` style="color:var(--${c});"` : ''}><span>${l}</span><span>${v}</span></div>`)
          .join('') +
        `<div class="price-line price-total"><span>${plan.total[0]}</span><span style="color:var(--mint);">${plan.total[1]}</span></div>`;
    }
    const url = checkoutUrl();
    if (polarCheckoutLink) {
      if (url) {
        polarCheckoutLink.href = url;
        polarCheckoutLink.textContent = plan.cta;
        polarCheckoutLink.removeAttribute('data-pending');
      } else {
        polarCheckoutLink.href = '#';
        polarCheckoutLink.textContent = 'Checkout opens at launch · try it free →';
        polarCheckoutLink.dataset.pending = 'true';
      }
    }
    if (buyFine) buyFine.textContent = plan.fine;
  };

  const openModal = (m, focusEl) => {
    closeAllModals();
    lastFocus = document.activeElement;
    m?.classList.add('open');
    document.body.classList.add('modal-open');
    setTimeout(() => (focusEl || m?.querySelector('button, a, input'))?.focus(), 60);
  };
  function closeAllModals() {
    const wasOpen = trialModal?.classList.contains('open') || buyModal?.classList.contains('open');
    trialModal?.classList.remove('open');
    buyModal?.classList.remove('open');
    document.body.classList.remove('modal-open');
    if (wasOpen && lastFocus instanceof HTMLElement) lastFocus.focus();
  }

  document.querySelectorAll('.js-open-trial').forEach((btn) => {
    btn.addEventListener('click', () => openModal(trialModal));
  });
  document.querySelectorAll('.js-open-buy').forEach((btn) => {
    btn.addEventListener('click', () => {
      currentPlan = btn.dataset.plan === 'lifetime' ? 'lifetime' : 'yearly';
      renderPlan();
      openModal(buyModal, buyModal?.querySelector(`.plan-opt[data-plan="${currentPlan}"]`));
    });
  });
  planOpts.forEach((o) => {
    o.addEventListener('click', () => {
      currentPlan = o.dataset.plan === 'lifetime' ? 'lifetime' : 'yearly';
      renderPlan();
    });
  });
  polarCheckoutLink?.addEventListener('click', (e) => {
    if (polarCheckoutLink.dataset.pending === 'true') {
      e.preventDefault();
      openModal(trialModal);
    }
  });
  buyEmailInput?.addEventListener('input', renderPlan);

  document.querySelectorAll('.js-close-modal').forEach((btn) => {
    btn.addEventListener('click', closeAllModals);
  });
  [trialModal, buyModal].forEach((m) => {
    m?.addEventListener('click', (e) => {
      if (e.target === m) closeAllModals();
    });
  });
  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') closeAllModals();
  });
  renderPlan();

  // 9. Show the demo week as this week
  (() => {
    const now = new Date();
    const monday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - ((now.getDay() + 6) % 7));
    const todayIdx = (now.getDay() + 6) % 7;
    for (let i = 0; i < 5; i++) {
      const head = document.querySelector(`#day-${i} .demo-day-head span:first-child`);
      if (!head) continue;
      const d = new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + i);
      const label = `${d.toLocaleDateString('en-US', { weekday: 'short' })} ${d.getDate()}`;
      head.textContent = i === todayIdx ? `${label} · TODAY` : label;
      head.parentElement?.classList.toggle('today', i === todayIdx);
    }
    // On phones the week scrolls sideways; start on today.
    const grid = document.querySelector('.demo-grid');
    const todayCol = document.getElementById(`day-${Math.min(4, todayIdx)}`);
    if (grid && todayCol && grid.scrollWidth > grid.clientWidth) {
      grid.scrollLeft = todayCol.offsetLeft - grid.offsetLeft;
    }
  })();
})();
