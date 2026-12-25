#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use egui::{Color32, CornerRadius, Vec2, ViewportCommand};
use flate2::read::GzDecoder;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

const LOGO_PNG: &[u8] = include_bytes!("../../assets/icons/app_icon.png");
const LOGO_ICO: &[u8] = include_bytes!("../../assets/icons/app_icon.ico");
const APP_EXE_GZ: &[u8] = include_bytes!("../../installer/sepuluh-jari.exe.gz");

#[derive(PartialEq, Eq)]
enum Step {
    Welcome,
    Finished,
    Error(String),
}

struct SetupWizard {
    step: Step,
    install_dir: String,
    create_start_menu: bool,
    create_desktop: bool,
    register_uninstall: bool,
    launch_after: bool,
    logo_tex: Option<egui::TextureHandle>,
}

impl SetupWizard {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::light();
        visuals.window_corner_radius = CornerRadius::same(6);
        cc.egui_ctx.set_visuals(visuals);

        let default_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("C:\\Program Files"))
            .join("Programs")
            .join("Sepuluh Jari");

        let logo_tex = image::load_from_memory(LOGO_PNG).ok().map(|img| {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
            cc.egui_ctx.load_texture("setup_logo", ci, egui::TextureOptions::LINEAR)
        });

        Self {
            step: Step::Welcome,
            install_dir: default_dir.to_string_lossy().to_string(),
            create_start_menu: true,
            create_desktop: true,
            register_uninstall: true,
            launch_after: true,
            logo_tex,
        }
    }

    fn run_install(&mut self) {
        let dir = PathBuf::from(self.install_dir.trim());
        if let Err(e) = fs::create_dir_all(&dir) {
            self.step = Step::Error(format!("Gagal membuat folder instalasi: {e}"));
            return;
        }

        // Decompress embedded Sepuluh Jari.exe
        let mut decoder = GzDecoder::new(APP_EXE_GZ);
        let mut exe_bytes = Vec::new();
        if let Err(e) = decoder.read_to_end(&mut exe_bytes) {
            self.step = Step::Error(format!("Gagal mengekstrak aplikasi: {e}"));
            return;
        }

        let exe_path = dir.join("Sepuluh Jari.exe");
        let ico_path = dir.join("app_icon.ico");
        let uninstall_path = dir.join("uninstall.cmd");

        if let Err(e) = fs::write(&exe_path, &exe_bytes) {
            self.step = Step::Error(format!("Gagal menyalin Sepuluh Jari.exe (tutup aplikasi jika sedang berjalan): {e}"));
            return;
        }
        let _ = fs::write(&ico_path, LOGO_ICO);

        // Create clean uninstaller script
        let uninstall_script = format!(
            "@echo off\r\ntaskkill /F /IM \"Sepuluh Jari.exe\" >nul 2>&1\r\nreg delete \"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\SepuluhJari\" /f >nul 2>&1\r\ndel /f /q \"%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Sepuluh Jari.lnk\" >nul 2>&1\r\ndel /f /q \"%USERPROFILE%\\Desktop\\Sepuluh Jari.lnk\" >nul 2>&1\r\nstart \"\" /b cmd /c \"timeout /t 1 /nobreak >nul & rmdir /s /q \\\"{}\\\"\"\r\n",
            dir.display()
        );
        let _ = fs::write(&uninstall_path, uninstall_script);

        // Create shortcuts & register Windows Add/Remove Programs via PowerShell
        let exe_s = exe_path.to_string_lossy().replace('\'', "''");
        let dir_s = dir.to_string_lossy().replace('\'', "''");
        let ico_s = ico_path.to_string_lossy().replace('\'', "''");
        let uninst_s = uninstall_path.to_string_lossy().replace('\'', "''");

        let mut ps = String::from("$wsh = New-Object -ComObject WScript.Shell;");
        if self.create_start_menu {
            ps.push_str(&format!(
                "$s1 = $wsh.CreateShortcut(\"$env:APPDATA\\Microsoft\\Windows\\Start Menu\\Programs\\Sepuluh Jari.lnk\"); $s1.TargetPath='{exe_s}'; $s1.WorkingDirectory='{dir_s}'; $s1.IconLocation='{ico_s},0'; $s1.Description='Sepuluh Jari - Aplikasi Belajar Mengetik 10 Jari'; $s1.Save();"
            ));
        }
        if self.create_desktop {
            ps.push_str(&format!(
                "$s2 = $wsh.CreateShortcut(\"$env:USERPROFILE\\Desktop\\Sepuluh Jari.lnk\"); $s2.TargetPath='{exe_s}'; $s2.WorkingDirectory='{dir_s}'; $s2.IconLocation='{ico_s},0'; $s2.Description='Sepuluh Jari - Aplikasi Belajar Mengetik 10 Jari'; $s2.Save();"
            ));
        }
        if self.register_uninstall {
            let size_kb = (exe_bytes.len() / 1024).max(1024);
            ps.push_str(&format!(
                "$k='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\SepuluhJari'; New-Item -Path $k -Force | Out-Null; Set-ItemProperty $k DisplayName 'Sepuluh Jari'; Set-ItemProperty $k DisplayVersion '1.0.0'; Set-ItemProperty $k Publisher 'Sepuluh Jari'; Set-ItemProperty $k DisplayIcon '{ico_s}'; Set-ItemProperty $k InstallLocation '{dir_s}'; Set-ItemProperty $k UninstallString '\"{uninst_s}\"'; Set-ItemProperty $k EstimatedSize {size_kb} -Type DWord;"
            ));
        }

        let _ = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
            .status();

        self.step = Step::Finished;
    }
}

