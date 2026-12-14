//! Loader check for district-logos, no title code run: loads the mod, then
//! maps the launcher's prepared title image the way the launcher does
//! (LoadLibraryExW, flags 0; the prepared image has no entry point and no
//! imports), and reports whether the three branch sites now jump into the stub.
//! usage: loadcheck <mod.dll> <prepared image.dll>
use std::ffi::c_void;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn GetLastError() -> u32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (dll, image) = (&args[1], &args[2]);
    unsafe {
        let m = LoadLibraryW(wide(dll).as_ptr());
        println!("mod: {}", if m.is_null() { format!("failed ({})", GetLastError()) } else { format!("loaded at {m:p}") });
        let base = LoadLibraryExW(wide(image).as_ptr(), std::ptr::null_mut(), 0) as u64;
        if base == 0 {
            println!("image: failed ({})", GetLastError());
            std::process::exit(2);
        }
        println!("image: mapped at {base:#x}");
        let mut patched = 0;
        for (name, rva) in [("re-check", 0x3cb9f67u64), ("entry", 0x3cba0bf), ("speed result", 0x3cba17c)] {
            let at = base + rva;
            let code = std::slice::from_raw_parts(at as *const u8, 5);
            let to = (at + 5).wrapping_add(i32::from_le_bytes(code[1..5].try_into().unwrap()) as i64 as u64);
            let outside = to < base || to >= base + 0xb06d000;
            println!("  {name:12} rva {rva:#x}: first byte {:#04x}, jumps to {to:#x} ({})", code[0],
                if code[0] == 0xE9 && outside { patched += 1; "stub" } else { "title code" });
        }
        println!("{patched}/3 sites patched");
    }
}
