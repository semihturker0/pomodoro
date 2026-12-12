//! Bildirim sesleri. Ses dosyası yok: dalga biçimini burada sayılarla üretiyoruz.

use std::num::NonZero;
use std::time::Duration;

const ORNEK_HIZI: u32 = 44_100; // saniyede örnek sayısı

#[derive(Clone, Copy, Debug)]
pub enum Zil {
    /// Yükselen üç nota: "mola zamanı".
    CalismaBitti,
    /// İnen iki nota: "işe dön".
    MolaBitti,
}

impl Zil {
    /// (frekans Hz, başlama anı sn) listesi.
    fn notalar(self) -> &'static [(f32, f32)] {
        match self {
            Zil::CalismaBitti => &[(784.0, 0.0), (1046.5, 0.18), (1318.5, 0.36)], // Sol, Do, Mi
            Zil::MolaBitti => &[(1046.5, 0.0), (784.0, 0.22)],                    // Do, Sol
        }
    }
}

/// Notaları üst üste bindirip tek kanallı örnek dizisi üretir.
/// Her nota hızla yükselir, sonra çan gibi yavaşça söner.
fn ornekler(zil: Zil) -> Vec<f32> {
    let notalar = zil.notalar();
    let son_baslangic = notalar.iter().map(|n| n.1).fold(0.0, f32::max);
    let toplam = ((son_baslangic + 1.2) * ORNEK_HIZI as f32) as usize;
    let mut v = vec![0.0_f32; toplam];
    for &(frekans, baslangic) in notalar {
        let ilk = (baslangic * ORNEK_HIZI as f32) as usize;
        for (i, ornek) in v.iter_mut().enumerate().skip(ilk) {
            let t = (i - ilk) as f32 / ORNEK_HIZI as f32;
            let zarf = (t * 400.0).min(1.0) * (-t * 4.0).exp();
            let aci = std::f32::consts::TAU * frekans * t;
            *ornek += 0.2 * zarf * (aci.sin() + 0.3 * (2.0 * aci).sin());
        }
    }
    v
}

/// Sesi çalar ve bitene kadar bekler: çağıran iş parçacığını bloklar.
/// Ses aygıtı yoksa sessizce hiçbir şey yapmaz.
pub fn cal(zil: Zil) {
    let Ok(mut cikis) = rodio::DeviceSinkBuilder::open_default_sink() else {
        return;
    };
    cikis.log_on_drop(false);
    let v = ornekler(zil);
    let sure = Duration::from_secs_f32(v.len() as f32 / ORNEK_HIZI as f32);
    let kanal = NonZero::new(1).unwrap();
    let hiz = NonZero::new(ORNEK_HIZI).unwrap();
    cikis.mixer().add(rodio::buffer::SamplesBuffer::new(kanal, hiz, v));
    std::thread::sleep(sure);
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ses_kirpilmaz() {
        // Örnekler -1..1 dışına çıkarsa hoparlörde cızırtı olur.
        for zil in [Zil::CalismaBitti, Zil::MolaBitti] {
            let v = ornekler(zil);
            assert!(!v.is_empty());
            assert!(v.iter().all(|s| s.abs() < 1.0), "{zil:?} kırpılıyor");
        }
    }
}
