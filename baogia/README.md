# Báo giá Châu Giang

Phần mềm báo giá cho xưởng sản xuất, thi công nội thất gỗ công nghiệp. Viết bằng Rust, là **ứng dụng Windows có cửa sổ riêng**, cài bằng một file MSI, làm việc không cần Internet và tự cập nhật khi có bản mới.

- **Thiết kế 3D**: dựng lại căn nhà từ số đo khảo sát, kéo thả nội thất, ra khối lượng vật tư và báo giá từ chính bản vẽ.
- Báo giá cho khách theo **md / m² / cái**, in A4 hoặc lưu PDF, xuất Excel có công thức.
- Đồng thời **bóc tách giá vốn** từ cấu tạo tủ (ván, nẹp, phụ kiện, nhân công, chi phí chung) để biết từng hạng mục lãi bao nhiêu. Bản gửi khách không bao giờ chứa giá vốn.
- Từ chính báo giá đó ra luôn **danh sách vật tư, bảng cắt, sơ đồ cắt ván** và **bản vẽ sản xuất** có lỗ khoan từng tấm, hình lắp ráp, tem QR.

## Cài đặt

1. Tải **[BaoGiaChauGiang.msi](https://github.com/ducpc2012s/chaugiang/releases/latest/download/BaoGiaChauGiang.msi)** (Windows 10 hoặc 11, 64-bit). Đường dẫn này luôn trỏ tới bản mới nhất, gửi cho máy khác dùng được ngay.
2. Bấm đúp. Không cần quyền quản trị. Cài xong phần mềm tự mở, có lối tắt ở màn hình chính và menu Start.

Bộ cài chưa có chữ ký số nên Windows có thể hiện “Windows protected your PC”: bấm **More info → Run anyway**. Phần mềm dùng Microsoft Edge WebView2 để hiển thị; Windows 11 và phần lớn Windows 10 đã có sẵn, máy thiếu thì phần mềm hỏi rồi tự tải từ Microsoft.

**Cập nhật:** phần mềm tự hỏi GitHub khi mở và mỗi 6 giờ. Có bản mới thì góc trên hiện “Có bản mới…”; vào **Cài đặt → Phiên bản & cập nhật → Cập nhật ngay**. Phần mềm tải bộ cài, đối chiếu mã SHA-256, sao lưu dữ liệu, đóng, cài rồi tự mở lại. Có thể tắt tự kiểm tra ở cùng chỗ đó.

**Dữ liệu** nằm ở `%LOCALAPPDATA%\BaoGiaChauGiang\du-lieu`, tách khỏi nơi cài; cập nhật hay gỡ phần mềm đều không đụng tới. Lỗi được ghi ở `nhat-ky.txt` trong thư mục đó.

**Chuyển từ bản chép tay** (`baogia.exe` cạnh thư mục `du-lieu`): mở bản cũ, **Cài đặt → Tải bản sao lưu**; cài bản MSI rồi **Cài đặt → Phục hồi từ tệp…**. Bản chép tay vẫn chạy được, dùng tiếp thư mục `du-lieu` cạnh nó, nhưng không tự cài bản mới.

## Phát hành bản mới (cho người giữ mã nguồn)

Đẩy một tag dạng `v1.2.3`, hoặc trên GitHub vào **Releases → Draft a new release → Choose a tag**, gõ tag mới rồi **Publish release**:

```bash
git tag v1.0.1
git push origin v1.0.1
```

GitHub Actions ([bo-cai.yml](../.github/workflows/bo-cai.yml)) chạy các phép thử, dựng MSI, cài thử trên Windows thật, thử tự cập nhật từ bản cũ lên bản này rồi mới đính bộ cài vào bản phát hành. Một bước hỏng thì không phát hành. Mất khoảng 10 phút.

- Số phiên bản lấy từ tag, không phải sửa trong mã. Tag sau phải lớn hơn tag trước thì các máy mới thấy.
- Ghi chú tự viết trong bản phát hành sẽ hiện trong phần mềm; để trống thì lấy tên các thay đổi từ lần phát hành trước.
- Kho mã phải để công khai: chuyển sang riêng tư thì máy khách không tải được bản mới.
- Đẩy mã thường cũng dựng và thử như trên, bộ cài nằm ở mục Artifacts của lần chạy, không phát hành.

## Tự biên dịch

Trên Windows cần [Rust](https://rustup.rs), Visual Studio Build Tools (C++) và WiX 5:

```powershell
cd baogia
cargo run --release                       # chạy ngay trong cửa sổ
dotnet tool install --global wix --version 5.0.2
cai-dat/dung.ps1 -Version 1.0.1           # ra phat-hanh/BaoGiaChauGiang.msi
```

Trên Linux, macOS phần mềm chạy phần máy chủ và mở bằng trình duyệt, chỉ để phát triển. Tuỳ chọn: `--du-lieu <thư mục>`, `--cong <số>`, `--khong-mo` (chỉ chạy máy chủ, không mở cửa sổ).

## Làm quen trong 10 phút

1. **Cài đặt**: điền thông tin công ty, tài khoản, điều khoản, các đợt thanh toán.
2. **Bảng giá** đi theo ba bước: **Giá vốn** (thay giá mẫu bằng giá nhập ván, nẹp, phụ kiện, công của xưởng) → **+ Lợi nhuận** (mức lãi muốn có) → **= Giá báo** (giá khách trả cho từng sản phẩm, đặt cạnh giá vốn và phần lãi).
3. **Lập báo giá mới**: nhập khách, chọn “+ Thêm hạng mục”, gõ Dài / Sâu / Cao. Mọi thay đổi tự lưu.
4. **Chi tiết** ở mỗi dòng: đổi loại ván, số khoang, ngăn kéo, phụ kiện; giá vốn tính lại ngay.
5. **Xem & in PDF** để gửi khách. Chuyển trạng thái “Đã gửi khách” để khoá báo giá; khách muốn sửa thì bấm **Bản điều chỉnh** (R2, R3…), bản cũ vẫn còn nguyên.

Mẹo:

- Gõ tiền kiểu nào cũng được: `1.200.000`, `1200000`, `1,2tr`, `850k`. Giảm giá gõ `5%` hoặc số tiền.
- `Enter` sang ô kế tiếp.
- Ô **Giá báo** gõ số là giá cố định; để trống thì phần mềm tự tính từ giá vốn và lợi nhuận (có chữ “tự tính”). Bảng giá và báo giá đều như vậy.
- Trong cả phần mềm, chữ xanh là **giá vốn** (xưởng bỏ ra), chữ nâu là **giá báo** (khách trả).
- Ngồi cạnh khách: bấm **Ẩn giá vốn**.
- Tủ đã chỉnh ưng ý: ⋯ → **Lưu thành sản phẩm mẫu**.

## Thiết kế 3D từ số đo khảo sát

Vào tab **Thiết kế 3D → Mở căn hộ mẫu** để xem thử, hoặc **+ Thiết kế mới** để làm công trình thật.

**Bố cục.** Màn hình để trống tối đa cho bản vẽ. Thanh trên có bốn kiểu xem: **Mặt bằng**, **Cả hai**, **3D**, **Mặt đứng**. Dải bên trái mở thư viện (Phòng & cửa, Tủ, đồ gỗ, Đồ trang trí); bấm lại lần nữa thì đóng. Bấm vào **số tiền** ở thanh trên để mở **bảng thông số**: chưa chọn gì thì là khối lượng và giá từng phòng, đang chọn món nào thì là thông số món đó. Bấm đúp vào một món cũng mở bảng này. Nút ⋯ có Vật tư & cắt ván, In bản vẽ, In mặt đứng và các việc khác.

### Chuột phải vào thứ cần chỉnh

Bấm chuột phải lên mặt bằng, mặt đứng hoặc hình 3D, menu hiện đúng cấu hình của thứ nằm dưới con trỏ. Chọn trong menu là bản vẽ đổi ngay, menu vẫn mở để chỉnh tiếp; bấm ra ngoài hoặc `Esc` để đóng.

| Chuột phải vào | Chỉnh được |
|---|---|
| Cửa | Loại cửa, hướng mở, số cánh, rộng × cao × cách sàn, cỡ hay dùng, màu cánh, vị trí trên tường, nhân bản, đưa ra giữa tường |
| Tủ, đồ gỗ | Kiểu cánh, tay nắm (của đúng cánh vừa bấm hoặc cả bộ), khoét lỗ và bo góc tấm ván, bo đầu tủ, bộ phong cách, mẫu của đúng khoang vừa bấm, kích thước, màu, đổi sang mẫu khác cùng loại, góc giao, kéo kín tường, xoay, nhân bản, nhìn gần, xem mặt đứng chi tiết |
| Đồ trang trí | Kích thước, màu, xoay, đổi mẫu |
| Tường | Thêm cửa ngay chỗ bấm, dài, dày, cao, khoảng thông thủy, uốn cong, thêm góc, màu tường, xem mặt đứng của tường |
| Sàn phòng | Tên, cao trần, trần giật cấp, sàn, màu tường, thêm đồ vào chỗ vừa bấm, xem mặt đứng các tường |
| Chỗ trống | Vẽ tường, vẽ phòng, bật tắt số đo, bắt điểm, giữ góc, mở cánh, vừa màn hình, khối lượng và giá |
| Khi đang vẽ tường, đặt đồ | Lùi một điểm, đổi thẳng / cong, kết thúc; huỷ món đang đặt |

Trên máy tính bảng, điện thoại: **giữ ngón tay** nửa giây. Bằng bàn phím: chọn món rồi `Shift+F10`. Ở trang soạn báo giá, chuột phải vào một hạng mục hoặc tên phòng cũng mở menu của dòng đó. Xoay và dời khung nhìn 3D bằng cách giữ rồi kéo chuột như trước.

Số cánh và màu cánh cửa chỉ để vẽ và xem 3D, không tính vào báo giá.

### Mặt đứng và mặt cắt

Bấm **Mặt đứng** ở thanh trên. Hình được chiếu từ chính các tấm ván của mô hình 3D, nên luôn khớp với bản vẽ và bảng cắt; sửa ở đâu thì mặt đứng đổi theo.

- **Theo tường**: chọn phòng, chọn tường (hoặc bấm vào cạnh phòng trên hình nhỏ). Có đủ tủ, cửa, thiết bị áp vào tường và chuỗi kích thước ngang, dọc. Vách tự do xem được cả hai mặt. Nút **Đồ rời** hiện thêm bàn ghế đứng giữa phòng.
- **Chi tiết từng món**: tủ có bốn hình cùng tỉ lệ là mặt đứng, mặt đứng bỏ cánh (ghi lọt lòng rộng × cao từng ngăn), mặt cắt A–A dọc qua một khoang và mặt cắt B–B nhìn từ trên, kèm ván, màu, phụ kiện. Bấm khoang khác để dời vết cắt A–A tới đó. Tủ góc liền khối có mặt đứng hai cạnh, chưa có mặt cắt. Giường, bàn có hình trước, bên, trên.
- Bấm để chọn, **bấm đúp vào tủ** để xem chi tiết, chuột phải để chỉnh ngay trên hình. Nút + và −, hoặc `Ctrl` + lăn chuột, để phóng to thu nhỏ.
- Nét đứt trên cánh chụm về phía **tay nắm**; bản lề ở phía đối diện.
- Nút **In** in ra A4 ngang, đúng tỉ lệ chẵn (1:20, 1:25, 1:30…) ghi trên từng tờ: món hoặc tường đang xem, cả phòng, hoặc trọn bộ công trình (tủ giống hệt nhau gộp một tờ). Khi in, chọn cỡ giấy A4 và **tỉ lệ 100%** thì đo thước trên giấy mới đúng.

### Các bước

**1. Dựng phòng.** Mọi số đo là kích thước **lọt lòng**, đúng như kéo thước tại hiện trường. Gõ `3650`, `3.650`, `3,65m` hay `365cm` đều được.

| Cách | Dùng khi |
|---|---|
| Nhập Ngang × Dọc × Cao | Phòng chữ nhật hoặc chữ L |
| Đo vòng quanh phòng | Có sổ khảo sát: gõ dài từng tường rồi bấm mũi tên chỉ hướng. Lệch nhỏ (1% chu vi, tối đa 150 mm) được chia đều; lệch lớn thì báo hở bao nhiêu để đo lại |
| Kéo khung, Vẽ từng góc | Phác nhanh, sau đó bấm vào số đo của tường để gõ số đúng |
| Vẽ tường tự do | Vách ngăn, tường lửng, đoạn tường lẻ: bấm từng điểm, **không cần khép kín**, dừng lúc nào cũng được. Bấm lại điểm đầu thì vòng tường tự thành phòng |
| Vẽ tường cong | Bấm hai đầu tường, rê chuột để uốn rồi bấm lần ba, hoặc gõ bán kính rồi `Enter`. Khi đang vẽ có thể đổi qua lại **Thẳng / Cong**, nên một vòng tường có thể gồm cả hai |

Khi vẽ, điểm **tự bắt** vào góc (ô vuông), trung điểm (tam giác), giao điểm hoặc chỗ chạm tường (dấu chéo), cạnh tường (vòng tròn), và canh thẳng hàng với các góc khác. Tắt, bật bằng nút nam châm hoặc `F3`; giữ `Shift` để đi tự do. Muốn đúng số đo thì gõ chiều dài ngay khi đang vẽ, rồi `Enter` hoặc bấm về hướng muốn đi.

**Dời tường mà hình không méo.** Bấm chọn bức tường rồi kéo thân tường: tường chỉ tịnh tiến song song, các tường nối vào tự dài ra hoặc ngắn lại và giữ nguyên hướng, dù tay rung. Tường ngăn hai phòng đi cùng cả hai phòng; tủ áp lưng vào tường đi theo tường. Phím mũi tên nhích 10 mm, `Shift` 100 mm, `Alt` 1 mm. Kéo chấm tròn ở góc cũng giữ nguyên các góc; muốn tường xiên thì tắt nút **Giữ góc** ở góc trên mặt bằng hoặc giữ `Alt` khi kéo.

**Số đo thông thủy (DIM).** Mỗi vách tự do và bức tường đang chọn luôn có số đo màu xanh từ mặt tường tới mặt tường đối diện ở cả hai phía, kể cả khi đang kéo. Bấm vào số, gõ kích thước cần có: bức tường tô cam tự dời tới đúng vị trí. Số màu nâu là chiều dài tường, cũng bấm để sửa được.

**Bề dày tường.** Bấm chọn tường rồi bấm nhãn cam **Dày …** trên bản vẽ, hoặc chọn 70, 100, 110, 150, 200, 220 trong menu chuột phải. Mỗi tường của phòng có thể dày khác nhau. Với tường phòng, mặt trong của phòng đang chọn đứng yên, bề dày nở về phía bên kia; với vách tự do, bề dày nở đều hai bên.

**Uốn cong tường có sẵn**: chọn tường → **Uốn cong tường này**, rồi kéo chấm giữa cung hoặc gõ bán kính, độ vồng. Diện tích sàn, trần, sơn, len chân tường tính theo cung thật. Tường đang có cửa thì phải bỏ cửa trước khi uốn.

**Phòng trong phòng** (nhà vệ sinh, kho, phòng thay đồ): kéo khung ngay bên trong phòng lớn. Diện tích phòng lớn tự trừ phòng con và bề dày tường của nó; dời phòng lớn thì mọi thứ bên trong đi theo. Tường tự do cũng trừ chân tường khỏi sàn, cộng hai mặt vào sơn và len chân tường, và nhận được cửa.

**Trần giật cấp**: chọn phòng → **Trần phẳng → Giật cấp**, nhập phần hạ xuống, bề rộng viền, có hay không đèn LED hắt. Cao trần của phòng là tới mặt trần trên.

Kéo tên phòng để ghép các phòng; chúng tự khít nhau đúng một bề dày tường. Sàn và trần có sẵn theo phòng. Cửa đặt ở một phòng cũng là cửa của phòng bên kia tường.

**2. Đặt đồ.** Kéo thẻ từ thư viện vào mặt bằng hoặc vào hình 3D (trên điện thoại: chạm thẻ rồi chạm chỗ đặt). Tủ tự áp lưng vào tường và khít vào nhau. Giữ `Shift` để đặt tự do. Bấm vào một món để:

- kéo chấm tròn hoặc gõ số để đổi kích thước; gõ khoảng cách tới tường trái, phải; **Kéo kín tường** để lấp hết khoảng trống;
- chỉnh từng khoang trên mặt đứng, đổi màu, loại ván, phụ kiện, thêm mặt đá.

Phím tắt: `R` xoay, `Ctrl+D` nhân bản, `Delete` xoá, `Ctrl+Z` hoàn tác, mũi tên dịch 10 mm.

**3. Kiểm tra.** Bảng thông số nhắc các chỗ tủ chồng nhau, chắn cửa, xuyên tường, cao hơn trần, che ổ điện hoặc đầu nước, cánh mở vướng tủ hay đồ vuông góc, cao hơn viền trần giật cấp, hai phòng đè lên nhau. Bấm **Mở cánh**, **Đi trong phòng** để cho khách xem; lưu ảnh hoặc in bản vẽ.

**4. Vật tư và báo giá.** **Vật tư & cắt ván** ra số tấm ván theo từng màu, nẹp, phụ kiện, bảng cắt và sơ đồ cắt. **Tạo báo giá** đưa mọi sản phẩm vào báo giá theo phòng.

- Sửa bản vẽ rồi bấm **Cập nhật báo giá**: chỉ những gì bản vẽ thay đổi mới được ghi sang. Dòng tự thêm, giá báo và câu chữ đã sửa tay trên báo giá được giữ nguyên. Báo giá đã khoá thì phần mềm lập bản điều chỉnh.
- Giá báo lấy từ **Bảng giá**. Sản phẩm bán theo cái mà đổi kích thước, hoặc bất kỳ sản phẩm nào đổi vật liệu, được tính lại từ giá vốn + lợi nhuận vì giá đặt cho mẫu không còn đúng.
- Mặt đá tính theo tổng chiều dài các tủ có mặt đá. Tủ góc liền khối tính hai cạnh tường trừ phần góc chung; hai dãy tủ thẳng đã ghép góc thì ô góc chỉ tính một lần, cho dãy chạy suốt.
- Sàn, len chân tường, trần, sơn tính theo diện tích thật của phòng (đã trừ cửa) khi tích chọn trong phòng. Các mục này chưa có giá mẫu, cần nhập ở **Bảng giá**.

Hình 3D của tủ dựng từ đúng danh sách tấm ván dùng để cắt, nên nhìn thấy gì thì bảng cắt có đúng tấm đó.

### Chỉnh tủ theo từng khoang (cabin)

Bấm đúp một tủ trên mặt bằng hoặc hình 3D, bảng thông số hiện **mặt đứng** của nó để kéo chia khoang. Muốn nhanh thì chuột phải thẳng vào khoang rồi chọn **Khoang**. **Phóng to** để làm việc trên hình lớn.

- Bấm một khoang trên mặt đứng, hoặc bấm thẳng vào khoang trong hình 3D (khi tủ đang được chọn), rồi chọn mẫu: một cánh, hai cánh, ngăn kéo, ngăn kéo + cánh, hở, cánh nâng, treo áo, đợt gấp đồ, lò + vi sóng.
- Kéo vạch giữa hai khoang để đổi bề rộng, kéo vạch giữa hai ô để đổi chiều cao; hoặc bấm số đo rồi gõ. Khoang có số in đậm là đã đặt cứng, các khoang còn lại tự chia đều phần còn lại khi tủ dài ra hay ngắn lại.
- Mỗi khoang chia được nhiều ô chồng lên nhau. Mỗi ô chọn riêng: cánh mở (số cánh, bên bản lề), ngăn kéo, hở, cánh nâng, ô thiết bị, mặt giả; số đợt, ngăn kéo âm, suốt treo, ván mặt riêng (ví dụ cánh kính).
- **Khoang trống** chừa chỗ cho máy rửa bát, máy giặt: không có thùng, không tính ván, mặt đá vẫn chạy qua.
- Đổi chỗ, chia đôi, thêm, xoá khoang; **Tách thành tủ rời**, **Gộp với tủ kề**; **Lưu tủ này thành mẫu** để dùng lại ở công trình khác. Thư viện có sẵn nhóm **Cabin lẻ** để ghép dãy.

Tủ chưa chỉnh khoang vẫn khai nhanh theo số lượng như trước. Tủ cánh lùa và tủ góc liền khối có cách chia riêng.

### Kiểu cánh, tay nắm, bộ phong cách

Chuột phải vào một cánh → **Kiểu cánh** hoặc **Tay nắm**. Chọn phạm vi ở đầu bảng: **Cánh này**, **Cả ô**, **Cả khoang** hay **Cả tủ**, rồi bấm hình mẫu; hình 3D, mặt đứng, bảng cắt và giá đổi theo ngay.

- **10 kiểu cánh**: phẳng, khung nổi (shaker), phào tân cổ điển, soi rãnh dọc, lam sóng, lá sách, khung kính, khung kính vòm, mây đan, dán gương.
- **13 kiểu tay nắm**: thanh, núm tròn, thanh dài, tay nắm âm (chén lắp chìm), nhôm ốp mép, rãnh nhôm gola, khoét bán nguyệt, khoét máng ở mép, vát mép, lỗ tròn móc tay, lỗ bầu dục, nhấn mở, không tay nắm.
- **Bộ phong cách**: 12 bộ (Tối giản, Bắc Âu, Japandi, Tân cổ điển, Đông Dương, Công nghiệp…) đổi kiểu cánh, tay nắm và màu trong một lần bấm.
- Kiểu phay vào mặt cánh cần ván sơn hoặc hút PVC. Đang dùng ván phủ melamine, laminate, acrylic thì có cảnh báo lộ lõi.
- Cánh quá nhỏ cho kính, mây (dưới 240 mm) tự về khung nổi và có báo.

### Khoét lỗ, cắt cung, bo góc tấm ván

Chuột phải vào tủ → **Khoét lỗ, bo góc tấm ván** (trỏ vào tấm nào thì mở đúng tấm đó). Cửa sổ hiện tấm ván nhìn thẳng, chọn nét rồi kéo tới chỗ cần hoặc gõ số.

| Nét | Dùng cho |
|---|---|
| Lỗ tròn, lỗ chữ nhật, lỗ bầu dục | Luồn dây, ổ điện, lỗ thoát khí, lỗ móc tay |
| Khoét cung ở mép | Bán nguyệt trên đợt, hõm ghế ngồi |
| Khoét máng ở mép | Rãnh tay nắm, chừa ống nước |
| Bo tròn góc, vát góc | Góc tủ hở, góc bàn |
| Cong cả cạnh | Đợt cong, mặt bàn cong |

- Vị trí đo từ đầu, giữa hoặc cuối cạnh, nên **tủ đổi kích thước thì nét khoét đi theo tấm**.
- **Chép sang tấm cùng loại** để khoét đồng loạt mọi đợt. `Delete` xoá nét, `Ctrl+Z` hoàn tác.
- Khoét trúng ốc cam, chốt hay bản lề thì bản vẽ sản xuất báo đỏ, không tự dời.
- Nẹp dán theo cả đoạn cong. Nẹp dày khó uốn vào cung nhỏ: thử với máy của xưởng trước khi nhận bán kính dưới 100 mm.

**Bo đầu tủ**: chuột phải → **Bo đầu tủ** → chọn đầu trái, đầu phải, bo tròn hay vát. Đầu tủ đang có cánh thì phần mềm thêm một khoang hở rộng tối đa 350 mm để bo. Cả đáy, nóc, đợt và len chân cong theo.

### Tủ rượu, tủ âm tường, tủ góc chéo

Thư viện có thêm 27 mẫu; mẫu nào cũng tính lại số cánh, số đợt, số ô theo kích thước đang nhập.

- **Ô rượu**: trong bảng khoang, chọn **Ô vuông từng chai**, **Ô chéo chữ X** hoặc **Giá treo ly**. Ô vuông lọt lòng khoảng 100 mm cho chai 750 ml ([đường kính chai 70–89 mm](https://wineracks.com/pages/wine-bottle-dimensions-sizes)), giá sâu tối đa 320 mm. Kéo tủ rộng ra thì số ô tự tăng.
- **Tủ âm tường**: mẫu “Tủ rượu âm tường”, “Hốc kệ trang trí âm tường”, hoặc bật **Tủ âm tường, có nẹp viền** cho tủ bất kỳ. Kéo vào tường là tủ chìm hẳn, chỉ nẹp viền nổi ra. Tường mỏng hơn tủ thì báo cần hốc sâu bao nhiêu. Phần mềm không kiểm tra kết cấu tường: đục tường chịu lực phải hỏi kỹ sư.
- **Tủ góc**: chọn mặt bằng **chữ L** hoặc **cắt chéo 45°**. Có tủ áo góc chéo, tủ bếp treo góc chéo, tủ góc kính trưng bày, kệ góc bo tròn, kệ góc vát.

### Màu và vật liệu

47 màu chia bốn nhóm: vân gỗ, màu trơn, đá và bê tông, vải và kim loại. Vân do phần mềm tự vẽ, mô phỏng gần giống để khách hình dung, **không phải mã màu của hãng**; chốt màu bằng mẫu ván thật.

### Hai dãy tủ giao nhau ở góc

Đặt hoặc kéo một tủ tới chạm tủ vuông góc với nó, phần mềm tự ghép góc:

- **Dãy chạy suốt** đi tận vào góc. Phần nằm sau dãy kia là góc khuất: không làm cánh, có tấm bịt. Sau góc khuất là nẹp bù 50 mm rồi tới khoang góc có cánh 450 mm để lấy đồ; bản lề nằm phía xa góc.
- **Dãy đâm vào** được dời hoặc cắt ngắn cho vừa mặt trước dãy kia, có nẹp bù để cánh và ngăn kéo mở không chạm tay nắm; len chân nối liền.
- Mục **góc giao** trong bảng thông số hoặc menu chuột phải cho phép đổi dãy chạy suốt, đổi bề rộng nẹp, thay bằng tủ góc chữ L liền khối, hoặc tắt tự ghép. Khoang góc quá ngắn thì có nút nới đủ chỗ.
- Tủ cao đứng cạnh dãy thấp không thể bỏ khuất cả chiều cao, nên phần mềm đề nghị cho dãy thấp chạy suốt.
- Bản vẽ cũ không tự đổi khi mở. Chọn tủ có cảnh báo “mở vướng” rồi bấm **Ghép góc**.

Chỉ ghép tự động cho góc 90°, dãy đâm vào ở đầu tủ. Đâm vào giữa thân tủ (chữ T) thì có cảnh báo, cần tự chia lại khoang.

### Tủ cánh lùa và tủ góc liền khối

**Cánh lùa**: chọn tủ → **Chia nhanh theo số lượng → Cánh lùa**, hoặc kéo mẫu “Tủ quần áo cánh lùa”.

- Rộng cánh = (lọt lòng + 40 × (số cánh − 1)) ÷ số cánh; cao cánh = lọt lòng − 40. Hai lớp cánh và khe ray chiếm 46 mm + 2 lần dày cánh, nên vách và đợt lùi vào chừng đó. Nên làm tủ sâu từ 600 mm.
- Ray tính cả trên lẫn dưới, làm tròn lên mét. Ngăn kéo âm chỉ đặt ở khoang kéo ra không vướng cánh, có hai vách đệm.
- Khe ray, độ chồng mép mỗi hãng một khác: **đối chiếu catalogue bộ ray của xưởng trước khi cắt**.

**Tủ góc**: mẫu “góc L liền khối” cho bếp dưới, bếp trên và tủ áo. Kéo tới gần góc phòng, tủ tự xoay và ôm góc. Dài và Sâu là hai cạnh áp tường; sâu thân tủ chỉnh trong **Cấu tạo tủ góc**.

- Đáy, nóc, đợt là một tấm chữ L khoét góc; phần khoét bỏ vẫn tính vào ván. Cả hai cạnh lớn hơn khổ rộng tấm thì ghép hai tấm và có nhắc.
- Hai cánh gập đôi, dùng cặp bản lề góc 165° + 135°.

## Bản vẽ sản xuất và hệ liên kết

Mở từ: trang vẽ → **⋯ → Bản vẽ sản xuất, lỗ khoan, tem**; chuột phải vào một tủ → **Bản vẽ sản xuất, lỗ khoan** (chỉ tủ đó); hoặc nút **Bản vẽ sản xuất** trong báo giá và trang Vật tư.

- **Tờ đầu mỗi tủ**: hình tách rời có đánh số, phụ kiện cho một chiếc, việc thợ phải làm tay, bảng tấm với khổ thành phẩm và **khổ cắt đã trừ nẹp**. Dãy nhiều thùng có hình cả dãy và hình từng thùng.
- **Bản khoan từng tấm**: tọa độ tính từ góc trái dưới của tấm đã dán nẹp, cạnh nẹp vẽ đậm. Lỗ nét đứt nằm ở mặt sau hoặc cạnh tấm. Bảng bên cạnh ghi loại lỗ, đường kính, độ sâu, tọa độ.
- **Tấm có khoét, bo, phay** vẽ đúng hình thật kèm khung khổ phôi, tọa độ nét khoét, vùng phay và độ sâu; cột Chi tiết trong bảng cắt và Excel ghi “phay CNC theo bản vẽ”.
- **Số hiệu tấm** như `T3-05` (tủ 3, tấm 5) dùng chung cho bản vẽ, bảng cắt, sơ đồ cắt, tem và Excel. Tấm giống hệt nhau trong cùng một tủ dùng chung một số hiệu.
- **Tem dán tấm**: 24 tem 70 × 37 mm mỗi tờ A4, mã QR chứa số hiệu, tên tấm và khổ cắt.
- **Excel** có thêm tờ **Lỗ khoan**, mỗi dòng một lỗ.

**Quy cách** chỉnh ở **Cài đặt → Liên kết & khoan**, hoặc riêng cho một báo giá trong **Thiết lập riêng cho báo giá này**. Mặc định:

| Mục | Cách đặt |
|---|---|
| Ghép tấm | Ốc cam 15 mm (tâm cách cạnh 34) + chốt gỗ 8×30. Đổi được sang vít 7×50 hoặc chốt + keo |
| Vị trí | Ốc đầu cách mép 50, các ốc cách nhau không quá 400; chốt cách ốc đầu 32. Mối ngắn còn một ốc, một chốt |
| Hậu | Ốp sau lưng; đổi được sang lùa rãnh (tủ góc luôn ốp) |
| Bản lề | Chén Φ35 sâu 13, tâm cách cạnh cánh 22,5, cách đầu cánh 100; đế lùi 37 từ mép trước. Vướng đợt, vách, ray thì tự dời |
| Ray bi | Lỗ đầu lùi 37 từ mặt trước hộp ngăn kéo, các lỗ sau cách 128 |
| Đợt | 4 chốt Φ5, thêm một nấc 32 mm lên và xuống |

Hai lỗ của mỗi liên kết được tính từ cùng một điểm trong tủ nên luôn trùng tâm. Lỗ đụng nhau, quá sát mép hay gần thủng ván được báo đỏ kèm số hiệu tấm.

**Không khoan sẵn**, bản vẽ có ghi chú: ray âm và bản lề góc (theo dưỡng của hãng), bánh xe cánh lùa, đáy ngăn kéo, len chân, tấm che hồi, nẹp bù, ghép thùng với thùng, đợt tủ góc. Tay nắm chỉ khoan khi đã nhập khoảng cách hai lỗ.

> **Trước khi khoan hàng loạt**, đối chiếu với dưỡng của đúng loại ốc cam, bản lề, ray đang dùng và cắt thử một tủ. Số mặc định theo quy cách phổ biến; độ sâu lỗ thân ốc và tâm chén bản lề có đối chiếu tài liệu hãng ([Häfele Minifix 15](https://www.hwt-pro.com/en/furniture-fittings/furniture-connectors/minifix-connectors/154/haefele-connector-housing-minifix-15-die-cast-zinc-without-cover-edge-for-wood-thickness-13-mm), [Blum](https://blum.com/us/en/products/hingesystems/clip-top-blumotion/assembly)), các số còn lại chưa.

**Ốc, chốt trong giá vốn.** Dữ liệu mới tính số ốc, chốt đếm từ bản vẽ, và “Vật tư phụ” chỉ còn 6.000 đ/m² cho keo, vít vặt. Dữ liệu lập từ bản cũ để **tắt** nên tiền không đổi; muốn dùng thì tích **Tính ốc, chốt, vít thật vào giá vốn** và giảm “Vật tư phụ” để khỏi tính hai lần. Danh sách mua hàng luôn có ốc, chốt dù bật hay tắt.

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
| Hậu | hậu ốp: cao thùng × rộng khoang; hậu lùa rãnh: lòng tủ + 2 × độ sâu rãnh |
| Khổ cắt | thành phẩm − độ dày nẹp các cạnh dán + phần máy dán cạnh phay bớt. Tiền ván vẫn tính theo khổ thành phẩm |
| Cánh, mặt ngăn kéo | trừ khe hở 3 mm, dán cạnh 4 mặt |
| Vách ngang giữa hai ô khác loại | như đáy tủ |
| Góc khuất | tấm bịt bằng ván thùng: cao thùng × phần khuất |
| Nẹp bù | ván cánh: cao thùng × bề rộng nẹp, dán cạnh 4 mặt |
| Bản lề mỗi cánh | ≤ 900: 2 · ≤ 1600: 3 · ≤ 2000: 4 · ≤ 2400: 5 · hơn: 6 |

**Giá vốn** = (ván + nẹp + phụ kiện + vật tư phụ + công xưởng + công dán cạnh + công lắp) × (1 + % chi phí chung)

- Tiền ván = diện tích tinh × (1 + % hao hụt) ÷ diện tích tấm × giá tấm.

**Giá báo tự tính** từ giá vốn, làm tròn lên nghìn đồng, theo một trong hai cách (chọn ở **Bảng giá → Lợi nhuận**):

- *Trên giá báo* (mặc định): giá vốn ÷ (1 − %). Đặt 25% nghĩa là bán 100 lãi 25.
- *Trên giá vốn*: giá vốn × (1 + %). Đặt 25% nghĩa là bán 125 lãi 25, tức chỉ 20% doanh thu.

**Tổng cộng** = cộng hạng mục − giảm giá + VAT trên phần sau giảm giá. Đợt thanh toán cuối nhận phần lẻ do làm tròn để tổng các đợt luôn khớp.

### Vì sao tin được con số

- Tiền là số nguyên đồng, tỷ lệ là số thập phân chính xác; không dùng số thực dấu phẩy động khi tính.
- Số in ra chính là số dùng để tính tiếp, nên khách bấm máy tính sẽ ra đúng.
- Thiếu dữ liệu thì phần mềm báo thiếu: hạng mục chưa có giá vốn thì không kết luận lãi, thiếu ván thì không đưa giá vốn.
- Báo giá giữ bản chụp giá vật tư lúc lập. Sửa bảng giá không làm đổi báo giá cũ cho đến khi bấm **Cập nhật giá vốn**.
- Bộ kiểm thử (`cargo test`) có một tủ tính tay từng chi tiết, từng đồng, và 2.000 báo giá ngẫu nhiên kiểm tra mọi con số cộng nhân khớp nhau.
- Lỗ khoan cũng có một tủ tính tay; mọi mẫu ở nhiều cỡ không có lỗ nào đụng nhau; 1.500 tủ ngẫu nhiên luôn khoan trùng tâm và không khoan lút ra ngoài tấm.

## VAT 8% và mốc 31/12/2026

Mức giảm 10% → 8% theo Nghị quyết 204/2025/QH15 và Nghị định 174/2025/NĐ-CP hết hiệu lực sau **31/12/2026**. Phần mềm tự dùng 10% cho báo giá đề ngày từ 01/01/2027, cảnh báo khi báo giá 8% còn hiệu lực vắt qua mốc này, và in kèm ghi chú cho khách. Nếu được gia hạn, đổi ngày trong **Cài đặt**. Hàng hoá cụ thể có thuộc diện giảm hay không cần kế toán xác nhận.

## Nguồn của giá mẫu

Giá có sẵn chỉ để chạy thử, **phải thay trước khi báo giá thật**.

| Nhóm | Cơ sở |
|---|---|
| MDF chống ẩm 17mm phủ Melamine, nẹp PVC, bản lề Blum, ray bi Häfele, ray âm Blum | Giá niêm yết công khai tìm được tháng 12/2026 ([Gỗ Hiếu Hương](https://gohieuhuong.vn/san-pham/mdf-chong-am-thai-lan-vanachai/), [Ba Thanh](https://www.bathanhtaybac.com/san-pham/lmr-mmr-hmr), [Mô Đun](https://modun.com.vn/chi-pvc-dan-go-cong-nghiep.html), [Hafele VN](https://hafelevn.com/bang-gia-blum), [Tủ bếp Á Châu](https://tubepachau.com/ban-le-ray-truot-tu-hafele)) |
| Bộ cánh lùa, ray cánh lùa, bản lề góc | **Ước lượng**. Để so sánh: catalogue An Cường ghi bộ giảm chấn đóng cho 2 cánh lùa 1.420.000 đ ([trang 48–49](https://catalogues.ancuong.com/view/618713891/48-49)) |
| Trần giật cấp, đèn LED | Chưa có đơn giá, phải nhập. Knauf nêu 150.000–280.000 đ/m² cho trần giật cấp ([Knauf](https://knauf.com/vi-VN/ung-dung/tran/tran-thach-cao/tran-thach-cao-giat-cap)) |
| Ốc cam, chốt gỗ, vít 7×50, chốt đỡ đợt | **Ước lượng**, không tìm được giá niêm yết |
| Laminate, Acrylic, Plywood, kính, phụ kiện khác, thuê ngoài | Ước lượng |
| Phụ thu kiểu cánh, giá phay khoét CNC, tay nắm kiểu mới, MDF sơn, mây, gương, kính 5 mm | **Số tự đặt để chạy thử**, không tìm được nguồn dùng được. Sửa ở **Bảng giá → Kiểu cánh & phay** |
| Nhân công, chi phí chung, hao hụt, lợi nhuận | Ước lượng; không tìm được nguồn công khai đáng tin, xưởng cần lấy từ số liệu của mình |

## Dùng chung nhiều máy

**Cài đặt → Dùng chung trong mạng nội bộ**: đặt mật khẩu, mở lại phần mềm, rồi mở địa chỉ được hiển thị từ máy hoặc điện thoại cùng Wi-Fi. Mỗi thay đổi được ghi theo từng ô nên hai người sửa hai ô khác nhau không đè lên nhau. Kết nối nội bộ không mã hoá: chỉ bật trong mạng tin cậy và không mở cổng ra Internet. Ai có mật khẩu đều xem được giá vốn.

## Giới hạn hiện tại

- Bóc tách dựng sẵn cho thùng tủ (cánh mở, cánh lùa), tủ góc chữ L vuông, tấm phẳng, giường và bàn. Góc phòng không vuông khai báo từng chi tiết trong “Chi tiết ván”. Cánh và hồi cong (uốn ván) chưa có: chỉ cắt cong trong mặt tấm phẳng. Cánh gập của tủ góc chữ L chỉ dùng tay nắm gắn mặt, chưa có kiểu kính, mây, gương. Tủ góc chưa có mặt cắt trong khung Mặt đứng, chưa có ngăn kéo và mâm xoay (thêm mâm xoay ở phụ kiện khác).
- Khoang góc khuất chưa có mâm xoay hay kệ kéo góc; thêm ở phụ kiện khác. Nẹp bù ở đầu tủ sát tường không tự thêm.
- Thiết kế 3D: trần phẳng hoặc giật cấp một bậc hạ viền quanh tường; phòng có phòng con hay vách cao tới trần thì viền chỉ tính theo tường bao ngoài. Chưa có trần nhiều bậc, mái dốc, cầu thang, nhiều tầng trong một bản vẽ. Mặt đứng tường cong vẽ theo dây cung, không trải phẳng. Tường cong là cung tròn, chưa đặt được cửa và tủ chưa tự áp lưng vào mặt cong. Chưa nhập được file CAD hoặc mô hình 3D bên ngoài. Hình 3D để trao đổi với khách, không thay ảnh render.
- Hai máy cùng sửa một bản vẽ: máy lưu sau được báo để tải lại, không ghi đè lên nhau.
- Máy không bật được WebGL vẫn dùng được mặt bằng, khối lượng và báo giá, chỉ không xem được 3D.
- Sơ đồ cắt dùng đường cắt suốt và là lời giải tốt, không phải lời giải tối ưu tuyệt đối.
- Hình lắp ráp tách rời vẽ tấm cong thành hộp chữ nhật và không vẽ tấm đặt xiên (vách chéo ô rượu, cánh tủ góc chéo); có ghi tên các tấm đó.
- Bản vẽ sản xuất chưa xuất DXF hay mã máy CNC. Máy khoan, máy CNC dùng tờ **Lỗ khoan** trong Excel thì phải tự nhập hoặc chuyển đổi.
- Giá vốn tính theo % hao hụt. Công trình nhỏ mua chẵn tấm có thể tốn hơn; trang **Vật tư & cắt ván** hiện rõ khoản chênh này.

## Mã nguồn

```text
src/
├── money.rs       đọc/định dạng số, đọc số tiền bằng chữ
├── model.rs       cấu trúc dữ liệu
├── cabin.rs       chia khoang, ô, góc khuất và nẹp bù
├── form.rs        biên dạng tấm: khoét, bo, cung, phần phay
├── style.rs       kiểu cánh, tay nắm, ô rượu, mặt bằng tủ góc
├── calc.rs        bóc tách, giá vốn, đơn giá, tổng hợp
├── joinery.rs     hệ liên kết, lỗ khoan, rãnh, khổ cắt từng tấm
├── nesting.rs     xếp chi tiết lên tấm
├── production.rs  dự trù vật tư cho cả công trình
├── design.rs      thiết kế: phòng, khép số đo, cảnh báo, sinh và cập nhật báo giá
├── scene.rs       hình khối 3D của sản phẩm, đồ trang trí, bảng màu
├── edit.rs        kiểm tra và ghi từng thao tác sửa
├── seed.rs        dữ liệu mẫu
├── store.rs       SQLite, sao lưu, phục hồi
├── xlsx.rs        xuất Excel
├── desktop.rs     cửa sổ ứng dụng Windows (WebView2)
├── update.rs      hỏi, tải và kiểm tra bản mới từ GitHub
└── web/           các trang giao diện (HTML dựng bằng Rust)
static/            CSS và JavaScript hiển thị, thao tác chuột; khối lượng và tiền đều tính trong Rust
tests/             kiểm thử số học và kiểm thử qua HTTP
```

## Thư viện bên ngoài

Phần hiển thị 3D dùng [three.js](https://threejs.org) 0.188.0 (giấy phép MIT, xem `static/three.LICENSE.txt`), nhúng sẵn trong file chạy nên không cần Internet. `static/three.js` là bản đóng gói từ `static/three.entry.js`:

```bash
npm install three@0.188.0 esbuild
npx esbuild static/three.entry.js --bundle --format=esm --minify --legal-comments=eof --outfile=static/three.js
```
