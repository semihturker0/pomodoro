//! Derlemeden önce çalışır. Windows'ta ikonu .exe dosyasının içine gömer
//! (Gezgin'de ve masaüstü kısayolunda görünen ikon budur; pencere ikonu ayrıca main.rs'te).

fn main() {
    println!("cargo:rerun-if-changed=assets/ikon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/ikon.ico")
            .compile()
            .expect("Windows kaynak dosyası derlenemedi");
    }
}
