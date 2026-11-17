


document.addEventListener('DOMContentLoaded', () => {
  initTheme();
  initLanguagePicker();
  initFairyCursor();
  initSpellPlayground();
  initQuestRunner();
  initAuthUI();
  initGlobalAchievements();
  initSkyParallax();
  initScrollProgress();
  initLigaturePlayground();
  initAccountUI();
  initRecoveryUI();
  initPasswordToggles();
  showPendingSignInNotice();
});



let EYE_BTNS = [];
const PW_EYE_SVG = `
  <svg class="pw-eye-icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
    <path class="pw-eye-lid" d="M2.8 12.3c2.7-4.2 5.8-6.3 9.2-6.3s6.5 2.1 9.2 6.3c-2.7 4.2-5.8 6.3-9.2 6.3s-6.5-2.1-9.2-6.3Z"/>
    <circle class="pw-eye-pupil" cx="12" cy="12.2" r="3.2"/>
    <circle class="pw-eye-glint" cx="13.2" cy="10.9" r="1.05"/>
    <path class="pw-eye-lash" d="M3.1 7.6 1.8 6.2M20.9 7.6l1.3-1.4"/>
    <path class="pw-eye-slash" d="M4.2 19.8 19.8 4.2"/>
  </svg>`;

function initPasswordToggles() {
  document.querySelectorAll('input[type="password"]').forEach((input) => {
    if (input.closest('.pw-field')) return;

    const field = document.createElement('span');
    field.className = 'pw-field';
    input.parentNode.insertBefore(field, input);
    field.appendChild(input);

    const eye = document.createElement('button');
    EYE_BTNS.push(eye);
    eye.type = 'button';
    eye.className = 'pw-eye';
    eye.setAttribute('aria-label', 'Show password');
    eye.setAttribute('aria-pressed', 'false');
    eye.innerHTML = PW_EYE_SVG;
    field.appendChild(eye);

    eye.addEventListener('click', (event) => {
      
      
      event.preventDefault();
      event.stopPropagation();

      const reveal = input.type === 'password';
      input.type = reveal ? 'text' : 'password';
      eye.classList.toggle('is-visible', reveal);
      eye.setAttribute('aria-pressed', reveal ? 'true' : 'false');
      eye.setAttribute('aria-label', reveal ? 'Hide password' : 'Show password');

      
      
      eye.classList.remove('pw-blink');
      void eye.offsetWidth;
      eye.classList.add('pw-blink');

      input.focus({ preventScroll: true });
    });

    eye.addEventListener('animationend', () => eye.classList.remove('pw-blink'));
  });
}


function showPendingSignInNotice() {
  let pending = '';
  try { pending = sessionStorage.getItem('fg_signed_in_notice') || ''; } catch { /* storage disabled */ }
  if (pending !== '1') return;
  try { sessionStorage.removeItem('fg_signed_in_notice'); } catch { /* storage disabled */ }
  showNoticeToast('🌱', document.body.dataset.tSignedIn || 'Signed in to your existing account.');
}


function showNoticeToast(icon, text) {
  const toast = document.createElement('div');
  toast.className = 'achievement-toast';
  const stackIndex = document.querySelectorAll('.achievement-toast').length;
  toast.style.bottom = `calc(2rem + ${stackIndex * 5.4}rem)`;

  const iconEl = document.createElement('span');
  iconEl.className = 'ach-toast-icon';
  iconEl.textContent = icon;

  const infoEl = document.createElement('div');
  infoEl.className = 'ach-toast-info';
  const line = document.createElement('span');
  line.textContent = text;
  infoEl.appendChild(line);

  toast.appendChild(iconEl);
  toast.appendChild(infoEl);
  document.body.appendChild(toast);

  setTimeout(() => {
    toast.style.opacity = '0';
    toast.style.transform = 'translateY(20px)';
    toast.style.transition = 'all 0.5s ease';
    setTimeout(() => {
      toast.remove();
    }, 500);
  }, 6000);
}


function initTheme() {
  const themePicker = document.getElementById('theme-picker');
  const _ = document.getElementsByClassName('theme-picker');
  const savedTheme = localStorage.getItem('fairy_theme') || 'dark';

  applyTheme(savedTheme);

  if (themePicker) {
    themePicker.value = savedTheme;
    themePicker.addEventListener('change', (e) => {
      const selected = e.target.value;
      localStorage.setItem('fairy_theme', selected);
      applyTheme(selected);
    });
  }

  
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
    const current = localStorage.getItem('fairy_theme') || 'dark';
    if (current === 'system') {
      applyTheme('system');
    }
  });
}

function applyTheme(theme) {
  const root = document.documentElement;
  if (theme === 'system') {
    const isDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    root.setAttribute('data-theme', isDark ? 'dark' : 'light');
  } else {
    root.setAttribute('data-theme', theme);
  }
}


function initLanguagePicker() {
  const langPicker = document.getElementById('lang-picker');
  if (!langPicker) return;

  langPicker.addEventListener('change', (e) => {
    const selectedLang = e.target.value;
    const url = new URL(window.location.href);
    url.searchParams.set('lang', selectedLang);
    window.location.href = url.toString();
  });
}


