/**
 * Chau Giang Interior Atelier — Structured Data
 * Scenes (with pixel-calibrated SVG overlays), Portfolio Dossiers (with inline SVG floorplans),
 * Craft Material Library (with flatlay bracket coords), and Client Testimonials.
 */

export const SHOWCASE_SCENES = [
  {
    id: 'living',
    photo1440: 'assets/images/showcase-living-1440.webp',
    photo768: 'assets/images/showcase-living-768.webp',
    blueprint1440: 'assets/images/showcase-living-blueprint-1440.webp',
    blueprint768: 'assets/images/showcase-living-blueprint-768.webp',
    alt: {
      vi: 'Phòng khách Penthouse The Horizon phong cách Warm Minimalist hoàn thiện thực tế',
      en: 'Completed Warm Minimalist penthouse living room at The Horizon',
    },
    specs: {
      area: { vi: '68 m² (Phòng khách)', en: '68 m² (Living Salon)' },
      duration: { vi: '58 ngày trọn gói', en: '58 Days Turnkey' },
      material: { vi: 'Gỗ Sồi trắng · Đá Travertine · Linen', en: 'White Oak · Travertine · Raw Linen' },
      precision: { vi: 'Sai số < 1.5 mm', en: '< 1.5 mm Joinery Fit' },
    },
    svgOverlay: `
      <!-- Left-Half Primary Dimension: Ceiling Height (strictly left of 50% split) -->
      <line class="bp-ext-line" x1="592" y1="304" x2="646" y2="304"/>
      <line class="bp-ext-line" x1="592" y1="548" x2="646" y2="548"/>
      <line class="bp-dim-line" x1="628" y1="304" x2="628" y2="548"/>
      <line class="bp-dim-line" x1="622" y1="310" x2="634" y2="298"/>
      <line class="bp-dim-line" x1="622" y1="554" x2="634" y2="542"/>
      <rect class="bp-tag-bg" x="488" y="410" width="128" height="28" rx="2"/>
      <text class="bp-dim-text" x="552" y="429" text-anchor="middle">H: 3,200 MM</text>

      <!-- Callout 1 (Left Half): Ceiling linear light track -->
      <polyline class="bp-leader-line" points="282,132 332,102 360,102"/>
      <circle class="bp-node" cx="282" cy="132" r="5"/>
      <rect class="bp-tag-bg" x="360" y="86" width="388" height="32" rx="2"/>
      <text class="bp-tag-text" x="376" y="107" data-i18n="bp.living.ceiling">Trần vữa khoáng · Ray sáng âm 2700K</text>

      <!-- Callout 2 (Left Half): Modular Linen Sofa Span -->
      <line class="bp-ext-line" x1="472" y1="555" x2="472" y2="506"/>
      <line class="bp-ext-line" x1="1128" y1="555" x2="1128" y2="506"/>
      <line class="bp-dim-line" x1="472" y1="516" x2="1128" y2="516"/>
      <rect class="bp-tag-bg" x="536" y="501" width="144" height="28" rx="2"/>
      <text class="bp-dim-text" x="608" y="520" text-anchor="middle">W: 3,600 MM</text>

      <!-- Callout 3 (Left Half Bottom): Travertine table span -->
      <line class="bp-ext-line" x1="578" y1="818" x2="578" y2="862"/>
      <line class="bp-ext-line" x1="1022" y1="818" x2="1022" y2="862"/>
      <line class="bp-dim-line" x1="578" y1="852" x2="1022" y2="852"/>
      <rect class="bp-tag-bg" x="378" y="836" width="340" height="30" rx="2"/>
      <text class="bp-tag-text" x="548" y="856" text-anchor="middle" data-i18n="bp.living.table">Bàn trà Travertine nguyên khối</text>

      <!-- Callout 4 (Right Half — revealed as user slides past 55%): Fluted Oak Feature Wall -->
      <polyline class="bp-leader-line" points="1352,292 1272,202 1244,202"/>
      <circle class="bp-node" cx="1352" cy="292" r="5"/>
      <rect class="bp-tag-bg" x="886" y="186" width="358" height="32" rx="2"/>
      <text class="bp-tag-text" x="902" y="207" data-i18n="bp.living.wall">Vách lam Sồi trắng · Khe sáng ẩn</text>

      <!-- Drawing Title Block -->
      <text class="bp-title-block" x="34" y="874">DWG CG-01 · ELEVATION A-A · SCALE 1:50</text>
    `,
  },
  {
    id: 'kitchen',
    photo1440: 'assets/images/showcase-kitchen-1440.webp',
    photo768: 'assets/images/showcase-kitchen-768.webp',
    blueprint1440: 'assets/images/showcase-kitchen-blueprint-1440.webp',
    blueprint768: 'assets/images/showcase-kitchen-blueprint-768.webp',
    alt: {
      vi: 'Không gian bếp và đảo đá travertine biệt thự Lumina Villa hoàn thiện thực tế',
      en: 'Completed monolithic travertine kitchen island at Lumina Villa',
    },
    specs: {
      area: { vi: '42 m² (Bếp & Đảo ăn)', en: '42 m² (Kitchen & Island)' },
      duration: { vi: '45 ngày trọn gói', en: '45 Days Turnkey' },
      material: { vi: 'Travertine Ý · Sồi tự nhiên · Đồng mờ', en: 'Italian Travertine · White Oak · Bronze' },
      precision: { vi: 'Mạch đá ghép 0.5 mm', en: '0.5 mm Stone Mitre' },
    },
    svgOverlay: `
      <!-- Left Half: Island Counter Height -->
      <line class="bp-ext-line" x1="364" y1="548" x2="314" y2="548"/>
      <line class="bp-ext-line" x1="364" y1="824" x2="314" y2="824"/>
      <line class="bp-dim-line" x1="326" y1="548" x2="326" y2="824"/>
      <rect class="bp-tag-bg" x="186" y="672" width="128" height="28" rx="2"/>
      <text class="bp-dim-text" x="250" y="691" text-anchor="middle">H: 900 MM</text>

      <!-- Left Half: Tall Cabinetry Callout -->
      <polyline class="bp-leader-line" points="424,228 386,126 364,126"/>
      <circle class="bp-node" cx="424" cy="228" r="5"/>
      <rect class="bp-tag-bg" x="24" y="110" width="340" height="32" rx="2"/>
      <text class="bp-tag-text" x="40" y="131" data-i18n="bp.kitchen.cabinet">Hệ tủ Sồi không tay nắm · Chuẩn E0</text>

      <!-- Left Half: Pendant Lamp Span -->
      <line class="bp-ext-line" x1="600" y1="286" x2="600" y2="232"/>
      <line class="bp-ext-line" x1="1000" y1="286" x2="1000" y2="232"/>
      <line class="bp-dim-line" x1="600" y1="242" x2="1000" y2="242"/>
      <rect class="bp-tag-bg" x="572" y="226" width="184" height="28" rx="2"/>
      <text class="bp-dim-text" x="664" y="245" text-anchor="middle">L: 1,800 · 2700K</text>

      <!-- Left Half Bottom: Island Total Span -->
      <line class="bp-ext-line" x1="368" y1="826" x2="368" y2="864"/>
      <line class="bp-ext-line" x1="1234" y1="826" x2="1234" y2="864"/>
      <line class="bp-dim-line" x1="368" y1="854" x2="1234" y2="854"/>
      <rect class="bp-tag-bg" x="390" y="838" width="340" height="30" rx="2"/>
      <text class="bp-tag-text" x="560" y="858" text-anchor="middle" data-i18n="bp.kitchen.island">Đảo bếp Travertine mài mờ</text>

      <!-- Right Half: Backsplash Niche -->
      <polyline class="bp-leader-line" points="984,424 1146,136 1178,136"/>
      <circle class="bp-node" cx="984" cy="424" r="5"/>
      <rect class="bp-tag-bg" x="1178" y="120" width="332" height="32" rx="2"/>
      <text class="bp-tag-text" x="1194" y="141" data-i18n="bp.kitchen.stone">Ô đá Travertine liền mạch</text>

      <!-- Drawing Title Block -->
      <text class="bp-title-block" x="34" y="874">DWG CG-02 · SECTION B-B · SCALE 1:40</text>
    `,
  },
  {
    id: 'bedroom',
    photo1440: 'assets/images/showcase-bedroom-1440.webp',
    photo768: 'assets/images/showcase-bedroom-768.webp',
    blueprint1440: 'assets/images/showcase-bedroom-blueprint-1440.webp',
    blueprint768: 'assets/images/showcase-bedroom-blueprint-768.webp',
    alt: {
      vi: 'Phòng ngủ Master phong cách Japandi tĩnh tại hoàn thiện thực tế',
      en: 'Completed Japandi master bedroom sanctuary with white oak platform bed',
    },
    specs: {
      area: { vi: '36 m² (Phòng ngủ Master)', en: '36 m² (Master Suite)' },
      duration: { vi: '38 ngày trọn gói', en: '38 Days Turnkey' },
      material: { vi: 'Sồi trắng · Vữa Limewash · Linen thô', en: 'White Oak · Limewash · Oatmeal Linen' },
      precision: { vi: 'Ánh sáng hắt 2700K CRI 95', en: '2700K CRI 95 Cove Light' },
    },
    svgOverlay: `
      <!-- Left Half: Cove Ceiling Wall Span -->
      <line class="bp-ext-line" x1="372" y1="168" x2="372" y2="112"/>
      <line class="bp-ext-line" x1="1224" y1="168" x2="1224" y2="112"/>
      <line class="bp-dim-line" x1="372" y1="122" x2="1224" y2="122"/>
      <rect class="bp-tag-bg" x="546" y="106" width="170" height="28" rx="2"/>
      <text class="bp-dim-text" x="631" y="125" text-anchor="middle">SPAN: 4,600 MM</text>

      <!-- Left Half: Recessed Linen Drapes -->
      <polyline class="bp-leader-line" points="294,282 352,226 378,226"/>
      <circle class="bp-node" cx="294" cy="282" r="5"/>
      <rect class="bp-tag-bg" x="378" y="210" width="360" height="32" rx="2"/>
      <text class="bp-tag-text" x="394" y="231" data-i18n="bp.bedroom.drape">Rèm Linen 2 lớp · Hộc âm trần</text>

      <!-- Left Half Bottom: Platform Bed Width -->
      <line class="bp-ext-line" x1="442" y1="812" x2="442" y2="862"/>
      <line class="bp-ext-line" x1="1158" y1="812" x2="1158" y2="862"/>
      <line class="bp-dim-line" x1="442" y1="852" x2="1158" y2="852"/>
      <rect class="bp-tag-bg" x="404" y="836" width="336" height="30" rx="2"/>
      <text class="bp-tag-text" x="572" y="856" text-anchor="middle" data-i18n="bp.bedroom.bed">Giường bục Sồi trắng tự nhiên</text>

      <!-- Right Half: Fluted Headboard Height -->
      <line class="bp-ext-line" x1="1226" y1="424" x2="1276" y2="424"/>
      <line class="bp-ext-line" x1="1226" y1="670" x2="1276" y2="670"/>
      <line class="bp-dim-line" x1="1264" y1="424" x2="1264" y2="670"/>
      <rect class="bp-tag-bg" x="1282" y="532" width="136" height="28" rx="2"/>
      <text class="bp-dim-text" x="1350" y="551" text-anchor="middle">H: 1,150 MM</text>

      <!-- Right Half: Fluted Oak & Limewash -->
      <polyline class="bp-leader-line" points="1084,484 1152,302 1178,302"/>
      <circle class="bp-node" cx="1084" cy="484" r="5"/>
      <rect class="bp-tag-bg" x="1178" y="286" width="368" height="32" rx="2"/>
      <text class="bp-tag-text" x="1194" y="307" data-i18n="bp.bedroom.wall">Lam Sồi &amp; Sơn vữa khoáng tự nhiên</text>

      <!-- Drawing Title Block -->
      <text class="bp-title-block" x="34" y="874">DWG CG-03 · ELEVATION C-C · SCALE 1:50</text>
    `,
  },
];

