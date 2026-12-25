fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/app_icon.ico");
        res.set("ProductName", "Sepuluh Jari");
        res.set("FileDescription", "Sepuluh Jari - Aplikasi Belajar Mengetik 10 Jari");
        res.set("ProductVersion", "1.0.0");
        res.set("LegalCopyright", "Copyright (c) 2026 Sepuluh Jari");
        if let Err(err) = res.compile() {
            println!("cargo:warning=winresource compile skipped: {err}");
        }
    }
}
