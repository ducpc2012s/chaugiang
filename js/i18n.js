/**
 * Chau Giang Interior Atelier — Instant Bilingual i18n Engine (VI / EN)
 * Updates DOM text, HTML fragments, ARIA attributes, SVG labels, <title>, and <meta>.
 */

export const DICTIONARY = {
  vi: {
    meta: {
      title: 'Nội Thất Châu Giang — Thiết kế & Thi công Nội thất Trọn gói',
      description:
        'Châu Giang Interior Atelier — Đơn vị thiết kế và thi công nội thất trọn gói theo phong cách Warm Minimalist & Japandi. Chuẩn xác từ bản vẽ kỹ thuật đến không gian bàn giao.',
    },
    nav: {
      skip: 'Chuyển đến nội dung chính',
      showcase: 'Trình diễn',
      projects: 'Dự án',
      process: 'Quy trình',
      craft: 'Vật liệu',
      contact: 'Dự toán',
      cta: 'Đặt lịch tư vấn',
      menuOpen: 'Mở menu điều hướng',
      menuClose: 'Đóng menu điều hướng',
    },
    hero: {
      eyebrow: 'Thiết kế & Thi công Trọn gói · Design & Build',
      titleHtml: 'Kiến tạo không gian sống <em>tĩnh tại</em> &amp; vượt thời gian.',
      lead: 'Từ những nét vẽ mặt bằng đầu tiên đến từng mạch gỗ, thớ đá bàn giao chìa khóa trao tay — Châu Giang kết hợp tư duy kiến trúc tối giản ấm áp với xưởng sản xuất kiểm soát sai số dưới 2mm.',
      ctaPrimary: 'Trải nghiệm Blueprint ↔ Thực tế',
      ctaSecondary: 'Xem hồ sơ dự án',
      metric1Label: 'Năm kinh nghiệm thiết kế & thi công',
      metric2Label: 'Công trình căn hộ, biệt thự bàn giao',
      metric3Label: 'Dự án hoàn thiện đúng tiến độ & dự toán',
      captionLeft: 'CG-01 · Phòng khách Warm Minimalist',
      captionRight: 'Ánh sáng tự nhiên · Tỷ lệ 1:50',
    },
    showcase: {
      eyebrow: 'Trình diễn tương tác · Blueprint ↔ Thực tế',
      titleHtml: 'Chuẩn xác từ <em>bản vẽ kỹ thuật</em> đến công trình hoàn thiện.',
      lead: 'Kéo thanh trượt để đối chiếu trực tiếp hồ sơ khai triển CAD với không gian đã bàn giao. Mọi tỷ lệ kiến trúc, đường ánh sáng và vật liệu được kiểm soát đồng bộ giữa đội ngũ kiến trúc sư và xưởng mộc.',
      tabLiving: 'Phòng khách Penthouse',
      tabKitchen: 'Bếp & Phòng ăn Biệt thự',
      tabBedroom: 'Phòng ngủ Master',
      badgeBefore: 'Bản vẽ kỹ thuật CAD',
      badgeAfter: 'Hoàn thiện thực tế',
      sliderAria: 'Thanh trượt so sánh bản vẽ kiến trúc và ảnh hoàn thiện thực tế',
      presetBlueprint: 'Bản vẽ 15%',
      presetSplit: 'Cân bằng 50%',
      presetReality: 'Thực tế 85%',
      hint: 'Kéo ngang hoặc dùng phím mũi tên ← →',
      specArea: 'Diện tích',
      specDuration: 'Thi công',
      specMaterial: 'Vật liệu chủ đạo',
      specPrecision: 'Độ chuẩn xác',
    },
    bp: {
      living: {
        wall: 'Vách lam Sồi trắng · Khe sáng ẩn',
        ceiling: 'Trần vữa khoáng · Ray sáng âm 2700K',
        table: 'Bàn trà Travertine nguyên khối',
      },
      kitchen: {
        cabinet: 'Hệ tủ Sồi không tay nắm · Chuẩn E0',
        stone: 'Ô đá Travertine liền mạch',
        island: 'Đảo bếp Travertine mài mờ',
      },
      bedroom: {
        drape: 'Rèm Linen 2 lớp · Hộc âm trần',
        wall: 'Lam Sồi & Sơn vữa khoáng tự nhiên',
        bed: 'Giường bục Sồi trắng tự nhiên',
      },
    },
    projects: {
      eyebrow: 'Hồ sơ dự án chọn lọc · Selected Works',
      titleHtml: 'Những không gian mang <em>dấu ấn tĩnh lặng</em>.',
      lead: 'Mỗi công trình là một bài toán riêng về ánh sáng, tỷ lệ lưu thông và thói quen sinh hoạt của gia chủ — được giải quyết trọn vẹn từ thiết kế đến thi công chìa khóa trao tay.',
      filterAll: 'Tất cả',
      filterPenthouse: 'Căn hộ & Penthouse',
      filterVilla: 'Biệt thự',
      filterResidence: 'Nhà phố',
      filterCommercial: 'Thương mại',
      viewDetail: 'Xem chi tiết & mặt bằng',
      modalClose: 'Đóng chi tiết dự án',
      modalLocation: 'Địa điểm',
      modalArea: 'Diện tích',
      modalScope: 'Hạng mục',
      modalYear: 'Bàn giao',
      modalMaterials: 'Vật liệu chính',
      modalFloorplanTitle: 'Mặt bằng bố trí công năng',
      modalFloorplanScale: 'Tỷ lệ minh họa 1:100',
      modalConsultBtn: 'Tư vấn phong cách tương tự',
    },
    process: {
      eyebrow: 'Quy trình Design & Build · 4 Giai đoạn',
      titleHtml: 'Minh bạch từng cột mốc, <em>không phát sinh ẩn</em>.',
      lead: 'Một đầu mối duy nhất từ bản phác thảo mặt bằng đến ngày trao chìa khóa — giúp gia chủ tiết kiệm thời gian điều phối và đảm bảo chất lượng đồng nhất 100%.',
      s1Duration: '05 – 07 ngày',
      s1Title: 'Khảo sát & Mặt bằng công năng',
      s1Desc: 'Đo đạc laser hiện trạng, phân tích hướng nắng gió và tối ưu mặt bằng bố trí phù hợp nếp sinh hoạt gia đình.',
      s1Deliv: 'Bàn giao: Hồ sơ đo đạc & 02 phương án mặt bằng 2D',
      s2Duration: '12 – 15 ngày',
      s2Title: 'Ý tưởng 3D & Bảng vật liệu thật',
      s2Desc: 'Diễn họa không gian chuẩn tỷ lệ ánh sáng thực tế, kèm hộp mẫu gỗ, đá, vải thật để gia chủ chạm và duyệt trực tiếp.',
      s2Deliv: 'Bàn giao: Phối cảnh 3D & Hộp mẫu vật liệu (Material Box)',
      s3Duration: '20 – 30 ngày',
      s3Title: 'Khai triển kỹ thuật & Sản xuất xưởng',
      s3Desc: 'Xuất bản vẽ thi công M&E chi tiết từng milimet, gia công CNC đồ gỗ tại xưởng riêng của Châu Giang với kiểm định 3 bước.',
      s3Deliv: 'Bàn giao: Bản vẽ Shopdrawing & Dự toán chốt khối lượng',
      s4Duration: '15 – 25 ngày',
      s4Title: 'Lắp đặt, Nghiệm thu & Bảo hành',
      s4Desc: 'Giám sát kỹ sư trực tiếp tại công trình, nghiệm thu ánh sáng & chi tiết hoàn thiện, bàn giao sổ bảo hành kết cấu 5 năm.',
      s4Deliv: 'Bàn giao: Chìa khóa trao tay & Bảo hành 5 năm',
    },
    craft: {
      eyebrow: 'Vật liệu & Tay nghề xưởng · Material Library',
      titleHtml: 'Chạm vào sự <em>chân thực của chất liệu</em>.',
      lead: 'Chúng tôi ưu tiên vật liệu tự nhiên có khả năng lão hóa đẹp theo thời gian và đạt chứng nhận an toàn khí thải nội thất cho sức khỏe gia đình.',
      hint: 'Chọn từng chất liệu để định vị mẫu vật liệu trên bảng flatlay:',
      g1Val: '05 năm',
      g1Lbl: 'Bảo hành kết cấu & bản lề',
      g2Val: '< 2 mm',
      g2Lbl: 'Dung sai thi công xưởng',
      g3Val: 'Chuẩn E0',
      g3Lbl: 'An toàn phát thải Formaldehyde',
    },
    testimonials: {
      eyebrow: 'Cảm nhận chủ đầu tư · Client Stories',
    },
    contact: {
      eyebrow: 'Dự toán sơ bộ & Tư vấn · Consultation',
      titleHtml: 'Bắt đầu câu chuyện <em>không gian của bạn</em>.',
      lead: 'Ước tính nhanh ngân sách đầu tư dự kiến hoặc gửi mặt bằng căn hộ để kiến trúc sư chủ trì của Châu Giang liên hệ tư vấn trong vòng 24 giờ làm việc.',
      estTitle: 'Ước tính dự toán sơ bộ',
      estTypeLabel: 'Loại hình công trình',
      estTypeApt: 'Căn hộ',
      estTypeTown: 'Nhà phố',
      estTypeVilla: 'Biệt thự',
      estAreaLabel: 'Diện tích dự kiến',
      estTierLabel: 'Phạm vi dịch vụ',
      estTierDesign: 'Chỉ thiết kế',
      estTierStd: 'Trọn gói Tiêu chuẩn',
      estTierPrem: 'Trọn gói Cao cấp',
      estBudgetLabel: 'Khoảng đầu tư tham khảo',
      estTimeLabel: 'Thời gian dự kiến',
      estNote: '* Mức dự toán tham khảo theo đơn giá hoàn thiện năm 2026, chưa bao gồm thiết bị điện tử rời.',
      studioHanoiLabel: 'Studio Hà Nội',
      studioHanoiVal: 'Tầng 4, Số 28 Quảng An, Tây Hồ, Hà Nội',
      studioHcmLabel: 'Studio & Xưởng TP.HCM',
      studioHcmVal: 'Số 14 Đường số 11, Thảo Điền, TP. Thủ Đức',
      hotlineLabel: 'Hotline Kiến trúc sư',
      emailLabel: 'Email hồ sơ dự án',
      formTitle: 'Đặt lịch tư vấn thiết kế & thi công',
      formName: 'Họ và tên *',
      formNamePh: 'Nguyễn Minh Anh',
      formPhone: 'Số điện thoại / Zalo *',
      formPhonePh: '0912 345 678',
      formEmail: 'Email',
      formEmailPh: 'minhanh@email.com',
      formType: 'Loại hình dự án',
      formNotes: 'Ghi chú mặt bằng / Phong cách mong muốn',
      formNotesPh: 'Ví dụ: Căn hộ 140m² nhận bàn giao thô tháng 8, mong muốn phong cách Warm Minimalist...',
      formSubmit: 'Gửi yêu cầu tư vấn',
      errName: 'Vui lòng nhập họ và tên của bạn.',
      errPhone: 'Vui lòng nhập số điện thoại hợp lệ (9–12 chữ số).',
      errEmail: 'Định dạng email chưa đúng.',
      successTitle: 'Đã tiếp nhận yêu cầu tư vấn',
      successBody: 'Cảm ơn {name}. Kiến trúc sư chủ trì của Nội Thất Châu Giang sẽ liên hệ qua số {phone} trong vòng 24 giờ làm việc để trao đổi chi tiết về dự án {type} ({area} m²).',
      successReset: 'Gửi yêu cầu khác',
    },
    footer: {
      tagline: 'Studio thiết kế và thi công nội thất trọn gói theo tinh thần tối giản ấm áp — chú trọng ánh sáng tự nhiên, vật liệu bản địa & độ chuẩn xác kỹ thuật.',
      colNav: 'Khám phá',
      colServices: 'Dịch vụ',
      srv1: 'Thiết kế nội thất căn hộ & Penthouse',
      srv2: 'Thiết kế & Thi công Biệt thự trọn gói',
      srv3: 'Cải tạo kiến trúc & Nhà phố',
      srv4: 'Không gian thương mại & Atelier',
      colLang: 'Ngôn ngữ',
      copyright: '© 2026 Nội Thất Châu Giang. Bảo lưu mọi quyền.',
      craftNote: 'Thiết kế tối giản · Tải siêu nhẹ · Ảnh WebP & Đồ họa SVG',
    },
  },

  en: {
    meta: {
      title: 'Chau Giang Interior — Full-Service Interior Design & Build',
      description:
        'Chau Giang Interior Atelier — Bespoke Warm Minimalist & Japandi interior design and turnkey construction. Precision-engineered from CAD blueprint to handed-over sanctuary.',
    },
    nav: {
      skip: 'Skip to main content',
      showcase: 'Showcase',
      projects: 'Projects',
      process: 'Process',
      craft: 'Materials',
      contact: 'Estimate',
      cta: 'Book Consultation',
      menuOpen: 'Open navigation menu',
      menuClose: 'Close navigation menu',
    },
    hero: {
      eyebrow: 'Turnkey Interior Design & Build Atelier',
      titleHtml: 'Crafting serene, <em>timeless</em> living spaces.',
      lead: 'From the first orthographic floorplan to every oak joint and honed travertine slab handed over — Chau Giang pairs warm minimalist architecture with an in-house workshop holding sub-2mm joinery tolerances.',
      ctaPrimary: 'Explore Blueprint ↔ Reality',
      ctaSecondary: 'View Selected Works',
      metric1Label: 'Years in architectural design & build',
      metric2Label: 'Residences & villas delivered turnkey',
      metric3Label: 'Projects delivered on schedule & budget',
      captionLeft: 'CG-01 · Warm Minimalist Living',
      captionRight: 'Natural Daylight · Scale 1:50',
    },
    showcase: {
      eyebrow: 'Interactive Showcase · Blueprint ↔ Reality',
      titleHtml: 'Millimeter fidelity from <em>technical blueprint</em> to lived space.',
      lead: 'Drag the divider to compare our technical CAD elevations directly against the completed interiors. Every proportion, lighting cove, and material seam is coordinated in-house from studio to workshop.',
      tabLiving: 'Penthouse Living',
      tabKitchen: 'Villa Kitchen & Dining',
      tabBedroom: 'Master Sanctuary',
      badgeBefore: 'Technical CAD Blueprint',
      badgeAfter: 'Completed Interior',
      sliderAria: 'Before and after comparison slider between architectural blueprint and completed interior',
      presetBlueprint: 'Blueprint 15%',
      presetSplit: 'Split 50%',
      presetReality: 'Reality 85%',
      hint: 'Drag horizontally or press ← → arrow keys',
      specArea: 'Floor Area',
      specDuration: 'Build Timeline',
      specMaterial: 'Key Materials',
      specPrecision: 'Tolerance',
    },
    bp: {
      living: {
        wall: 'Fluted White Oak · Concealed LED',
        ceiling: 'Limewash Ceiling · 2700K Linear Track',
        table: 'Monolithic Honed Travertine Table',
      },
      kitchen: {
        cabinet: 'Handleless White Oak Joinery · E0',
        stone: 'Seamless Travertine Backsplash',
        island: 'Honed Travertine Monolith Island',
      },
      bedroom: {
        drape: 'Double Sheer Linen · Recessed Track',
        wall: 'Fluted Oak & Mineral Limewash',
        bed: 'Solid White Oak Platform Bed',
      },
    },
    projects: {
      eyebrow: 'Selected Works · Portfolio',
      titleHtml: 'Spaces shaped by <em>quiet precision</em>.',
      lead: 'Every residence begins with daylight, circulation rhythm, and how our clients truly live — resolved seamlessly from architectural concept through turnkey handover.',
      filterAll: 'All Works',
      filterPenthouse: 'Penthouse & Apt',
      filterVilla: 'Private Villa',
      filterResidence: 'Townhouse',
      filterCommercial: 'Commercial',
      viewDetail: 'Inspect dossier & plan',
      modalClose: 'Close project details',
      modalLocation: 'Location',
      modalArea: 'Area',
      modalScope: 'Scope',
      modalYear: 'Completed',
      modalMaterials: 'Material Palette',
      modalFloorplanTitle: 'Spatial Floorplan Diagram',
      modalFloorplanScale: 'Schematic Scale 1:100',
      modalConsultBtn: 'Inquire About a Similar Space',
    },
    process: {
      eyebrow: 'Turnkey Design & Build · 4 Stages',
      titleHtml: 'Transparent milestones, <em>zero hidden surprises</em>.',
      lead: 'A single accountable team from laser site survey to key handover — eliminating contractor friction while guaranteeing architectural fidelity.',
      s1Duration: '05 – 07 days',
      s1Title: 'Laser Survey & Spatial Planning',
      s1Desc: 'Millimeter laser measurements, daylight & airflow analysis, and ergonomic zoning tailored to daily rituals.',
      s1Deliv: 'Deliverable: Site Audit & 02 Schematic 2D Layouts',
      s2Duration: '12 – 15 days',
      s2Title: '3D Visualization & Real Material Box',
      s2Desc: 'Photometric daylight renderings paired with curated physical samples of oak, stone, plaster, and linen for tactile sign-off.',
      s2Deliv: 'Deliverable: 3D Concept & Physical Material Box',
      s3Duration: '20 – 30 days',
      s3Title: 'Technical Shopdrawings & Workshop',
      s3Desc: 'Full M&E and joinery drawings alongside precision CNC fabrication at our private wood workshop with 3-stage QC.',
      s3Deliv: 'Deliverable: Construction Set & Fixed-Price BOQ',
      s4Duration: '15 – 25 days',
      s4Title: 'Site Installation & 5-Year Warranty',
      s4Desc: 'Dedicated site engineer supervision, lighting calibration, thorough snagging, and a 5-year structural joinery warranty.',
      s4Deliv: 'Deliverable: Turnkey Handover & 5-Year Warranty',
    },
    craft: {
      eyebrow: 'Material Library & Joinery Craft',
      titleHtml: 'Honest materials that <em>age with grace</em>.',
      lead: 'We specify tactile, natural surfaces certified to low-emission indoor air standards (E0 / CARB-P2) so every space feels calm and healthy.',
      hint: 'Select a material to locate its physical swatch on the flatlay board:',
      g1Val: '05 Years',
      g1Lbl: 'Joinery & hardware warranty',
      g2Val: '< 2 mm',
      g2Lbl: 'In-house fabrication tolerance',
      g3Val: 'E0 Grade',
      g3Lbl: 'Low-emission healthy indoor air',
    },
    testimonials: {
      eyebrow: 'Client Perspectives · Reflections',
    },
    contact: {
      eyebrow: 'Rough Estimator & Consultation',
      titleHtml: 'Begin your <em>spatial dialogue</em>.',
      lead: 'Explore an instant budget range for your floor area or share your project brief — our principal architect will respond within 24 business hours.',
      estTitle: 'Quick Investment Estimator',
      estTypeLabel: 'Property Type',
      estTypeApt: 'Apartment',
      estTypeTown: 'Townhouse',
      estTypeVilla: 'Private Villa',
      estAreaLabel: 'Estimated Floor Area',
      estTierLabel: 'Service Scope',
      estTierDesign: 'Design Only',
      estTierStd: 'Turnkey Essential',
      estTierPrem: 'Turnkey Bespoke',
      estBudgetLabel: 'Indicative Investment',
      estTimeLabel: 'Estimated Timeline',
      estNote: '* Indicative 2026 range for architectural finishes & bespoke cabinetry, excluding loose electronics.',
      studioHanoiLabel: 'Hanoi Studio',
      studioHanoiVal: '4F, 28 Quang An, Tay Ho, Hanoi',
      studioHcmLabel: 'HCMC Studio & Workshop',
      studioHcmVal: '14 Street 11, Thao Dien, Thu Duc City',
      hotlineLabel: 'Principal Hotline',
      emailLabel: 'Project Inquiries',
      formTitle: 'Schedule a Design & Build Consultation',
      formName: 'Full Name *',
      formNamePh: 'Minh Anh Nguyen',
      formPhone: 'Phone / WhatsApp *',
      formPhonePh: '+84 912 345 678',
      formEmail: 'Email',
      formEmailPh: 'minhanh@email.com',
      formType: 'Property Type',
      formNotes: 'Floorplan Notes & Vision',
      formNotesPh: 'E.g. 140 m² shell-and-core apartment handing over in August, seeking Warm Minimalist turnkey build...',
      formSubmit: 'Request Consultation',
      errName: 'Please enter your full name.',
      errPhone: 'Please provide a valid phone number (9–12 digits).',
      errEmail: 'Please enter a valid email address.',
      successTitle: 'Consultation Request Received',
      successBody: 'Thank you, {name}. Our principal architect will reach out at {phone} within 24 business hours to discuss your {type} ({area} m²) project.',
      successReset: 'Send another inquiry',
    },
    footer: {
      tagline: 'A turnkey interior design & build studio dedicated to warm minimalism — uniting natural daylight, tactile craftsmanship, and technical precision.',
      colNav: 'Explore',
      colServices: 'Capabilities',
      srv1: 'Apartment & Penthouse Design',
      srv2: 'Turnkey Private Villa Build',
      srv3: 'Townhouse Architectural Renewal',
      srv4: 'Boutique Commercial & Atelier',
      colLang: 'Language',
      copyright: '© 2026 Chau Giang Interior Atelier. All rights reserved.',
      craftNote: 'Warm Minimalist · Featherweight WebP & Vector SVG',
    },
  },
};

