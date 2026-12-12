#!/bin/sh
# Pomodorust'u yalnız bu kullanıcı için kurar (sudo gerekmez):
# uygulama menüsünde ikonuyla görünür. Kaldırmak için: ./kur.sh --kaldir
set -e
cd "$(dirname "$0")"
BIN="$HOME/.local/bin"
UYG="$HOME/.local/share/applications"
IKON="$HOME/.local/share/icons/hicolor/256x256/apps"

if [ "$1" = "--kaldir" ]; then
    rm -f "$BIN/pomodorust" "$UYG/pomodorust.desktop" "$IKON/pomodorust.png"
    echo "Kaldırıldı."
    exit 0
fi

mkdir -p "$BIN" "$UYG" "$IKON"
install -m 755 pomodorust "$BIN/pomodorust"
install -m 644 pomodorust.png "$IKON/pomodorust.png"
sed "s|^Exec=.*|Exec=$BIN/pomodorust|" pomodorust.desktop > "$UYG/pomodorust.desktop"
echo "Kuruldu: uygulama menüsünde 'Pomodorust'. Ya da: $BIN/pomodorust"
