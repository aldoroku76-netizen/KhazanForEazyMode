
# KhazanForEazyMode

Aplikasi desktop Windows native murni (Rust + `egui`/`eframe` + Win32 API) yang berfungsi sebagai accessibility trainer dan launcher ringan untuk *The First Berserker: Khazan* (PC Single-Player). Dibangun ulang dari kolaborasi awal mahasiswa Game Application dan Cyber Security BINUS University menjadi satu file `.exe` standalone tanpa WebView, tanpa framework web, dan tanpa runtime eksternal.
<div align="center">
**[Download Latest Release (v1.0.0)]([https://github.com/aldoroku76-netizen/DW-Origins-EasyMode/releases/latest](https://github.com/aldoroku76-netizen/KhazanForEazyMode/releases))**


> **Disclaimer Tidak Resmi (Unofficial Project Notice):**
> KhazanForEazyMode adalah proyek independen buatan komunitas yang dikembangkan oleh **Timotius**. Aplikasi ini **TIDAK BERAFILIASI, TIDAK DISPONSORI, DAN TIDAK DIDUKUNG SECARA RESMI** oleh Neople, Nexon, maupun developer/publisher resmi *The First Berserker: Khazan*. Seluruh merek dagang dan aset game asli tetap menjadi milik pemegang hak cipta masing-masing. Gunakan hanya pada mode single-player/offline.

---

## Fitur Utama

- **Pure Native Windows Executable:** Satu binary standalone (`KhazanForEazyMode.exe`) dengan rendering OpenGL (`glow`) yang event-driven — konsumsi CPU/GPU turun ke idle (`0%` repaint) saat jendela launcher tidak fokus atau di-minimize.
- **Floating Circular Overlay:** Mode ikon bulat melayang yang transparan, always-on-top, dan bisa digeser (`drag`) di atas game tanpa perlu Alt-Tab.
- **Global Hotkeys (`Win32 RegisterHotKey`):** Mendukung toggle instan `F1`–`F5` dan `F9` langsung dari dalam game dengan thread listener blocking (tanpa polling keyboard).
- **Adaptive Process Watcher & Auto-Rollback:** Memantau proses `BBQ-Win64-Shipping.exe` tiap `1.8s` (atau `4.0s` saat aplikasi idle) serta mengembalikan seluruh byte memori asli secara otomatis saat modul dimatikan atau aplikasi ditutup.

---

## Daftar Modul & Hotkey Global

| Hotkey | Modul | Deskripsi | Mekanisme |
| --- | --- | --- | --- |
| `F1` | HP Penuh Otomatis | Menjaga HP tetap penuh selama bertarung | Stat Loop (`plstats` pointer) |
| `F2` | Stamina Tanpa Batas | Mengisi ulang stamina terus-menerus | Stat Loop (`plstats` pointer) |
| `F3` | Item Tidak Berkurang | Menahan stok item consumable saat dipakai | AOB Patch |
| `F4` | Vengeance Point Utuh | Menjaga Vengeance Point agar tetap utuh | AOB Patch |
| `F5` | Javelin & Spirit Bebas Pakai | Melewati batas konsumsi Spirit untuk Javelin | AOB Patch |
| `F9` | Toggle Floating Overlay | Beralih antara Launcher penuh dan Circular Overlay | Viewport Switcher |

---

## Arsitektur Aplikasi

Kode dipisahkan menjadi tiga lapisan independen agar mudah di-maintain setiap kali game menerima update patch:

```text
+-------------------------------------------------------+
|                   Presentation Layer                  |
|   Frameless Launcher & Circular Overlay (Rust egui)   |
|   - Event-driven repaint, zero WebView / JS runtime   |
+---------------------------+---------------------------+
                            | Direct Rust State Calls
+---------------------------v---------------------------+
|                   Application Core                    |
|     Adaptive Watcher, Stat Loop, Win32 Hotkeys        |
+---------------------------+---------------------------+
                            | Win32 Memory API
+---------------------------v---------------------------+
|                    Game Integration                   |
|   64KB Chunked AOB Scanner & Isolated Patch Offsets   |
+-------------------------------------------------------+
```

- **Presentation Layer (`src/ui/`):** Tema obsidian-crimson-gold selaras dengan artwork `bg.jpg`, diagram anatomi isometrik 3-lapis native, dan drawer overlay bulat.
- **Application Core (`src/core/trainer.rs`, `src/core/hotkeys.rs`):** State engine thread-safe, adaptive process watcher, dan listener hotkey Win32 `WM_HOTKEY`.
- **Game Integration (`src/core/memory.rs`):** Pembungkus Win32 API (`OpenProcess`, `ReadProcessMemory`, `WriteProcessMemory`, `VirtualProtectEx`, dan AOB scanner 64 KB chunk dengan overlap).

---

## Cara Penggunaan (Step-by-Step)

1. Ekstrak arsip rilis `KhazanForEazyMode-v1.0.0-win64.zip` ke folder pilihan Anda.
2. Klik kanan `KhazanForEazyMode.exe` lalu pilih **Run as Administrator** (diperlukan agar Windows mengizinkan akses baca/tulis memori ke proses game).
3. Klik **Atur Lokasi KZ.exe** bila lokasi game Anda berbeda dari default (`E:\Games\The First Berserker Khazan\KZ.exe`), lalu klik **Buka Game** (atau jalankan game secara manual).
4. Setelah proses `BBQ-Win64-Shipping.exe` aktif, status di panel kiri otomatis berubah menjadi **Terhubung ke Game** (atau klik **Sambung ke Game**).
5. Nyalakan modul yang diinginkan melalui switch UI atau langsung tekan `F1`–`F5` di dalam game.
6. Tekan `F9` atau tombol **Overlay Bulat (F9)** untuk beralih ke ikon bulat melayang.

---

## Build dari Source

```powershell
# 1. Clone repositori
git clone https://github.com/aldoroku76-netizen/KhazanForEazyMode.git
cd KhazanForEazyMode

# 2. Build production + buat arsip ZIP di dist-release/
powershell -ExecutionPolicy Bypass -File scripts/package-release.ps1
```

> Catatan: Script `scripts/package-release.ps1` otomatis menggunakan `x86_64-pc-windows-msvc` jika Visual Studio C++ Build Tools terpasang, atau melakukan fallback ke toolchain `x86_64-pc-windows-gnu` (WinLibs MinGW).

---

## Troubleshooting

- **Gagal terhubung ke proses game (`OpenProcess` ditolak):**
  Pastikan `KhazanForEazyMode.exe` dijalankan dengan **Run as Administrator**, dan game sudah masuk ke proses `BBQ-Win64-Shipping.exe`.
- **Floating Circular Overlay tidak muncul di atas game:**
  Ubah pengaturan tampilan di dalam game *The First Berserker: Khazan* dari **Fullscreen (Exclusive)** ke **Borderless Windowed**. Pada mode Exclusive Fullscreen, Windows memblokir jendela overlay aplikasi lain tampil di atas layar game.
- **False Positive Antivirus / Windows Defender:**
  Karena binary ini belum memiliki *EV Code Signing Certificate* komersial dan menggunakan Win32 memory API (`OpenProcess`, `VirtualProtectEx`, `WriteProcessMemory`) untuk memodifikasi memori game single-player, beberapa antivirus dapat memicu peringatan heuristik. Anda dapat memeriksa seluruh kode sumber di repositori ini dan mem-build binary sendiri dari source lewat `scripts/package-release.ps1`.
- **Signature AOB tidak ditemukan setelah game mendapat patch:**
  Pembaruan resmi game dapat mengubah instruksi mesin. Cukup perbarui konstanta signature AOB atau offset pointer pada `src/core/memory.rs` lalu build ulang tanpa mengubah kode UI.

---

## Lisensi

Proyek ini dilisensikan di bawah [MIT License](LICENSE) (`Copyright (c) 2026 Timotius`). Lihat berkas `LICENSE` untuk pemberitahuan lengkap proyek independen/unofficial.
