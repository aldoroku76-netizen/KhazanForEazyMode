# KhazanForEazyMode

Standalone accessibility trainer dan launcher ringan untuk *The First Berserker: Khazan* (PC Single-Player). Dibangun ulang dari kolaborasi awal mahasiswa Game Application dan Cyber Security BINUS University dengan fokus pada performa rendah resource, antarmuka taktis, dan penggunaan tanpa Alt-Tab.

> **Disclaimer Tidak Resmi:**
> KhazanForEazyMode adalah proyek independen buatan komunitas yang dikembangkan oleh Timotius. Proyek ini **tidak berafiliasi, tidak disponsori, dan tidak didukung secara resmi** oleh Neople, Nexon, atau developer resmi *The First Berserker: Khazan*. Semua merek dagang dan aset game asli tetap menjadi milik pemegang hak cipta masing-masing. Gunakan hanya pada mode single-player/offline.

---

## Fitur Utama

- **Low-Overhead Runtime:** Dibangun dengan Tauri v2 (Rust + WebView2) untuk footprint RAM minimal tanpa membebani VRAM atau frame rate saat game berjalan.
- **Floating Circular Overlay:** Akses toggle fitur langsung di atas layar game (`always-on-top`) melalui ikon bulat melayang atau hotkey global tanpa perlu Alt-Tab.
- **Visual Launcher Terkurasi:** Menggunakan identitas visual asli yang telah di-crop rasio `16:10`, dipertajam, dan dikompresi ke WebP, dengan animasi serta loop scroll yang otomatis berhenti saat jendela tidak aktif.
- **Safe Process Detection & Auto-Rollback:** Deteksi otomatis proses `BBQ-Win64-Shipping.exe` dengan interval polling adaptif (`1500ms` aktif / `4000ms` standby) serta pemulihan byte memori asli saat fitur dimatikan atau aplikasi ditutup.

---

## Daftar Modul & Hotkey Global

| Hotkey | Modul | Deskripsi | Mekanisme |
| --- | --- | --- | --- |
| `F1` | HP Penuh Otomatis | Menjaga HP tetap penuh saat bertarung | Stat Loop (`plstats` pointer) |
| `F2` | Stamina Tanpa Batas | Mengisi ulang stamina terus-menerus | Stat Loop (`plstats` pointer) |
| `F3` | Item Tidak Berkurang | Menahan jumlah item consumable saat dipakai | AOB Patch |
| `F4` | Vengeance Point Utuh | Menahan Vengeance Point agar tidak berkurang | AOB Patch |
| `F5` | Javelin & Spirit Bebas Pakai | Melewati batas konsumsi Spirit untuk Javelin | AOB Patch |
| `F9` | Toggle Floating Overlay | Beralih antara Launcher penuh dan Overlay bulat | Window Switcher |

---

## Arsitektur Aplikasi

Aplikasi dipisahkan menjadi tiga lapisan utama agar stabil terhadap pembaruan patch game:

```text
+-------------------------------------------------------+
|                   Presentation Layer                  |
|   Launcher UI & Floating Overlay (React + TS + CSS)   |
|   - Auto-suspend animations on window blur/minimize   |
+---------------------------+---------------------------+
                            | IPC Bridge (Tauri Commands)
+---------------------------v---------------------------+
|                   Application Core                    |
|        Process Watcher, Hotkey Manager, State         |
+---------------------------+---------------------------+
                            | Win32 Memory API
+---------------------------v---------------------------+
|                    Game Integration                   |
|   Signature Scanner (AOB) & Isolated Memory Patches   |
+-------------------------------------------------------+
```

- **Presentation Layer (`src/`):** React 19, TypeScript, desain token obsidian-crimson, Lenis smooth scroll, dan diagram isometrik 3-lapis.
- **Application Core (`src-tauri/src/core/trainer.rs`, `commands.rs`):** State engine thread-safe, adaptive process watcher, stat refill loop, dan global shortcut handler.
- **Game Integration (`src-tauri/src/core/memory.rs`):** Pembungkus Win32 API (`OpenProcess`, `ReadProcessMemory`, `WriteProcessMemory`, `VirtualProtectEx`, dan AOB scanner 64KB chunk dengan overlap).

---

## Instalasi & Build dari Source

```bash
# 1. Clone repositori
git clone https://github.com/aldoroku76-netizen/KhazanForEazyMode.git
cd KhazanForEazyMode

# 2. Install dependensi frontend
npm install

# 3. Jalankan mode development
npm run tauri dev

# 4. Build production & arsip ZIP siap distribusi di dist-release/
npm run package:release
```

### Catatan Toolchain Windows

- Secara default di Windows, Tauri menggunakan toolchain `x86_64-pc-windows-msvc` (Visual Studio C++ Build Tools).
- Jika MSVC belum terpasang, script `scripts/package-release.ps1` otomatis mendeteksi apakah `link.exe` tersedia dan melakukan fallback ke `x86_64-pc-windows-gnu` serta menyertakan `WebView2Loader.dll` ke folder rilis.

---

## Cara Penggunaan

1. Jalankan `KhazanForEazyMode.exe` sebagai **Administrator** agar akses baca/tulis memori proses Windows diizinkan.
2. Klik **Buka Game** (atur lokasi `KZ.exe` lewat tombol **Atur Lokasi KZ.exe** bila perlu) atau jalankan *The First Berserker: Khazan* secara manual.
3. Trainer akan otomatis terhubung ke `BBQ-Win64-Shipping.exe`, atau klik **Sambung ke Game**.
4. Aktifkan modul lewat daftar switch atau langsung tekan `F1`–`F5` di dalam game.
5. Tekan `F9` atau tombol **Overlay Bulat (F9)** untuk menyusutkan launcher ke ikon melayang di atas layar game.

---

## Troubleshooting

- **Gagal menyambung ke proses game (`OpenProcess` ditolak):** Pastikan `KhazanForEazyMode.exe` dijalankan dengan hak Administrator dan game sudah masuk ke proses `BBQ-Win64-Shipping.exe`.
- **Signature AOB tidak ditemukan setelah update game:** Patch resmi game dapat mengubah instruksi mesin. Perbarui konstanta signature AOB atau offset pointer pada `src-tauri/src/core/memory.rs` tanpa perlu menyentuh lapisan UI.
- **Error `WebView2Loader.dll` tidak ditemukan (build portable):** Pastikan `WebView2Loader.dll` berada di folder yang sama dengan `KhazanForEazyMode.exe` dan Microsoft Edge WebView2 Runtime terpasang di Windows.

---

## Lisensi

Proyek ini dirilis di bawah [MIT License](LICENSE). Lihat berkas `LICENSE` untuk detail hak cipta dan pemberitahuan proyek tidak resmi.
