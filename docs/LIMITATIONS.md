# Keterbatasan

| Fitur | Keterbatasan |
|---|---|
| Notifikasi aplikasi lain | Hanya Linux (D-Bus). Windows mensyaratkan aplikasi berpaket MSIX; macOS tidak menyediakan API. Di ketiga sistem, Atol bisa mengirim dan menampilkan notifikasinya sendiri. |
| Media | macOS hanya Spotify dan Music (lewat AppleScript). |
| Blur kaca | Blur desktop asli hanya macOS bentuk kapsul. Sistem lain memakai transparansi dan gradasi. Linux tanpa compositor menampilkan latar hitam di sekitar island. |
| Wayland | Dijalankan lewat XWayland agar bisa diposisikan. Pintasan global bisa tidak bekerja. |
| Progres unduhan / transfer | Hanya file sementara di folder Unduhan, berupa jumlah byte tanpa persentase. Tidak ada API transfer file tingkat OS. |
| Kecerahan | Tidak di macOS. Linux butuh `brightnessctl` untuk mengubah. Monitor eksternal Windows umumnya tidak didukung. |
| Volume, mikrofon | Linux butuh `pactl`. Mikrofon dan kamera tidak tersedia di macOS. |
| Suhu, baterai | Hanya jika sensor dilaporkan OS; jika tidak tampil `n/a`. |
| Nama Wi-Fi | Linux butuh NetworkManager; macOS terbaru bisa menyembunyikan SSID. |
| Kalender | File `.ics` acara tunggal; acara berulang (RRULE) belum didukung. |
| Tanya AI, terjemahan, ringkasan | Butuh API key Gemini milik Anda dan internet. Kuota dan biaya mengikuti akun Google Anda. |
| Kurs | Kurs acuan harian dari Frankfurter, bukan kurs jual-beli bank. |
| Waktu shalat | Dihitung dari posisi matahari untuk kota yang diisi; bisa selisih beberapa menit dari jadwal resmi. Anggap zona waktu komputer sama dengan kota tersebut. |
| Lirik melayang | Hanya lirik tersinkron. Di Wayland posisinya bisa tidak mengikuti. |
| OCR dan alat teks terpilih | Belum ada. |
| Google Calendar | Lewat alamat `.ics` rahasia kalender, bukan login Google. |
| Flatpak | Cermin notifikasi, nama Wi-Fi, autostart, dan ikon tray bisa tidak tersedia karena sandbox. |

## Status pengujian

Diuji langsung: Linux (Ubuntu 24.04, X11 virtual). Windows dan macOS dibangun oleh CI dan belum diuji di perangkat asli. Updater baru bisa diuji ujung ke ujung setelah ada dua rilis.
