//! Offline checks: no title code runs. The decisions are run on the CPU
//! against landing pads placed where the stub's jumps go; the real-code test
//! copies only the checked windows out of the title file (read-only) into a
//! scratch block, set `DL_EXE` to its path to run it.

use super::*;

const NAME_ONLY: u32 = 1;
const MARK: u32 = 2;
const LOGO: u32 = 3;
const SPEED: u32 = 4;
const DEFERRED: u32 = 5;
const SPAN: usize = 0x3cbc000;

/// A scratch block standing in for the image (read-write, committed).
unsafe fn fake_image() -> u64 {
    let p = VirtualAlloc(core::ptr::null_mut(), SPAN, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    assert!(!p.is_null(), "scratch image");
    p as u64
}

/// `mov eax, id; ret` at every place the stub can jump to, and the code pages executable.
unsafe fn landing_pads(base: u64) {
    for (rva, id) in [
        (RVA_NAME_ONLY, NAME_ONLY),
        (RVA_MARK, MARK),
        (RVA_LOGO, LOGO),
        (RVA_SPEED, SPEED),
        (RVA_DEFERRED, DEFERRED),
    ] {
        let mut pad = vec![0xB8];
        pad.extend_from_slice(&id.to_le_bytes());
        pad.push(0xC3);
        core::ptr::copy_nonoverlapping(pad.as_ptr(), (base + rva as u64) as *mut u8, pad.len());
    }
    let mut old = 0;
    let lo = base + 0x3cb9000;
    assert!(VirtualProtect(lo as _, 0x2000, PAGE_EXECUTE_READWRITE, &mut old) != 0);
    FlushInstructionCache(GetCurrentProcess(), lo as _, 0x2000);
}

/// Calls `at` with the registers and flags the title holds there: r15 =
/// district record (0 = none), bpl = discovered bit, ebx = location hash,
/// rsi = the location item (its hash first), flags = the speed compare
/// (`fast`: above the limit). Returns (pad id, ebx at the pad).
unsafe fn call_site(at: u64, record: u64, discovered: u64, zone: u64, fast: bool) -> (u32, u32) {
    let item: u32 = 0xA1B2_C3D4;
    let id: u64;
    let ebx: u64;
    core::arch::asm!(
        "push rbx",
        "push rbp",
        "mov rbx, {zone}",
        "mov rbp, {disc}",
        "mov r15, {rec}",
        "mov eax, {cmp:e}",
        "cmp eax, 1",
        "call {at}",
        "mov {ebx}, rbx",
        "pop rbp",
        "pop rbx",
        zone = in(reg) zone,
        disc = in(reg) discovered,
        rec = in(reg) record,
        cmp = in(reg) if fast { 2u64 } else { 1 },
        at = in(reg) at,
        ebx = lateout(reg) ebx,
        in("rsi") &item as *const u32,
        out("rax") id,
        out("r15") _,
    );
    (id as u32, ebx as u32)
}

/// The whole behaviour, on a freshly patched image (last district = none).
unsafe fn run_sequence(base: u64) {
    let entry = base + RVA_ENTRY as u64;
    let recheck = base + RVA_RECHECK as u64;
    let speed = base + RVA_SPEED_RESULT as u64;
    let (a, b, c, d) = (0x1111, 0x2222, 0x3333, 0x4444);
    let steps: [(&str, u64, u64, u64, u64, bool, u32); 17] = [
        ("no district record: name only", entry, 0, 1, a, false, NAME_ONLY),
        ("undiscovered: first-visit path", entry, 1, 0, a, false, SPEED),
        ("slow enough, undiscovered: mark + logo", speed, 1, 0, 0, false, MARK),
        ("slow enough, discovered: logo, no mark", speed, 1, 1, 0, false, LOGO),
        ("too fast, undiscovered: deferred as unmodded", speed, 1, 0, 0, true, DEFERRED),
        ("too fast, discovered: name only as unmodded", speed, 1, 1, 0, true, NAME_ONLY),
        ("same district again: name only", entry, 1, 1, a, false, NAME_ONLY),
        ("different discovered district: first-visit checks", entry, 1, 1, b, false, SPEED),
        ("unnamed area: name only", entry, 0, 1, c, false, NAME_ONLY),
        ("back into the same district: name only", entry, 1, 1, b, false, NAME_ONLY),
        ("into another district: first-visit checks", entry, 1, 1, a, false, SPEED),
        ("deferred re-check, new district: logo", recheck, 1, 1, b, false, LOGO),
        ("deferred re-check, same district: name only", recheck, 1, 1, b, false, NAME_ONLY),
        ("deferred re-check, undiscovered: mark + logo", recheck, 1, 0, d, false, MARK),
        ("deferred re-check, no record: name only", recheck, 0, 0, c, false, NAME_ONLY),
        ("same as the deferred one: name only", entry, 1, 1, d, false, NAME_ONLY),
        ("undiscovered is always the first-visit path", entry, 1, 0, d, false, SPEED),
    ];
    for (what, at, record, discovered, zone, fast, want) in steps {
        let (got, ebx) = call_site(at, record, discovered, zone, fast);
        assert_eq!(got, want, "{what}");
        if at == speed && !fast {
            assert_eq!(ebx, 0xA1B2_C3D4, "{what}: ebx loaded from the item as the title does");
        }
    }
}

#[test]
fn patched_spans_end_where_the_title_continues() {
    assert_eq!(RVA_RECHECK + 15, RVA_MARK);
    assert_eq!(RVA_ENTRY + 15, RVA_NAME_ONLY);
    assert_eq!(RVA_SPEED_RESULT + 9, RVA_DEFERRED);
    for (rva, len) in [(RVA_RECHECK, 15), (RVA_ENTRY, 15), (RVA_SPEED_RESULT, 9)] {
        assert!(WINDOWS.iter().any(|&(lo, hi, _)| lo <= rva && rva + len <= hi), "{rva:#x} inside a checked window");
    }
    for rva in [RVA_NAME_ONLY, RVA_MARK, RVA_LOGO, RVA_SPEED, RVA_DEFERRED] {
        assert!(WINDOWS.iter().any(|&(lo, hi, _)| lo <= rva && rva + 10 <= hi), "{rva:#x} inside a checked window");
    }
}

#[test]
fn decisions_run_on_the_cpu() {
    unsafe {
        let base = fake_image();
        let block = alloc_near(base + RVA_ENTRY as u64, base, base + SPAN as u64).expect("stub block");
        let stub = build_stub(base, block, block + PAGE).expect("stub");
        core::ptr::copy_nonoverlapping(stub.code.as_ptr(), block as *mut u8, stub.code.len());
        let mut old = 0;
        assert!(VirtualProtect(block as _, PAGE as usize, PAGE_EXECUTE_READ, &mut old) != 0);
        for (rva, to, len) in [(RVA_SPEED_RESULT, stub.speed_result, 9), (RVA_ENTRY, stub.entry, 15), (RVA_RECHECK, stub.recheck, 15)] {
            let at = base + rva as u64;
            let bytes = site_jump(at, to, len).expect("site jump");
            assert_eq!(bytes.len(), len);
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, len);
        }
        landing_pads(base);
        run_sequence(base);
    }
}

