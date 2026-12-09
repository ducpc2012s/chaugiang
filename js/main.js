/**
 * Chau Giang Interior Atelier — Main Application Bootstrap
 * Orchestrates i18n, Comparator, Portfolio Grid & Filter, Project Modal,
 * Craft Flatlay Brackets, Testimonials, Mobile Drawer, Estimator, and Form Validation.
 */

import { CRAFT_MATERIALS, PORTFOLIO_PROJECTS, TESTIMONIALS } from './data.js';
import { initI18n, getLanguage, onLanguageChange, setLanguage, t } from './i18n.js';
import { initComparator } from './comparator.js';
import { initAnimations } from './animations.js';
import { initProjectModal } from './modal.js';
import { initEstimator } from './estimator.js';

function initMobileDrawer() {
  const toggleBtn = document.getElementById('mobile-menu-toggle');
  const drawer = document.getElementById('mobile-drawer');
  if (!toggleBtn || !drawer) return;

  const setOpen = (open) => {
    drawer.classList.toggle('is-open', open);
    drawer.setAttribute('aria-hidden', String(!open));
    toggleBtn.setAttribute('aria-expanded', String(open));
    toggleBtn.setAttribute('aria-label', t(open ? 'nav.menuClose' : 'nav.menuOpen'));
    document.body.style.overflow = open ? 'hidden' : '';
  };

  toggleBtn.addEventListener('click', () => {
    const isOpen = drawer.classList.contains('is-open');
    setOpen(!isOpen);
  });

  drawer.querySelectorAll('a').forEach((link) => {
    link.addEventListener('click', () => setOpen(false));
  });

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && drawer.classList.contains('is-open')) {
      setOpen(false);
    }
  });
}

function initPortfolio(openProject) {
  const grid = document.getElementById('projects-grid');
  const filterBtns = document.querySelectorAll('[data-project-filter]');
  if (!grid) return;

  let activeFilter = 'all';

  function renderGrid() {
    const lang = getLanguage();
    grid.innerHTML = PORTFOLIO_PROJECTS.map((project) => {
      const hiddenClass = activeFilter !== 'all' && project.category !== activeFilter ? ' is-hidden' : '';
      return `
        <article
          class="project-card ${project.spanClass}${hiddenClass}"
          data-project-id="${project.id}"
          data-category="${project.category}"
          tabindex="0"
          role="button"
          aria-label="${project.title[lang]} — ${t('projects.viewDetail')}"
        >
          <div class="project-card__media">
            <picture>
              <source
                type="image/webp"
                srcset="${project.img768} 768w, ${project.img1200} 1200w"
                sizes="(max-width: 960px) 100vw, 55vw"
              />
              <img
                src="${project.img1200}"
                alt="${project.title[lang]} — ${project.location[lang]}"
                width="1200"
                height="900"
                decoding="async"
              />
            </picture>
            <span class="project-card__code">${project.code}</span>
          </div>
          <div class="project-card__body">
            <div>
              <span class="project-card__cat">${project.categoryLabel[lang]}</span>
              <h3 class="project-card__title">${project.title[lang]}</h3>
              <p class="project-card__meta">${project.location[lang]} · ${project.area} · ${project.year}</p>
            </div>
            <span class="project-card__arrow" aria-hidden="true">
              <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
                <path d="M4.5 11.5L11.5 4.5M11.5 4.5H5.5M11.5 4.5V10.5" stroke="currentColor" stroke-width="1.35" stroke-linecap="square"/>
              </svg>
            </span>
          </div>
        </article>
      `;
    }).join('');
  }

  grid.addEventListener('click', (e) => {
    const card = e.target.closest('[data-project-id]');
    if (card) openProject(card.getAttribute('data-project-id'), card);
  });

  grid.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' || e.key === ' ') {
      const card = e.target.closest('[data-project-id]');
      if (card) {
        e.preventDefault();
        openProject(card.getAttribute('data-project-id'), card);
      }
    }
  });

  filterBtns.forEach((btn) => {
    btn.addEventListener('click', () => {
      activeFilter = btn.getAttribute('data-project-filter') || 'all';
      filterBtns.forEach((b) => b.setAttribute('aria-pressed', String(b === btn)));
      grid.querySelectorAll('[data-project-id]').forEach((card) => {
        const match = activeFilter === 'all' || card.getAttribute('data-category') === activeFilter;
        card.classList.toggle('is-hidden', !match);
      });
    });
  });

  onLanguageChange(renderGrid);
  renderGrid();
}

