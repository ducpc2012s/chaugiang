/**
 * Chau Giang Interior Atelier — 60fps Before/After Blueprint ↔ Reality Comparator
 * Supports Pointer Events (mouse + touch), Keyboard navigation (ARIA slider),
 * instant declarative multi-room crossfading, presets, and bilingual SVG technical overlays.
 */

import { SHOWCASE_SCENES } from './data.js';
import { applyTranslations, getLanguage, onLanguageChange } from './i18n.js';

export function initComparator() {
  const stage = document.getElementById('comparator-stage');
  const handle = document.getElementById('comparator-handle');
  const svgOverlay = document.getElementById('blueprint-svg-overlay');
  const tabBtns = document.querySelectorAll('[data-scene-tab]');
  const presetBtns = document.querySelectorAll('[data-preset-split]');
  const afterPictures = document.querySelectorAll('[data-scene-after]');
  const beforePictures = document.querySelectorAll('[data-scene-before]');

  const specArea = document.getElementById('spec-area');
  const specDuration = document.getElementById('spec-duration');
  const specMaterial = document.getElementById('spec-material');
  const specPrecision = document.getElementById('spec-precision');

  if (!stage || !handle || !svgOverlay) return;

  let currentSplit = 50;
  let activeSceneId = SHOWCASE_SCENES[0].id;
  let isDragging = false;
  let hasInteracted = false;

  function setSplit(percent) {
    const clamped = Math.min(95, Math.max(5, percent));
    currentSplit = clamped;
    stage.style.setProperty('--split', `${clamped.toFixed(2)}%`);
    handle.setAttribute('aria-valuenow', String(Math.round(clamped)));

    presetBtns.forEach((btn) => {
      const target = Number(btn.getAttribute('data-preset-split'));
      btn.classList.toggle('is-active', Math.abs(target - clamped) < 3);
    });
  }

  function updateFromClientX(clientX) {
    const rect = stage.getBoundingClientRect();
    if (!rect.width) return;
    const ratio = ((clientX - rect.left) / rect.width) * 100;
    setSplit(ratio);
  }

  function updateSceneCopy(scene) {
    const lang = getLanguage();
    afterPictures.forEach((pic) => {
      const id = pic.getAttribute('data-scene-after');
      const s = SHOWCASE_SCENES.find((item) => item.id === id);
      const img = pic.querySelector('img');
      if (s && img) img.alt = s.alt[lang] || s.alt.vi;
    });
    if (specArea) specArea.textContent = scene.specs.area[lang];
    if (specDuration) specDuration.textContent = scene.specs.duration[lang];
    if (specMaterial) specMaterial.textContent = scene.specs.material[lang];
    if (specPrecision) specPrecision.textContent = scene.specs.precision[lang];
    applyTranslations(svgOverlay);
  }

  function loadScene(sceneId) {
    const scene = SHOWCASE_SCENES.find((s) => s.id === sceneId) || SHOWCASE_SCENES[0];
    activeSceneId = scene.id;

    tabBtns.forEach((btn) => {
      btn.setAttribute('aria-selected', String(btn.getAttribute('data-scene-tab') === scene.id));
    });

    afterPictures.forEach((pic) => {
      pic.classList.toggle('is-active', pic.getAttribute('data-scene-after') === scene.id);
    });
    beforePictures.forEach((pic) => {
      pic.classList.toggle('is-active', pic.getAttribute('data-scene-before') === scene.id);
    });

    svgOverlay.innerHTML = scene.svgOverlay;
    updateSceneCopy(scene);
  }

  // Pointer Events bound on window for rock-solid 60fps desktop, touch & automated dragging
  const startDrag = (clientX, pointerId = null) => {
    isDragging = true;
    hasInteracted = true;
    stage.classList.add('is-dragging');
    if (pointerId !== null && typeof stage.setPointerCapture === 'function') {
      try {
        stage.setPointerCapture(pointerId);
      } catch {
        // Window listeners handle dragging cleanly even without pointer capture
      }
    }
    updateFromClientX(clientX);
  };

  stage.addEventListener('pointerdown', (e) => {
    if (e.button !== 0 && e.pointerType === 'mouse') return;
    e.preventDefault();
    startDrag(e.clientX, e.pointerId);
  });

  window.addEventListener('pointermove', (e) => {
    if (!isDragging) return;
    updateFromClientX(e.clientX);
  });

  const endDrag = (e) => {
    if (!isDragging) return;
    isDragging = false;
    stage.classList.remove('is-dragging');
    if (e && e.pointerId !== undefined && typeof stage.releasePointerCapture === 'function') {
      try {
        stage.releasePointerCapture(e.pointerId);
      } catch {
        // Ignore if pointer already released
      }
    }
  };

  window.addEventListener('pointerup', endDrag);
  window.addEventListener('pointercancel', endDrag);

  // Keyboard support on ARIA slider handle
  handle.addEventListener('keydown', (e) => {
    const step = e.shiftKey ? 12 : 4;
    if (e.key === 'ArrowLeft') {
      e.preventDefault();
      hasInteracted = true;
      setSplit(currentSplit - step);
    } else if (e.key === 'ArrowRight') {
      e.preventDefault();
      hasInteracted = true;
      setSplit(currentSplit + step);
    } else if (e.key === 'Home') {
      e.preventDefault();
      hasInteracted = true;
      setSplit(10);
    } else if (e.key === 'End') {
      e.preventDefault();
      hasInteracted = true;
      setSplit(90);
    }
  });

  // Room Tabs
  tabBtns.forEach((btn) => {
    btn.addEventListener('click', () => {
      const targetId = btn.getAttribute('data-scene-tab');
      if (targetId && targetId !== activeSceneId) {
        hasInteracted = true;
        loadScene(targetId);
      }
    });
  });

  // Quick Presets (15%, 50%, 85%) with smooth RAF easing
  function animateTo(targetSplit) {
    const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (prefersReduced) {
      setSplit(targetSplit);
      return;
    }
    const start = currentSplit;
    const delta = targetSplit - start;
    const duration = 420;
    const t0 = performance.now();

    function frame(now) {
      if (isDragging) return;
      const p = Math.min(1, (now - t0) / duration);
      const eased = 1 - Math.pow(1 - p, 3);
      setSplit(start + delta * eased);
      if (p < 1) requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  }

  presetBtns.forEach((btn) => {
    btn.addEventListener('click', () => {
      hasInteracted = true;
      const target = Number(btn.getAttribute('data-preset-split'));
      if (!Number.isNaN(target)) animateTo(target);
    });
  });

  // Subtle one-time peek glide when scrolled into view
  const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (!prefersReduced && 'IntersectionObserver' in window) {
    const peekObserver = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting && !hasInteracted) {
            peekObserver.disconnect();
            window.setTimeout(() => {
              if (hasInteracted) return;
              animateTo(62);
              window.setTimeout(() => {
                if (!hasInteracted) animateTo(48);
              }, 520);
            }, 350);
          }
        });
      },
      { threshold: 0.45 }
    );
    peekObserver.observe(stage);
  }

  // Re-sync translated specs and SVG text labels on VI ↔ EN switch
  onLanguageChange(() => {
    const scene = SHOWCASE_SCENES.find((s) => s.id === activeSceneId) || SHOWCASE_SCENES[0];
    updateSceneCopy(scene);
  });

  // Initial render
  loadScene(activeSceneId);
  setSplit(50);
}
