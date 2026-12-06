# Pomodoro

Rust ve [egui](https://github.com/emilk/egui) (eframe) ile yazılmış basit, hafif bir masaüstü pomodoro sayacı.

- 25 dk çalışma, 5 dk kısa mola, her 4 çalışmada bir 15 dk uzun mola (ayarlardan değişir)
- Başlat / duraklat, sıfırla, atla; kalan süre pencere başlığında
- Süre bitince pencere dikkat ister (görev çubuğunda yanıp söner)
- Klavye: `Boşluk` başlat/duraklat · `R` sıfırla · `S` atla
- Süre gerçek saatten hesaplanır; sayaç dururken işlemci boşta kalır

## Çalıştırma

```sh
cargo run --release
```

Linux, Windows ve macOS'ta çalışır. Linux'ta X11 ya da Wayland masaüstü gerekir.

## Test

```sh
cargo test
```

## Lisans

[MIT](LICENSE)
