//! Pomodorust: basit bir pomodoro sayacı (egui / eframe).
//!
//! Akış: çalışma -> kısa mola -> çalışma -> ... her `uzun_mola_araligi` çalışmada bir uzun mola.
//! Süre gerçek saatten (Instant) hesaplanır; kare hızına bağlı değildir.

// Windows'ta sürüm derlemesinde arkada boş komut penceresi açılmasın.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod metin;
mod ses;

use eframe::egui;
use metin::{Dil, Metin};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Arayüz bu boyuta (nokta) göre tasarlandı; pencere büyüdükçe her şey aynı oranda büyür.
const TEMEL_BOYUT: egui::Vec2 = egui::vec2(360.0, 300.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Evre {
    Calisma,
    KisaMola,
    UzunMola,
}

impl Evre {
    fn ad(self, m: &Metin) -> &'static str {
        match self {
            Evre::Calisma => m.calisma,
            Evre::KisaMola => m.kisa_mola,
            Evre::UzunMola => m.uzun_mola,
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

/// Kullanıcının değiştirebildiği ayarlar. Diske kaydedilir.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)] // kayıtta olmayan alan varsayılanını alır: yeni ayar eklemek eski kaydı bozmaz
struct Ayarlar {
    calisma_dk: u32,
    kisa_mola_dk: u32,
    uzun_mola_dk: u32,
    uzun_mola_araligi: u32,
    ses_acik: bool,
    dil: Dil,
}

impl Default for Ayarlar {
    fn default() -> Self {
        Self {
            calisma_dk: 25,
            kisa_mola_dk: 5,
            uzun_mola_dk: 15,
            uzun_mola_araligi: 4,
            ses_acik: true,
            dil: Dil::sistemden(),
        }
    }
}

/// Diske yazılan her şey.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kayit {
    ayarlar: Ayarlar,
    /// Ömür boyu tamamlanan (süresi dolan) çalışma sayısı.
    toplam_biten: u64,
}

struct Pomodoro {
    ayarlar: Ayarlar,
    evre: Evre,
    /// Bu evrede, duraklatmalar dahil, harcanmış süre.
    gecen: Duration,
    /// Sayaç çalışıyorsa son başlatma anı.
    baslangic: Option<Instant>,
    /// Bu oturumda tamamlanan çalışma turu sayısı (uzun molayı bu belirler).
    biten_calisma: u32,
    /// Ömür boyu tamamlanan çalışma sayısı.
    toplam_biten: u64,
    ayarlar_acik: bool,
    /// Kurulu zilin çalacağı an ve sesli olup olmadığı.
    alarm: Option<(Instant, bool)>,
    /// Her yeni zil kurulumunda artar. Uyanan zil iş parçacığı sayının
    /// değiştiğini görürse (duraklatıldı, atlandı...) çalmadan çıkar.
    alarm_nesli: Arc<AtomicU64>,
}

impl Pomodoro {
    fn yeni(kayit: Kayit) -> Self {
        Self {
            ayarlar: kayit.ayarlar,
            evre: Evre::Calisma,
            gecen: Duration::ZERO,
            baslangic: None,
            biten_calisma: 0,
            toplam_biten: kayit.toplam_biten,
            ayarlar_acik: false,
            alarm: None,
            alarm_nesli: Arc::new(AtomicU64::new(0)),
        }
    }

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
                    self.toplam_biten += 1;
                }
                if self.biten_calisma > 0 && self.biten_calisma.is_multiple_of(self.ayarlar.uzun_mola_araligi.max(1)) {
                    Evre::UzunMola
                } else {
                    Evre::KisaMola
                }
            }
            Evre::KisaMola | Evre::UzunMola => Evre::Calisma,
        };
        self.sifirla();
    }

    /// Süre dolduğunda dikkat isteyip zil çalacak arka plan iş parçacığını kurar ya da iptal eder.
    ///
    /// Neden ayrı iş parçacığı: pencere simge durumundayken eframe `ui`yı hiç çağırmaz,
    /// yani süre dolduğunu ancak pencere açılınca fark ederdik. İş parçacığı ise uyur ve
    /// tam zamanında uyanır.
    fn alarmi_guncelle(&mut self, ctx: &egui::Context) {
        let istenen = self
            .baslangic
            .map(|b| (b + self.evre_suresi().saturating_sub(self.gecen), self.ayarlar.ses_acik));
        if istenen == self.alarm {
            return; // zaten doğru kurulu
        }
        // Sayıyı artırmak, önceki kurulumu geçersiz kılar.
        let nesil = self.alarm_nesli.fetch_add(1, Ordering::SeqCst) + 1;
        self.alarm = istenen;

        let Some((an, sesli)) = istenen else { return };
        let zil = if self.evre == Evre::Calisma { ses::Zil::CalismaBitti } else { ses::Zil::MolaBitti };
        let nesil_sayaci = Arc::clone(&self.alarm_nesli);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            std::thread::sleep(an.saturating_duration_since(Instant::now()));
            if nesil_sayaci.load(Ordering::SeqCst) != nesil {
                return; // bu arada duraklatıldı, atlandı ya da süre değişti
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
            ctx.request_repaint();
            if sesli {
                ses::cal(zil);
            }
        });
    }

    fn ana_gorunum(&mut self, ui: &mut egui::Ui, kalan: Duration) {
        let m = self.ayarlar.dil.metin();
        ui.vertical_centered(|ui| {
            ui.add_space(12.0);
            ui.label(egui::RichText::new(self.evre.ad(m)).size(22.0).color(self.evre.renk()));
            ui.label(egui::RichText::new(sure_yazisi(kalan)).size(72.0).monospace().strong());

            let oran = 1.0 - kalan.as_secs_f32() / self.evre_suresi().as_secs_f32().max(1.0);
            ui.add(egui::ProgressBar::new(oran).fill(self.evre.renk()).desired_width(260.0));
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                // Düğmeleri ortalamak için kabaca boşluk (90 + 70 + 70 + aralıklar).
                ui.add_space((ui.available_width() - 250.0).max(0.0) / 2.0);
                let yazi = if self.calisiyor() { m.duraklat } else { m.baslat };
                if ui.add_sized([90.0, 32.0], egui::Button::new(yazi)).clicked() {
                    self.baslat_duraklat();
                }
                if ui.add_sized([70.0, 32.0], egui::Button::new(m.sifirla)).clicked() {
                    self.sifirla();
                }
                if ui.add_sized([70.0, 32.0], egui::Button::new(m.atla)).clicked() {
                    self.sonraki_evre(false);
                }
            });

            ui.add_space(8.0);
            ui.label(format!(
                "{}: {} · {}: {}",
                m.bu_oturum, self.biten_calisma, m.toplam, self.toplam_biten
            ));
            ui.small(m.kisayollar);
            ui.add_space(8.0);
            if ui.button(m.ayarlar).clicked() {
                self.ayarlar_acik = true;
            }
        });
    }

    fn ayarlar_gorunumu(&mut self, ui: &mut egui::Ui) {
        let m = self.ayarlar.dil.metin();
        let a = &mut self.ayarlar;
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(8.0);
            ui.heading(m.ayarlar);
            ui.add_space(8.0);
            ui.add(egui::Slider::new(&mut a.calisma_dk, 1..=90).text(m.calisma_dk));
            ui.add(egui::Slider::new(&mut a.kisa_mola_dk, 1..=30).text(m.kisa_mola_dk));
            ui.add(egui::Slider::new(&mut a.uzun_mola_dk, 1..=60).text(m.uzun_mola_dk));
            ui.add(egui::Slider::new(&mut a.uzun_mola_araligi, 1..=8).text(m.uzun_mola_araligi));
            ui.add_space(8.0);
            ui.checkbox(&mut a.ses_acik, m.ses);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(format!("{}:", m.dil));
                for dil in [Dil::Tr, Dil::En] {
                    ui.radio_value(&mut a.dil, dil, dil.ad());
                }
            });
            ui.add_space(12.0);
            if ui.button(m.geri).clicked() {
                self.ayarlar_acik = false;
            }
        });
    }
}

