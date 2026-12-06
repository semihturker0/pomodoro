//! Basit bir pomodoro sayacı (egui / eframe).
//!
//! Akış: çalışma -> kısa mola -> çalışma -> ... her `uzun_mola_araligi` çalışmada bir uzun mola.
//! Süre gerçek saatten (Instant) hesaplanır; kare hızına bağlı değildir.

// Windows'ta sürüm derlemesinde arkada boş komut penceresi açılmasın.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Evre {
    Calisma,
    KisaMola,
    UzunMola,
}

impl Evre {
    fn ad(self) -> &'static str {
        match self {
            Evre::Calisma => "Çalışma",
            Evre::KisaMola => "Kısa mola",
            Evre::UzunMola => "Uzun mola",
        }
    }

    fn renk(self) -> egui::Color32 {
        match self {
            Evre::Calisma => egui::Color32::from_rgb(214, 96, 77),
            Evre::KisaMola => egui::Color32::from_rgb(98, 168, 140),
            Evre::UzunMola => egui::Color32::from_rgb(96, 132, 196),
        }
    }
}

/// Kullanıcının değiştirebildiği süreler (dakika).
struct Ayarlar {
    calisma_dk: u32,
    kisa_mola_dk: u32,
    uzun_mola_dk: u32,
    uzun_mola_araligi: u32,
}

impl Default for Ayarlar {
    fn default() -> Self {
        Self { calisma_dk: 25, kisa_mola_dk: 5, uzun_mola_dk: 15, uzun_mola_araligi: 4 }
    }
}

struct Pomodoro {
    ayarlar: Ayarlar,
    evre: Evre,
    /// Bu evrede, duraklatmalar dahil, harcanmış süre.
    gecen: Duration,
    /// Sayaç çalışıyorsa son başlatma anı.
    baslangic: Option<Instant>,
    /// Tamamlanan çalışma turu sayısı.
    biten_calisma: u32,
    ayarlar_acik: bool,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            ayarlar: Ayarlar::default(),
            evre: Evre::Calisma,
            gecen: Duration::ZERO,
            baslangic: None,
            biten_calisma: 0,
            ayarlar_acik: false,
        }
    }
}

impl Pomodoro {
    fn evre_suresi(&self) -> Duration {
        let dk = match self.evre {
            Evre::Calisma => self.ayarlar.calisma_dk,
            Evre::KisaMola => self.ayarlar.kisa_mola_dk,
            Evre::UzunMola => self.ayarlar.uzun_mola_dk,
        };
        Duration::from_secs(u64::from(dk) * 60)
    }

    fn toplam_gecen(&self) -> Duration {
        self.gecen + self.baslangic.map_or(Duration::ZERO, |b| b.elapsed())
    }

    fn kalan(&self) -> Duration {
        self.evre_suresi().saturating_sub(self.toplam_gecen())
    }

    fn calisiyor(&self) -> bool {
        self.baslangic.is_some()
    }

    fn baslat_duraklat(&mut self) {
        match self.baslangic.take() {
            Some(b) => self.gecen += b.elapsed(),
            None => self.baslangic = Some(Instant::now()),
        }
    }

    fn sifirla(&mut self) {
        self.gecen = Duration::ZERO;
        self.baslangic = None;
    }

    /// Evreyi bitirip sıradakine geçer. `kendiliginden`: süre doldu mu, yoksa kullanıcı mı atladı.
    fn sonraki_evre(&mut self, kendiliginden: bool) {
        self.evre = match self.evre {
            Evre::Calisma => {
                if kendiliginden {
                    self.biten_calisma += 1;
                }
                if self.biten_calisma > 0 && self.biten_calisma % self.ayarlar.uzun_mola_araligi.max(1) == 0 {
                    Evre::UzunMola
                } else {
                    Evre::KisaMola
                }
            }
            Evre::KisaMola | Evre::UzunMola => Evre::Calisma,
        };
        self.sifirla();
    }
}

fn sure_yazisi(d: Duration) -> String {
    let s = d.as_secs();
    format!("{:02}:{:02}", s / 60, s % 60)
}