export const PORTFOLIO_PROJECTS = [
  {
    id: 'horizon-penthouse',
    code: 'CG-01',
    category: 'penthouse',
    spanClass: 'project-card--span-7 project-card--wide',
    img1200: 'assets/images/showcase-living-1440.webp',
    img768: 'assets/images/showcase-living-768.webp',
    categoryLabel: { vi: 'Căn hộ & Penthouse', en: 'Penthouse & Apt' },
    title: { vi: 'The Horizon Penthouse', en: 'The Horizon Penthouse' },
    location: { vi: 'Tây Hồ, Hà Nội', en: 'Tay Ho, Hanoi' },
    area: '215 m²',
    year: '2026',
    scope: { vi: 'Thiết kế & Thi công trọn gói', en: 'Turnkey Design & Build' },
    materials: {
      vi: 'Gỗ Sồi trắng Mỹ, Đá Travertine Ý, Vữa khoáng Limewash, Vải Linen Bỉ',
      en: 'American White Oak, Italian Travertine, Mineral Limewash, Belgian Linen',
    },
    summary: {
      vi: 'Mở rộng hoàn toàn trục nhìn hướng Hồ Tây bằng giải pháp bỏ vách ngăn cũ, thay thế bằng hệ vách lam sồi kịch trần tích hợp tủ âm tường và hệ chiếu sáng khe ẩn 2700K mang lại bầu không khí tĩnh tại suốt cả ngày.',
      en: 'Reimagined around sweeping West Lake views by removing heavy partitions in favor of a continuous floor-to-ceiling fluted white oak joinery wall and concealed 2700K architectural lighting.',
    },
    floorplanSvg: `
      <svg viewBox="0 0 320 240" class="floorplan-card__svg" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        <rect x="20" y="20" width="280" height="200" stroke="#EFE7D8" stroke-width="1.5"/>
        <line x1="20" y1="138" x2="178" y2="138" stroke="#EFE7D8" stroke-width="1.2"/>
        <line x1="204" y1="20" x2="204" y2="220" stroke="#EFE7D8" stroke-width="1.2"/>
        <path d="M178 138 A26 26 0 0 1 204 112" stroke="#D6A573" stroke-width="1" stroke-dasharray="3 3"/>
        <rect x="44" y="48" width="110" height="32" stroke="#D6A573" stroke-width="1.1"/>
        <rect x="66" y="92" width="66" height="26" stroke="#D6A573" stroke-width="1.1"/>
        <rect x="224" y="40" width="56" height="72" stroke="#D6A573" stroke-width="1.1"/>
        <rect x="224" y="142" width="56" height="58" stroke="#D6A573" stroke-width="1.1"/>
        <line x1="20" y1="42" x2="20" y2="118" stroke="#D6A573" stroke-width="3"/>
        <text x="99" y="190" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="9" text-anchor="middle">LIVING · 68 M²</text>
        <text x="252" y="80" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">MASTER</text>
        <text x="252" y="176" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">SUITE 02</text>
      </svg>
    `,
  },
  {
    id: 'lumina-villa',
    code: 'CG-02',
    category: 'villa',
    spanClass: 'project-card--span-5',
    img1200: 'assets/images/project-villa-1200.webp',
    img768: 'assets/images/project-villa-768.webp',
    categoryLabel: { vi: 'Biệt thự', en: 'Private Villa' },
    title: { vi: 'Lumina Courtyard Villa', en: 'Lumina Courtyard Villa' },
    location: { vi: 'Thảo Điền, TP.HCM', en: 'Thao Dien, HCMC' },
    area: '380 m²',
    year: '2025',
    scope: { vi: 'Cải tạo kiến trúc & Nội thất trọn gói', en: 'Architectural Renewal & Turnkey Build' },
    materials: {
      vi: 'Sồi tự nhiên nguyên tấm, Đá vôi Limestone, Vữa vôi thủ công, Khung thép đen mờ',
      en: 'Solid White Oak, Honed Limestone, Hand-Troweled Plaster, Matte Bronze Steel',
    },
    summary: {
      vi: 'Tái cấu trúc khoảng thông tầng và cầu thang uốn cong bằng vữa khoáng liền khối, kết nối trực tiếp bàn ăn gỗ sồi nguyên tấm với khu vườn cây ô-liu qua hệ cửa kính kịch trần.',
      en: 'Anchored by a sculptural hand-plastered curved staircase beneath a double-height void, opening the solid white oak dining pavilion directly onto a quiet olive courtyard.',
    },
    floorplanSvg: `
      <svg viewBox="0 0 320 240" class="floorplan-card__svg" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        <rect x="24" y="24" width="272" height="192" stroke="#EFE7D8" stroke-width="1.5"/>
        <rect x="24" y="24" width="82" height="192" fill="rgba(107,115,98,0.16)" stroke="#D6A573" stroke-width="1" stroke-dasharray="4 3"/>
        <circle cx="64" cy="118" r="18" stroke="#D6A573" stroke-width="1"/>
        <rect x="142" y="114" width="68" height="38" stroke="#D6A573" stroke-width="1.2"/>
        <path d="M126 86 Q165 44 236 44" stroke="#EFE7D8" stroke-width="1.4"/>
        <path d="M126 98 Q165 60 236 60" stroke="#EFE7D8" stroke-width="1"/>
        <rect x="242" y="88" width="38" height="106" stroke="#D6A573" stroke-width="1.1"/>
        <text x="65" y="176" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">COURTYARD</text>
        <text x="176" y="172" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">DINING · VOID</text>
        <text x="261" y="144" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">KITCHEN</text>
      </svg>
    `,
  },
  {
    id: 'kanso-atelier',
    code: 'CG-03',
    category: 'commercial',
    spanClass: 'project-card--span-5',
    img1200: 'assets/images/project-atelier-1200.webp',
    img768: 'assets/images/project-atelier-768.webp',
    categoryLabel: { vi: 'Thương mại', en: 'Commercial' },
    title: { vi: 'Kanso Tea & Gallery', en: 'Kanso Tea & Gallery' },
    location: { vi: 'Quận 1, TP.HCM', en: 'District 1, HCMC' },
    area: '120 m²',
    year: '2026',
    scope: { vi: 'Thiết kế & Thi công không gian trải nghiệm', en: 'Flagship Experience Design & Build' },
    materials: {
      vi: 'Đá Travertine nguyên khối bo cong, Trần nan gỗ Sồi, Gốm thủ công & Đá mài',
      en: 'Curved Monolithic Travertine, Slatted Oak Ceiling, Artisanal Ceramic & Limestone',
    },
    summary: {
      vi: 'Không gian trà thất kết hợp phòng trưng bày gốm thủ công, lấy quầy đá travertine nguyên khối bo cạnh mềm mại và hệ trần nan gỗ tiêu âm làm trung tâm đón ánh nắng sớm.',
      en: 'A serene tea lounge and ceramic gallery centered around a soft-radius monolithic travertine bar beneath an acoustic slatted oak ceiling washed in morning light.',
    },
    floorplanSvg: `
      <svg viewBox="0 0 320 240" class="floorplan-card__svg" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        <rect x="26" y="24" width="268" height="192" stroke="#EFE7D8" stroke-width="1.5"/>
        <rect x="64" y="64" width="46" height="114" rx="14" stroke="#D6A573" stroke-width="1.4"/>
        <rect x="164" y="54" width="110" height="24" stroke="#EFE7D8" stroke-width="1"/>
        <rect x="184" y="118" width="76" height="44" stroke="#D6A573" stroke-width="1.1"/>
        <line x1="176" y1="108" x2="268" y2="108" stroke="#D6A573" stroke-width="1" stroke-dasharray="3 3"/>
        <line x1="176" y1="172" x2="268" y2="172" stroke="#D6A573" stroke-width="1" stroke-dasharray="3 3"/>
        <text x="87" y="198" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">TEA BAR</text>
        <text x="222" y="144" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">LOUNGE</text>
      </svg>
    `,
  },
  {
    id: 'an-nhien-residence',
    code: 'CG-04',
    category: 'residence',
    spanClass: 'project-card--span-7 project-card--wide',
    img1200: 'assets/images/showcase-bedroom-1440.webp',
    img768: 'assets/images/showcase-bedroom-768.webp',
    categoryLabel: { vi: 'Nhà phố', en: 'Townhouse' },
    title: { vi: 'An Nhiên Townhouse', en: 'An Nhien Townhouse' },
    location: { vi: 'Phú Mỹ Hưng, TP.HCM', en: 'Phu My Hung, HCMC' },
    area: '165 m²',
    year: '2025',
    scope: { vi: 'Thiết kế & Thi công nội thất trọn gói', en: 'Turnkey Interior Design & Build' },
    materials: {
      vi: 'Sồi trắng lau dầu tự nhiên, Sơn hiệu ứng Limewash, Thảm len dệt tay, Rèm Linen',
      en: 'Natural Oiled White Oak, Mineral Limewash, Hand-Woven Wool Rug, Raw Linen',
    },
    summary: {
      vi: 'Giải bài toán nhà phố ống bằng giải pháp nội thất thấp sàn kiểu Nhật giúp tăng cảm giác chiều cao trần, giấu toàn bộ hệ kỹ thuật sau vách lam gỗ sồi và khe sáng hắt êm dịu.',
      en: 'Solves narrow urban townhouse proportions through low-slung Japanese platform joinery that amplifies ceiling height while hiding utilities behind fluted oak and soft cove illumination.',
    },
    floorplanSvg: `
      <svg viewBox="0 0 320 240" class="floorplan-card__svg" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        <rect x="44" y="20" width="232" height="200" stroke="#EFE7D8" stroke-width="1.5"/>
        <line x1="44" y1="132" x2="276" y2="132" stroke="#EFE7D8" stroke-width="1.2"/>
        <rect x="108" y="42" width="104" height="68" stroke="#D6A573" stroke-width="1.3"/>
        <rect x="76" y="42" width="24" height="24" stroke="#D6A573" stroke-width="1"/>
        <rect x="220" y="42" width="24" height="24" stroke="#D6A573" stroke-width="1"/>
        <rect x="64" y="152" width="90" height="48" stroke="#D6A573" stroke-width="1"/>
        <rect x="174" y="152" width="82" height="48" stroke="#EFE7D8" stroke-width="1"/>
        <text x="160" y="80" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">MASTER BED</text>
        <text x="109" y="180" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">WALK-IN</text>
        <text x="215" y="180" fill="#B8B0A4" font-family="IBM Plex Mono, monospace" font-size="8" text-anchor="middle">BATH</text>
      </svg>
    `,
  },
];

