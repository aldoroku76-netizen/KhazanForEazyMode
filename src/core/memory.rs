use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use windows_sys::Win32::Foundation::{CloseHandle, FALSE, HANDLE};
use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, Process32FirstW, Process32NextW,
    MODULEENTRY32W, PROCESSENTRY32W, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Memory::{VirtualProtectEx, PAGE_EXECUTE_READWRITE};
use windows_sys::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION,
    PROCESS_VM_READ, PROCESS_VM_WRITE,
};

pub const GAME_EXE_NAME: &str = "BBQ-Win64-Shipping.exe";
pub const DEFAULT_LAUNCHER_PATH: &str = r"E:\Games\The First Berserker Khazan\KZ.exe";

const STILL_ACTIVE: u32 = 259;

// Pointer chain & offsets for player stats (isolated for fast game-patch updates)
pub const AOB_GAME_PTR: &str = "48 8B 05 ?? ?? ?? ?? 48 8B D1 48 8B 88 28 0B 00 00";
pub const PLSTATS_OFFSETS: &[usize] = &[0xD78, 0x38, 0x0, 0x30, 0x270, 0xEC8, 0x128];
pub const OFFSET_MAX_HP: usize = 0xCA8;
pub const OFFSET_CUR_HP: usize = 0x1DE0;
pub const OFFSET_MAX_STAMINA: usize = 0xA0;
pub const OFFSET_CUR_STAMINA: usize = 0x1E30;

// AOB patch signatures
pub const AOB_NO_ITEM_LOST: &str = "2B ?? 8B ?? B9 ?? ?? ?? ?? 0F 49 ?? 89 ?? ?? 85";
pub const AOB_NO_VENGEANCE_LOST: &str = "2B C8 89 8B 6C 04 00 00";
pub const AOB_ALWAYS_JAVELIN: &str =
    "7E ?? 40 ?? ?? ?? 45 ?? ?? C6 ?? ?? ?? ?? 4C ?? ?? 48 ?? ?? E8 ?? ?? ?? ?? 48";
pub const PATCH_NOP_2: &[u8] = &[0x90, 0x90];

pub struct GameProcess {
    pub pid: u32,
    pub handle: HANDLE,
    pub module_base: usize,
    pub module_size: usize,
}

unsafe impl Send for GameProcess {}

impl Drop for GameProcess {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

impl GameProcess {
    pub fn attach(exe_name: &str) -> Result<Self, String> {
        let pid = find_process_pid(exe_name)
            .ok_or_else(|| format!("Proses {exe_name} belum berjalan."))?;

        let access =
            PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION | PROCESS_QUERY_INFORMATION;
        let handle = unsafe { OpenProcess(access, FALSE, pid) };
        if handle.is_null() {
            return Err(
                "Gagal membuka proses game. Jalankan KhazanForEazyMode sebagai Administrator."
                    .to_string(),
            );
        }

        match find_module_region(pid, exe_name) {
            Ok((module_base, module_size)) => Ok(Self {
                pid,
                handle,
                module_base,
                module_size,
            }),
            Err(err) => {
                unsafe {
                    CloseHandle(handle);
                }
                Err(err)
            }
        }
    }

    pub fn is_alive(&self) -> bool {
        let mut exit_code: u32 = 0;
        let ok = unsafe { GetExitCodeProcess(self.handle, &mut exit_code) };
        ok != 0 && exit_code == STILL_ACTIVE
    }

    pub fn read_bytes(&self, address: usize, len: usize) -> Result<Vec<u8>, String> {
        let mut buffer = vec![0u8; len];
        let mut bytes_read: usize = 0;
        let ok = unsafe {
            ReadProcessMemory(
                self.handle,
                address as *const c_void,
                buffer.as_mut_ptr() as *mut c_void,
                len,
                &mut bytes_read,
            )
        };
        if ok == 0 || bytes_read != len {
            return Err(format!("Gagal membaca memori pada 0x{address:X}"));
        }
        Ok(buffer)
    }

    pub fn write_bytes(&self, address: usize, data: &[u8]) -> Result<(), String> {
        let mut bytes_written: usize = 0;
        let ok = unsafe {
            WriteProcessMemory(
                self.handle,
                address as *mut c_void,
                data.as_ptr() as *const c_void,
                data.len(),
                &mut bytes_written,
            )
        };
        if ok == 0 || bytes_written != data.len() {
            return Err(format!("Gagal menulis memori pada 0x{address:X}"));
        }
        Ok(())
    }

    pub fn write_protected_bytes(&self, address: usize, data: &[u8]) -> Result<(), String> {
        let mut old_protect: u32 = 0;
        let changed = unsafe {
            VirtualProtectEx(
                self.handle,
                address as *mut c_void,
                data.len(),
                PAGE_EXECUTE_READWRITE,
                &mut old_protect,
            )
        };

        let write_res = self.write_bytes(address, data);

        if changed != 0 {
            let mut restore_tmp: u32 = 0;
            unsafe {
                VirtualProtectEx(
                    self.handle,
                    address as *mut c_void,
                    data.len(),
                    old_protect,
                    &mut restore_tmp,
                );
            }
        }

        write_res
    }