#[test]
fn stub_disassembly() {
    use iced_x86::{Decoder, DecoderOptions, Formatter, IntelFormatter};
    let (base, at) = (0x1_4000_0000u64, 0x1_3fff_0000u64);
    let stub = build_stub(base, at, at + PAGE).expect("stub");
    let mut decoder = Decoder::with_ip(64, &stub.code, at, DecoderOptions::NONE);
    let mut formatter = IntelFormatter::new();
    let mut out = String::new();
    while decoder.can_decode() {
        let insn = decoder.decode();
        assert!(!insn.is_invalid(), "invalid instruction at {:#x}", insn.ip());
        let mut text = String::new();
        formatter.format(&insn, &mut text);
        println!("{:#x}  {text}", insn.ip());
        out.push_str(&text);
        out.push('\n');
        if text.starts_with("jmp qword ptr") {
            // the absolute target follows the jump
            let off = (insn.next_ip() - at) as usize;
            let target = u64::from_le_bytes(stub.code[off..off + 8].try_into().unwrap());
            println!("            -> {target:#x} (rva {:#x})", target - base);
            decoder.set_position(off + 8).unwrap();
            decoder.set_ip(insn.next_ip() + 8);
        }
    }
    assert!(out.contains("test bpl,bpl") && out.contains("test r15,r15") && out.contains("mov ebx,[rsi]"));
    assert!(out.matches("cmp ebx,[").count() == 2 && out.matches("mov [").count() == 2);
}