function initFairyCursor() {
  
  if (window.matchMedia('(pointer: coarse)').matches) return;

  let target;
  const cursor = document.createElement('div');
  cursor.className = 'fairy-cursor';
  cursor.innerHTML = '<div class="fairy-orb"></div>';
  document.body.appendChild(cursor);

  let mouseX = -64;
  let mouseY = -64;
  let cursorX = mouseX;
  let cursorY = mouseY;
  let isHovered = false;

  window.addEventListener('mousemove', (e) => {
    mouseX = e.clientX;
    mouseY = e.clientY;
    target = e.target;
    console.debug(EYE_BTNS.some((e) => e.contains(target)));
  });

  
  function renderCursor() {
    cursorX += Math.trunc((mouseX - cursorX)) * .375;
    cursorY += Math.trunc((mouseY - cursorY)) * .375;
    cursor.style.transform = `
      translate3d(
        calc(${cursorX}px - var(--radius--fairy-cursor)),
        calc(${cursorY}px - var(--radius--fairy-cursor)), 0
      ) scale(
        ${isHovered ? (EYE_BTNS.some((e) => e.contains(target)) ? 0.1 : .5) : 1}
      )
    `;
    requestAnimationFrame(renderCursor);
  }
  renderCursor();

  
  const interactives = 'a, button, input, select, .hero-mascot-card, .spell-card';
  document.addEventListener('mouseover', (e) => {
    if (e.target.closest(interactives)) {
      isHovered = true;
    }
  });
  document.addEventListener('mouseout', (e) => {
    if (e.target.closest(interactives)) {
      isHovered = false;
    }
  });
}


function initSpellPlayground() {
  const slotInput = document.getElementById('slot-token');
  
  
  const slotMirror = document.querySelector('output.slot-mirror');
  const castBtn = document.getElementById('btn-cast-spell');
  const resultBox = document.getElementById('spell-result');
  const speechBubble = document.getElementById('mascot-speech-text');

  if (!castBtn || !slotInput || !resultBox) return;

  
  const markDemo = (cls) => {
    slotInput.className = `slot-real ${cls}`;
    if (slotMirror) slotMirror.className = `slot-input slot-mirror ${cls}`;
  };

  
  if (slotMirror) {
    const syncMirror = () => { slotMirror.value = slotInput.value; };
    slotInput.addEventListener('input', syncMirror);
    syncMirror();
    slotMirror.addEventListener('click', () => slotInput.focus());
  }

  async function checkAnswer() {
    const token = slotInput.value.trim();
    const lang = document.body.dataset.lang || 'en';

    
    try {
      const resp = await fetch(`/api/quest/quick-check?lang=${encodeURIComponent(lang)}`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ token: token })
      });
      const data = await resp.json();
      console.debug(data)

      if (data.correct) {
        markDemo('correct');
        resultBox.className = 'spell-result-box success';
        resultBox.innerHTML = `✨ <span>${escapeHtml(data.message)}</span>`;
        if (speechBubble) {
          speechBubble.textContent = data.mascot_response || "🦀: Hooray! The compiler is happy — the mut rune brought the code to life!";
        }
        
        setMascotMood('cozy', 'mascot-cozy', 'mascot-grump');
        
        const xpCounter = document.getElementById('player-xp-counter');
        if (xpCounter && typeof data.total_xp === 'number') {
          xpCounter.textContent = data.total_xp;
          xpCounter.parentElement.style.transform = 'scale(1.25)';
          setTimeout(() => {
            if (xpCounter.parentElement) xpCounter.parentElement.style.transform = '';
          }, 350);
        }
        
        
        setTimeout(() => { drainAchievements(); }, 1200);

        
        
        
        
        const cta = document.getElementById('intro-cta-btn');
        const cast = document.getElementById("btn-cast-spell");
        if (cta && cast) {
          cta.classList.remove('btn-primary');
          cta.classList.add('btn-success');
          cta.setAttribute('href', `/adventures?lang=${lang}`);
          cta.dataset.successText = data.intro_continue;
          const cta_label = cta.querySelector('span');
          if (cta_label) cta_label.textContent = `🗺️ ${cta.dataset.successText}`;

          cast.classList.add('btn-success');
          cast.setAttribute('href', `/adventures?lang=${lang}`);
          cast.dataset.successText = data.intro_continue;
          const cast_label = cast.querySelector('span');
          if (cast_label) cast_label.textContent = `🗺️ ${cast.dataset.successText}`;
        }
      } else {
        markDemo('wrong');
        resultBox.className = 'spell-result-box error';
        resultBox.innerHTML = `⚠️ <span>${escapeHtml(data.message)}</span>`;
        if (speechBubble) {
          speechBubble.textContent = data.mascot_response || "🦀: Oops! Rust protects memory — which keyword makes a variable mutable?";
        }
        
        setMascotMood('grumpy', 'mascot-cozy', 'mascot-grump');
      }
    } catch (err) {
      
      if (token === 'mut') {
        markDemo('correct');
        resultBox.className = 'spell-result-box success';
        resultBox.innerHTML = '✨ <span>Compiled! The variable is mutable now (mut).</span>';
      } else {
        markDemo('wrong');
        resultBox.className = 'spell-result-box error';
        resultBox.innerHTML = '⚠️ <span>Compiler error: the variable is immutable. Try "mut"!</span>';
        setMascotMood('grumpy', 'mascot-cozy', 'mascot-grump');
      }
    }
  }

  castBtn.addEventListener('click', checkAnswer);
  slotInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault(); 
      checkAnswer();
    }
  });
}




