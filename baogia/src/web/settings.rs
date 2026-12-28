use super::{
    editor::{join_form, payments_form},
    icons,
    ui::*,
};
use crate::{model::*, money::*};
use maud::{Html, html};

const TABS: [(&str, &str); 4] = [
    ("cong-ty", "Công ty & In ấn"),
    ("bao-gia", "Báo giá & Thuế"),
    ("lien-ket", "Liên kết & Khoan CNC"),
    ("he-thong", "Sao lưu & Mạng LAN"),
];

pub fn normalize_tab(s: &str) -> &'static str {
    match s {
        "bao-gia" => "bao-gia",
        "lien-ket" => "lien-ket",
        "he-thong" => "he-thong",
        _ => "cong-ty",
    }
}

fn tab_icon(k: &str) -> Html {
    match k {
        "cong-ty" => icons::building(),
        "bao-gia" => icons::quote(),
        "lien-ket" => icons::sliders(),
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
