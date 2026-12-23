// maclayer: loads an x86-64 macOS (Mach-O) program into a Windows process and runs it.
mod appkit;
mod libsystem;
mod objc;
use std::ffi::{c_void, CString};

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(a: *mut c_void, n: usize, t: u32, p: u32) -> *mut c_void;
    fn VirtualProtect(a: *mut c_void, n: usize, p: u32, old: *mut u32) -> i32;
}

type Res<T> = Result<T, String>;

fn bytes<const N: usize>(d: &[u8], o: usize) -> Res<[u8; N]> {
    o.checked_add(N).and_then(|e| d.get(o..e)).map(|s| s.try_into().unwrap())
        .ok_or_else(|| format!("file is truncated or corrupt at offset {o:#x}"))
}
fn u16a(d: &[u8], o: usize) -> Res<u16> { bytes(d, o).map(u16::from_le_bytes) }
fn u32a(d: &[u8], o: usize) -> Res<u32> { bytes(d, o).map(u32::from_le_bytes) }
fn u64a(d: &[u8], o: usize) -> Res<u64> { bytes(d, o).map(u64::from_le_bytes) }
fn cstr(d: &[u8], o: usize) -> Res<String> {
    let s = d.get(o..).ok_or("string outside file")?;
    let n = s.iter().position(|&b| b == 0).ok_or("unterminated string")?;
    Ok(String::from_utf8_lossy(&s[..n]).into_owned())
}

struct Segment { name: String, vmaddr: u64, vmsize: u64, fileoff: u64, filesize: u64, prot: u32 }

fn run(path: &str, args: &[String], verbose: bool) -> Res<i32> {
    let f = std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    match u32a(&f, 0)? {
        0xfeedfacf => {}
        0xbebafeca => return Err("universal (fat) files are not supported yet".into()),
        _ => return Err("not a 64-bit macOS program".into()),
    }
    if u32a(&f, 4)? != 0x0100_0007 { return Err("only Intel (x86_64) programs are supported".into()); }
    if u32a(&f, 12)? != 2 { return Err("not an executable program".into()); }

    // 1. Read the load commands.
    let (mut segs, mut entry, mut fixups, mut sections) = (Vec::new(), None, None, Vec::new());
    let mut o = 32;
    for _ in 0..u32a(&f, 16)? {
        let (cmd, size) = (u32a(&f, o)?, u32a(&f, o + 4)? as usize);
        if size < 8 { return Err("corrupt load command".into()); }
        match cmd {
            0x19 => {
                let raw: [u8; 16] = bytes(&f, o + 8)?;
                segs.push(Segment {
                    name: String::from_utf8_lossy(&raw).trim_end_matches('\0').into(),
                    vmaddr: u64a(&f, o + 24)?, vmsize: u64a(&f, o + 32)?,
                    fileoff: u64a(&f, o + 40)?, filesize: u64a(&f, o + 48)?, prot: u32a(&f, o + 60)?,
                });
                for i in 0..u32a(&f, o + 64)? as usize {
                    let at = o + 72 + i * 80;
                    let raw: [u8; 16] = bytes(&f, at)?;
                    sections.push((String::from_utf8_lossy(&raw).trim_end_matches('\0').to_string(),
                        u64a(&f, at + 32)?, u64a(&f, at + 40)?, u32a(&f, at + 64)? & 0xff));
                }
            }
            0x8000_0028 => entry = Some(u64a(&f, o + 8)?),
            0x8000_0034 => fixups = Some(u32a(&f, o + 8)? as usize),
            0x8000_0022 | 0x22 => return Err("old-style dyld info is not supported yet".into()),
            0xc | 0x8000_0018 if verbose => eprintln!("[load] needs {}", cstr(&f, o + u32a(&f, o + 8)? as usize)?),
            _ => {}
        }
        o += size;
    }
    let entry = entry.ok_or("no entry point")?;

    // 2. Copy the segments into memory, at whatever address Windows gives us.
    let base = segs.iter().find(|s| s.name == "__TEXT").ok_or("no __TEXT segment")?.vmaddr;
    let end = segs.iter().filter(|s| s.vmaddr >= base).filter_map(|s| s.vmaddr.checked_add(s.vmsize)).max().unwrap();
    let total = (end - base) as usize;
    let mem = unsafe { VirtualAlloc(std::ptr::null_mut(), total, 0x3000, 4) } as *mut u8;
    if mem.is_null() { return Err("Windows refused to allocate memory".into()); }
    let image = unsafe { std::slice::from_raw_parts_mut(mem, total) };
    if verbose { eprintln!("[load] wanted {base:#x}, loaded at {mem:p}"); }
    for s in segs.iter().filter(|s| s.vmaddr >= base) {
        if s.filesize > s.vmsize { return Err("corrupt segment".into()); }
        let (at, n, from) = ((s.vmaddr - base) as usize, s.filesize as usize, s.fileoff as usize);
        let src = from.checked_add(n).and_then(|e| f.get(from..e)).ok_or("segment outside file")?;
        image[at..at + n].copy_from_slice(src);
        if verbose { eprintln!("[load] {:<12} +{at:#07x} {:#x} bytes, prot {}", s.name, s.vmsize, s.prot); }
    }

    // 3. Fix pointers, and connect macOS functions to our Windows versions.
    unsafe { appkit::install() };
    if let Some(h) = fixups { apply_fixups(&f, h, image, base, verbose)?; }

    // 4. Register the classes stored in the program.
    let mut img = objc::Image { start: mem as usize, size: total, sections: Vec::new() };
    for (name, addr, size, kind) in sections {
        let at = addr.checked_sub(base).filter(|a| a.checked_add(size).is_some_and(|e| e <= total as u64));
        let at = at.ok_or_else(|| format!("section {name} is outside the program"))?;
        img.sections.push(objc::Section { name, addr: mem as usize + at as usize, size: size as usize, kind });
    }
    let loads = unsafe { img.register(verbose) };

    // 5. Set memory permissions, then jump to the program's main().
    for s in segs.iter().filter(|s| s.vmaddr >= base && s.vmsize > 0) {
        let p = match s.prot & 7 { 0 => 1, 1 => 2, 2 | 3 => 4, 4 | 5 => 0x20, _ => 0x40 };
        let mut old = 0;
        let at = unsafe { mem.add((s.vmaddr - base) as usize) };
        if unsafe { VirtualProtect(at.cast(), s.vmsize as usize, p, &mut old) } == 0 {
            return Err(format!("could not protect {}", s.name));
        }
    }
    if entry as usize >= total { return Err("entry point outside program".into()); }
    let owned: Vec<CString> = std::iter::once(path.to_string()).chain(args.iter().cloned())
        .map(|a| CString::new(a).unwrap()).collect();
    let mut argv: Vec<*const i8> = owned.iter().map(|a| a.as_ptr()).collect();
    argv.push(std::ptr::null());
    let empty = [std::ptr::null::<i8>()];
    type Main = unsafe extern "sysv64" fn(i32, *const *const i8, *const *const i8, *const *const i8) -> i32;
    let main: Main = unsafe { std::mem::transmute(mem.add(entry as usize)) };
    if verbose { eprintln!("[load] starting program\n"); }
    unsafe {
        img.start(loads, |f| {
            let f: Main = std::mem::transmute(f);
            f(owned.len() as i32, argv.as_ptr(), empty.as_ptr(), empty.as_ptr());
        });
    }
    Ok(unsafe { main(owned.len() as i32, argv.as_ptr(), empty.as_ptr(), empty.as_ptr()) })
}