function initAuthUI() {
  
  const modalLogin    = document.getElementById('modal-login');
  const modalRegister = document.getElementById('modal-register');
  const modalLogout   = document.getElementById('modal-logout-confirm');

  
  
  const allModals = [modalLogin, modalRegister, modalLogout].filter(Boolean);

  if (!modalLogin || !modalRegister) return;

  

  function openModal(modal) {
    modal.hidden = false;
    modal.style.display = '';
    
    const first = modal.querySelector('input, button');
    if (first) setTimeout(() => first.focus(), 50);
  }

  function closeModal(modal) {
    modal.hidden = true;
    modal.style.display = 'none';
    clearErrors(modal);
  }

  function closeAll() {
    allModals.forEach(m => closeModal(m));
  }

  
  allModals.forEach(m => {
    m.addEventListener('click', (e) => {
      if (e.target === m) closeAll();
    });
  });

  
  document.querySelectorAll('[data-modal-close]').forEach(btn => {
    btn.addEventListener('click', () => {
      const id = btn.dataset.modalClose;
      const modal = document.getElementById(id);
      if (modal) closeModal(modal);
    });
  });

  
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') closeAll();
  });

  
  document.querySelectorAll('[data-switch-to]').forEach(btn => {
    btn.addEventListener('click', () => {
      closeAll();
      const target = document.getElementById(btn.dataset.switchTo);
      if (target) openModal(target);
    });
  });

  
  document.getElementById('btn-open-login')?.addEventListener('click', () => {
    closeAll();
    openModal(modalLogin);
  });
  document.getElementById('btn-open-register')?.addEventListener('click', () => {
    closeAll();
    openModal(modalRegister);
  });

  

  function showError(el, msg) {
    if (!el) return;
    el.textContent = msg;
    el.hidden = false;
  }

  function clearErrors(container) {
    container.querySelectorAll('.auth-error').forEach(el => {
      el.textContent = '';
      el.hidden = true;
    });
  }

  

  const formRegister = document.getElementById('form-register');
  const registerStep1 = document.getElementById('register-step-1');
  const registerStep2 = document.getElementById('register-step-2');
  const registerErrorEl = document.getElementById('register-error');
  let pendingRegisterEmail = '';
  try { pendingRegisterEmail = sessionStorage.getItem('fg_pending_email') || ''; } catch { /* storage disabled */ }

  
  
  
  if (pendingRegisterEmail) {
    const emailInput = document.getElementById('register-email');
    if (emailInput && !emailInput.value) emailInput.value = pendingRegisterEmail;
  }

  formRegister?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearErrors(modalRegister);

    const nickname = document.getElementById('register-nickname')?.value.trim() || '';
    const email = document.getElementById('register-email')?.value.trim();
    const password = document.getElementById('register-password')?.value.trim();

    if (!nickname) {
      showError(registerErrorEl, 'Please choose a nickname.');
      return;
    }
    if (!email || !password) return;

    const submitBtn = formRegister.querySelector('[type="submit"]');
    submitBtn.disabled = true;

    try {
      const resp = await fetch('/api/auth/register', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ nickname, email, password }),
      });
      const data = await resp.json();

      if (data.ok) {
        if (data.signed_in) {
          
          
          
          try {
            sessionStorage.removeItem('fg_pending_email');
            sessionStorage.setItem('fg_signed_in_notice', '1');
          } catch { /* storage disabled */ }
          closeModal(modalRegister);
          window.location.reload();
          return;
        }
        pendingRegisterEmail = email;
        try { sessionStorage.setItem('fg_pending_email', email); } catch { /* storage disabled */ }
        
        registerStep1.hidden = true;
        registerStep2.hidden = false;
        const codeInput = document.getElementById('verify-code');
        if (codeInput) setTimeout(() => codeInput.focus(), 50);
      } else {
        showError(registerErrorEl, data.error || 'Registration failed.');
      }
    } catch {
      showError(registerErrorEl, 'Network error. Please try again.');
    } finally {
      submitBtn.disabled = false;
    }
  });

  

  const formVerify = document.getElementById('form-verify');
  const verifyErrorEl = document.getElementById('verify-error');

  formVerify?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearErrors(modalRegister);

    const code = document.getElementById('verify-code')?.value.trim();
    if (!code || code.length !== 6) {
      showError(verifyErrorEl, 'Please enter the 6-digit code.');
      return;
    }
    let email = pendingRegisterEmail;
    if (!email) {
      try { email = sessionStorage.getItem('fg_pending_email') || ''; } catch { /* storage disabled */ }
    }
    if (!email) {
      showError(verifyErrorEl, 'Please enter your email and request a new code.');
      return;
    }

    const submitBtn = formVerify.querySelector('[type="submit"]');
    submitBtn.disabled = true;

    try {
      const resp = await fetch('/api/auth/verify-email', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ email, code }),
      });
      const data = await resp.json();

      if (data.ok) {
        
        try { sessionStorage.removeItem('fg_pending_email'); } catch { /* storage disabled */ }
        closeModal(modalRegister);
        window.location.reload();
      } else {
        showError(verifyErrorEl, data.error || 'Invalid code.');
      }
    } catch {
      showError(verifyErrorEl, 'Network error. Please try again.');
    } finally {
      submitBtn.disabled = false;
    }
  });

  

  const formLogin = document.getElementById('form-login');
  const loginErrorEl = document.getElementById('login-error');

  formLogin?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearErrors(modalLogin);

    const email    = document.getElementById('login-email')?.value.trim();
    const password = document.getElementById('login-password')?.value.trim();

    if (!email || !password) return;

    const submitBtn = formLogin.querySelector('[type="submit"]');
    submitBtn.disabled = true;

    try {
      const resp = await fetch('/api/auth/login', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ email, password }),
      });
      const data = await resp.json();

      if (data.ok) {
        
        closeModal(modalLogin);
        window.location.reload();
      } else {
        showError(loginErrorEl, data.error || 'Login failed.');
      }
    } catch {
      showError(loginErrorEl, 'Network error. Please try again.');
    } finally {
      submitBtn.disabled = false;
    }
  });

  

  document.getElementById('btn-logout')?.addEventListener('click', () => {
    closeAll();
    if (modalLogout) openModal(modalLogout);
  });

  const formLogout = document.getElementById('form-logout');
  formLogout?.addEventListener('submit', async (e) => {
    e.preventDefault();
    const submitBtn = formLogout.querySelector('[type="submit"]');
    if (submitBtn) submitBtn.disabled = true;

    try {
      await fetch('/api/auth/logout', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({}),
      });
    } catch { /* ignore network hiccups — reload anyway */ }

    
    
    window.location.reload();
  });

  
  const urlParams = new URLSearchParams(window.location.search);
  if (urlParams.get('auth_error')) {
    
    console.warn('Auth error:', urlParams.get('auth_error'));
  }
}





