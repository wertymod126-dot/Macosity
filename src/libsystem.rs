// Windows versions of functions that macOS programs expect from libSystem.
// Mac code passes arguments differently from Windows code, hence extern "sysv64".
use std::alloc::{alloc, dealloc, Layout};
use std::ffi::CStr;
use std::io::Write;

pub fn lookup(name: &str) -> Option<usize> {
    Some(match name {
        "_puts" => puts as *const () as usize,
        "_printf" => printf as *const () as usize,
        "_snprintf" => snprintf as *const () as usize,
        "_putchar" => putchar as *const () as usize,
        "_write" => write as *const () as usize,
        "_strlen" => strlen as *const () as usize,
        "_memset" => memset as *const () as usize,
        "_memcpy" | "_memmove" => memmove as *const () as usize,
        "_malloc" => malloc as *const () as usize,
        "_free" => free as *const () as usize,
        "_getpid" => getpid as *const () as usize,
        "___stack_chk_guard" => stack_guard(),
        "___stack_chk_fail" => stack_check_failed as *const () as usize,
        "_exit" => exit as *const () as usize,
        _ => return None,
    })
}

pub fn quit(code: i32) -> ! {
    let _ = std::io::stdout().flush();
    std::process::exit(code & 0xff) // macOS keeps only the low 8 bits
}
fn out(b: &[u8]) -> i32 { if std::io::stdout().write_all(b).is_ok() { b.len() as i32 } else { -1 } }

// Compilers place this secret number on the stack and check it before returning, to
// catch buffer overruns. It is random on each run and its lowest byte is zero.
fn stack_guard() -> usize {
    use std::hash::{BuildHasher, RandomState};
    static GUARD: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    GUARD.get_or_init(|| RandomState::new().hash_one(0) as usize & !0xff) as *const usize as usize
}
unsafe extern "sysv64" fn stack_check_failed() -> ! { crate::objc::fail("the program overran a buffer and was stopped".into()) }

unsafe extern "sysv64" fn exit(code: i32) -> ! { quit(code) }
unsafe extern "sysv64" fn getpid() -> i32 { std::process::id() as i32 }
unsafe extern "sysv64" fn strlen(s: *const i8) -> usize { CStr::from_ptr(s).to_bytes().len() }
unsafe extern "sysv64" fn putchar(c: i32) -> i32 { out(&[c as u8]); c & 0xff }
unsafe extern "sysv64" fn puts(s: *const i8) -> i32 { out(CStr::from_ptr(s).to_bytes()); out(b"\n") }
unsafe extern "sysv64" fn write(fd: i32, p: *const u8, n: usize) -> isize {
    let b = std::slice::from_raw_parts(p, n);
    let ok = match fd { 1 => out(b) >= 0 && std::io::stdout().flush().is_ok(), 2 => std::io::stderr().write_all(b).is_ok(), _ => false };
    if ok { n as isize } else { -1 }
}

unsafe extern "sysv64" fn memset(p: *mut u8, v: i32, n: usize) -> *mut u8 { std::ptr::write_bytes(p, v as u8, n); p }
unsafe extern "sysv64" fn memmove(to: *mut u8, from: *const u8, n: usize) -> *mut u8 { std::ptr::copy(from, to, n); to }

// The block size is kept in the 16 bytes before the pointer, so free() can find it.
unsafe extern "sysv64" fn malloc(n: usize) -> *mut u8 {
    let Some(size) = n.checked_add(16) else { return std::ptr::null_mut() };
    let Ok(l) = Layout::from_size_align(size, 16) else { return std::ptr::null_mut() };
    let p = alloc(l);
    if p.is_null() { return p; }
    *(p as *mut usize) = size;
    p.add(16)
}
unsafe extern "sysv64" fn free(p: *mut u8) {
    if p.is_null() { return; }
    let p = p.sub(16);
    dealloc(p, Layout::from_size_align_unchecked(*(p as *mut usize), 16));
}

// Mac variadic calls put integers in 5 registers, decimals in xmm0-7 and the rest on
// the stack. Spelling all of them out lets us read them without special compiler support.
// Limit: up to 6 stack values.
#[allow(clippy::too_many_arguments)]
unsafe extern "sysv64" fn printf(
    fmt: *const i8, a: u64, b: u64, c: u64, d: u64, e: u64,
    f0: f64, f1: f64, f2: f64, f3: f64, f4: f64, f5: f64, f6: f64, f7: f64,
    s0: u64, s1: u64, s2: u64, s3: u64, s4: u64, s5: u64,
) -> i32 {
    out(&format(fmt, &[a, b, c, d, e], &[f0, f1, f2, f3, f4, f5, f6, f7], &[s0, s1, s2, s3, s4, s5]))
}