fn sure_yazisi(d: Duration) -> String {
    let s = d.as_secs();
    format!("{:02}:{:02}", s / 60, s % 60)
}

/// Pencere boyutuna göre yakınlaştırma çarpanını ayarlar: arayüz `TEMEL_BOYUT`a sığacak
/// kadar büyür ya da küçülür, en-boy oranı korunur.
fn olcegi_ayarla(ctx: &egui::Context) {
    let zum = ctx.zoom_factor();
    // Pencerenin, zum 1 olsaydı nokta cinsinden boyutu.
    let boyut = ctx.content_rect().size() * zum;
    let hedef = (boyut.x / TEMEL_BOYUT.x).min(boyut.y / TEMEL_BOYUT.y).clamp(0.5, 5.0);
    if (hedef - zum).abs() > 0.01 {
        ctx.set_zoom_factor(hedef);
    }
}

impl eframe::App for Pomodoro {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        olcegi_ayarla(&ctx);

        // Süre doldu mu? (Dikkat isteme ve zil, `alarmi_guncelle`nin iş parçacığında.)
        if self.calisiyor() && self.kalan().is_zero() {
            // Zili iptal etmeden unut: o anda çalıyor olabilir.
            self.alarm = None;
            self.sonraki_evre(true);
        }

        let m = self.ayarlar.dil.metin();
        let kalan = self.kalan();
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{} · {}",
            sure_yazisi(kalan),
            self.evre.ad(m)
        )));

        if self.ayarlar_acik {
            egui::CentralPanel::default().show(ui, |ui| self.ayarlar_gorunumu(ui));
        } else {
            // Klavye: boşluk = başlat/duraklat, R = sıfırla, S = atla (yalnız ana görünümde)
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
            egui::CentralPanel::default().show(ui, |ui| self.ana_gorunum(ui, kalan));
        }

        self.alarmi_guncelle(&ctx);

        // Sayaç çalışırken saniyede birkaç kez yeniden çiz; dururken hiç (işlemci boşta kalır).
        if self.calisiyor() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let kayit = Kayit { ayarlar: self.ayarlar, toplam_biten: self.toplam_biten };
        eframe::set_value(storage, eframe::APP_KEY, &kayit);
    }
}

