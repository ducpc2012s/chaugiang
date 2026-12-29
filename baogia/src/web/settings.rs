use super::{
    editor::{join_form, payments_form},
    icons,
    ui::*,
};
use crate::{model::*, money::*};
use maud::{Html, html};

const TABS: [(&str, &str); 5] = [
    ("cong-ty", "Công ty & In ấn"),
    ("bao-gia", "Báo giá & Thuế"),
    ("lien-ket", "Liên kết & Khoan CNC"),
    ("ai", "Render AI"),
    ("he-thong", "Sao lưu & Mạng LAN"),
];

pub fn normalize_tab(s: &str) -> &'static str {
    match s {
        "bao-gia" => "bao-gia",
        "lien-ket" => "lien-ket",
        "ai" => "ai",
        "he-thong" => "he-thong",
        _ => "cong-ty",
    }
}

fn tab_icon(k: &str) -> Html {
    match k {
        "cong-ty" => icons::building(),
        "bao-gia" => icons::quote(),
        "lien-ket" => icons::sliders(),
        "ai" => icons::sparkles(),
        _ => icons::download(),
    }
}

pub fn settings(s: &Settings, lib: &Library, tab: &str, dir: &str, local: bool, lan_urls: &[String]) -> Html {
    let tab = normalize_tab(tab);
    let c = &s.company;
    let on = |x: bool| x.then_some("page");
    let body = html! {
        div.bar {
            div.titled { h1 { "Cài đặt" } }
        }
        nav.tabs.set-tabs aria-label="Nhóm cài đặt" {
            @for (k, label) in TABS {
                a href={ "/cai-dat?muc=" (k) } aria-current=[on(k == tab)] { (tab_icon(k)) (label) }
            }
        }
        @match tab {
            "bao-gia" => {
                section.card {
                    h2 { (icons::quote()) "Mặc định cho báo giá mới" }
                    div.set-grid-sm {
                        (input("prefix", &s.prefix, "Ký hiệu số báo giá").field())
                        (input("valid_days", &s.valid_days.to_string(), "Hiệu lực mặc định").num().suffix("ngày").field())
                    }
                    h3 { "Đợt thanh toán mặc định" }
                    (payments_form(&s.payments, None))
                    (area("terms", &s.terms, "Điều khoản mặc định (mỗi dòng một ý)", 6, ""))
                }
                section.card {
                    h2 { (icons::percent()) "Thuế GTGT (VAT)" }
                    p.mute.nho { "Báo giá đề ngày trước hoặc đúng ngày dưới đây dùng thuế suất giảm, sau đó tự về thuế suất thường. Khi chính sách gia hạn chỉ cần đổi ngày." }
                    div.set-grid-sm {
                        (input("vat_standard", &fmt_dec(s.vat_standard), "Thuế suất thường").num().suffix("%").field())
                        (input("vat_reduced", &fmt_dec(s.vat_reduced), "Thuế suất giảm").num().suffix("%").field())
                        (date("vat_reduced_until", s.vat_reduced_until, "Áp dụng mức giảm đến hết"))
                    }
                }
            }
            "lien-ket" => {
                section.card #lib-lien-ket {
                    h2 { (icons::sliders()) "Liên kết & Khoan CNC mặc định" }
                    p.mute.nho { "Cách xưởng ghép tủ và khoan lỗ dùng để dựng bản vẽ sản xuất và đếm ốc, chốt. Đây là mặc định cho báo giá mới; mỗi báo giá có thể chỉnh riêng." }
                    (join_form(&lib.book.join))
                    div.note { (icons::alert()) span { "Trước khi khoan hàng loạt, hãy đối chiếu với dưỡng của đúng loại ốc cam, bản lề, ray xưởng đang dùng rồi cắt thử một tủ." } }
                }
            }
            "ai" => {
                @let (eff_key, key_src) = crate::ai_render::resolve_key(s);
                @let active_res = crate::ai_render::normalize_size(&s.ai33_resolution, crate::ai_render::DEFAULT_MODEL);
                @let active_fmt = crate::ai_render::normalize_output_format(&s.ai33_output_format);
                section.card {
                    h2 { (icons::sparkles()) "Render phối cảnh AI · Imagen v3 (OpenSpeaker / AI33)" }
                    p.mute.nho {
                        "Kết nối trực tiếp OpenSpeaker / AI33 (" code { "https://api.ai33.pro/v3/image" } ") bằng API Key riêng (header " code { "xi-api-key" } ") để biến góc nhìn 3D thành ảnh phối cảnh nội thất siêu thực ngay trong trang Thiết kế 3D."
                    }
                    div.ai-status-row {
                        @match key_src {
                            crate::ai_render::KeySource::Settings => {
                                span.ai-badge.ok { (icons::check_circle()) "Đã kết nối · " code { (crate::ai_render::mask_key(&eff_key)) } }
                                span.mute.nho { "Lưu cục bộ trong dữ liệu phần mềm trên máy này." }
                            }
                            crate::ai_render::KeySource::Env => {
                                span.ai-badge.ok { (icons::check_circle()) "Đang dùng biến môi trường AI33_API_KEY · " code { (crate::ai_render::mask_key(&eff_key)) } }
                            }
                            crate::ai_render::KeySource::None => {
                                span.ai-badge.off { (icons::key()) "Chưa cấu hình API Key OpenSpeaker / AI33" }
                                span.mute.nho { "Phần mềm vẫn vẽ 3D và báo giá offline bình thường; chỉ cần khóa khi bấm Render AI." }
                            }
                        }
                    }
                    @if local {
                        form.ai-form data-ai="1" {
                            label.f {
                                span {
                                    @if !s.ai33_api_key.trim().is_empty() { "Thay đổi API Key OpenSpeaker / AI33 (để trống nếu chỉ đổi cấu hình mặc định)" }
                                    @else { "API Key OpenSpeaker / AI33 (xi-api-key)" }
                                }
                                input type="password" name="api_key" autocomplete="off" spellcheck="false"
                                    placeholder=(if !s.ai33_api_key.trim().is_empty() { "Dán khóa mới để thay thế khóa hiện tại…" } else { "Dán API Key lấy từ tài khoản OpenSpeaker / AI33…" });
                            }
                            div.ai-form-row {
                                label.f {
                                    span { "Độ phân giải mặc định" }
                                    select name="resolution" {
                                        option value="1K" selected[active_res == "1K"] { "1K — Nhanh & tiết kiệm (750 cr/ảnh)" }
                                        option value="2K" selected[active_res == "2K"] { "2K — Sắc nét khuyên dùng (1.400 cr/ảnh)" }
                                        option value="4K" selected[active_res == "4K"] { "4K — Siêu nét in ấn (3.000 cr/ảnh)" }
                                    }
                                }
                                label.f {
                                    span { "Định dạng ảnh mặc định" }
                                    select name="output_format" {
                                        option value="webp" selected[active_fmt == "webp"] { "WebP — Nhẹ, chỉnh tiếp 4K mượt (Khuyên dùng)" }
                                        option value="png" selected[active_fmt == "png"] { "PNG — Không nén" }
                                    }
                                }
                            }
                            div.actions {
                                button.primary type="submit" name="act" value="save" { (icons::check()) "Lưu cài đặt AI" }
                                button type="button" data-ai-test="1" { (icons::sync()) "Kiểm tra kết nối & số dư" }
                                @if !s.ai33_api_key.trim().is_empty() {
                                    button.danger type="submit" name="act" value="clear" { (icons::trash()) "Xoá API Key" }
                                }
                            }
                            div #ai-test-msg role="status" aria-live="polite" {}
                        }
                    } @else {
                        div.note { (icons::lock()) span { "Vì bảo mật, chỉ có thể nhập, kiểm tra hoặc xoá API Key trực tiếp trên máy chủ đang chạy phần mềm." } }
                    }
                }
                section.card {
                    h2 { (icons::info()) "Thông số Imagen v3 & định mức credits (api.ai33.pro)" }
                    div.ai-models {
                        div.ai-model-card {
                            div.ai-model-head { b { "1K · Xem nhanh phương án" } code { "750 credits / ảnh" } }
                            p.mute.nho { "550 credits nền + 200 credits ảnh tham chiếu 3D (@img1). Phù hợp kiểm tra nhanh ánh sáng & góc máy." }
                        }
                        div.ai-model-card {
                            div.ai-model-head { b { "2K · Khuyên dùng gửi khách" } code { "1.400 credits / ảnh" } }
                            p.mute.nho { "1.200 credits nền + 200 credits ảnh tham chiếu 3D (@img1). Sắc nét vân gỗ, mặt đá và ánh sáng đèn LED." }
                        }
                        div.ai-model-card {
                            div.ai-model-head { b { "4K · In ấn & trình chiếu lớn" } code { "3.000 credits / ảnh" } }
                            p.mute.nho { "2.800 credits nền + 200 credits ảnh tham chiếu 3D (@img1). Nên dùng định dạng WebP để dễ chỉnh sửa tiếp (< 5 MB)." }
                        }
                    }
                    ol.ai-steps {
                        li { "Lấy API Key từ bảng điều khiển OpenSpeaker / AI33 (endpoint " code { "https://api.ai33.pro" } ", xác thực qua header " code { "xi-api-key" } ")." }
                        li { "Dán khóa vào ô phía trên, bấm " b { "Lưu cài đặt AI" } " rồi bấm " b { "Kiểm tra kết nối & số dư" } " (gọi " code { "GET /v1/credits" } ", hoàn toàn miễn phí)." }
                        li { "Vào bất kỳ bản vẽ Thiết kế 3D nào, bấm " b { "Render AI" } ", chọn góc chụp tự động hoặc tự đặt camera / mặt cắt 3D rồi bấm tạo ảnh." }
                    }
                    p.mute.nho { (icons::lock()) " Khóa API chỉ được lưu trên máy tính của bạn và gửi trực tiếp qua HTTPS tới api.ai33.pro khi bấm tạo ảnh. Không bao giờ xuất hiện trong bản in, Excel hay báo giá gửi khách." }
                }
            }
            "he-thong" => {
                section.card {
                    h2 { (icons::download()) "Sao lưu & phục hồi dữ liệu" }
                    p { "Dữ liệu nằm tại " code { (dir) } ". Phần mềm tự sao lưu mỗi ngày vào thư mục “sao-luu” và giữ 30 bản. Nên tải thêm một bản lưu dự phòng sang máy khác." }
                    div.actions {
                        a.btn href="/sao-luu" { (icons::download()) "Tải bản sao lưu" }
                        @if local { label.btn { (icons::upload()) "Phục hồi từ tệp…" input type="file" accept=".db" data-restore="1" hidden; } }
                    }
                }
                section.card {
                    h2 { (icons::sync()) "Phiên bản & cập nhật" }
                    p { "Đang dùng bản " b { (crate::update::VERSION) } "." }
                    @if local {
                        div #cap-nhat role="status" {}
                        (check("auto_update", s.auto_update, "Tự kiểm tra bản mới khi mở phần mềm (cần Internet)"))
                    }
                }
                section.card {
                    h2 { (icons::wifi()) "Dùng chung trong mạng nội bộ (LAN)" }
                    @if local {
                        p { "Bật để điện thoại, máy tính khác cùng Wi-Fi mở được báo giá trên máy này. Máy khác phải nhập mật khẩu; máy này thì không." }
                        form.lan data-lan="1" {
                            label.f { span { "Mật khẩu cho máy khác (ít nhất 8 ký tự)" } input type="password" name="password" autocomplete="new-password" minlength="8"; }
                            div.actions {
                                button.primary name="lan" value="1" { (icons::lock()) @if s.lan { "Đổi mật khẩu" } @else { "Bật dùng chung" } }
                                @if s.lan { button name="lan" value="0" { "Tắt dùng chung" } }
                            }
                        }
                        @if s.lan { p { "Đang bật (có hiệu lực từ lần mở phần mềm kế tiếp sau khi thay đổi)." @if !lan_urls.is_empty() { " Địa chỉ cho máy khác: " @for u in lan_urls { code { (u) } " " } } } }
                    } @else { p { "Chỉ thay đổi được trên máy đang chạy phần mềm." } }
                }
            }
            _ => {
                section.card {
                    h2 { (icons::building()) "Thông tin công ty (hiển thị trên bản in báo giá)" }
                    div.grid {
                        (input("company.name", &c.name, "Tên công ty").class("w2").field())
                        (input("company.phone", &c.phone, "Điện thoại").field())
                        (input("company.email", &c.email, "Email").field())
                        (input("company.tax_code", &c.tax_code, "Mã số thuế").field())
                        (input("company.address", &c.address, "Địa chỉ").class("w2").field())
                        (input("company.bank", &c.bank, "Tài khoản nhận tiền").class("w2").hint("Số TK – Ngân hàng – Chủ TK").field())
                    }
                }
            }
        }
    };
    page("Cài đặt", Tab::Settings, body)
}

pub fn login(failed: bool) -> Html {
    page("Đăng nhập", Tab::None, html! {
        form.login.card method="post" action="/dang-nhap" {
            img src="/static/favicon.svg" alt="" width="48" height="48";
            h1 { "Báo giá Châu Giang" }
            label.f { span { "Mật khẩu" } input type="password" name="password" autofocus required autocomplete="current-password"; }
            @if failed { p.lo { "Mật khẩu chưa đúng." } }
            button.primary { "Vào" }
        }
    })
}