#[allow(clippy::too_many_arguments)]
unsafe extern "sysv64" fn snprintf(
    buf: *mut u8, size: usize, fmt: *const i8, c: u64, d: u64, e: u64,
    f0: f64, f1: f64, f2: f64, f3: f64, f4: f64, f5: f64, f6: f64, f7: f64,
    s0: u64, s1: u64, s2: u64, s3: u64, s4: u64, s5: u64,
) -> i32 {
    let r = format(fmt, &[c, d, e], &[f0, f1, f2, f3, f4, f5, f6, f7], &[s0, s1, s2, s3, s4, s5]);
    if size > 0 {
        let n = r.len().min(size - 1);
        std::ptr::copy_nonoverlapping(r.as_ptr(), buf, n);
        *buf.add(n) = 0;
    }
    r.len() as i32
}

unsafe fn format(fmt: *const i8, ints: &[u64], floats: &[f64; 8], stack: &[u64]) -> Vec<u8> {
    let (mut i, mut x, mut s) = (0, 0, 0);
    let mut next_stack = || { s += 1; stack.get(s - 1).copied().unwrap_or(0) };
    let mut r: Vec<u8> = Vec::new();
    let f = CStr::from_ptr(fmt).to_bytes();
    let mut k = 0;
    while k < f.len() {
        if f[k] != b'%' { r.push(f[k]); k += 1; continue; }
        let start = k; k += 1;
        let (mut left, mut zero) = (false, false);
        while k < f.len() && (f[k] == b'-' || f[k] == b'0') { if f[k] == b'-' { left = true } else { zero = true } k += 1; }
        let num = |k: &mut usize| { let mut n = 0usize; while *k < f.len() && f[*k].is_ascii_digit() { n = (n * 10 + (f[*k] - b'0') as usize).min(4096); *k += 1; } n };
        let width = num(&mut k);
        let prec = if k < f.len() && f[k] == b'.' { k += 1; Some(num(&mut k)) } else { None };
        let mut long = false;
        while k < f.len() && matches!(f[k], b'l' | b'z' | b'j' | b't' | b'q' | b'h') { long |= f[k] != b'h'; k += 1; }
        let Some(&conv) = f.get(k) else { r.extend(&f[start..]); break };
        k += 1;
        let mut int = || { i += 1; if i <= ints.len() { ints[i - 1] } else { next_stack() } };
        let text: Vec<u8> = match conv {
            b'%' => b"%".to_vec(),
            b'd' | b'i' => { let v = int(); if long { (v as i64).to_string() } else { (v as i32).to_string() }.into_bytes() }
            b'u' => { let v = int(); if long { v } else { v as u32 as u64 }.to_string().into_bytes() }
            b'x' => { let v = int(); format!("{:x}", if long { v } else { v as u32 as u64 }).into_bytes() }
            b'X' => { let v = int(); format!("{:X}", if long { v } else { v as u32 as u64 }).into_bytes() }
            b'p' => format!("{:#x}", int()).into_bytes(),
            b'c' => vec![int() as u8],
            b's' => {
                let p = int() as *const i8;
                if p.is_null() { b"(null)".to_vec() }
                else if let Some(m) = prec { (0..m).map(|j| *p.add(j) as u8).take_while(|&b| b != 0).collect() }
                else { CStr::from_ptr(p).to_bytes().to_vec() }
            }
            b'f' => {
                x += 1;
                let v = if x <= 8 { floats[x - 1] } else { f64::from_bits(next_stack()) };
                format!("{:.*}", prec.unwrap_or(6), v).into_bytes()
            }
            _ => f[start..k].to_vec(), // not written yet: show it as typed
        };
        let pad = width.saturating_sub(text.len());
        if left { r.extend(&text); r.extend(vec![b' '; pad]); }
        else if zero && !matches!(conv, b's' | b'c') {
            let sign = text.starts_with(b"-") as usize;
            r.extend(&text[..sign]); r.extend(vec![b'0'; pad]); r.extend(&text[sign..]);
        } else { r.extend(vec![b' '; pad]); r.extend(&text); }
    }
    r
}