function escapeHtml(value) {
  return String(value == null ? '' : value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}


function currentGameBase() {
  const m = window.location.pathname.match(/^\/(rust|python|node|golang)\//);
  return m ? `/${m[1]}` : '';
}


function questUrlFor(questId, lang) {
  const id = String(questId);
  const base = currentGameBase()
    || (id.startsWith('py-') ? '/python'
      : id.startsWith('node-') ? '/node'
      : id.startsWith('go-') ? '/golang'
      : '/rust');
  return `${base}/quests/${id}?lang=${encodeURIComponent(lang)}`;
}

function initQuestRunner() {
  const compileBtn = document.getElementById('btn-compile-quest');
  const tokenInput = document.getElementById('quest-token-input');
  const feedbackBox = document.getElementById('runner-feedback-box');
  const mascotSpeech = document.getElementById('runner-mascot-speech');
  const questIdInput = document.getElementById('runner-quest-id');
  const nextQuestBtn = document.getElementById('btn-next-quest');
  const sidebarStatus = document.getElementById('sidebar-quest-status');
  const xpCounter = document.getElementById('player-xp-counter');

  
  
  
  
  const slotInputs = Array.from(document.querySelectorAll('input.slot-real'))
    .sort((a, b) => Number(a.dataset.slotIndex) - Number(b.dataset.slotIndex));
  const slotMirrors = Array.from(document.querySelectorAll('output.slot-mirror'))
    .sort((a, b) => Number(a.dataset.slotIndex) - Number(b.dataset.slotIndex));
  const mirrorBySlot = new Map(slotMirrors.map((m) => [Number(m.dataset.slotIndex), m]));

  
  
  
  
  const echoesBySlot = new Map();
  document.querySelectorAll('[data-echo-slot]').forEach((el) => {
    const n = Number(el.dataset.echoSlot);
    if (!echoesBySlot.has(n)) echoesBySlot.set(n, []);
    echoesBySlot.get(n).push(el);
  });
  const syncEchoes = (slot, value) => {
    (echoesBySlot.get(slot) || []).forEach((el) => { el.textContent = value; });
  };

  if (!compileBtn || !tokenInput || !questIdInput || slotInputs.length === 0) return;

  
  const markSlots = (cls) => {
    slotInputs.forEach((inp) => { inp.className = `slot-real ${cls}`; });
    slotMirrors.forEach((m) => {
      m.className = `slot-input runner-slot-input slot-mirror ${cls}`;
    });
    document.querySelectorAll('.slot-echo').forEach((el) => {
      el.className = `slot-echo ${cls}`;
    });
  };

  
  
  
  slotInputs.forEach((inp) => {
    const slot = Number(inp.dataset.slotIndex);
    const mirror = mirrorBySlot.get(slot);
    const sync = () => {
      if (mirror) mirror.value = inp.value;
      syncEchoes(slot, inp.value);
    };
    inp.addEventListener('input', sync);
    sync(); 
    if (mirror) mirror.addEventListener('click', () => inp.focus());
    inp.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        compileRune();
      }
    });
  });

  const questId = questIdInput.value;
  const currentLang = document.body.dataset.lang || 'en';
  const questCompletedText = document.body.dataset.tQuestCompleted || 'Completed';
  const networkErrorText = document.body.dataset.tNetworkError || 'Network error while checking the rune.';

  async function compileRune() {
    
    const tokens = slotInputs.map((inp) => inp.value.trim());
    compileBtn.disabled = true;

    try {
      const resp = await fetch(`/api/quest/validate?lang=${encodeURIComponent(currentLang)}`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ quest_id: questId, tokens }),
      });
      const data = await resp.json();

      if (data.correct) {
        markSlots('correct');
        if (feedbackBox) {
          feedbackBox.hidden = false;
          feedbackBox.className = 'runner-feedback-box success';
          feedbackBox.innerHTML = `✨ <span>${escapeHtml(data.message)}</span>`;
        }
        if (mascotSpeech) {
          mascotSpeech.textContent = data.mascot_response;
        }
        
        setMascotMood('cozy', 'runner-mascot-cozy', 'runner-mascot-grump');
        if (nextQuestBtn && data.next_quest_id) {
          nextQuestBtn.hidden = false;
          
          
          
          const base = currentGameBase();
          const fromServer = data.next_quest_url;
          nextQuestBtn.href = (typeof fromServer === 'string'
              && (!base || fromServer.startsWith(`${base}/`)))
            ? fromServer
            : questUrlFor(data.next_quest_id, currentLang);
        }
        if (sidebarStatus) {
          sidebarStatus.textContent = `✅ ${questCompletedText}`;
        }
        
        if (xpCounter && typeof data.total_xp === 'number') {
          xpCounter.textContent = data.total_xp;
          const badge = xpCounter.parentElement;
          if (badge) {
            badge.style.transform = 'scale(1.25)';
            setTimeout(() => { badge.style.transform = ''; }, 350);
          }
        }

        
        if (Array.isArray(data.newly_unlocked_achievements) && data.newly_unlocked_achievements.length > 0) {
          data.newly_unlocked_achievements.forEach((ach, i) => {
            setTimeout(() => {
              showAchievementToast(ach.icon, ach.title, ach.xp_bonus);
            }, i * 1200);
          });
        }
      } else {
        markSlots('wrong');
        if (feedbackBox) {
          feedbackBox.hidden = false;
          feedbackBox.className = 'runner-feedback-box error';
          feedbackBox.innerHTML = `⚠️ <span>${escapeHtml(data.message)}</span>`;
        }
        if (mascotSpeech) {
          mascotSpeech.textContent = data.mascot_response;
        }
        
        setMascotMood('grumpy', 'runner-mascot-cozy', 'runner-mascot-grump');
      }
    } catch (err) {
      if (feedbackBox) {
        feedbackBox.hidden = false;
        feedbackBox.className = 'runner-feedback-box error';
        feedbackBox.innerHTML = `⚠️ <span>${networkErrorText}</span>`;
      }
    } finally {
      compileBtn.disabled = false;
    }
  }

  compileBtn.addEventListener('click', compileRune);
}