fn main() -> eframe::Result {
    let ikon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/ikon.png"))
        .expect("assets/ikon.png geçerli bir PNG değil");
    let secenekler = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("pomodorust") // kayıt klasörünün adı da bu
            .with_icon(ikon)
            .with_inner_size(TEMEL_BOYUT)
            .with_min_inner_size(TEMEL_BOYUT * 0.8),
        ..Default::default()
    };
    eframe::run_native(
        "Pomodorust",
        secenekler,
        Box::new(|cc| {
            // Ölçeği pencere boyutu belirliyor; Ctrl +/- ile elle yakınlaştırma kapalı.
            cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
            let kayit: Kayit = cc
                .storage
                .and_then(|s| eframe::get_value(s, eframe::APP_KEY))
                .unwrap_or_default();
            Ok(Box::new(Pomodoro::yeni(kayit)))
        }),
    )
}

#[cfg(test)]
mod testler {
    use super::*;

    fn yeni_sayac() -> Pomodoro {
        Pomodoro::yeni(Kayit::default())
    }

    #[test]
    fn dort_calismadan_sonra_uzun_mola() {
        let mut p = yeni_sayac();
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
        let mut p = yeni_sayac();
        p.sonraki_evre(false);
        assert_eq!(p.evre, Evre::KisaMola);
        assert_eq!(p.biten_calisma, 0);
        assert_eq!(p.toplam_biten, 0);
    }

    #[test]
    fn toplam_kayittan_devam_eder() {
        let mut p = Pomodoro::yeni(Kayit { toplam_biten: 41, ..Default::default() });
        p.sonraki_evre(true); // çalışma bitti -> sayılır
        p.sonraki_evre(true); // mola bitti -> sayılmaz
        assert_eq!(p.toplam_biten, 42);
        assert_eq!(p.biten_calisma, 1);
    }

    #[test]
    fn eski_kayit_okunur() {
        // Alanı eksik bir kayıt (ör. eski sürümden) hata vermeden okunmalı.
        let k: Kayit = ron::from_str("(toplam_biten: 7)").unwrap();
        assert_eq!(k.toplam_biten, 7);
        assert_eq!(k.ayarlar.calisma_dk, 25);
    }

    #[test]
    fn sure_bicimi() {
        assert_eq!(sure_yazisi(Duration::from_secs(25 * 60)), "25:00");
        assert_eq!(sure_yazisi(Duration::from_secs(61)), "01:01");
    }
}