impl eframe::App for Pomodoro {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Süre doldu mu?
        if self.calisiyor() && self.kalan().is_zero() {
            self.sonraki_evre(true);
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
        }

        let kalan = self.kalan();
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{} · {}",
            sure_yazisi(kalan),
            self.evre.ad()
        )));

        // Klavye: boşluk = başlat/duraklat, R = sıfırla, S = atla
        let (bosluk, r, s) = ctx.input(|i| {
            (i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::R), i.key_pressed(egui::Key::S))
        });
        if bosluk {
            self.baslat_duraklat();
        }
        if r {
            self.sifirla();
        }
        if s {
            self.sonraki_evre(false);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(12.0);
                ui.label(egui::RichText::new(self.evre.ad()).size(22.0).color(self.evre.renk()));
                ui.label(egui::RichText::new(sure_yazisi(kalan)).size(72.0).monospace().strong());

                let oran = 1.0 - kalan.as_secs_f32() / self.evre_suresi().as_secs_f32().max(1.0);
                ui.add(egui::ProgressBar::new(oran).fill(self.evre.renk()).desired_width(260.0));
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    // Düğmeleri ortalamak için kabaca boşluk.
                    ui.add_space((ui.available_width() - 250.0).max(0.0) / 2.0);
                    let yazi = if self.calisiyor() { "Duraklat" } else { "Başlat" };
                    if ui.add_sized([90.0, 32.0], egui::Button::new(yazi)).clicked() {
                        self.baslat_duraklat();
                    }
                    if ui.add_sized([70.0, 32.0], egui::Button::new("Sıfırla")).clicked() {
                        self.sifirla();
                    }
                    if ui.add_sized([70.0, 32.0], egui::Button::new("Atla")).clicked() {
                        self.sonraki_evre(false);
                    }
                });

                ui.add_space(8.0);
                ui.label(format!("Tamamlanan çalışma: {}", self.biten_calisma));
                ui.small("Boşluk: başlat/duraklat · R: sıfırla · S: atla");
                ui.add_space(8.0);
                ui.checkbox(&mut self.ayarlar_acik, "Ayarlar");
            });

            if self.ayarlar_acik {
                ui.separator();
                let a = &mut self.ayarlar;
                ui.add(egui::Slider::new(&mut a.calisma_dk, 1..=90).text("çalışma (dk)"));
                ui.add(egui::Slider::new(&mut a.kisa_mola_dk, 1..=30).text("kısa mola (dk)"));
                ui.add(egui::Slider::new(&mut a.uzun_mola_dk, 1..=60).text("uzun mola (dk)"));
                ui.add(egui::Slider::new(&mut a.uzun_mola_araligi, 1..=8).text("uzun mola her (tur)"));
            }
        });

        // Sayaç çalışırken saniyede birkaç kez yeniden çiz; dururken hiç (işlemci boşta kalır).
        if self.calisiyor() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}

fn main() -> eframe::Result {
    let secenekler = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([360.0, 340.0])
            .with_min_inner_size([300.0, 280.0]),
        ..Default::default()
    };
    eframe::run_native("Pomodoro", secenekler, Box::new(|_cc| Ok(Box::new(Pomodoro::default()))))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn dort_calismadan_sonra_uzun_mola() {
        let mut p = Pomodoro::default();
        let mut sira = Vec::new();
        for _ in 0..8 {
            p.sonraki_evre(true);
            sira.push(p.evre);
        }
        use Evre::*;
        assert_eq!(sira, vec![KisaMola, Calisma, KisaMola, Calisma, KisaMola, Calisma, UzunMola, Calisma]);
        assert_eq!(p.biten_calisma, 4);
    }

    #[test]
    fn atlamak_turu_saymaz() {
        let mut p = Pomodoro::default();
        p.sonraki_evre(false);
        assert_eq!(p.evre, Evre::KisaMola);
        assert_eq!(p.biten_calisma, 0);
    }

    #[test]
    fn sure_bicimi() {
        assert_eq!(sure_yazisi(Duration::from_secs(25 * 60)), "25:00");
        assert_eq!(sure_yazisi(Duration::from_secs(61)), "01:01");
    }
}