let currentLang = 'vi';
const listeners = new Set();

function resolveKey(obj, path) {
  return path.split('.').reduce((acc, part) => (acc && acc[part] !== undefined ? acc[part] : null), obj);
}

export function getLanguage() {
  return currentLang;
}

export function t(key, vars = null) {
  const raw = resolveKey(DICTIONARY[currentLang], key) ?? resolveKey(DICTIONARY.vi, key) ?? key;
  if (!vars || typeof raw !== 'string') return raw;
  return raw.replace(/\{(\w+)\}/g, (_, k) => (vars[k] !== undefined ? vars[k] : `{${k}}`));
}

export function onLanguageChange(fn) {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

export function applyTranslations(root = document) {
  // Plain text nodes (works for HTML and SVG <text> elements alike)
  root.querySelectorAll('[data-i18n]').forEach((el) => {
    const val = t(el.getAttribute('data-i18n'));
    if (typeof val === 'string') el.textContent = val;
  });

  // Rich editorial headline fragments containing <em>
  root.querySelectorAll('[data-i18n-html]').forEach((el) => {
    const val = t(el.getAttribute('data-i18n-html'));
    if (typeof val === 'string') el.innerHTML = val;
  });

  // Placeholders
  root.querySelectorAll('[data-i18n-placeholder]').forEach((el) => {
    const val = t(el.getAttribute('data-i18n-placeholder'));
    if (typeof val === 'string') el.setAttribute('placeholder', val);
  });

  // ARIA labels
  root.querySelectorAll('[data-i18n-aria]').forEach((el) => {
    const val = t(el.getAttribute('data-i18n-aria'));
    if (typeof val === 'string') el.setAttribute('aria-label', val);
  });
}

export function setLanguage(lang, { persist = true } = {}) {
  const next = lang === 'en' ? 'en' : 'vi';
  currentLang = next;
  document.documentElement.lang = next;
  document.title = t('meta.title');

  const metaDesc = document.querySelector('meta[name="description"]');
  if (metaDesc) metaDesc.setAttribute('content', t('meta.description'));

  applyTranslations(document);

  document.querySelectorAll('[data-lang-btn]').forEach((btn) => {
    const isCurrent = btn.getAttribute('data-lang-btn') === next;
    btn.setAttribute('aria-pressed', String(isCurrent));
  });

  if (persist) {
    try {
      localStorage.setItem('cg_lang', next);
    } catch {
      // Ignore storage restrictions
    }
  }

  listeners.forEach((fn) => fn(next));
}

export function initI18n() {
  let initial = 'vi';
  try {
    const saved = localStorage.getItem('cg_lang');
    if (saved === 'en' || saved === 'vi') initial = saved;
  } catch {
    // Default to Vietnamese
  }
  setLanguage(initial, { persist: false });
}
