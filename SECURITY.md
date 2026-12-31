# Keamanan

- Update diverifikasi dengan tanda tangan minisign sebelum dipasang; manifest diambil lewat HTTPS.
- Semua permintaan HTTP dari backend dibatasi HTTPS. CSP melarang skrip dari luar.
- Perintah IPC memvalidasi input; izin webview seminimal mungkin.
- Token Spotify disimpan di keychain sistem (PKCE, tanpa client secret).
- Clipboard, unduhan, screenshot, aplikasi, dan notifikasi aplikasi lain mati secara bawaan.
- Tidak membutuhkan hak administrator.
- CI menjalankan `npm audit` dan `cargo audit`. Lockfile disertakan agar build bisa diulang.

Code signing sistem operasi (Authenticode, Apple Developer ID) membutuhkan sertifikat milik pemilik proyek.
Pemindaian malware (misalnya VirusTotal) dilakukan manual pada file rilis. Tidak ada jaminan 100% bebas risiko.

Laporkan celah lewat GitHub Security Advisories, jangan lewat issue publik.
