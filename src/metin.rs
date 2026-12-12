//! Arayüz metinleri: Türkçe ve İngilizce.
//!
//! Yeni bir metin eklemek için: `Metin`e alan ekle, sonra `TR` ve `EN`e karşılığını yaz.
//! Birini unutursan derleyici hata verir; çeviri eksik kalamaz.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Dil {
    Tr,
    En,
}

impl Dil {
    /// Sistem dili Türkçeyse Türkçe, değilse İngilizce.
    pub fn sistemden() -> Self {
        match sys_locale::get_locale() {
            Some(yerel) if yerel.to_lowercase().starts_with("tr") => Dil::Tr,
            _ => Dil::En,
        }
    }

    pub fn metin(self) -> &'static Metin {
        match self {
            Dil::Tr => &TR,
            Dil::En => &EN,
        }
    }

    /// Dil seçicide görünen ad: her dil kendi dilinde yazılır.
    pub fn ad(self) -> &'static str {
        match self {
            Dil::Tr => "Türkçe",
            Dil::En => "English",
        }
    }
}

pub struct Metin {
    pub calisma: &'static str,
    pub kisa_mola: &'static str,
    pub uzun_mola: &'static str,
    pub baslat: &'static str,
    pub duraklat: &'static str,
    pub sifirla: &'static str,
    pub atla: &'static str,
    pub bu_oturum: &'static str,
    pub toplam: &'static str,
    pub kisayollar: &'static str,
    pub ayarlar: &'static str,
    pub geri: &'static str,
    pub calisma_dk: &'static str,
    pub kisa_mola_dk: &'static str,
    pub uzun_mola_dk: &'static str,
    pub uzun_mola_araligi: &'static str,
    pub ses: &'static str,
    pub dil: &'static str,
}

const TR: Metin = Metin {
    calisma: "Çalışma",
    kisa_mola: "Kısa mola",
    uzun_mola: "Uzun mola",
    baslat: "Başlat",
    duraklat: "Duraklat",
    sifirla: "Sıfırla",
    atla: "Atla",
    bu_oturum: "Bu oturum",
    toplam: "Toplam",
    kisayollar: "Boşluk: başlat/duraklat · R: sıfırla · S: atla",
    ayarlar: "Ayarlar",
    geri: "Geri",
    calisma_dk: "çalışma (dk)",
    kisa_mola_dk: "kısa mola (dk)",
    uzun_mola_dk: "uzun mola (dk)",
    uzun_mola_araligi: "uzun mola her (tur)",
    ses: "Süre bitince ses çal",
    dil: "Dil",
};

const EN: Metin = Metin {
    calisma: "Focus",
    kisa_mola: "Short break",
    uzun_mola: "Long break",
    baslat: "Start",
    duraklat: "Pause",
    sifirla: "Reset",
    atla: "Skip",
    bu_oturum: "This session",
    toplam: "All time",
    kisayollar: "Space: start/pause · R: reset · S: skip",
    ayarlar: "Settings",
    geri: "Back",
    calisma_dk: "focus (min)",
    kisa_mola_dk: "short break (min)",
    uzun_mola_dk: "long break (min)",
    uzun_mola_araligi: "long break every (rounds)",
    ses: "Play a sound when time is up",
    dil: "Language",
};
