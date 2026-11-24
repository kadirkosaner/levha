//! On Windows builds, embeds the application icon and version details into
//! `Levha.exe`, so Explorer, the taskbar and file properties show them.

fn main() {
    println!("cargo:rerun-if-changed=assets/levha.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    windows_resources();
}

fn windows_resources() {
    let mut resources = winresource::WindowsResource::new();
    resources
        .set_icon("assets/levha.ico")
        .set("ProductName", "Levha")
        .set("FileDescription", "Levha project board")
        .set("LegalCopyright", "Levha contributors");
    if let Err(error) = resources.compile() {
        println!("cargo:warning=could not embed the Windows icon: {error}");
    }
}