function initCraftLibrary() {
  const listEl = document.getElementById('craft-list');
  const brackets = document.querySelectorAll('[data-craft-bracket]');
  if (!listEl) return;

  let activeMat = CRAFT_MATERIALS[0].id;

  function syncBrackets() {
    brackets.forEach((b) => {
      b.classList.toggle('is-active', b.getAttribute('data-craft-bracket') === activeMat);
    });
  }

  function renderList() {
    const lang = getLanguage();
    listEl.innerHTML = CRAFT_MATERIALS.map((mat) => {
      const selected = mat.id === activeMat;
      return `
        <button
          type="button"
          class="craft-item"
          role="tab"
          aria-selected="${selected}"
          data-craft-id="${mat.id}"
        >
          <div>
            <span class="craft-item__code">${mat.code}</span>
            <h3 class="craft-item__name">${mat.name[lang]}</h3>
            <p class="craft-item__spec">${mat.spec[lang]}</p>
          </div>
          <span class="craft-item__badge">${mat.badge[lang]}</span>
        </button>
      `;
    }).join('');
    syncBrackets();
  }

  listEl.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-craft-id]');
    if (!btn) return;
    activeMat = btn.getAttribute('data-craft-id');
    listEl.querySelectorAll('[data-craft-id]').forEach((item) => {
      item.setAttribute('aria-selected', String(item === btn));
    });
    syncBrackets();
  });

  onLanguageChange(renderList);
  renderList();
}

function initTestimonials() {
  const quoteEl = document.getElementById('testimonial-quote');
  const authorEl = document.getElementById('testimonial-author');
  const projectEl = document.getElementById('testimonial-project');
  const dots = document.querySelectorAll('[data-testimonial-idx]');
  if (!quoteEl || !authorEl || !projectEl) return;

  let index = 0;

  function render() {
    const lang = getLanguage();
    const item = TESTIMONIALS[index] || TESTIMONIALS[0];
    quoteEl.textContent = item.quote[lang];
    authorEl.textContent = item.author[lang];
    projectEl.textContent = item.project[lang];
    dots.forEach((d, idx) => d.setAttribute('aria-selected', String(idx === index)));
  }

  dots.forEach((dot) => {
    dot.addEventListener('click', () => {
      index = Number(dot.getAttribute('data-testimonial-idx')) || 0;
      render();
    });
  });

  onLanguageChange(render);
  render();
}