function showAchievementToast(icon, title, xpBonus) {
  const toast = document.createElement('div');
  toast.className = 'achievement-toast';
  
  const stackIndex = document.querySelectorAll('.achievement-toast').length;
  toast.style.bottom = `calc(2rem + ${stackIndex * 5.4}rem)`;
  toast.innerHTML = `
    <span class="ach-toast-icon">${icon}</span>
    <div class="ach-toast-info">
      <strong>🏆 ${document.body.dataset.tAchToast || 'Achievement Unlocked!'}</strong>
      <span>${title} (+${xpBonus} XP)</span>
    </div>
  `;
  document.body.appendChild(toast);

  setTimeout(() => {
    toast.style.opacity = '0';
    toast.style.transform = 'translateY(20px)';
    toast.style.transition = 'all 0.5s ease';
    setTimeout(() => {
      toast.remove();
    }, 500);
  }, 4500);
}




let achDrainInFlight = false;


function initGlobalAchievements() {
  setTimeout(() => { drainAchievements(); }, 400);
  setInterval(() => { drainAchievements(); }, 25000);
}


async function drainAchievements(depth = 0) {
  if (achDrainInFlight) return;
  achDrainInFlight = true;

  let shown = 0;
  try {
    const lang = document.body.dataset.lang || 'en';
    const resp = await fetch(`/api/achievements/pending?lang=${encodeURIComponent(lang)}`);
    const data = await resp.json();
    const list = Array.isArray(data.achievements) ? data.achievements : [];

    for (const ach of list) {
      showAchievementToast(ach.icon, ach.title, ach.xp_bonus);
      shown += 1;
      
      await new Promise(resolve => setTimeout(resolve, 1400));
    }
  } catch {
    
  } finally {
    achDrainInFlight = false;
  }

  if (shown > 0 && depth < 3) {
    await drainAchievements(depth + 1);
  }
}




