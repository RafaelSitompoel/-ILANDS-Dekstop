# Merilis

## Sekali saja

1. **Settings > Secrets and variables > Actions**, tambahkan:
   - `TAURI_SIGNING_PRIVATE_KEY`: seluruh isi file kunci privat.
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: kata sandinya.
2. **Settings > Pages > Source**: GitHub Actions.
3. Simpan cadangan kunci privat. Jika hilang, pengguna lama tidak bisa menerima update.
4. Opsional: secrets `APPLE_*` untuk signing dan notarisasi macOS.

Ganti kunci kapan saja sebelum rilis pertama: `npx tauri signer generate -w ilands.key`, lalu tempel kunci publik ke `src-tauri/tauri.conf.json`.

## Setiap rilis

1. Samakan versi di `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, dan `package.json`.
2. Buka **Actions > Release > Run workflow** (atau `git tag v1.0.0 && git push origin v1.0.0`).
3. Workflow membangun semua installer, `latest.json`, dan `SHA256SUMS`, lalu menerbitkan rilis.

Tulis `[security]` di catatan draft rilis (sebelum job publish) untuk menandai update wajib.

Tanpa secret kunci, installer tetap dibuat tetapi rilis itu tidak memiliki `latest.json` (tidak ada update otomatis ke versi tersebut).

## Website

Folder `site/` adalah hasil build website untuk Pages dari branch `main`. Setelah mengubah `website/`, jalankan `npm run site` lalu commit.
