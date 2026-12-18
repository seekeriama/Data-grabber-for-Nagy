//! FourPointProbe_GageRR.exe: nhánh đo mẫu Gage R&R. Dùng chung toàn bộ mã với chương trình
//! đo online (offset, mật khẩu, auto submit, cỡ chữ...), chỉ khác màn hình Setup và file CSV.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[path = "main.rs"]
#[allow(unused_attributes)]
mod app;

fn main() -> eframe::Result<()> {
    app::app_main(true)
}
