# Pomodorust

Rust ve [egui](https://github.com/emilk/egui) (eframe) ile yazılmış basit, hafif bir masaüstü pomodoro sayacı.

![Pomodorust](assets/ekran-goruntusu.png)

- 25 dk çalışma, 5 dk kısa mola, her 4 çalışmada bir 15 dk uzun mola (ayarlardan değişir)
- Başlat / duraklat, sıfırla, atla; kalan süre pencere başlığında
- Süre bitince bildirim sesi çalar ve pencere dikkat ister (pencere küçültülmüş olsa bile)
- Tamamlanan pomodoro sayısı: bu oturum ve ömür boyu toplam (atlananlar sayılmaz)
- Türkçe ve İngilizce arayüz (ilk açılışta sistem dilinden seçilir)
- Pencere büyüyüp küçüldükçe arayüz aynı oranda ölçeklenir
- Ayarlar, dil ve toplam sayaç diske kaydedilir
- Klavye: `Boşluk` başlat/duraklat · `R` sıfırla · `S` atla
- Süre gerçek saatten hesaplanır; sayaç dururken işlemci boşta kalır

## İndirme

[Releases](https://github.com/semihturker0/pomodorust/releases/latest) sayfasından:

| Sistem | Dosya |
|---|---|
| Windows | `pomodorust-windows-x86_64.exe`: indir, çift tıkla |
| macOS (Intel ve Apple Silicon) | `pomodorust-macos.zip`: aç, `Pomodorust.app`'i Uygulamalar'a sürükle |
| Linux (çoğu PC) | `pomodorust-linux-x86_64.tar.gz` |
| Linux (ARM: Raspberry Pi 4/5 64 bit vb.) | `pomodorust-linux-aarch64.tar.gz` |

**Linux:** arşivi açıp `./pomodorust` ile çalıştır; menüye eklemek için `./kur.sh` (sudo gerekmez,
kaldırmak için `./kur.sh --kaldir`). glibc 2.35 ve üstü gerekir: Ubuntu 22.04+, Debian 12+, Fedora 36+,
Mint 21+, Arch ve türevleri.

**macOS:** uygulama Apple geliştirici imzası taşımadığı için ilk açılışta engellenir.
Sistem Ayarları > Gizlilik ve Güvenlik > "Yine de Aç" ile bir kez izin ver
ya da Terminal'de: `xattr -dr com.apple.quarantine /Applications/Pomodorust.app`

**Windows:** SmartScreen "Windows bilgisayarınızı korudu" derse: Ek bilgi > Yine de çalıştır.

## Kaynaktan çalıştırma

```sh
cargo run --release
```

Linux'ta derleme için X11/Wayland geliştirme paketleri ve `libasound2-dev` (Debian/Ubuntu) gerekir.

## Test

```sh
cargo test
```

## İkon

`assets/ikon.png` ve `assets/ikon.ico`, `araclar/ikon_uret.py` ile üretilir (yalnız Python standart kütüphanesi):

```sh
python3 araclar/ikon_uret.py
```

## Lisans

[MIT](LICENSE)
