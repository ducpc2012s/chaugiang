# Nội Thất Châu Giang — Interior Design & Build Landing Page

Landing website song ngữ **Việt / Anh** cho thương hiệu thiết kế & thi công nội thất trọn gói **Nội Thất Châu Giang** (`Châu Giang Interior Atelier`), theo phong cách thẩm mỹ **Warm Minimalist / Japandi & Organic Modern**.

## Điểm nổi bật kỹ thuật

- **Siêu nhẹ, không framework**: Thuần HTML5 ngữ nghĩa + Vanilla CSS + Vanilla ES Modules (`0` phụ thuộc ngoài).
- **Trình diễn trọng tâm Before/After Blueprint ↔ Thực tế (60fps)**:
  - Kết hợp ảnh hoàn thiện tối ưu **WebP** đa kích thước (`1440w` / `768w`) với bản vẽ nét kiến trúc CAD khớp pixel 100% và lớp **Inline Vector SVG** chú thích kích thước/vật liệu tự động đổi ngôn ngữ `VI ↔ EN`.
  - Hỗ trợ kéo mượt bằng chuột (`Pointer Events`), cảm ứng di động, phím mũi tên (`←` `→`, chuẩn ARIA `role="slider"`), nút preset (`15% / 50% / 85%`) và chuyển đổi 3 không gian (Phòng khách Penthouse, Bếp Biệt thự, Phòng ngủ Master).
- **Hệ thống đồ họa SVG tinh giản**:
  - Logo monogram kiến trúc vector & khung thước định vị Hero.
  - 4 minh họa quy trình Design & Build tự vẽ nét theo thao tác cuộn trang (`stroke-dashoffset` + `prefers-reduced-motion`).
  - Khung định vị mẫu vật liệu tương tác trên bảng flatlay (`#craft`).
  - Mặt bằng bố trí công năng bằng Inline SVG trong Modal chi tiết từng dự án.
- **Công cụ Ước tính Dự toán Sơ bộ & Đặt lịch Tư vấn**: Tính toán tức thì theo loại hình, diện tích (`50–400 m²`), gói dịch vụ và tự động quy đổi hiển thị `VNĐ` / `USD` theo ngôn ngữ.

## Phần mềm báo giá nội bộ

Thư mục [`baogia/`](baogia/) là phần mềm báo giá đồ gỗ công nghiệp viết bằng Rust (ứng dụng Windows: thiết kế 3D, bóc tách giá vốn, in báo giá, sơ đồ cắt ván). Xem [hướng dẫn và nơi tải](baogia/README.md). Phần này độc lập với website.

## Cấu trúc thư mục

```text
chaugiang/
├── index.html              # HTML5 ngữ nghĩa, SEO metadata, Inline SVGs
├── css/
│   ├── tokens.css          # Biến màu HSL, typography, khoảng cách, chuyển động
│   ├── base.css            # Reset, texture vữa khoáng SVG, accessibility
│   ├── components.css      # Header, Comparator, Portfolio, Modal, Estimator, Form
│   └── sections.css        # Bố cục 7 phân khu & responsive breakpoints
├── js/
│   ├── i18n.js             # Từ điển song ngữ VI/EN & cập nhật DOM/SVG tức thì
│   ├── data.js             # Dữ liệu 3 cảnh Showcase, Dự án, Vật liệu, Đánh giá
│   ├── comparator.js       # Bộ điều khiển Before/After 60fps
│   ├── animations.js       # Scroll reveal, SVG stroke-draw, đếm chỉ số
│   ├── modal.js            # Modal chi tiết dự án kèm mặt bằng SVG
│   ├── estimator.js        # Công cụ ước tính ngân sách & thời gian thi công
│   └── main.js             # Khởi tạo ứng dụng & xác thực biểu mẫu
└── assets/
    ├── images/             # Ảnh WebP đa kích thước & lớp Blueprint khớp pixel
    └── svg/favicon.svg     # Favicon vector
```

## Chạy thử cục bộ

Vì dự án dùng chuẩn **ES Modules** (`<script type="module">`), hãy mở qua static server cục bộ:

```bash
python3 -m http.server 8080
```

Sau đó truy cập `http://localhost:8080`.

## Triển khai (Deploy)

Dự án hoàn toàn tĩnh, có thể deploy trực tiếp lên **GitHub Pages**, **Cloudflare Pages**, **Vercel** hoặc **Netlify** mà không cần bước build.