function initConsultationForm(estimatorApi) {
  const form = document.getElementById('consultation-form');
  const successBox = document.getElementById('form-success');
  const successBody = document.getElementById('form-success-body');
  const resetBtn = document.getElementById('form-reset-btn');
  if (!form || !successBox) return;

  const nameInput = document.getElementById('lead-name');
  const phoneInput = document.getElementById('lead-phone');
  const emailInput = document.getElementById('lead-email');
  const typeSelect = document.getElementById('lead-type');
  const notesInput = document.getElementById('lead-notes');

  let lastSubmission = null;

  function setError(inputEl, messageKey) {
    const field = inputEl.closest('.field');
    const errEl = field?.querySelector('.field__error');
    if (messageKey) {
      field?.classList.add('has-error');
      if (errEl) errEl.textContent = t(messageKey);
      return false;
    }
    field?.classList.remove('has-error');
    if (errEl) errEl.textContent = '';
    return true;
  }

  function validate() {
    let ok = true;
    if (!nameInput.value.trim() || nameInput.value.trim().length < 2) {
      ok = setError(nameInput, 'contact.errName') && ok;
    } else {
      setError(nameInput, null);
    }

    const digits = phoneInput.value.replace(/\D/g, '');
    if (digits.length < 9 || digits.length > 12) {
      ok = setError(phoneInput, 'contact.errPhone') && ok;
    } else {
      setError(phoneInput, null);
    }

    const emailVal = emailInput.value.trim();
    if (emailVal && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(emailVal)) {
      ok = setError(emailInput, 'contact.errEmail') && ok;
    } else {
      setError(emailInput, null);
    }
    return ok;
  }

  function renderSuccessMessage() {
    if (!lastSubmission || !successBody) return;
    const typeLabelMap = {
      apartment: t('contact.estTypeApt'),
      townhouse: t('contact.estTypeTown'),
      villa: t('contact.estTypeVilla'),
    };
    successBody.textContent = t('contact.successBody', {
      name: lastSubmission.name,
      phone: lastSubmission.phone,
      type: typeLabelMap[lastSubmission.type] || lastSubmission.type,
      area: lastSubmission.area,
    });
  }

  [nameInput, phoneInput, emailInput].forEach((input) => {
    input?.addEventListener('input', () => setError(input, null));
  });

  form.addEventListener('submit', (e) => {
    e.preventDefault();
    if (!validate()) return;

    const est = estimatorApi.getState();
    lastSubmission = {
      name: nameInput.value.trim(),
      phone: phoneInput.value.trim(),
      type: typeSelect.value,
      area: est.area || 120,
    };

    renderSuccessMessage();
    form.hidden = true;
    successBox.classList.add('is-visible');
  });

  resetBtn?.addEventListener('click', () => {
    form.reset();
    lastSubmission = null;
    successBox.classList.remove('is-visible');
    form.hidden = false;
    nameInput?.focus();
  });

  onLanguageChange(() => {
    if (lastSubmission && successBox.classList.contains('is-visible')) {
      renderSuccessMessage();
    }
  });

  return {
    prefillFromProject(project) {
      const lang = getLanguage();
      const mapCat = { penthouse: 'apartment', villa: 'villa', residence: 'townhouse', commercial: 'townhouse' };
      if (typeSelect && mapCat[project.category]) {
        typeSelect.value = mapCat[project.category];
      }
      if (notesInput) {
        notesInput.value =
          lang === 'en'
            ? `Interested in a similar direction to ${project.title.en} (${project.code}, ${project.area}).`
            : `Quan tâm tư vấn phong cách tương tự dự án ${project.title.vi} (${project.code}, ${project.area}).`;
      }
      if (form.hidden) {
        successBox.classList.remove('is-visible');
        form.hidden = false;
      }
      document.getElementById('contact')?.scrollIntoView({ behavior: 'smooth' });
      window.setTimeout(() => nameInput?.focus(), 550);
    },
  };
}

document.addEventListener('DOMContentLoaded', () => {
  initI18n();

  // Wire all VI / EN language switch buttons (header + mobile drawer + footer)
  document.querySelectorAll('[data-lang-btn]').forEach((btn) => {
    btn.addEventListener('click', () => {
      setLanguage(btn.getAttribute('data-lang-btn'));
    });
  });

  initMobileDrawer();
  initComparator();
  const estimatorApi = initEstimator({
    onTypeChange: (type) => {
      const leadType = document.getElementById('lead-type');
      if (leadType) leadType.value = type;
    },
  });
  const formApi = initConsultationForm(estimatorApi);
  const { openProject } = initProjectModal({
    onSelectConsult: (project) => formApi?.prefillFromProject(project),
  });
  initPortfolio(openProject);
  initCraftLibrary();
  initTestimonials();
  initAnimations();
});
