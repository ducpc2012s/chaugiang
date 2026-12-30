//! Gắn biểu tượng, số phiên bản và khai báo tương thích vào tệp chạy Windows.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=cai-dat/bieu-tuong.ico");
    println!("cargo:rerun-if-changed=cai-dat/ung-dung.manifest");
    println!("cargo:rerun-if-env-changed=BAOGIA_VERSION");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = std::env::var("BAOGIA_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").into());
    let num = version.split('.').fold(0u64, |a, p| a << 16 | p.parse::<u64>().expect("số phiên bản phải có dạng 1.2.3")) << 16;
    let mut r = winresource::WindowsResource::new();
    r.set_icon("cai-dat/bieu-tuong.ico")
        .set_manifest_file("cai-dat/ung-dung.manifest")
        .set("ProductName", "CabiPro")
        .set("FileDescription", "CabiPro — Thiết kế 3D, CNC & Báo giá nội thất")
        .set("CompanyName", "Nội Thất Châu Giang")
        .set("ProductVersion", &version)
        .set("FileVersion", &version)
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, num)
        .set_version_info(winresource::VersionInfo::FILEVERSION, num);
    r.compile().expect("không gắn được tài nguyên Windows");
}