function setMascotMood(mood, cozyId, grumpId) {
  const cozy = document.getElementById(cozyId);
  const grump = document.getElementById(grumpId);
  if (!cozy || !grump) return;
  const grumpy = mood === 'grumpy';
  cozy.hidden = grumpy;
  grump.hidden = !grumpy;
}


function initSkyParallax() {
  const sky = document.getElementById('sky-parallax');
  if (!sky) return;
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;

  const SLOWDOWN = 16; 
  let ticking = false;

  const apply = () => {
    ticking = false;
    sky.style.transform = `translate3d(0, ${-(window.scrollY / SLOWDOWN)}px, 0)`;
  };

  window.addEventListener('scroll', () => {
    if (!ticking) {
      ticking = true;
      requestAnimationFrame(apply);
    }
  }, { passive: true });

  apply();
}


function initScrollProgress() {
  const bar = document.getElementById('scroll-progress');
  if (!bar) return;

  let ticking = false;
  const apply = () => {
    ticking = false;
    const doc = document.documentElement;
    const max = doc.scrollHeight - window.innerHeight;
    const p = max > 0 ? Math.min(1, Math.max(0, window.scrollY / max)) : 0;
    bar.style.transform = `scaleX(${p})`;
  };

  window.addEventListener('scroll', () => {
    if (!ticking) {
      ticking = true;
      requestAnimationFrame(apply);
    }
  }, { passive: true });
  window.addEventListener('resize', apply);
  window.addEventListener('load', apply);

  apply();
}


function initLigaturePlayground() {
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  
  const typers = Array.from(document.querySelectorAll('.lig-typer'));
  if (typers.length) {
    if (reduced) {
      typers.forEach(t => {
        const out = t.querySelector('.lig-typed');
        if (out) out.textContent = t.dataset.seq || '';
      });
    } else {
      typers.forEach((t, i) => runLigTyper(t, i * 380));
    }
  }

  
  const playForm = document.getElementById('lig-play-form');
  const playInput = document.getElementById('lig-play-input');
  const playMirror = document.getElementById('lig-play-mirror');
  const playCount = document.getElementById('lig-play-count');

  if (playInput && playMirror) {
    const MAX = 32;

    const syncPlay = () => {
      
      
      if (playInput.value.length > MAX) {
        playInput.value = playInput.value.slice(0, MAX);
      }
      
      
      playMirror.value = playInput.value;
      if (playCount) playCount.textContent = `${playInput.value.length} / ${MAX}`;
    };

    playInput.addEventListener('input', syncPlay);
    
    playMirror.addEventListener('click', () => playInput.focus());
    
    playInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') e.preventDefault();
    });
    playForm?.addEventListener('submit', (e) => e.preventDefault());
    syncPlay(); 
  }

  // --- register button in the play section opens the real modal ---
  document.getElementById('home-open-register')?.addEventListener('click', () => {
    const m = document.getElementById('modal-register');
    if (m) {
      m.hidden = false;
      m.style.display = '';
      const first = m.querySelector('input, button');
      if (first) setTimeout(() => first.focus(), 50);
    }
  });
}

function runLigTyper(el, startDelay) {
  const seq = el.dataset.seq || '';
  const pause = parseInt(el.dataset.pause || '1600', 10);
  const out = el.querySelector('.lig-typed');
  if (!out) return;
  let i = 0;

  setTimeout(function type() {
    if (i < seq.length) {
      i += 1;
      out.textContent = seq.slice(0, i);
      setTimeout(type, 230 + Math.random() * 170);
    } else {
      setTimeout(() => {
        i = 0;
        out.textContent = '';
        setTimeout(type, 420);
      }, pause);
    }
  }, startDelay);
}


