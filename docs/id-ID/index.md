---
title: ARGVUS Wellness
description: Pengingat pribadi dan lokal untuk istirahat mata, minum air, dan bergerak, di jendela atau di terminal.
---

# ARGVUS Wellness

ARGVUS Wellness mengingatkan Anda untuk mengistirahatkan mata, minum air, dan bergerak. Aplikasi ini hanya berjalan di komputer Anda. Aplikasi ini tidak memiliki akses jaringan dan tidak mengirim telemetri. Waktu bawaan hanyalah titik awal, bukan saran medis.

ARGVUS Wellness berjalan tanpa desktop ARGVUS. Dengan desktop ARGVUS, warnanya mengikuti tema yang aktif, dan `argvus wellness` menjalankan perintah yang sama.

```bash
argvus-wellness            # jendela, atau antarmuka terminal saat tidak ada layar
argvus-wellness --gui      # jendela
argvus-wellness --tui      # antarmuka terminal
argvus-wellness status     # pewaktu dan air minum hari ini
```

## Pengingat

Ada tiga pengingat:

- **Perawatan mata**: setiap 20 menit, istirahat 20 detik. Lihat sesuatu yang jauh.
- **Hidrasi**: setiap 45 menit. Minum segelas air (250 ml). Tidak ada istirahat.
- **Gerak**: setiap 60 menit, istirahat 2 menit. Berdiri dan gerakkan tubuh.

Setiap pengingat punya hitungan mundurnya sendiri. Hanya satu pengingat yang tampil di layar dalam satu waktu, dan ada jeda satu menit di antara dua pengingat. Pengingat mulai menghitung lagi hanya setelah dijawab atau sudah habis waktunya.

Jawab pengingat dengan **Selesai**, **Tunda**, atau **Lewati**. Perawatan mata dan Gerak juga punya **Mulai istirahat**. Untuk air, **Selesai** mencatat satu gelas. Pengingat yang tidak dijawab siapa pun dalam dua menit dihitung sebagai tidak dijawab.

## Tampilan pengingat

Pengaturan **Tampilan pengingat** memilih gaya tampilannya:

- **Notifikasi**: pengingat tampil sebagai notifikasi desktop, dengan jawaban yang sama sebagai tombol. Istirahat tetap terbuka sebagai kartu, karena istirahat membutuhkan hitungan mundur.
- **Kartu di layar** (bawaan): kartu mengambang berisi jawaban.
- **Istirahat layar penuh**: Perawatan mata dan Gerak langsung membuka istirahat layar penuh. Hidrasi memakai kartu.

Jika kartu tidak bisa terbuka, notifikasi desktop dipakai sebagai gantinya. Tekan **Escape** atau tutup kartu untuk melewatinya.

## Istirahat dan waktu jauh dari layar

Jika komputer tidur selama 5 menit atau lebih, Perawatan mata dan Gerak memulai hitungan mundurnya dari awal, karena Anda sedang jauh dari layar. Hal yang sama terjadi jika layanan berhenti selama 5 menit atau lebih setelah sebuah pengingat jatuh tempo. Hidrasi tidak diatur ulang.

## Jendela

Jendela terbuka dengan `argvus-wellness` saat layar tersedia, atau dengan `argvus-wellness --gui`. Menjalankannya lagi akan membawa jendela yang sudah terbuka ke depan.

Jendela memiliki lima halaman: **Ringkasan**, **Perawatan mata**, **Hidrasi**, **Gerak**, dan **Pengaturan**. Ringkasan menampilkan pengingat berikutnya, air hari ini, dan tindakan cepat. Halaman Hidrasi menambah satu gelas atau jumlah lain, serta mengubah atau menghapus catatan hari ini.

| Tombol | Aksi |
|---|---|
| Ctrl+1 sampai Ctrl+5 | Ganti halaman |
| Tab | Pindah antar kontrol |
| Enter | Pilih |
| Ctrl+P | Jeda atau lanjutkan pengingat |
| F5 | Segarkan |
| Escape | Tutup dialog, atau tutup jendela |

