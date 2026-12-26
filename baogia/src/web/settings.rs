use super::{editor::payments_form, icons, ui::*};
use crate::{model::*, money::*};
use maud::{Html, html};

pub fn settings(s: &Settings, dir: &str, local: bool, lan_urls: &[String]) -> Html {
    let c = &s.company;
    let body = html! {
        div.bar { div.titled { h1 { "Cài đặt" } } }
        section.card { h2 { (icons::building()) "Thông tin công ty (in trên báo giá)" } div.grid {
            (input("company.name", &c.name, "Tên công ty").class("w2").field())
            (input("company.phone", &c.phone, "Điện thoại").field())
            (input("company.address", &c.address, "Địa chỉ").class("w2").field())
            (input("company.email", &c.email, "Email").field())
            (input("company.tax_code", &c.tax_code, "Mã số thuế").field())
            (input("company.bank", &c.bank, "Tài khoản nhận tiền").class("w2").hint("Số TK – Ngân hàng – Chủ TK").field())
        } }
        section.card { h2 { (icons::quote()) "Báo giá mới" } div.grid {
            (input("prefix", &s.prefix, "Ký hiệu số báo giá").field())
            (input("valid_days", &s.valid_days.to_string(), "Hiệu lực mặc định").num().suffix("ngày").field())
        }
            h3 { "Thanh toán mặc định" } (payments_form(&s.payments, None))
            (area("terms", &s.terms, "Điều khoản mặc định (mỗi dòng một ý)", 6, ""))
        }
        section.card { h2 { (icons::percent()) "Thuế GTGT" }
            p { "Báo giá đề ngày trước hoặc đúng ngày dưới đây dùng thuế suất giảm, sau đó tự về thuế suất thường. Nếu Quốc hội gia hạn, chỉ cần đổi ngày." }
            div.grid {
                (input("vat_standard", &fmt_dec(s.vat_standard), "Thuế suất thường").num().suffix("%").field())
                (input("vat_reduced", &fmt_dec(s.vat_reduced), "Thuế suất giảm").num().suffix("%").field())
                (date("vat_reduced_until", s.vat_reduced_until, "Áp dụng mức giảm đến hết"))
            }
        }
        section.card { h2 { (icons::wrench()) "Sản xuất" }
            p { "Cách ghép tấm, khoảng cách lỗ khoan, bản lề, ray dùng cho bản vẽ sản xuất." }
            div.actions { a.btn href="/bang-gia?nhom=lien-ket" { (icons::sliders()) "Liên kết & khoan" } }
        }
        section.card { h2 { (icons::download()) "Sao lưu" }
            p { "Dữ liệu nằm tại " code { (dir) } ". Phần mềm tự sao lưu mỗi ngày vào thư mục “sao-luu” và giữ 30 bản. Nên tải thêm một bản để ở máy khác." }
            div.actions {
                a.btn href="/sao-luu" { (icons::download()) "Tải bản sao lưu" }
                @if local { label.btn { (icons::upload()) "Phục hồi từ tệp…" input type="file" accept=".db" data-restore="1" hidden; } }
            }
        }
        section.card { h2 { (icons::sync()) "Phiên bản & cập nhật" }
            p { "Đang dùng bản " b { (crate::update::VERSION) } "." }
            @if local {
                div #cap-nhat role="status" {}
                (check("auto_update", s.auto_update, "Tự kiểm tra bản mới khi mở phần mềm (cần Internet)"))
            }
        }
        section.card { h2 { (icons::wifi()) "Dùng chung trong mạng nội bộ" }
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
