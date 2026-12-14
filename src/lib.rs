//! district-logos: a mod that shows a district's logo each time the
//! player enters a different district, not only on the first visit.
//!
//! The title's location tracker (one function, run once a frame) shows the
//! 4-second district logo only when the district just entered is not yet
//! marked discovered, and marks it then. This mod changes three branches of
//! that function. A district other than the one the player was last in now
//! takes the first-visit path (the title's own checks stay: HUD free, speed,
//! its logo setting), but an already discovered district is not marked again,
//! so the discovery state and the save stay exactly as the title keeps them.
//! Coming back into the same district (out of an interior or an unnamed area)
//! stays as in the unmodded title, and so does an entry above the title's
//! speed limit for the logo (40 m/s): area name only. Undiscovered districts
//! are unchanged.
//!
//! ```text
//! location change -> district record? --no--> name only (unchanged)
//!                        | yes
//!                    discovered? --no--> first visit (unchanged)
//!                        | yes
//!                    same district as last? --yes--> name only (unchanged)
//!                        | no
//!                    speed <= 40 m/s? --no--> name only (unchanged)
//!                        | yes
//!                    logo (4 s), nothing marked
//! ```
//!
//! Loading: the launcher loads every .dll in its `mods` folder before it
//! maps the title. This DLL registers a loader notification and patches the
//! title image the moment it is mapped, before any title code runs. It first
//! checks the code it changes (FNV-1a 64 of three windows); on any other
//! build it changes nothing. `LARP_DISTRICT_LOGOS=0` turns it off. What it
//! did goes to `district-logos.log` beside the DLL.

use core::ffi::c_void;
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

