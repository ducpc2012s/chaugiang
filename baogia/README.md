# Báo giá Châu Giang

Phần mềm báo giá cho xưởng sản xuất, thi công nội thất gỗ công nghiệp. Viết bằng Rust, đóng gói thành **một file chạy duy nhất**, không cần cài thêm gì, không cần Internet.

- Báo giá cho khách theo **md / m² / cái**, in A4 hoặc lưu PDF, xuất Excel có công thức.
- Đồng thời **bóc tách giá vốn** từ cấu tạo tủ (ván, nẹp, phụ kiện, nhân công, chi phí chung) để biết từng hạng mục lãi bao nhiêu. Bản gửi khách không bao giờ chứa giá vốn.
- Từ chính báo giá đó ra luôn **danh sách vật tư, bảng cắt và sơ đồ cắt ván**.

## Chạy phần mềm

**Windows:** chép `baogia.exe` vào một thư mục riêng (ví dụ `D:\BaoGia`), bấm đúp. Trình duyệt tự mở. Giữ cửa sổ đen mở trong lúc làm việc. Dữ liệu nằm trong thư mục `du-lieu` ngay cạnh file chạy.

**Tự biên dịch** (cần [Rust](https://rustup.rs) và một trình biên dịch C):

```bash
cd baogia
cargo run --release                                   # chạy ngay
cargo build --release --target x86_64-pc-windows-gnu  # tạo .exe từ Linux (cần mingw-w64)
```

Tuỳ chọn: `--du-lieu <thư mục>`, `--cong <số>`, `--khong-mo`.

## Làm quen trong 10 phút

1. **Cài đặt**: điền thông tin công ty, tài khoản, điều khoản, các đợt thanh toán.
2. **Bảng giá**: thay giá mẫu bằng giá nhập thực tế (Ván, Nẹp, Phụ kiện), rồi chỉnh **Định mức & lợi nhuận** (công xưởng, công lắp, chi phí chung, % lợi nhuận). Tab “Đơn giá bán” cho thấy ngay giá nên bán và mức lãi từng sản phẩm.
3. **Lập báo giá mới**: nhập khách, chọn “+ Thêm hạng mục”, gõ Dài / Sâu / Cao. Mọi thay đổi tự lưu.
4. **Chi tiết** ở mỗi dòng: đổi loại ván, số khoang, ngăn kéo, phụ kiện; giá vốn tính lại ngay.
5. **Xem & in PDF** để gửi khách. Chuyển trạng thái “Đã gửi khách” để khoá báo giá; khách muốn sửa thì bấm **Bản điều chỉnh** (R2, R3…), bản cũ vẫn còn nguyên.

Mẹo:

- Gõ tiền kiểu nào cũng được: `1.200.000`, `1200000`, `1,2tr`, `850k`. Giảm giá gõ `5%` hoặc số tiền.
- `Enter` sang ô kế tiếp.
- Ngồi cạnh khách: bấm **Ẩn / hiện giá vốn**.
- Tủ đã chỉnh ưng ý: ⋯ → **Lưu thành sản phẩm mẫu**.

## Công thức

**Khối lượng** (làm tròn 2 số lẻ, sau khi nhân số lượng):

| Đơn vị | Cách tính |
|---|---|
| md | Dài × SL |
| m² (dài × cao) | Dài × Cao × SL: tủ áo, vách, kệ |
| m² (dài × sâu) | Dài × Sâu × SL: mặt bàn, mặt đá |
| cái, bộ, gói | SL |

Có thể đặt khối lượng tối thiểu mỗi chiếc (ví dụ tủ 0,7 md vẫn tính 1 md).

**Bóc tách thùng tủ.** Mỗi khoang là một thùng riêng; tự chia khoang ≤ 900 mm; tủ cao quá 2400 tự tách thùng kịch trần.

| Chi tiết | Kích thước |
|---|---|
| Hồi (2) | cao thùng × (sâu − dày cánh − dày hậu) |
| Đáy, nóc, đợt | (rộng khoang − 2 × dày ván) × sâu hồi; đợt lùi 20 mm |
| Hậu | cao thùng × rộng khoang (hậu ốp) |
| Cánh, mặt ngăn kéo | trừ khe hở 3 mm, dán cạnh 4 mặt |
| Bản lề mỗi cánh | ≤ 900: 2 · ≤ 1600: 3 · ≤ 2000: 4 · ≤ 2400: 5 · hơn: 6 |

**Giá thành** = (ván + nẹp + phụ kiện + vật tư phụ + công xưởng + công dán cạnh + công lắp) × (1 + % chi phí chung)

- Tiền ván = diện tích tinh × (1 + % hao hụt) ÷ diện tích tấm × giá tấm.

**Giá bán** từ giá thành, làm tròn lên nghìn đồng, theo một trong hai cách (chọn trong định mức):

- *% trên giá bán* (mặc định): giá thành ÷ (1 − %). Đặt 25% nghĩa là bán 100 lãi 25.
- *% trên giá thành*: giá thành × (1 + %). Đặt 25% nghĩa là bán 125 lãi 25, tức chỉ 20% doanh thu.

**Tổng cộng** = cộng hạng mục − giảm giá + VAT trên phần sau giảm giá. Đợt thanh toán cuối nhận phần lẻ do làm tròn để tổng các đợt luôn khớp.

### Vì sao tin được con số

- Tiền là số nguyên đồng, tỷ lệ là số thập phân chính xác; không dùng số thực dấu phẩy động khi tính.
- Số in ra chính là số dùng để tính tiếp, nên khách bấm máy tính sẽ ra đúng.
- Thiếu dữ liệu thì phần mềm báo thiếu: hạng mục chưa có giá vốn thì không kết luận lãi, thiếu ván thì không đưa giá vốn.
- Báo giá giữ bản chụp giá vật tư lúc lập. Sửa bảng giá không làm đổi báo giá cũ cho đến khi bấm **Cập nhật giá vốn**.
- Bộ kiểm thử (`cargo test`) có một tủ tính tay từng chi tiết, từng đồng, và 2.000 báo giá ngẫu nhiên kiểm tra mọi con số cộng nhân khớp nhau.

## VAT 8% và mốc 31/12/2026

Mức giảm 10% → 8% theo Nghị quyết 204/2025/QH15 và Nghị định 174/2025/NĐ-CP hết hiệu lực sau **31/12/2026**. Phần mềm tự dùng 10% cho báo giá đề ngày từ 01/01/2027, cảnh báo khi báo giá 8% còn hiệu lực vắt qua mốc này, và in kèm ghi chú cho khách. Nếu được gia hạn, đổi ngày trong **Cài đặt**. Hàng hoá cụ thể có thuộc diện giảm hay không cần kế toán xác nhận.

## Nguồn của giá mẫu

Giá có sẵn chỉ để chạy thử, **phải thay trước khi báo giá thật**.

| Nhóm | Cơ sở |
|---|---|
| MDF chống ẩm 17mm phủ Melamine, nẹp PVC, bản lề Blum, ray bi Häfele, ray âm Blum | Giá niêm yết công khai tìm được tháng 12/2026 ([Gỗ Hiếu Hương](https://gohieuhuong.vn/san-pham/mdf-chong-am-thai-lan-vanachai/), [Ba Thanh](https://www.bathanhtaybac.com/san-pham/lmr-mmr-hmr), [Mô Đun](https://modun.com.vn/chi-pvc-dan-go-cong-nghiep.html), [Hafele VN](https://hafelevn.com/bang-gia-blum), [Tủ bếp Á Châu](https://tubepachau.com/ban-le-ray-truot-tu-hafele)) |
| Laminate, Acrylic, Plywood, kính, phụ kiện khác, thuê ngoài | Ước lượng |
| Nhân công, chi phí chung, hao hụt, lợi nhuận | Ước lượng; không tìm được nguồn công khai đáng tin, xưởng cần lấy từ số liệu của mình |

## Dùng chung nhiều máy

**Cài đặt → Dùng chung trong mạng nội bộ**: đặt mật khẩu, mở lại phần mềm, rồi mở địa chỉ được hiển thị từ máy hoặc điện thoại cùng Wi-Fi. Mỗi thay đổi được ghi theo từng ô nên hai người sửa hai ô khác nhau không đè lên nhau. Kết nối nội bộ không mã hoá: chỉ bật trong mạng tin cậy và không mở cổng ra Internet. Ai có mật khẩu đều xem được giá vốn.

## Giới hạn hiện tại

- Bóc tách dựng sẵn cho thùng tủ và tấm phẳng. Bàn, giường, chi tiết cong, cánh lùa khai báo từng chi tiết trong “Chi tiết ván”.
- Sơ đồ cắt dùng đường cắt suốt và là lời giải tốt, không phải lời giải tối ưu tuyệt đối; chưa xuất file cho máy CNC.
- Giá vốn tính theo % hao hụt. Công trình nhỏ mua chẵn tấm có thể tốn hơn; trang **Vật tư & cắt ván** hiện rõ khoản chênh này.

## Mã nguồn

```text
src/
├── money.rs       đọc/định dạng số, đọc số tiền bằng chữ
├── model.rs       cấu trúc dữ liệu
├── calc.rs        bóc tách, giá vốn, đơn giá, tổng hợp
├── nesting.rs     xếp chi tiết lên tấm
├── production.rs  dự trù vật tư cho cả công trình
├── edit.rs        kiểm tra và ghi từng thao tác sửa
├── seed.rs        dữ liệu mẫu
├── store.rs       SQLite, sao lưu, phục hồi
├── xlsx.rs        xuất Excel
└── web/           các trang giao diện (HTML dựng bằng Rust)
static/            CSS và một lớp JavaScript mỏng, không chứa phép tính
tests/             kiểm thử số học và kiểm thử qua HTTP
```