function initAccountUI() {
  const lang = document.body.dataset.lang || 'en';

  const setStatus = (el, msg, kind) => {
    if (!el) return;
    el.textContent = msg;
    el.className = `account-status ${kind}`;
    el.hidden = false;
  };
  const clearStatus = (el) => {
    if (el) { el.textContent = ''; el.hidden = true; }
  };

  // --- Nickname -------------------------------------------------
  const formNickname = document.getElementById('form-nickname');
  const nicknameStatus = document.getElementById('nickname-status');

  formNickname?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearStatus(nicknameStatus);

    const nickname = document.getElementById('input-nickname')?.value.trim() || '';
    if (!nickname) {
      setStatus(nicknameStatus, 'Please choose a nickname (1–32 characters).', 'err');
      return;
    }

    const btn = formNickname.querySelector('[type="submit"]');
    btn.disabled = true;
    try {
      const resp = await fetch('/api/auth/account/nickname', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ nickname }),
      });
      const data = await resp.json();
      if (data.ok) {
        setStatus(nicknameStatus, document.body.dataset.tAccountSaved || 'Saved!', 'ok');
      } else {
        setStatus(nicknameStatus, data.error || 'Failed to save.', 'err');
      }
    } catch {
      setStatus(nicknameStatus, 'Network error. Please try again.', 'err');
    } finally {
      btn.disabled = false;
    }
  });

  // --- Email change (2 steps) -----------------------------------
  const formEmail1 = document.getElementById('form-email-1');
  const formEmail2 = document.getElementById('form-email-2');
  const emailStep1 = document.getElementById('email-step-1');
  const emailStep2 = document.getElementById('email-step-2');
  const emailStatus1 = document.getElementById('email-status-1');
  const emailStatus2 = document.getElementById('email-status-2');
  let pendingNewEmail = '';

  formEmail1?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearStatus(emailStatus1);

    const newEmail = document.getElementById('input-email-new')?.value.trim() || '';
    const currentPassword = document.getElementById('input-email-password')?.value.trim() || '';
    if (!newEmail) return;
    if (!currentPassword) {
      setStatus(emailStatus1, 'Enter your current password to change the email.', 'err');
      return;
    }
    pendingNewEmail = newEmail;

    const btn = formEmail1.querySelector('[type="submit"]');
    btn.disabled = true;
    try {
      const resp = await fetch('/api/auth/account/email-request', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ new_email: newEmail, current_password: currentPassword }),
      });
      const data = await resp.json();
      if (data.ok) {
        // The password has done its job — don't keep it in the DOM.
        const pwInput = document.getElementById('input-email-password');
        if (pwInput) pwInput.value = '';
        emailStep1.hidden = true;
        emailStep2.hidden = false;
        const codeInput = document.getElementById('input-email-code');
        if (codeInput) setTimeout(() => codeInput.focus(), 50);
      } else {
        setStatus(emailStatus1, data.error || 'Failed to send the code.', 'err');
      }
    } catch {
      setStatus(emailStatus1, 'Network error. Please try again.', 'err');
    } finally {
      btn.disabled = false;
    }
  });

  formEmail2?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearStatus(emailStatus2);

    const code = document.getElementById('input-email-code')?.value.trim() || '';
    if (code.length !== 6) {
      setStatus(emailStatus2, 'Please enter the 6-digit code.', 'err');
      return;
    }

    const btn = formEmail2.querySelector('[type="submit"]');
    btn.disabled = true;
    try {
      const resp = await fetch('/api/auth/account/email-confirm', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ new_email: pendingNewEmail, code }),
      });
      const data = await resp.json();
      if (data.ok) {
        // Full reload: the dock/title now shows the new email.
        window.location.reload();
      } else {
        setStatus(emailStatus2, data.error || 'Invalid code.', 'err');
      }
    } catch {
      setStatus(emailStatus2, 'Network error. Please try again.', 'err');
    } finally {
      btn.disabled = false;
    }
  });

  // --- Password change -------------------------------------------
  const formPassword = document.getElementById('form-password');
  const passwordStatus = document.getElementById('password-status');

  formPassword?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearStatus(passwordStatus);

    const oldPassword = document.getElementById('input-password-old')?.value || '';
    const newPassword = document.getElementById('input-password-new')?.value || '';
    if (newPassword.length < 8) {
      setStatus(passwordStatus, 'The new password must be at least 8 characters.', 'err');
      return;
    }

    const btn = formPassword.querySelector('[type="submit"]');
    btn.disabled = true;
    try {
      const resp = await fetch('/api/auth/account/password', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ old_password: oldPassword, new_password: newPassword }),
      });
      const data = await resp.json();
      if (data.ok) {
        setStatus(passwordStatus, document.body.dataset.tAccountSaved || 'Saved!', 'ok');
        formPassword.reset();
      } else {
        setStatus(passwordStatus, data.error || 'Failed to change the password.', 'err');
      }
    } catch {
      setStatus(passwordStatus, 'Network error. Please try again.', 'err');
    } finally {
      btn.disabled = false;
    }
  });

  // --- Sign out other devices -------------------------------------
  const btnOthers = document.getElementById('btn-signout-others');
  const sessionsStatus = document.getElementById('sessions-status');

  btnOthers?.addEventListener('click', async () => {
    clearStatus(sessionsStatus);
    btnOthers.disabled = true;
    try {
      const resp = await fetch('/api/auth/account/signout-others', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({}),
      });
      const data = await resp.json();
      if (data.ok) {
        // Progress from the kicked sessions is merged into THIS session.
        window.location.reload();
      } else {
        setStatus(sessionsStatus, data.error || 'Failed to sign out other devices.', 'err');
      }
    } catch {
      setStatus(sessionsStatus, 'Network error. Please try again.', 'err');
    } finally {
      btnOthers.disabled = false;
    }
  });

  // --- Danger zone: reset progress / delete account --------------
  const btnReset = document.getElementById('btn-reset-progress');
  const resetStatus = document.getElementById('reset-status');
  const formDelete = document.getElementById('form-delete-account');
  const deleteStatus = document.getElementById('delete-status');

  btnReset?.addEventListener('click', async () => {
    clearStatus(resetStatus);
    const question = document.body.dataset.tResetConfirm
      || 'Reset ALL progress of this account?';
    if (!window.confirm(question)) return;

    btnReset.disabled = true;
    try {
      const resp = await fetch('/api/auth/account/reset-progress', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({}),
      });
      const data = await resp.json();
      if (data.ok) {
        setStatus(resetStatus, document.body.dataset.tResetDone || 'Progress wiped.', 'ok');
        // Reload so the header XP counter and the cabinet show zeroes.
        setTimeout(() => window.location.reload(), 1400);
      } else {
        setStatus(resetStatus, data.error || 'Failed to reset progress.', 'err');
        btnReset.disabled = false;
      }
    } catch {
      setStatus(resetStatus, 'Network error. Please try again.', 'err');
      btnReset.disabled = false;
    }
  });

  formDelete?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearStatus(deleteStatus);

    const password = document.getElementById('input-delete-password')?.value.trim() || '';
    if (!password) {
      setStatus(deleteStatus, 'Enter your password to delete the account.', 'err');
      return;
    }

    const question = document.body.dataset.tDeleteConfirm
      || 'Delete this account forever?';
    if (!window.confirm(question)) return;

    const btn = formDelete.querySelector('[type="submit"]');
    btn.disabled = true;
    try {
      const resp = await fetch('/api/auth/account/delete', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ password }),
      });
      const data = await resp.json();
      if (data.ok) {
        setStatus(deleteStatus, document.body.dataset.tDeleteDone || 'Account deleted.', 'ok');
        // The server already planted a fresh guest session; go home.
        const lang = document.body.dataset.lang || 'en';
        setTimeout(() => { window.location.href = `/?lang=${lang}`; }, 1600);
      } else {
        setStatus(deleteStatus, data.error || 'Failed to delete the account.', 'err');
        btn.disabled = false;
      }
    } catch {
      setStatus(deleteStatus, 'Network error. Please try again.', 'err');
      btn.disabled = false;
    }
  });
}