    pub fn read_i32(&self, address: usize) -> Result<i32, String> {
        let bytes = self.read_bytes(address, 4)?;
        Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn write_i32(&self, address: usize, value: i32) -> Result<(), String> {
        self.write_bytes(address, &value.to_le_bytes())
    }

    pub fn read_u64(&self, address: usize) -> Result<usize, String> {
        let bytes = self.read_bytes(address, 8)?;
        let raw = u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        Ok(raw as usize)
    }

    /// Scans the main module in 64 KB chunks with boundary overlap so patterns
    /// crossing page/chunk boundaries are never missed.
    pub fn scan_aob(&self, pattern_str: &str) -> Result<Option<usize>, String> {
        let pattern = parse_aob(pattern_str)?;
        if pattern.is_empty() {
            return Ok(None);
        }

        const CHUNK_SIZE: usize = 0x10000;
        let overlap = pattern.len().saturating_sub(1);
        let mut offset: usize = 0;
        let mut carry: Vec<u8> = Vec::new();

        while offset < self.module_size {
            let to_read = (self.module_size - offset).min(CHUNK_SIZE);
            let current_addr = self.module_base + offset;
            let mut chunk = vec![0u8; to_read];
            let mut bytes_read: usize = 0;

            let ok = unsafe {
                ReadProcessMemory(
                    self.handle,
                    current_addr as *const c_void,
                    chunk.as_mut_ptr() as *mut c_void,
                    to_read,
                    &mut bytes_read,
                )
            };

            if ok == 0 || bytes_read == 0 {
                carry.clear();
                offset += to_read;
                continue;
            }

            chunk.truncate(bytes_read);
            let carry_len = carry.len();
            let mut window = Vec::with_capacity(carry_len + chunk.len());
            window.extend_from_slice(&carry);
            window.extend_from_slice(&chunk);

            if let Some(pos) = find_pattern(&window, &pattern) {
                let match_addr = current_addr - carry_len + pos;
                return Ok(Some(match_addr));
            }

            carry.clear();
            if overlap > 0 && window.len() >= overlap {
                carry.extend_from_slice(&window[window.len() - overlap..]);
            }

            offset += to_read;
        }

        Ok(None)
    }

    pub fn resolve_plstats_address(&self) -> Result<Option<usize>, String> {
        let Some(addr) = self.scan_aob(AOB_GAME_PTR)? else {
            return Ok(None);
        };

        let rel_offset = self.read_i32(addr + 3)? as isize;
        let game_ptr = ((addr + 7) as isize + rel_offset) as usize;
        let mut cursor = self.read_u64(game_ptr)?;
        if cursor == 0 {
            return Ok(None);
        }

        for &off in PLSTATS_OFFSETS {
            cursor = self.read_u64(cursor + off)?;
            if cursor == 0 {
                return Ok(None);
            }
        }

        Ok(Some(cursor))
    }
}

pub fn parse_aob(aob_str: &str) -> Result<Vec<Option<u8>>, String> {
    let mut parsed = Vec::new();
    for token in aob_str.split_whitespace() {
        if token == "?" || token == "??" || token.eq_ignore_ascii_case("xx") {
            parsed.push(None);
        } else {
            let byte = u8::from_str_radix(token, 16)
                .map_err(|_| format!("Token AOB tidak valid: '{token}'"))?;
            parsed.push(Some(byte));
        }
    }
    Ok(parsed)
}

fn find_pattern(haystack: &[u8], pattern: &[Option<u8>]) -> Option<usize> {
    if haystack.len() < pattern.len() || pattern.is_empty() {
        return None;
    }

    haystack.windows(pattern.len()).position(|window| {
        window
            .iter()
            .zip(pattern.iter())
            .all(|(b, p)| match p {
                Some(expected) => *b == *expected,
                None => true,
            })
    })
}

fn utf16_z_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn find_process_pid(exe_name: &str) -> Option<u32> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot.is_null() {
        return None;
    }

    let mut entry: PROCESSENTRY32W = unsafe { zeroed() };
    entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

    let mut found_pid = None;
    if unsafe { Process32FirstW(snapshot, &mut entry) } != 0 {
        loop {
            let name = utf16_z_to_string(&entry.szExeFile);
            if name.eq_ignore_ascii_case(exe_name) {
                found_pid = Some(entry.th32ProcessID);
                break;
            }
            if unsafe { Process32NextW(snapshot, &mut entry) } == 0 {
                break;
            }
        }
    }

    unsafe {
        CloseHandle(snapshot);
    }
    found_pid
}

fn find_module_region(pid: u32, module_name: &str) -> Result<(usize, usize), String> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) };
    if snapshot.is_null() {
        return Err("Gagal membaca daftar module proses game.".to_string());
    }

    let mut entry: MODULEENTRY32W = unsafe { zeroed() };
    entry.dwSize = size_of::<MODULEENTRY32W>() as u32;

    let mut result = Err(format!("Module '{module_name}' tidak ditemukan di proses."));
    if unsafe { Module32FirstW(snapshot, &mut entry) } != 0 {
        loop {
            let name = utf16_z_to_string(&entry.szModule);
            if name.eq_ignore_ascii_case(module_name) {
                result = Ok((entry.modBaseAddr as usize, entry.modBaseSize as usize));
                break;
            }
            if unsafe { Module32NextW(snapshot, &mut entry) } == 0 {
                break;
            }
        }
    }

    unsafe {
        CloseHandle(snapshot);
    }
    result
}