export const CRAFT_MATERIALS = [
  {
    id: 'oak',
    code: 'MAT-01',
    badge: { vi: 'FSC · E0', en: 'FSC · E0' },
    name: { vi: 'Gỗ Sồi trắng tự nhiên', en: 'Natural White Oak' },
    spec: {
      vi: 'Sấy chuẩn độ ẩm 8–12% chống cong vênh khí hậu nhiệt đới, hoàn thiện dầu thực vật mờ giữ nguyên vân gỗ chạm tay chân thực.',
      en: 'Kiln-dried to 8–12% moisture for tropical stability, finished in matte botanical oil that preserves the natural open grain.',
    },
  },
  {
    id: 'travertine',
    code: 'MAT-02',
    badge: { vi: 'ITALIA HONED', en: 'ITALIAN HONED' },
    name: { vi: 'Đá Travertine mài mờ', en: 'Honed Italian Travertine' },
    spec: {
      vi: 'Đá trầm tích tự nhiên cắt ngang thớ, xử lý phủ chống thấm nano không bóng giúp bề mặt đảo bếp và bàn trà luôn dịu mắt dưới nắng.',
      en: 'Cross-cut natural limestone sealed with breathable matte nano-protection for glare-free durability across islands and plinths.',
    },
  },
  {
    id: 'linen',
    code: 'MAT-03',
    badge: { vi: 'OEKO-TEX', en: 'OEKO-TEX' },
    name: { vi: 'Vải Linen & Len dệt thô', en: 'Raw Belgian Linen & Wool' },
    spec: {
      vi: 'Sợi lanh tự nhiên thoáng khí, lọc ánh sáng gắt thành lớp nắng mềm mại; toàn bộ vỏ đệm sofa tháo giặt và thay mới dễ dàng.',
      en: 'Breathable flax weaves that diffuse harsh daylight into a soft glow; tailored slipcovers engineered for effortless upkeep.',
    },
  },
  {
    id: 'limewash',
    code: 'MAT-04',
    badge: { vi: '0% VOC', en: 'ZERO VOC' },
    name: { vi: 'Sơn vữa khoáng Limewash', en: 'Mineral Limewash Plaster' },
    spec: {
      vi: 'Thi công thủ công nhiều lớp bay cho hiệu ứng loang mây nhẹ nhàng, không mùi độc hại, điều hòa độ ẩm tường và kháng nấm mốc.',
      en: 'Hand-troweled mineral layers creating nuanced tonal depth with zero VOC emissions and natural breathability.',
    },
  },
];