/// The section-mapped offset of `rva` in a PE file.
fn file_offset(pe: &[u8], rva: u32) -> usize {
    let u16_at = |o: usize| u16::from_le_bytes(pe[o..o + 2].try_into().unwrap()) as usize;
    let u32_at = |o: usize| u32::from_le_bytes(pe[o..o + 4].try_into().unwrap());
    let nt = u32_at(0x3c) as usize;
    let sections = nt + 24 + u16_at(nt + 20);
    for i in 0..u16_at(nt + 6) {
        let s = sections + i * 40;
        let (va, raw_size, raw) = (u32_at(s + 12), u32_at(s + 16), u32_at(s + 20));
        if va <= rva && rva < va + raw_size {
            return (raw + rva - va) as usize;
        }
    }
    panic!("rva {rva:#x} not in the file");
}

#[test]
fn patches_the_real_code() {
    let Some(exe) = std::env::var_os("DL_EXE") else {
        eprintln!("DL_EXE not set: skipped");
        return;
    };
    let file = std::fs::read(&exe).expect("title file");
    unsafe {
        // Another build: one byte off in a window, nothing may change.
        let other = fake_image();
        for (lo, hi, _) in WINDOWS {
            let off = file_offset(&file, lo);
            core::ptr::copy_nonoverlapping(file[off..].as_ptr(), (other + lo as u64) as *mut u8, (hi - lo) as usize);
        }
        *((other + WINDOWS[1].0 as u64 + 3) as *mut u8) ^= 0x01;
        let before: Vec<u8> = core::slice::from_raw_parts((other + 0x3cb9000) as *const u8, 0x2000).to_vec();
        assert_eq!(patch_image(other, SPAN as u64), Err(Refusal::WrongBuild));
        assert_eq!(core::slice::from_raw_parts((other + 0x3cb9000) as *const u8, 0x2000), &before[..]);

        // The supported build.
        let base = fake_image();
        for (lo, hi, _) in WINDOWS {
            let off = file_offset(&file, lo);
            core::ptr::copy_nonoverlapping(file[off..].as_ptr(), (base + lo as u64) as *mut u8, (hi - lo) as usize);
        }
        let stub = patch_image(base, SPAN as u64).expect("patched");
        for (rva, len) in [(RVA_RECHECK, 15usize), (RVA_ENTRY, 15), (RVA_SPEED_RESULT, 9)] {
            let at = base + rva as u64;
            let code = core::slice::from_raw_parts(at as *const u8, len);
            assert_eq!(code[0], 0xE9, "{rva:#x} starts with jmp rel32");
            let to = (at + 5).wrapping_add(i32::from_le_bytes(code[1..5].try_into().unwrap()) as i64 as u64);
            assert!(to >= stub && to < stub + PAGE, "{rva:#x} jumps into the stub");
        }
        landing_pads(base);
        run_sequence(base);
    }
}