impl eframe::App for SetupWizard {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::WHITE).inner_margin(egui::Margin::same(22)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_tex {
                        ui.image((tex.id(), Vec2::splat(60.0)));
                        ui.add_space(12.0);
                    }
                    ui.vertical(|ui| {
                        ui.heading(egui::RichText::new("Sepuluh Jari 1.0 Setup").strong().size(21.0));
                        ui.label(
                            egui::RichText::new("Aplikasi Belajar Mengetik 10 Jari — Native Rust + egui")
                                .color(Color32::from_rgb(0x47, 0x55, 0x69)),
                        );
                    });
                });

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(12.0);

                match &self.step {
                    Step::Welcome => {
                        ui.strong("Lokasi Instalasi:");
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.install_dir).desired_width(360.0));
                            if ui.button("Pilih...").clicked() {
                                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                    self.install_dir = folder.join("Sepuluh Jari").to_string_lossy().to_string();
                                }
                            }
                        });
                        ui.add_space(14.0);
                        ui.strong("Opsi Instalasi:");
                        ui.checkbox(&mut self.create_start_menu, "Buat shortcut di Windows Start Menu");
                        ui.checkbox(&mut self.create_desktop, "Buat shortcut di Desktop");
                        ui.checkbox(&mut self.register_uninstall, "Daftarkan di Windows Installed Apps (Add/Remove Programs)");

                        ui.add_space(28.0);
                        ui.separator();
                        ui.add_space(10.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_sized(
                                    [120.0, 34.0],
                                    egui::Button::new(egui::RichText::new("Install").color(Color32::WHITE).strong())
                                        .fill(Color32::from_rgb(0x23, 0x51, 0xF5)),
                                )
                                .clicked()
                            {
                                self.run_install();
                            }
                            if ui.add_sized([95.0, 34.0], egui::Button::new("Batal")).clicked() {
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        });
                    }
                    Step::Finished => {
                        ui.label(
                            egui::RichText::new("✓  Sepuluh Jari 1.0 berhasil diinstal!")
                                .color(Color32::from_rgb(0x16, 0x80, 0x34))
                                .strong()
                                .size(16.0),
                        );
                        ui.add_space(8.0);
                        ui.label(format!("Lokasi: {}", self.install_dir));
                        ui.add_space(14.0);
                        ui.checkbox(&mut self.launch_after, "Jalankan Sepuluh Jari sekarang");

                        ui.add_space(46.0);
                        ui.separator();
                        ui.add_space(10.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_sized(
                                    [120.0, 34.0],
                                    egui::Button::new(egui::RichText::new("Selesai").color(Color32::WHITE).strong())
                                        .fill(Color32::from_rgb(0x26, 0xA6, 0x38)),
                                )
                                .clicked()
                            {
                                if self.launch_after {
                                    let exe = PathBuf::from(self.install_dir.trim()).join("Sepuluh Jari.exe");
                                    let _ = Command::new("explorer.exe").arg(exe).spawn();
                                }
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        });
                    }
                    Step::Error(msg) => {
                        ui.colored_label(Color32::from_rgb(0xCC, 0x22, 0x22), msg);
                        ui.add_space(20.0);
                        if ui.button("Kembali").clicked() {
                            self.step = Step::Welcome;
                        }
                    }
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Sepuluh Jari 1.0 — Setup Wizard")
        .with_inner_size([500.0, 350.0])
        .with_resizable(false);

    if let Ok(img) = image::load_from_memory(LOGO_PNG) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        viewport = viewport.with_icon(Arc::new(egui::IconData {
            rgba: rgba.into_raw(),
            width: w,
            height: h,
        }));
    }

    eframe::run_native(
        "Sepuluh Jari Setup",
        eframe::NativeOptions { viewport, ..Default::default() },
        Box::new(|cc| Ok(Box::new(SetupWizard::new(cc)))),
    )
}