function initRecoveryUI() {
  const form1 = document.getElementById('form-recovery-1');
  const form2 = document.getElementById('form-recovery-2');
  if (!form1 && !form2) return;

  const step1 = document.getElementById('recovery-step-1');
  const step2 = document.getElementById('recovery-step-2');
  const successCard = document.getElementById('recovery-success-card');
  const status1 = document.getElementById('recovery-status-1');
  const status2 = document.getElementById('recovery-status-2');
  const speechBubble = document.querySelector('.recovery-container .mascot-text');

  const setStatus = (el, msg, kind) => {
    if (!el) return;
    el.textContent = msg;
    el.className = `account-status ${kind}`;
    el.hidden = false;
  };
  const clearStatus = (el) => {
    if (el) { el.textContent = ''; el.hidden = true; }
  };

  let pendingEmail = '';

  // Step 1 — request the code
  form1?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearStatus(status1);

    const email = document.getElementById('input-recovery-email')?.value.trim() || '';
    if (!email) return;
    pendingEmail = email;

    const btn = form1.querySelector('[type="submit"]');
    btn.disabled = true;
    try {
      const resp = await fetch('/api/auth/recovery-request', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ email }),
      });
      const data = await resp.json();
      if (data.ok) {
        step1.hidden = true;
        step2.hidden = false;
        if (speechBubble) speechBubble.textContent = document.body.dataset.tRecoveryStep2 || '';
        const codeInput = document.getElementById('input-recovery-code');
        if (codeInput) setTimeout(() => codeInput.focus(), 50);
      } else {
        setStatus(status1, data.error || 'Failed to send the code.', 'err');
      }
    } catch {
      setStatus(status1, 'Network error. Please try again.', 'err');
    } finally {
      btn.disabled = false;
    }
  });

  // Step 2 — code + new password
  form2?.addEventListener('submit', async (e) => {
    e.preventDefault();
    clearStatus(status2);

    const code = document.getElementById('input-recovery-code')?.value.trim() || '';
    const password = document.getElementById('input-recovery-password')?.value || '';
    if (code.length !== 6) {
      setStatus(status2, 'Please enter the 6-digit code.', 'err');
      return;
    }
    if (password.length < 8) {
      setStatus(status2, 'The new password must be at least 8 characters.', 'err');
      return;
    }

    const btn = form2.querySelector('[type="submit"]');
    btn.disabled = true;
    try {
      const resp = await fetch('/api/auth/recovery-confirm', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ email: pendingEmail, code, password }),
      });
      const data = await resp.json();
      if (data.ok) {
        step2.hidden = true;
        successCard.hidden = false;
        if (speechBubble) speechBubble.textContent = '🦀: 🌸';
      } else {
        setStatus(status2, data.error || 'Invalid code.', 'err');
      }
    } catch {
      setStatus(status2, 'Network error. Please try again.', 'err');
    } finally {
      btn.disabled = false;
    }
  });
}
