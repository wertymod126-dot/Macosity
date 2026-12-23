// A small Objective-C runtime. Mac apps create and control everything by sending
// messages to objects: objc_msgSend(object, "method name", arguments...).
// Not written yet: freeing objects (retain/release do nothing), super calls,
// instance variables, and classes compiled into the program file.
use std::collections::HashMap;
use std::ffi::{c_char, CStr, CString};
use std::sync::Mutex;

pub type Id = *mut Obj;
pub type Sel = *const c_char;

#[repr(C)] #[derive(Clone, Copy, Default, Debug)]
pub struct Rect { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }

#[repr(C)]
pub struct Class { isa: *mut Class, sup: *mut Class, name: String, methods: HashMap<usize, usize> }

// Every object starts with a pointer to its class. The rest is our own data.
#[repr(C)]
pub struct Obj {
    pub isa: *mut Class,
    pub hwnd: usize,
    pub frame: Rect,
    pub text: CString,
    pub target: usize,
    pub action: usize,
    pub font: f64,
    pub align: isize,
    pub content: usize,
    pub children: Vec<usize>,
}

static CLASSES: Mutex<Option<HashMap<String, usize>>> = Mutex::new(None);
static SELECTORS: Mutex<Option<HashMap<CString, usize>>> = Mutex::new(None);

pub fn lookup(name: &str) -> Option<usize> {
    Some(match name {
        "_objc_msgSend" => objc_msgSend as *const () as usize,
        "_objc_getClass" => objc_get_class as *const () as usize,
        "_sel_registerName" => sel_register_name as *const () as usize,
        "_objc_allocateClassPair" => objc_allocate_class_pair as *const () as usize,
        "_objc_registerClassPair" => objc_register_class_pair as *const () as usize,
        "_class_addMethod" => class_add_method as *const () as usize,
        _ => return None,
    })
}

pub fn fail(msg: String) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    eprintln!("maclayer: {msg}");
    std::process::exit(1)
}

// The same name always gives the same pointer, so methods are compared by address.
pub fn sel(name: &CStr) -> Sel {
    let mut t = SELECTORS.lock().unwrap();
    let t = t.get_or_insert_with(HashMap::new);
    if let Some(&p) = t.get(name) { return p as Sel; }
    let p = name.to_owned().into_raw() as usize;
    t.insert(name.to_owned(), p);
    p as Sel
}

pub fn class(name: &str) -> *mut Class {
    CLASSES.lock().unwrap().as_ref().and_then(|t| t.get(name).copied()).unwrap_or(0) as *mut Class
}
pub fn publish(c: *mut Class) {
    let name = unsafe { (*c).name.clone() };
    CLASSES.lock().unwrap().get_or_insert_with(HashMap::new).insert(name, c as usize);
}

// A class is a pair: one table for object methods, one ("meta") for class methods.
pub unsafe fn make_class(name: &str, sup: *mut Class) -> *mut Class {
    let new = |isa, sup| Box::into_raw(Box::new(Class { isa, sup, name: name.into(), methods: HashMap::new() }));
    let meta = new(std::ptr::null_mut(), if sup.is_null() { sup } else { (*sup).isa });
    let c = new(meta, sup);
    if sup.is_null() { (*meta).sup = c; }
    c
}
pub unsafe fn method(c: *mut Class, name: &CStr, f: *const ()) { (*c).methods.insert(sel(name) as usize, f as usize); }
pub unsafe fn class_method(c: *mut Class, name: &CStr, f: *const ()) { method((*c).isa, name, f) }