type Handle = *mut c_void;

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The build this mod was made for (the launcher's known-build label).
const BUILD: &str = "Series X 1.0.2.1";

/// Code windows checked before anything is written: (start RVA, end RVA,
/// FNV-1a 64 of the original bytes). They hold the three patched spans,
/// the four places the stub jumps to, and the instructions that load the
/// registers the stub reads (r15 = district record, bpl = its discovered
/// bit, ebx = the location's name hash).
const WINDOWS: [(u32, u32, u64); 3] = [
    (0x3cb9f3a, 0x3cb9fa4, 0xed15_6e17_fbe5_fd93),
    (0x3cba0aa, 0x3cba0d8, 0x315c_f094_bdca_9186),
    (0x3cba114, 0x3cba196, 0xd3ec_523f_d548_8321),
];
/// Smallest image that holds every window.
const MIN_IMAGE: u64 = 0x3cba196;

/// Decision after a deferred entry is re-checked (15 bytes: test, sete, or, jne).
const RVA_RECHECK: u32 = 0x3cb9f67;
/// Decision when the location changes (15 bytes: test, setne, xor, test, jne).
const RVA_ENTRY: u32 = 0x3cba0bf;
/// Speed check result (9 bytes: ja deferred; mov ebx,[rsi]; jmp mark).
const RVA_SPEED_RESULT: u32 = 0x3cba17c;
/// Too fast: the logo is deferred (time stamp kept for a re-check).
const RVA_DEFERRED: u32 = 0x3cba185;
/// Already discovered: no logo (area name only).
const RVA_NAME_ONLY: u32 = 0x3cba0ce;
/// Mark the district discovered, then the logo if that succeeded.
const RVA_MARK: u32 = 0x3cb9f76;
/// The logo itself (4 s), after the title's logo setting check.
const RVA_LOGO: u32 = 0x3cb9f9a;
/// Speed check (logo deferred above 40 m/s), then `RVA_SPEED_RESULT`.
const RVA_SPEED: u32 = 0x3cba114;

const DLL_PROCESS_ATTACH: u32 = 1;
const LDR_DLL_NOTIFICATION_REASON_LOADED: u32 = 1;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const PAGE_GUARD: u32 = 0x100;
const STD_ERROR_HANDLE: u32 = -12i32 as u32;
/// Stub block: code page, then a data page holding the last district.
const STUB_BLOCK: usize = 0x2000;
const PAGE: u64 = 0x1000;

#[repr(C)]
struct MemoryBasicInformation {
    base_address: *mut c_void,
    allocation_base: *mut c_void,
    allocation_protect: u32,
    partition_id: u16,
    region_size: usize,
    state: u32,
    protect: u32,
    kind: u32,
}

#[repr(C)]
struct ModuleInfo {
    base: *mut c_void,
    size: u32,
    entry: *mut c_void,
}

/// LDR_DLL_LOADED_NOTIFICATION_DATA.
#[repr(C)]
struct LoadedData {
    flags: u32,
    full_name: *const c_void,
    base_name: *const c_void,
    base: *mut c_void,
    size: u32,
}

type Notification = unsafe extern "system" fn(u32, *const LoadedData, *mut c_void);
type Register = unsafe extern "system" fn(u32, Notification, *mut c_void, *mut *mut c_void) -> i32;

#[link(name = "kernel32")]
extern "system" {
    fn DisableThreadLibraryCalls(module: Handle) -> i32;
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetProcAddress(module: Handle, name: *const u8) -> *mut c_void;
    fn GetModuleFileNameW(module: Handle, buf: *mut u16, len: u32) -> u32;
    fn GetEnvironmentVariableW(name: *const u16, buf: *mut u16, len: u32) -> u32;
    fn GetCurrentProcess() -> Handle;
    fn VirtualAlloc(addr: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
    fn VirtualProtect(addr: *mut c_void, size: usize, protect: u32, old: *mut u32) -> i32;
    fn VirtualQuery(addr: *const c_void, info: *mut MemoryBasicInformation, len: usize) -> usize;
    fn FlushInstructionCache(process: Handle, addr: *const c_void, size: usize) -> i32;
    fn K32EnumProcessModules(process: Handle, modules: *mut Handle, cb: u32, needed: *mut u32) -> i32;
    fn K32GetModuleInformation(process: Handle, module: Handle, info: *mut ModuleInfo, cb: u32) -> i32;
    fn GetStdHandle(which: u32) -> Handle;
    fn WriteFile(file: Handle, buf: *const u8, len: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
}

static PATCHED: AtomicBool = AtomicBool::new(false);
static LOG: OnceLock<PathBuf> = OnceLock::new();
static mut COOKIE: *mut c_void = core::ptr::null_mut();

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn log(line: &str) {
    if let Some(path) = LOG.get() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{line}");
        }
    }
}

/// One line on the console, written straight to the handle (no Rust lock is
/// taken while the loader lock is held).
fn say(line: &str) {
    let text = format!("{line}\r\n");
    let mut written = 0u32;
    // SAFETY: a valid buffer and length; a null or invalid handle makes WriteFile fail.
    unsafe {
        let handle = GetStdHandle(STD_ERROR_HANDLE);
        if !handle.is_null() && handle as isize != -1 {
            WriteFile(handle, text.as_ptr(), text.len() as u32, &mut written, core::ptr::null_mut());
        }
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Whether `[at, at + len)` is committed, readable memory.
unsafe fn readable(at: u64, len: usize) -> bool {
    for p in [at, at + len as u64 - 1] {
        let mut info: MemoryBasicInformation = core::mem::zeroed();
        if VirtualQuery(p as *const c_void, &mut info, core::mem::size_of::<MemoryBasicInformation>()) == 0 {
            return false;
        }
        if info.state != MEM_COMMIT || info.protect == 0 || info.protect & (PAGE_NOACCESS | PAGE_GUARD) != 0 {
            return false;
        }
    }
    true
}

/// A tiny x86-64 assembler: bytes, short-branch fixups, rip-relative operands.
struct Asm {
    at: u64,
    b: Vec<u8>,
}

impl Asm {
    fn here(&self) -> u64 {
        self.at + self.b.len() as u64
    }
    fn put(&mut self, bytes: &[u8]) {
        self.b.extend_from_slice(bytes);
    }
    /// `op` followed by a 32-bit displacement to `target`, relative to the end
    /// of the instruction (jmp rel32, and rip-relative memory operands).
    fn rel32(&mut self, op: &[u8], target: u64) -> Option<()> {
        self.put(op);
        let next = self.here() + 4;
        let d = i32::try_from(target as i64 - next as i64).ok()?;
        self.put(&d.to_le_bytes());
        Some(())
    }
    /// `jmp [rip+0]` with the absolute target after it (no register used).
    fn jmp_abs(&mut self, target: u64) {
        self.put(&[0xFF, 0x25, 0, 0, 0, 0]);
        self.put(&target.to_le_bytes());
    }
    /// A short conditional branch; `bind` sets where it goes.
    fn jcc8(&mut self, op: u8) -> usize {
        self.put(&[op, 0]);
        self.b.len() - 1
    }
    fn bind(&mut self, fixup: usize) -> Option<()> {
        let d = self.b.len() - (fixup + 1);
        self.b[fixup] = u8::try_from(d).ok().filter(|d| *d < 0x80)?;
        Some(())
    }
    fn align(&mut self, n: usize) {
        while self.b.len() % n != 0 {
            self.b.push(0xCC);
        }
    }
}

/// The stub's code and its three entries.
struct Stub {
    code: Vec<u8>,
    /// Replaces the speed check's result: too fast -> as unmodded (deferred
    /// if undiscovered, else name only); else discovered -> logo, else ->
    /// mark + logo.
    speed_result: u64,
    /// Replaces the decision after a deferred entry.
    recheck: u64,
    /// Replaces the decision on a location change.
    entry: u64,
}

const TEST_R15: [u8; 3] = [0x4D, 0x85, 0xFF]; // test r15, r15
const TEST_BPL: [u8; 3] = [0x40, 0x84, 0xED]; // test bpl, bpl
const CMP_EBX_RIP: [u8; 2] = [0x3B, 0x1D]; // cmp ebx, [rip+d32]
const MOV_RIP_EBX: [u8; 2] = [0x89, 0x1D]; // mov [rip+d32], ebx
const MOV_EBX_RSI: [u8; 2] = [0x8B, 0x1E]; // mov ebx, [rsi]
const JZ: u8 = 0x74;
const JNZ: u8 = 0x75;
const JA: u8 = 0x77;

/// Builds the stub for an image at `base`, its code at `at`, the last
/// district's hash (u32) at `last`.
fn build_stub(base: u64, at: u64, last: u64) -> Option<Stub> {
    let mut a = Asm { at, b: Vec::new() };

    // speed_result: flags still hold the title's speed compare (ja = too
    // fast); bpl = discovered bit (left as the title loaded it).
    let speed_result = a.here();
    let too_fast = a.jcc8(JA);
    a.put(&MOV_EBX_RSI);
    let dispatch = a.here();
    a.put(&TEST_BPL);
    let to_logo = a.jcc8(JNZ);
    a.jmp_abs(base + RVA_MARK as u64);
    a.bind(to_logo)?;
    a.jmp_abs(base + RVA_LOGO as u64);
    a.bind(too_fast)?;
    a.put(&TEST_BPL);
    let to_name = a.jcc8(JNZ);
    a.jmp_abs(base + RVA_DEFERRED as u64);
    a.bind(to_name)?;
    a.jmp_abs(base + RVA_NAME_ONLY as u64);

    // One decision, `next` the way on for a new district.
    let decision = |a: &mut Asm, next: &dyn Fn(&mut Asm) -> Option<()>| -> Option<u64> {
        a.align(16);
        let start = a.here();
        a.put(&TEST_R15);
        let no_record = a.jcc8(JZ);
        a.put(&TEST_BPL);
        let undiscovered = a.jcc8(JZ);
        a.rel32(&CMP_EBX_RIP, last)?;
        let same = a.jcc8(JZ);
        a.bind(undiscovered)?;
        a.rel32(&MOV_RIP_EBX, last)?;
        next(a)?;
        a.bind(no_record)?;
        a.bind(same)?;
        a.jmp_abs(base + RVA_NAME_ONLY as u64);
        Some(start)
    };
    // After a deferred entry the speed check already passed: on to dispatch.
    let recheck = decision(&mut a, &|a| a.rel32(&[0xE9], dispatch))?;
    // On a location change: the title's speed check first.
    let entry = decision(&mut a, &|a| {
        a.jmp_abs(base + RVA_SPEED as u64);
        Some(())
    })?;
    Some(Stub { code: a.b, speed_result, recheck, entry })
}

/// `jmp to` at `site`, padded with NOPs to `len` bytes.
fn site_jump(site: u64, to: u64, len: usize) -> Option<Vec<u8>> {
    let mut a = Asm { at: site, b: Vec::new() };
    a.rel32(&[0xE9], to)?;
    match len - 5 {
        4 => a.put(&[0x0F, 0x1F, 0x40, 0x00]),
        10 => a.put(&[0x66, 0x0F, 0x1F, 0x84, 0, 0, 0, 0, 0, 0x90]),
        _ => return None,
    }
    Some(a.b)
}

/// A block for the stub within jump reach of `near` (below the image, else above it).
unsafe fn alloc_near(near: u64, image_lo: u64, image_hi: u64) -> Option<u64> {
    const GRANULE: u64 = 0x1_0000;
    const REACH: u64 = 0x7000_0000;
    let mut a = (image_lo & !(GRANULE - 1)).checked_sub(GRANULE)?;
    while a >= near.saturating_sub(REACH) && a >= GRANULE {
        let p = VirtualAlloc(a as *mut c_void, STUB_BLOCK, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
        if !p.is_null() {
            return Some(p as u64);
        }
        a -= GRANULE;
    }
    let mut a = (image_hi + GRANULE - 1) & !(GRANULE - 1);
    while a + STUB_BLOCK as u64 <= near + REACH {
        let p = VirtualAlloc(a as *mut c_void, STUB_BLOCK, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
        if !p.is_null() {
            return Some(p as u64);
        }
        a += GRANULE;
    }
    None
}

/// Writes `bytes` over code at `at`.
unsafe fn write_code(at: u64, bytes: &[u8]) -> bool {
    let mut old = 0u32;
    if VirtualProtect(at as *mut c_void, bytes.len(), PAGE_EXECUTE_READWRITE, &mut old) == 0 {
        return false;
    }
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len());
    let mut ignored = 0u32;
    VirtualProtect(at as *mut c_void, bytes.len(), old, &mut ignored);
    FlushInstructionCache(GetCurrentProcess(), at as *const c_void, bytes.len());
    true
}

#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    TooSmall,
    WrongBuild,
    NoStubMemory,
    Encoding,
    Protect,
}

/// Patches the image at `base` (`size` bytes). Returns the stub address.
unsafe fn patch_image(base: u64, size: u64) -> Result<u64, Refusal> {
    if size < MIN_IMAGE {
        return Err(Refusal::TooSmall);
    }
    for (lo, hi, want) in WINDOWS {
        let len = (hi - lo) as usize;
        let at = base + lo as u64;
        if !readable(at, len) || fnv1a64(core::slice::from_raw_parts(at as *const u8, len)) != want {
            return Err(Refusal::WrongBuild);
        }
    }
    let block = alloc_near(base + RVA_ENTRY as u64, base, base + size).ok_or(Refusal::NoStubMemory)?;
    let last = block + PAGE;
    let stub = build_stub(base, block, last).ok_or(Refusal::Encoding)?;
    let sites = [
        (RVA_SPEED_RESULT, stub.speed_result, 9),
        (RVA_ENTRY, stub.entry, 15),
        (RVA_RECHECK, stub.recheck, 15),
    ];
    let mut writes = Vec::new();
    for (rva, to, len) in sites {
        let at = base + rva as u64;
        writes.push((at, site_jump(at, to, len).ok_or(Refusal::Encoding)?));
    }
    core::ptr::copy_nonoverlapping(stub.code.as_ptr(), block as *mut u8, stub.code.len());
    let mut old = 0u32;
    if VirtualProtect(block as *mut c_void, PAGE as usize, PAGE_EXECUTE_READ, &mut old) == 0 {
        return Err(Refusal::Protect);
    }
    FlushInstructionCache(GetCurrentProcess(), block as *const c_void, stub.code.len());
    for (at, bytes) in writes {
        if !write_code(at, &bytes) {
            return Err(Refusal::Protect);
        }
    }
    Ok(block)
}

/// Looks at one mapped module; patches it if it is the supported build.
unsafe fn consider(base: u64, size: u64, how: &str) {
    if PATCHED.load(Ordering::Acquire) || size < MIN_IMAGE {
        return;
    }
    match patch_image(base, size) {
        Ok(stub) => {
            PATCHED.store(true, Ordering::Release);
            log(&format!(
                "patched the title image at {base:#x} ({how}): a district's logo now shows on every entry into a different district (stub at {stub:#x})"
            ));
            say("District logos: on (a district's logo shows each time you enter a different district).");
        }
        Err(Refusal::TooSmall) => {}
        Err(Refusal::WrongBuild) => log(&format!(
            "image at {base:#x} ({} MiB, {how}): not the {BUILD} code this mod patches; left unchanged",
            size >> 20
        )),
        Err(e) => {
            log(&format!("image at {base:#x} ({how}): not patched ({e:?}); left as it was"));
            say("District logos: could not patch the game; it runs unmodified (see district-logos.log).");
        }
    }
}

unsafe extern "system" fn on_dll_loaded(reason: u32, data: *const LoadedData, _context: *mut c_void) {
    if reason != LDR_DLL_NOTIFICATION_REASON_LOADED || data.is_null() {
        return;
    }
    consider((*data).base as u64, (*data).size as u64, "on load");
}

fn switched_off() -> bool {
    let name = wide("LARP_DISTRICT_LOGOS");
    let mut buf = [0u16; 16];
    // SAFETY: valid buffers and lengths.
    let n = unsafe { GetEnvironmentVariableW(name.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    n > 0 && n < buf.len() && String::from_utf16_lossy(&buf[..n]).trim() == "0"
}

unsafe fn attach(module: Handle) {
    DisableThreadLibraryCalls(module);
    let mut buf = vec![0u16; 1024];
    let n = GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) as usize;
    if n > 0 && n < buf.len() {
        let path = PathBuf::from(String::from_utf16_lossy(&buf[..n])).with_extension("log");
        let _ = std::fs::write(&path, b"");
        let _ = LOG.set(path);
    }
    log(&format!("district-logos {VERSION} (for {BUILD})"));
    if switched_off() {
        log("off: LARP_DISTRICT_LOGOS=0; nothing changed");
        return;
    }
    let ntdll = GetModuleHandleW(wide("ntdll.dll").as_ptr());
    let register = if ntdll.is_null() {
        core::ptr::null_mut()
    } else {
        GetProcAddress(ntdll, b"LdrRegisterDllNotification\0".as_ptr())
    };
    if register.is_null() {
        log("LdrRegisterDllNotification not found: only an image already mapped can be patched");
    } else {
        let register: Register = core::mem::transmute(register);
        let status = register(0, on_dll_loaded, core::ptr::null_mut(), &raw mut COOKIE);
        if status != 0 {
            log(&format!("LdrRegisterDllNotification failed ({status:#x})"));
        }
    }
    // An image mapped before this DLL loaded (not the launcher's order today).
    let mut modules = vec![core::ptr::null_mut::<c_void>(); 1024];
    let mut needed = 0u32;
    let process = GetCurrentProcess();
    if K32EnumProcessModules(process, modules.as_mut_ptr(), (modules.len() * 8) as u32, &mut needed) != 0 {
        for &m in modules.iter().take((needed as usize / 8).min(modules.len())) {
            let mut info: ModuleInfo = core::mem::zeroed();
            if K32GetModuleInformation(process, m, &mut info, core::mem::size_of::<ModuleInfo>() as u32) != 0 {
                consider(info.base as u64, info.size as u64, "already mapped");
            }
        }
    }
    if !PATCHED.load(Ordering::Acquire) {
        log("waiting for the title image");
    }
}

/// # Safety
/// Called by the Windows loader.
#[no_mangle]
pub unsafe extern "system" fn DllMain(module: Handle, reason: u32, _reserved: *mut c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        attach(module);
    }
    1
}

#[cfg(test)]
mod tests;