export const TESTIMONIALS = [
  {
    quote: {
      vi: '“Điều khiến gia đình tôi ấn tượng nhất ở Châu Giang là lúc nhận nhà gần như giống hệt bản vẽ 3D đến từng khe đèn hắt và đường ghép đá. Tiến độ chốt từ đầu không lệch một ngày.”',
      en: '“What struck us most was walking in on handover day and seeing every lighting cove and travertine seam match the blueprint to the millimeter — delivered without a single day of delay.”',
    },
    author: { vi: 'Anh Hoàng Minh & Chị Lan Phương', en: 'Mr. Hoang Minh & Ms. Lan Phuong' },
    project: { vi: 'The Horizon Penthouse · 215 m² · Hà Nội', en: 'The Horizon Penthouse · 215 m² · Hanoi' },
  },
  {
    quote: {
      vi: '“Chúng tôi bận công việc nên cần một đơn vị làm trọn gói từ bản vẽ đến xưởng mộc. Nhờ có hộp mẫu vật liệu thật và bảng dự toán tách bạch ngay từ đầu, toàn bộ quá trình cực kỳ nhẹ nhàng.”',
      en: '“With demanding schedules, we needed one accountable partner from concept to woodshop. Their physical material box and transparent BOQ made the entire villa build effortless.”',
    },
    author: { vi: 'Chị Thảo Vy', en: 'Ms. Thao Vy' },
    project: { vi: 'Lumina Courtyard Villa · 380 m² · Thảo Điền', en: 'Lumina Courtyard Villa · 380 m² · Thao Dien' },
  },
  {
    quote: {
      vi: '“Không gian trà thất Kanso giữ được cảm giác tĩnh lặng đúng như tinh thần thương hiệu chúng tôi theo đuổi. Rất nhiều vị khách bước vào đều hỏi đơn vị nào thiết kế và thi công.”',
      en: '“Kanso holds the exact sense of quiet stillness our brand stands for. Nearly every guest who steps through the door asks who designed and crafted the space.”',
    },
    author: { vi: 'Anh Nhật Quang — Founder Kanso Tea', en: 'Mr. Nhat Quang — Founder, Kanso Tea' },
    project: { vi: 'Kanso Tea & Gallery · 120 m² · Quận 1', en: 'Kanso Tea & Gallery · 120 m² · District 1' },
  },
];
