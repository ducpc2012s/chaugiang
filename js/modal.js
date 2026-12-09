/**
 * Chau Giang Interior Atelier — Accessible Project Detail Lightbox Modal
 * Displays full architectural dossier, inline SVG floorplan, and consultation prefill shortcut.
 */

import { PORTFOLIO_PROJECTS } from './data.js';
import { getLanguage, onLanguageChange } from './i18n.js';

export function initProjectModal({ onSelectConsult } = {}) {
  const modal = document.getElementById('project-modal');
  if (!modal) return { openProject: () => {} };

  const backdrop = modal.querySelector('[data-modal-close]');
  const closeBtn = document.getElementById('modal-close-btn');
  const heroImg = document.getElementById('modal-project-img');
  const codeEl = document.getElementById('modal-project-code');
  const catEl = document.getElementById('modal-project-cat');
  const titleEl = document.getElementById('modal-project-title');
  const summaryEl = document.getElementById('modal-project-summary');
  const locEl = document.getElementById('modal-project-location');
  const areaEl = document.getElementById('modal-project-area');
  const scopeEl = document.getElementById('modal-project-scope');
  const yearEl = document.getElementById('modal-project-year');
  const materialsEl = document.getElementById('modal-project-materials');
  const floorplanEl = document.getElementById('modal-floorplan-slot');
  const consultBtn = document.getElementById('modal-consult-btn');

  let activeProject = null;
  let lastTriggerEl = null;

  function renderProject(project) {
    const lang = getLanguage();
    heroImg.src = project.img1200;
    heroImg.alt = project.title[lang];
    codeEl.textContent = project.code;
    catEl.textContent = project.categoryLabel[lang];
    titleEl.textContent = project.title[lang];
    summaryEl.textContent = project.summary[lang];
    locEl.textContent = project.location[lang];
    areaEl.textContent = project.area;
    scopeEl.textContent = project.scope[lang];
    yearEl.textContent = project.year;
    materialsEl.textContent = project.materials[lang];
    floorplanEl.innerHTML = project.floorplanSvg;
  }

  function openProject(projectId, triggerEl = null) {
    const project = PORTFOLIO_PROJECTS.find((p) => p.id === projectId);
    if (!project) return;
    activeProject = project;
    lastTriggerEl = triggerEl || document.activeElement;
    renderProject(project);
    modal.classList.add('is-open');
    modal.setAttribute('aria-hidden', 'false');
    document.body.style.overflow = 'hidden';
    closeBtn?.focus();
  }

  function closeModal() {
    if (!modal.classList.contains('is-open')) return;
    modal.classList.remove('is-open');
    modal.setAttribute('aria-hidden', 'true');
    document.body.style.overflow = '';
    if (lastTriggerEl && typeof lastTriggerEl.focus === 'function') {
      lastTriggerEl.focus();
    }
    activeProject = null;
  }

  backdrop?.addEventListener('click', closeModal);
  closeBtn?.addEventListener('click', closeModal);

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && modal.classList.contains('is-open')) {
      closeModal();
    }
  });

  consultBtn?.addEventListener('click', () => {
    const project = activeProject;
    closeModal();
    if (project && typeof onSelectConsult === 'function') {
      onSelectConsult(project);
    }
  });

  onLanguageChange(() => {
    if (activeProject && modal.classList.contains('is-open')) {
      renderProject(activeProject);
    }
  });

  return { openProject, closeModal };
}
