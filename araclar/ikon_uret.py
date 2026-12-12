#!/usr/bin/env python3
"""Pomodorust ikonunu çizer: pas renginde bir domates.

Yalnız standart kütüphane kullanır (PIL gerekmez). Çıktı:
  assets/ikon.png  (256x256, pencere ikonu)
  assets/ikon.ico  (16..256, Windows .exe ikonu)

Çalıştırma (repo kökünden):  python3 araclar/ikon_uret.py
"""

import math
import struct
import zlib
from pathlib import Path

ALT_ORNEK = 4  # kenar yumuşatma: her piksel 4x4 alt noktadan örneklenir


def renk_karistir(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def nokta_rengi(x, y):
    """(x, y) 0..1 aralığında; RGBA (0..1) döner, boşsa None."""
    # Sap ve yapraklar (gövdenin üstünde çizilir).
    cx, cy = 0.5, 0.25
    dx, dy = x - cx, y - cy
    # Sap: kısa, hafif eğik dikdörtgen.
    if abs(dx + (y - 0.12) * 0.25) < 0.035 and 0.07 < y < 0.25:
        return (0.27, 0.45, 0.18, 1.0)
    # 5 yaprak: merkezden dışa uzanan elipsler.
    for k in range(5):
        aci = -math.pi / 2 + k * 2 * math.pi / 5 + math.pi / 5
        ux, uy = math.cos(aci), math.sin(aci) * 0.55  # yaprakları yassılt
        boy = math.hypot(ux, uy)
        ux, uy = ux / boy, uy / boy
        boyuna = dx * ux + dy * uy
        enine = -dx * uy + dy * ux
        if 0 < boyuna < 0.21 and (enine / 0.05) ** 2 + ((boyuna - 0.105) / 0.105) ** 2 < 1:
            return (0.36, 0.62, 0.25, 1.0)

    # Gövde: biraz yassı daire.
    gx, gy = (x - 0.5) / 0.43, (y - 0.57) / 0.38
    r = math.hypot(gx, gy)
    if r < 1.0:
        koyu = (0.55, 0.16, 0.06)   # pas, gölge
        orta = (0.80, 0.29, 0.10)   # pas turuncusu
        acik = (0.96, 0.55, 0.30)   # parlama
        # Işık sol üstten: o yöne yakın noktalar açık.
        isik = max(0.0, 1.0 - math.hypot(gx + 0.45, gy + 0.45) / 1.2)
        c = renk_karistir(orta, koyu, min(1.0, r ** 3))
        c = renk_karistir(c, acik, isik ** 2 * 0.8)
        return (*c, 1.0)
    return None


def ciz(boyut):
    satirlar = []
    for py in range(boyut):
        satir = bytearray([0])  # PNG satır filtresi: yok
        for px in range(boyut):
            rt = gt = bt = at = 0.0
            for sy in range(ALT_ORNEK):
                for sx in range(ALT_ORNEK):
                    x = (px + (sx + 0.5) / ALT_ORNEK) / boyut
                    y = (py + (sy + 0.5) / ALT_ORNEK) / boyut
                    c = nokta_rengi(x, y)
                    if c:
                        rt += c[0]
                        gt += c[1]
                        bt += c[2]
                        at += 1
            n = ALT_ORNEK * ALT_ORNEK
            if at:
                satir += bytes([round(rt / at * 255), round(gt / at * 255), round(bt / at * 255), round(at / n * 255)])
            else:
                satir += bytes(4)
        satirlar.append(bytes(satir))
    return b"".join(satirlar)


def png(boyut):
    def parca(tur, veri):
        return struct.pack(">I", len(veri)) + tur + veri + struct.pack(">I", zlib.crc32(tur + veri))

    ihdr = struct.pack(">IIBBBBB", boyut, boyut, 8, 6, 0, 0, 0)  # 8 bit RGBA
    return (b"\x89PNG\r\n\x1a\n" + parca(b"IHDR", ihdr)
            + parca(b"IDAT", zlib.compress(ciz(boyut), 9)) + parca(b"IEND", b""))


def ico(boyutlar):
    """İçinde PNG taşıyan .ico (Windows Vista ve sonrası destekler)."""
    resimler = [png(b) for b in boyutlar]
    baslik = struct.pack("<HHH", 0, 1, len(resimler))
    konum = 6 + 16 * len(resimler)
    dizin = b""
    for b, veri in zip(boyutlar, resimler):
        dizin += struct.pack("<BBBBHHII", b % 256, b % 256, 0, 0, 1, 32, len(veri), konum)
        konum += len(veri)
    return baslik + dizin + b"".join(resimler)


if __name__ == "__main__":
    hedef = Path(__file__).resolve().parent.parent / "assets"
    hedef.mkdir(exist_ok=True)
    (hedef / "ikon.png").write_bytes(png(256))
    (hedef / "ikon.ico").write_bytes(ico([16, 24, 32, 48, 64, 128, 256]))
    print("yazıldı:", hedef / "ikon.png", hedef / "ikon.ico")