fn apply_fixups(f: &[u8], h: usize, image: &mut [u8], base: u64, verbose: bool) -> Res<()> {
    let starts = h + u32a(f, h + 4)? as usize;
    let (imports, symbols) = (h + u32a(f, h + 8)? as usize, h + u32a(f, h + 12)? as usize);
    if u32a(f, h + 20)? != 1 || u32a(f, h + 24)? != 0 { return Err("unsupported import format".into()); }

    let (mut targets, mut missing) = (Vec::new(), Vec::new());
    for i in 0..u32a(f, h + 16)? as usize {
        let v = u32a(f, imports + i * 4)?;
        let name = cstr(f, symbols + (v >> 9) as usize)?;
        match libsystem::lookup(&name).or_else(|| objc::lookup(&name)) {
            Some(a) => { if verbose { eprintln!("[bind] {name} -> Windows version"); } targets.push(a as u64) }
            None if v & 0x100 != 0 => targets.push(0),
            None => { missing.push(name); targets.push(0) }
        }
    }
    if !missing.is_empty() {
        return Err(format!("this program needs macOS functions we have not written yet: {}", missing.join(", ")));
    }

    let slide = image.as_ptr() as u64;
    for s in 0..u32a(f, starts)? as usize {
        let off = u32a(f, starts + 4 + s * 4)? as usize;
        if off == 0 { continue; }
        let seg = starts + off;
        let (page, format) = (u16a(f, seg + 4)? as usize, u16a(f, seg + 6)?);
        if format != 2 && format != 6 { return Err(format!("unsupported pointer format {format}")); }
        let segoff = u64a(f, seg + 8)? as usize;
        for p in 0..u16a(f, seg + 20)? as usize {
            let first = u16a(f, seg + 22 + p * 2)?;
            if first == 0xffff { continue; }
            let mut at = segoff + p * page + first as usize;
            loop {
                let v = u64a(image, at)?;
                let new = if v >> 63 == 1 {
                    targets.get((v & 0xff_ffff) as usize).ok_or("bad import number")?.wrapping_add((v >> 24) & 0xff)
                } else {
                    let t = v & 0xf_ffff_ffff;
                    let rel = if format == 2 { t.wrapping_sub(base) } else { t };
                    slide.wrapping_add(rel) | ((v >> 36) & 0xff) << 56
                };
                image[at..at + 8].copy_from_slice(&new.to_le_bytes());
                let next = ((v >> 51) & 0xfff) as usize;
                if next == 0 { break; }
                at += next * 4;
            }
        }
    }
    Ok(())
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let verbose = a.first().is_some_and(|s| s == "-v");
    if verbose { a.remove(0); }
    if a.is_empty() { eprintln!("usage: maclayer [-v] <macOS program> [arguments]"); std::process::exit(2); }
    match run(&a[0], &a[1..], verbose) {
        Ok(code) => { if verbose { eprintln!("\n[load] program returned {code}"); } libsystem::quit(code) }
        Err(e) => { eprintln!("maclayer: {e}"); std::process::exit(1) }
    }
}
