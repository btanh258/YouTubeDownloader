fn main() {
    println!("cargo:rerun-if-changed=app/icon_Youtube.ico");
    winresource::WindowsResource::new()
        .set_icon("app/icon_Youtube.ico")
        .set("ProductName", "YouTube Downloader")
        .compile()
        .expect("Windows SDK resource compiler required");
}
