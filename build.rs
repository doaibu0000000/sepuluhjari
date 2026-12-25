fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Sepuluh Jari");
        res.set("FileDescription", "Sepuluh Jari - Aplikasi Belajar Mengetik 10 Jari");
        res.set("LegalCopyright", "Sepuluh Jari");
        if let Err(err) = res.compile() {
            println!("cargo:warning=winresource compile skipped: {err}");
        }
    }
}