pub unsafe fn new_object(c: *mut Class) -> Id {
    Box::into_raw(Box::new(Obj {
        isa: c, hwnd: 0, frame: Rect::default(), text: CString::default(), target: 0, action: 0,
        font: 13.0, align: 0, content: 0, children: Vec::new(),
    }))
}
pub unsafe fn is_kind(o: Id, name: &str) -> bool {
    let (mut c, want) = ((*o).isa, class(name));
    while !c.is_null() { if c == want { return true; } c = (*c).sup; }
    false
}
pub unsafe fn find(o: Id, s: Sel) -> Option<usize> {
    let mut c = (*o).isa;
    while !c.is_null() {
        if let Some(&f) = (*c).methods.get(&(s as usize)) { return Some(f); }
        c = (*c).sup;
    }
    None
}
unsafe extern "sysv64" fn find_or_fail(o: Id, s: Sel) -> usize {
    find(o, s).unwrap_or_else(|| {
        let c = (*o).isa;
        let kind = if (*c).isa.is_null() { '+' } else { '-' }; // only metaclasses have no isa
        fail(format!("{kind}[{} {}] is not written yet", (*c).name, CStr::from_ptr(s).to_string_lossy()))
    })
}
/// Sends a one-argument message from our side to the Mac program.
pub unsafe fn send(o: Id, s: Sel, arg: Id) -> usize {
    if o.is_null() { return 0; }
    let f: unsafe extern "sysv64" fn(Id, Sel, Id) -> usize = std::mem::transmute(find_or_fail(o, s));
    f(o, s, arg)
}

// Finds the method, then jumps to it with every argument register exactly as it was.
// Messages to nil (0) do nothing and return 0.
#[unsafe(naked)]
#[allow(non_snake_case)]
unsafe extern "sysv64" fn objc_msgSend() {
    std::arch::naked_asm!(
        "test rdi, rdi", "jz 2f",
        "push rbp", "mov rbp, rsp", "sub rsp, 192",
        "mov [rsp], rdi", "mov [rsp+8], rsi", "mov [rsp+16], rdx", "mov [rsp+24], rcx",
        "mov [rsp+32], r8", "mov [rsp+40], r9", "mov [rsp+48], rax",
        "movaps [rsp+64], xmm0", "movaps [rsp+80], xmm1", "movaps [rsp+96], xmm2", "movaps [rsp+112], xmm3",
        "movaps [rsp+128], xmm4", "movaps [rsp+144], xmm5", "movaps [rsp+160], xmm6", "movaps [rsp+176], xmm7",
        "call {find}",
        "mov r11, rax",
        "mov rdi, [rsp]", "mov rsi, [rsp+8]", "mov rdx, [rsp+16]", "mov rcx, [rsp+24]",
        "mov r8, [rsp+32]", "mov r9, [rsp+40]", "mov rax, [rsp+48]",
        "movaps xmm0, [rsp+64]", "movaps xmm1, [rsp+80]", "movaps xmm2, [rsp+96]", "movaps xmm3, [rsp+112]",
        "movaps xmm4, [rsp+128]", "movaps xmm5, [rsp+144]", "movaps xmm6, [rsp+160]", "movaps xmm7, [rsp+176]",
        "leave", "jmp r11",
        "2:", "xor eax, eax", "xor edx, edx", "xorps xmm0, xmm0", "xorps xmm1, xmm1", "ret",
        find = sym find_or_fail,
    )
}

unsafe extern "sysv64" fn objc_get_class(name: *const c_char) -> *mut Class {
    let name = CStr::from_ptr(name).to_string_lossy();
    let c = class(&name);
    if c.is_null() { eprintln!("maclayer: warning: class {name} is not written yet"); }
    c
}
unsafe extern "sysv64" fn sel_register_name(name: *const c_char) -> Sel { sel(CStr::from_ptr(name)) }
unsafe extern "sysv64" fn objc_allocate_class_pair(sup: *mut Class, name: *const c_char, _extra: usize) -> *mut Class {
    let name = CStr::from_ptr(name).to_string_lossy();
    if class(&name).is_null() { make_class(&name, sup) } else { std::ptr::null_mut() }
}
unsafe extern "sysv64" fn objc_register_class_pair(c: *mut Class) { publish(c) }
unsafe extern "sysv64" fn class_add_method(c: *mut Class, s: Sel, f: usize, _types: *const c_char) -> bool {
    if c.is_null() || (*c).methods.contains_key(&(s as usize)) { return false; }
    (*c).methods.insert(s as usize, f);
    true
}
