# ILANDS

Dynamic Island untuk desktop. Tauri 2 + Rust di backend, Vue 3 + TypeScript di antarmuka.

![ILANDS memutar musik](docs/images/island-music.png)

## Menjalankan dari sumber

Butuh Node 22, Rust stable, dan [prasyarat Tauri](https://tauri.app/start/prerequisites/).

```bash
npm ci
npm run tauri dev
npm run tauri build -- --bundles deb   # atau nsis, dmg, rpm, appimage
```

Membangun installer memerlukan `TAURI_SIGNING_PRIVATE_KEY` (lihat [docs/RELEASING.md](docs/RELEASING.md)).

## Pengujian

```bash
npm test
cargo test --manifest-path src-tauri/Cargo.toml
tests/integration/run.sh src-tauri/target/debug/ilands   # Linux
```

## Struktur

| Folder | Isi |
|---|---|
| `src-tauri/` | Backend Rust: jendela, media, lirik, sistem, updater |
| `src/` | Island dan Settings Center (components, views, stores, composables, services, settings) |
| `website/` | Website resmi |
| `packaging/` | Paket Arch dan Flatpak |

Baca [docs/INSTALL.md](docs/INSTALL.md), [docs/LIMITATIONS.md](docs/LIMITATIONS.md), dan [SECURITY.md](SECURITY.md).