## Antarmuka terminal

`argvus-wellness --tui` membuka antarmuka terminal. Antarmuka ini memiliki halaman dan aksi yang sama dengan jendela.

| Tombol | Aksi |
|---|---|
| Tab, Shift+Tab, 1 sampai 5 | Ganti halaman |
| Atas, Bawah, j, k | Pindah |
| Kiri, Kanan, h, l | Ubah sebuah pengaturan |
| Enter, Spasi | Pilih |
| P | Jeda atau lanjutkan pengingat |
| Delete, D | Hapus catatan air yang dipilih |
| F5 | Segarkan |
| ? atau F1 | Tampilkan tombol |
| Q, Esc | Keluar dari halaman; Esc kembali dari layar lain |
| Ctrl+C | Keluar |

Saat dijalankan di luar terminal, misalnya dari menu aplikasi, antarmuka ini terbuka di jendela terminal melalui `argvus tui-terminal`. Ini membutuhkan paket `argvus`.

## Memilih antarmuka

`argvus-wellness` tanpa opsi memilih antarmuka dengan urutan ini:

1. Opsi `--gui` atau `--tui`.
2. Tanpa layar (`WAYLAND_DISPLAY` atau `DISPLAY`), antarmuka terminal.
3. Dengan ARGVUS terpasang, pilihan di Pusat Kendali ARGVUS: Tampilan → Gaya Aplikasi → Antarmuka Aplikasi.
4. Selain itu, jendela.

## Jeda dan jangan ganggu

**Jeda** menghentikan semua pengingat dan membekukan hitungan mundur. Gunakan **Jeda 1 jam** di tindakan cepat, atau jalankan `argvus-wellness pause --duration 30m`. Tanpa durasi, jeda berlangsung sampai Anda melanjutkannya. Jalankan `argvus-wellness resume` untuk mengakhirinya.

Saat **Tunggu saat jangan ganggu** aktif (bawaan), pengingat menunggu selama mode jangan ganggu menyala. ARGVUS Wellness hanya mendeteksi mode jangan ganggu di Dunst. Dengan server notifikasi lain, ia menganggap mode itu mati.

## Ikon bilah tugas

Ikon bilah tugas nonaktif secara default. Aktifkan di Control Center → Penampilan → Bilah Tugas → Ikon → Modul opsional → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). Opsi ini hanya muncul jika paket opsional `argvus-wellness` terpasang.

Ikon mengambil warna dari tema: normal saat pengingat berjalan, aksen saat ada pengingat di layar, warna jeda saat dijeda, dan redup saat layanan berhenti. Tooltip menampilkan pengingat berikutnya beserta waktunya, pengingat di layar (atau status jeda atau berhenti), dan air hari ini. Klik kiri membuka ARGVUS Wellness di antarmuka yang dipilih. Klik kanan menjeda atau melanjutkan pengingat, dan memulai layanan jika sedang berhenti. Membaca status untuk ikon tidak pernah memulai layanan.

## Mulai bersama sesi

Mulai otomatis mati secara bawaan. Saat antarmuka pertama kali dibuka, ia bertanya: **Mulai pengingat bersama sesi Anda?** Pilih **Jangan sekarang** untuk membiarkannya mati.

Pengaturan **Mulai bersama sesi** menyalakan layanan pengguna systemd `argvus-wellness.service`. Tanpa itu, layanan tetap dimulai saat antarmuka atau baris perintah membutuhkannya.

## Pengaturan

Pengaturan disimpan di `config.toml`. Ubah di halaman Pengaturan pada jendela atau antarmuka terminal. Kunci yang tidak ditulis memakai nilai bawaannya. Jika berkas tidak valid, atau sebuah nilai berada di luar rentangnya, nilai bawaan dipakai dan berkas tetap disimpan.

**Hapus riwayat** (Pengaturan, Data) menghapus setiap catatan air dan setiap pengingat yang sudah dijawab. Pengaturan Anda tetap ada.

