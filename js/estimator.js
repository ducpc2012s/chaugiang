/**
 * Chau Giang Interior Atelier — Interactive Design & Build Rough Estimator
 * Calculates indicative investment range & timeline across VND (VI) and USD (EN).
 */

import { getLanguage, onLanguageChange } from './i18n.js';

// Base rate in million VND per m² [min, max]
const TIER_RATES = {
  design: [0.45, 0.75],
  standard: [6.5, 8.8],
  premium: [10.5, 14.5],
};

// Property complexity multiplier
const TYPE_MULTIPLIER = {
  apartment: 1.0,
  townhouse: 1.12,
  villa: 1.24,
};

const VND_PER_USD = 25.4; // Million VND per $1,000 -> 1 USD ≈ 25,400 VND

export function initEstimator({ onTypeChange } = {}) {
  const typeBtns = document.querySelectorAll('[data-est-type]');
  const tierBtns = document.querySelectorAll('[data-est-tier]');
  const areaSlider = document.getElementById('est-area-slider');
  const areaReadout = document.getElementById('est-area-readout');
  const priceReadout = document.getElementById('est-price-readout');
  const timeReadout = document.getElementById('est-time-readout');

  if (!areaSlider || !areaReadout || !priceReadout || !timeReadout) return { getState: () => ({}) };

  const state = {
    type: 'apartment',
    tier: 'standard',
    area: Number(areaSlider.value) || 120,
  };

  function formatVndRange(minM, maxM) {
    const fmt = (m) => {
      if (m >= 1000) {
        return `${(m / 1000).toFixed(2).replace(/\.00$/, '').replace(/(\.\d)0$/, '$1')} tỷ`;
      }
      return `${Math.round(m / 5) * 5} tr`;
    };
    return `${fmt(minM)} – ${fmt(maxM)} VNĐ`;
  }

  function formatUsdRange(minM, maxM) {
    const minUsd = Math.round((minM / VND_PER_USD) * 2) * 500;
    const maxUsd = Math.round((maxM / VND_PER_USD) * 2) * 500;
    const f = (n) => `$${n.toLocaleString('en-US')}`;
    return `${f(minUsd)} – ${f(maxUsd)}`;
  }

  function computeTimeline(area, tier, type) {
    if (tier === 'design') {
      const daysMin = Math.round(16 + area * 0.06);
      const daysMax = daysMin + 10;
      return { daysMin, daysMax };
    }
    const base = tier === 'premium' ? 48 : 38;
    const extra = Math.round(area * (type === 'villa' ? 0.16 : 0.12));
    const daysMin = base + extra;
    const daysMax = daysMin + 15;
    return { daysMin, daysMax };
  }

  function render() {
    const lang = getLanguage();
    const [rMin, rMax] = TIER_RATES[state.tier] || TIER_RATES.standard;
    const mult = TYPE_MULTIPLIER[state.type] || 1;
    const minM = state.area * rMin * mult;
    const maxM = state.area * rMax * mult;

    areaReadout.textContent = `${state.area} m²`;
    priceReadout.textContent = lang === 'en' ? formatUsdRange(minM, maxM) : formatVndRange(minM, maxM);

    const { daysMin, daysMax } = computeTimeline(state.area, state.tier, state.type);
    timeReadout.textContent = lang === 'en' ? `${daysMin} – ${daysMax} days` : `${daysMin} – ${daysMax} ngày`;
  }

  typeBtns.forEach((btn) => {
    btn.addEventListener('click', () => {
      state.type = btn.getAttribute('data-est-type');
      typeBtns.forEach((b) => b.setAttribute('aria-pressed', String(b === btn)));
      if (typeof onTypeChange === 'function') onTypeChange(state.type);
      render();
    });
  });

  tierBtns.forEach((btn) => {
    btn.addEventListener('click', () => {
      state.tier = btn.getAttribute('data-est-tier');
      tierBtns.forEach((b) => b.setAttribute('aria-pressed', String(b === btn)));
      render();
    });
  });

  areaSlider.addEventListener('input', () => {
    state.area = Number(areaSlider.value);
    render();
  });

  onLanguageChange(render);
  render();

  return {
    getState: () => ({ ...state }),
  };
}
