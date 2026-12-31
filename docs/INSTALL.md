# Instalasi

Unduh dari halaman [Releases](https://github.com/RafaelSitompoel/-ILANDS-Dekstop/releases).

| Sistem | File | Perintah |
|---|---|---|
| Windows | `*-setup.exe` | jalankan (tanpa hak administrator) |
| macOS | `.dmg` (x64 = Intel, aarch64 = Apple Silicon) | seret ke Applications |
| Ubuntu / Debian | `.deb` | `sudo apt install ./ILANDS_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./ILANDS-*.rpm` |
| Arch | `.pkg.tar.zst` | `sudo pacman -U ilands-*.pkg.tar.zst` |
| Semua Linux | `.AppImage` | `chmod +x` lalu jalankan |
| Flatpak | `.flatpak` | `flatpak install --user ILANDS_*.flatpak` |

Cocokkan file dengan `SHA256SUMS`: `sha256sum -c SHA256SUMS --ignore-missing`.

Tanpa sertifikat berbayar, Windows SmartScreen dan macOS Gatekeeper akan memberi peringatan.

## Spotify (opsional)

1. Buat aplikasi di <https://developer.spotify.com/dashboard>.
2. Isi Redirect URI `http://127.0.0.1:43821/callback`.
3. Salin Client ID ke Settings > Spotify, lalu Hubungkan.