| Pengaturan | Kunci | Bawaan | Nilai yang diizinkan |
|---|---|---|---|
| Tampilan pengingat | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Lama penundaan | `snooze_minutes` | 5 | 1 sampai 120 menit |
| Tunggu saat jangan ganggu | `respect_do_not_disturb` | `true` | `true`, `false` |
| Perawatan mata | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | interval 1 sampai 480 menit; istirahat 5 sampai 3600 detik |
| Hidrasi | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | interval 1 sampai 480 menit; gelas 10 sampai 5000 ml; target 0 (tanpa target) sampai 20000 ml |
| Gerak | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | interval 1 sampai 480 menit; istirahat 5 sampai 3600 detik |

## Lokasi data Anda

| Data | Lokasi |
|---|---|
| Pengaturan | `~/.config/argvus/wellness/config.toml` |
| Riwayat: jawaban dan air | `~/.local/share/argvus/wellness/wellness.db` |
| Pewaktu: kapan setiap pengingat jatuh tempo berikutnya | `~/.local/state/argvus/wellness/timers.json` |

Folder-folder ini milik pengguna Anda. Data tidak pernah meninggalkan komputer Anda. Variabel `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, dan `XDG_STATE_HOME` mengubah folder ini jika berisi jalur absolut.

## Referensi baris perintah

Durasi ditulis misalnya `90s`, `25m`, atau `1h30m`. Yang terpanjang 24 jam. `--day` menerima tanggal dengan format `YYYY-MM-DD`. Jalankan `argvus-wellness --help` untuk daftar lengkapnya.

| Perintah | Fungsi |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Pewaktu dan air hari ini. Tidak menjalankan layanan. Dengan `--taskbar`, satu baris JSON dengan `text`, `tooltip` dan `class` (`running`, `reminder`, `paused` atau `stopped`) untuk ikon bilah tugas; tidak dapat digabung dengan `--json`. |
| `argvus-wellness done` | Menandai pengingat di layar sebagai selesai. Untuk air, mencatat satu gelas. |
| `argvus-wellness snooze [--duration WAKTU]` | Menampilkan kembali pengingat di layar nanti. Tanpa durasi, memakai penundaan yang diatur. |
| `argvus-wellness skip` | Melewati pengingat di layar. |
| `argvus-wellness pause [--duration WAKTU \| --toggle]` | Menghentikan pengingat sampai `resume`, atau selama waktu tertentu. Dengan `--toggle`, menjeda pengingat yang berjalan atau melanjutkannya jika dijeda; layanan yang berhenti hanya dimulai, dengan pengingat berjalan. Tidak dapat digabung dengan `--duration`. |
| `argvus-wellness resume` | Melanjutkan setelah jeda. |
| `argvus-wellness break start eye\|movement` | Memulai istirahat sekarang. |
| `argvus-wellness hydration add [ML]` | Mencatat air. Tanpa jumlah, satu gelas. |
| `argvus-wellness hydration list [--json]` | Menampilkan catatan air hari ini. |
| `argvus-wellness hydration edit ID ML` | Mengubah jumlah sebuah catatan. |
| `argvus-wellness hydration remove ID` | Menghapus sebuah catatan. |
| `argvus-wellness stats [--today \| --day YYYY-MM-DD] [--json]` | Menampilkan apa yang selesai pada suatu hari. |
| `argvus-wellness completions SHELL` | Mencetak skrip pelengkap otomatis sebuah shell. |

## Kode keluar

| Kode | Arti |
|---|---|
| 0 | Berhasil |
| 1 | Gagal |
| 2 | Penggunaan salah |
| 3 | Layanan tidak tersedia |
| 4 | Tidak ada yang perlu dilakukan: tidak ada pengingat di layar, atau pengingat sudah dijawab atau sudah tidak ada |

## Belum disertakan

Pewaktu Pomodoro, deteksi keadaan diam dan layar penuh, suara, profil, waktu layar, latihan napas, dan pengingat berkedip belum disertakan dalam versi ini.
