// A small Objective-C runtime. Mac apps create and control everything by sending
// messages to objects: objc_msgSend(object, "method name", arguments...).
// Not written yet: freeing objects (retain/release do nothing), protocols, properties
// looked up by name, and ivar sliding.
use std::collections::{HashMap, HashSet};
use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::Mutex;

pub type Id = *mut Obj;
pub type Sel = *const c_char;

#[repr(C)] #[derive(Clone, Copy, Default, Debug)]
pub struct Rect { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }

// Compiled programs contain ready-made classes in this exact 40-byte layout and point
// straight at them. We keep our own details behind the "cache" word, which Apple
// reserves for the runtime.
#[repr(C)]
pub struct Class { isa: *mut Class, sup: *mut Class, info: *mut Info, vtable: usize, data: usize }
pub struct Info { name: CString, methods: HashMap<usize, usize>, meta: bool, size: usize }

// An object starts with a pointer to its class, followed by the program's own fields.
#[repr(C)]
pub struct Obj { pub isa: *mut Class }

// Our data for windows, strings and so on sits just *before* the object, so that the
// program's fields stay exactly where its compiler expects them.
#[repr(C, align(16))]
pub struct Native {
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
pub unsafe fn nat(o: Id) -> &'static mut Native { &mut *(o as *mut Native).sub(1) }
unsafe fn info(c: *mut Class) -> &'static mut Info { &mut *(*c).info }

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
        "_objc_msgSendSuper" => objc_msgSendSuper as *const () as usize,
        "_objc_msgSendSuper2" => objc_msgSendSuper2 as *const () as usize,
        "_objc_alloc" => objc_alloc as *const () as usize,
        "_objc_alloc_init" => objc_alloc_init as *const () as usize,
        "_objc_opt_new" => objc_opt_new as *const () as usize,
        "_objc_opt_class" => objc_opt_class as *const () as usize,
        "_objc_opt_isKindOfClass" => objc_opt_is_kind as *const () as usize,
        "_objc_opt_self" | "_objc_retain" | "_objc_autorelease" | "_objc_retainAutorelease"
        | "_objc_autoreleaseReturnValue" | "_objc_retainAutoreleaseReturnValue"
        | "_objc_retainAutoreleasedReturnValue" => same as *const () as usize,
        "_objc_release" | "_objc_autoreleasePoolPop" => ignore as *const () as usize,
        "_objc_autoreleasePoolPush" => pool_push as *const () as usize,
        "_objc_storeStrong" => store_strong as *const () as usize,
        "_object_getClass" => object_get_class as *const () as usize,
        "_class_getName" => class_get_name as *const () as usize,
        "__objc_empty_cache" => &raw const EMPTY_CACHE as usize,
        "___CFConstantStringClassReference" => nonzero(class("__NSCFConstantString"))?,
        _ => {
            if let Some(n) = name.strip_prefix("_OBJC_CLASS_$_") { return nonzero(class(n)); }
            if let Some(n) = name.strip_prefix("_OBJC_METACLASS_$_") {
                return nonzero(class(n)).map(|c| unsafe { (*(c as *mut Class)).isa as usize });
            }
            return None;
        }
    })
}
static EMPTY_CACHE: [usize; 2] = [0; 2];
fn nonzero(c: *mut Class) -> Option<usize> { (!c.is_null()).then_some(c as usize) }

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
    let name = unsafe { info(c).name.to_string_lossy().into_owned() };
    CLASSES.lock().unwrap().get_or_insert_with(HashMap::new).insert(name, c as usize);
}

// A class is a pair: one table for object methods, one ("meta") for class methods.
pub unsafe fn make_class(name: &str, sup: *mut Class) -> *mut Class {
    let size = if sup.is_null() { 8 } else { info(sup).size };
    let new = |isa, sup, meta| {
        let i = Info { name: CString::new(name).unwrap(), methods: HashMap::new(), meta, size };
        Box::into_raw(Box::new(Class { isa, sup, info: Box::into_raw(Box::new(i)), vtable: 0, data: 0 }))
    };
    let meta = new(std::ptr::null_mut(), if sup.is_null() { sup } else { (*sup).isa }, true);
    let c = new(meta, sup, false);
    if sup.is_null() { (*meta).sup = c; }
    c
}
pub unsafe fn method(c: *mut Class, name: &CStr, f: *const ()) { info(c).methods.insert(sel(name) as usize, f as usize); }
pub unsafe fn class_method(c: *mut Class, name: &CStr, f: *const ()) { method((*c).isa, name, f) }

pub unsafe fn new_object(c: *mut Class) -> Id {
    use std::alloc::{alloc_zeroed, Layout};
    let head = std::mem::size_of::<Native>();
    let Ok(layout) = Layout::from_size_align(head + info(c).size.max(8), 16) else { fail("object is too large".into()) };
    let p = alloc_zeroed(layout) as *mut Native;
    if p.is_null() { fail("out of memory".into()); }
    p.write(Native {
        hwnd: 0, frame: Rect::default(), text: CString::default(), target: 0, action: 0,
        font: 13.0, align: 0, content: 0, children: Vec::new(),
    });
    let o = p.add(1) as Id;
    (*o).isa = c;
    o
}
pub unsafe fn is_kind(o: Id, name: &str) -> bool {
    is_kind_of(o, class(name))
}
pub unsafe fn is_kind_of(o: Id, want: *mut Class) -> bool {
    if o.is_null() { return false; }
    let mut c = (*o).isa;
    while !c.is_null() { if c == want { return true; } c = (*c).sup; }
    false
}
pub unsafe fn find(o: Id, s: Sel) -> Option<usize> { find_from((*o).isa, s) }
unsafe fn find_from(mut c: *mut Class, s: Sel) -> Option<usize> {
    while !c.is_null() {
        if let Some(&f) = info(c).methods.get(&(s as usize)) { return Some(f); }
        c = (*c).sup;
    }
    None
}
unsafe fn unknown(c: *mut Class, s: Sel) -> ! {
    let kind = if info(c).meta { '+' } else { '-' };
    fail(format!("{kind}[{} {}] is not written yet", info(c).name.to_string_lossy(), CStr::from_ptr(s).to_string_lossy()))
}
unsafe extern "sysv64" fn find_or_fail(o: Id, s: Sel) -> usize {
    find(o, s).unwrap_or_else(|| unknown((*o).isa, s))
}
// "super" calls pass a pair: the object, and the class to search from.
#[repr(C)] struct Super { object: Id, class: *mut Class }
unsafe extern "sysv64" fn find_super(p: *const Super, s: Sel) -> usize {
    find_from((*p).class, s).unwrap_or_else(|| unknown((*p).class, s))
}
unsafe extern "sysv64" fn find_super2(p: *const Super, s: Sel) -> usize {
    let above = (*(*p).class).sup; // this version names the class whose parent we want
    find_from(above, s).unwrap_or_else(|| unknown((*p).class, s))
}
/// Sends a one-argument message from our side to the Mac program.
pub unsafe fn send(o: Id, s: Sel, arg: Id) -> usize {
    if o.is_null() { return 0; }
    let f: unsafe extern "sysv64" fn(Id, Sel, Id) -> usize = std::mem::transmute(find_or_fail(o, s));
    f(o, s, arg)
}

// Finds the method, then jumps to it with every argument register exactly as it was.
macro_rules! jump_to_method {
    ($find:path, $before:literal, $after:literal) => {
        std::arch::naked_asm!(
            $before,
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
            "leave",
            $after,
            "jmp r11",
            "2:", "xor eax, eax", "xor edx, edx", "xorps xmm0, xmm0", "xorps xmm1, xmm1", "ret",
            find = sym $find,
        )
    };
}
// Messages to nil (0) do nothing and return 0.
#[unsafe(naked)] #[allow(non_snake_case)]
unsafe extern "sysv64" fn objc_msgSend() { jump_to_method!(find_or_fail, "test rdi, rdi\njz 2f", "") }
#[unsafe(naked)] #[allow(non_snake_case)]
unsafe extern "sysv64" fn objc_msgSendSuper() { jump_to_method!(find_super, "", "mov rdi, [rdi]") }
#[unsafe(naked)] #[allow(non_snake_case)]
unsafe extern "sysv64" fn objc_msgSendSuper2() { jump_to_method!(find_super2, "", "mov rdi, [rdi]") }

unsafe extern "sysv64" fn objc_get_class(name: *const c_char) -> *mut Class {
    let name = CStr::from_ptr(name).to_string_lossy();
    let c = class(&name);
    if c.is_null() { eprintln!("maclayer: warning: class {name} is not written yet"); }
    c
}
unsafe extern "sysv64" fn sel_register_name(name: *const c_char) -> Sel { sel(CStr::from_ptr(name)) }
unsafe extern "sysv64" fn objc_allocate_class_pair(sup: *mut Class, name: *const c_char, extra: usize) -> *mut Class {
    let name = CStr::from_ptr(name).to_string_lossy();
    if !class(&name).is_null() { return std::ptr::null_mut(); }
    let c = make_class(&name, sup);
    info(c).size += extra;
    c
}
unsafe extern "sysv64" fn objc_register_class_pair(c: *mut Class) { publish(c) }
unsafe extern "sysv64" fn class_add_method(c: *mut Class, s: Sel, f: usize, _types: *const c_char) -> bool {
    if c.is_null() || info(c).methods.contains_key(&(s as usize)) { return false; }
    info(c).methods.insert(s as usize, f);
    true
}

// ---- Shortcuts that compilers use in place of common messages
unsafe fn msg(o: Id, name: &CStr) -> Id { send(o, sel(name), std::ptr::null_mut()) as Id }
unsafe extern "sysv64" fn objc_alloc(c: Id) -> Id { msg(c, c"alloc") }
unsafe extern "sysv64" fn objc_alloc_init(c: Id) -> Id { msg(msg(c, c"alloc"), c"init") }
unsafe extern "sysv64" fn objc_opt_new(c: Id) -> Id { msg(c, c"new") }
unsafe extern "sysv64" fn objc_opt_class(o: Id) -> Id { msg(o, c"class") }
unsafe extern "sysv64" fn objc_opt_is_kind(o: Id, c: *mut Class) -> bool { is_kind_of(o, c) }
unsafe extern "sysv64" fn same(o: Id) -> Id { o }
unsafe extern "sysv64" fn ignore(_: Id) {}
unsafe extern "sysv64" fn pool_push() -> *mut c_void { 1 as *mut c_void }
unsafe extern "sysv64" fn store_strong(slot: *mut Id, new: Id) { *slot = new; }
unsafe extern "sysv64" fn object_get_class(o: Id) -> *mut Class { if o.is_null() { std::ptr::null_mut() } else { (*o).isa } }
unsafe extern "sysv64" fn class_get_name(c: *mut Class) -> *const c_char { if c.is_null() { c"nil".as_ptr() } else { info(c).name.as_ptr() } }

// ---- Classes compiled into the program file
pub struct Section { pub name: String, pub addr: usize, pub size: usize, pub kind: u32 }
pub struct Image { pub start: usize, pub size: usize, pub sections: Vec<Section> }

impl Image {
    // Reads a value the program's class data points to, refusing addresses outside the program.
    unsafe fn read<T: Copy>(&self, at: usize) -> T {
        let end = self.start + self.size;
        if at < self.start || at > end || end - at < std::mem::size_of::<T>() { fail(format!("corrupt class data at {at:#x}")); }
        (at as *const T).read_unaligned()
    }
    unsafe fn string(&self, at: usize) -> &CStr {
        self.read::<u8>(at);
        let bytes = std::slice::from_raw_parts(at as *const u8, self.start + self.size - at);
        CStr::from_bytes_until_nul(bytes).unwrap_or_else(|_| fail("corrupt name in class data".into()))
    }
    unsafe fn pointers(&self, section: &str) -> Vec<usize> {
        self.sections.iter().filter(|s| s.name == section)
            .flat_map(|s| (0..s.size / 8).map(move |i| s.addr + i * 8)).collect()
    }
    // Method lists come in two forms: full pointers, or 32-bit distances (newer, smaller).
    unsafe fn methods(&self, list: usize) -> Vec<(usize, usize)> {
        if list == 0 { return Vec::new(); }
        let (flags, count) = (self.read::<u32>(list), self.read::<u32>(list + 4) as usize);
        let (small, step) = (flags >> 31 == 1, (flags & 0xfffc) as usize);
        if step != if small { 12 } else { 24 } { fail(format!("unknown method list format {flags:#x}")); }
        let far = |at: usize| at.wrapping_add_signed(self.read::<i32>(at) as isize);
        (0..count).map(|i| {
            let e = list + 8 + i * step;
            let (name, code) = if small { (self.read(far(e)), far(e + 8)) } else { (self.read(e), self.read(e + 16)) };
            self.read::<u8>(code);
            // Short lists name methods through __objc_selrefs, which register() has already converted.
            let ready = small && self.sections.iter().any(|s| s.name == "__objc_selrefs" && (s.addr..s.addr + s.size).contains(&far(e)));
            (if ready { name } else { sel(self.string(name)) as usize }, code)
        }).collect()
    }
    unsafe fn add_class(&self, c: *mut Class, meta: bool) -> Vec<(usize, usize)> {
        let c_data = self.read::<[usize; 5]>(c as usize);
        let ro = c_data[4] & !7; // the low bits mark Swift classes
        let (start, size) = (self.read::<u32>(ro + 4) as usize, self.read::<u32>(ro + 8) as usize);
        let name = self.string(self.read(ro + 24)).to_owned();
        if c_data[1] == 0 { fail(format!("class {} has no parent class", name.to_string_lossy())); }
        let methods = self.methods(self.read(ro + 32));
        let i = Info { name, methods: methods.iter().copied().collect(), meta, size: size.max(start) };
        (*c).info = Box::into_raw(Box::new(i));
        methods
    }

    /// Registers the program's classes. Returns the +load methods to call, parents first.
    pub unsafe fn register(&self, verbose: bool) -> Vec<(usize, usize)> {
        for slot in self.pointers("__objc_selrefs") {
            *(slot as *mut usize) = sel(self.string(self.read(slot))) as usize;
        }
        let load = sel(c"load") as usize;
        let (mut classes, mut loads, mut late) = (Vec::new(), Vec::new(), Vec::new());
        for slot in self.pointers("__objc_classlist") {
            let c = self.read::<usize>(slot) as *mut Class;
            self.add_class(c, false);
            let own = self.add_class((*c).isa, true);
            loads.extend(own.iter().filter(|m| m.0 == load).map(|m| (c as usize, m.1)));
            publish(c);
            classes.push(c);
        }
        // Every link between classes must lead to a class we know.
        let known: HashSet<usize> = CLASSES.lock().unwrap().iter().flatten()
            .flat_map(|(_, &c)| [c, (*(c as *mut Class)).isa as usize]).collect();
        for &c in &classes {
            for link in [(*c).sup, (*(*c).isa).sup] {
                if !known.contains(&(link as usize)) { fail(format!("class {} has a corrupt parent class", info(c).name.to_string_lossy())); }
            }
        }
        for &c in &classes {
            let (mut up, mut steps) = (c, 0);
            while !up.is_null() { up = (*up).sup; steps += 1; if steps > known.len() { fail("classes are each other's parents".into()); } }
            // Fields must begin after the parent's. Moving them is not supported yet.
            let (ro, parent) = ((*c).data & !7, info((*c).sup));
            if (self.read::<u32>(ro + 4) as usize) < parent.size {
                fail(format!("class {} needs its fields moved, which is not supported yet", info(c).name.to_string_lossy()));
            }
            if verbose {
                eprintln!("[objc] class {} : {} ({} methods)", info(c).name.to_string_lossy(), parent.name.to_string_lossy(), info(c).methods.len());
            }
        }
        // Categories add methods to classes that already exist.
        for slot in self.pointers("__objc_catlist") {
            let cat = self.read::<[usize; 4]>(self.read(slot));
            let c = cat[1] as *mut Class;
            if c.is_null() { continue; }
            if !known.contains(&cat[1]) { fail("a category belongs to a corrupt class".into()); }
            let on_class = self.methods(cat[3]);
            late.extend(on_class.iter().filter(|m| m.0 == load).map(|m| (cat[1], m.1)));
            info(c).methods.extend(self.methods(cat[2]));
            info((*c).isa).methods.extend(on_class);
            if verbose { eprintln!("[objc] category {} on {}", self.string(cat[0]).to_string_lossy(), info(c).name.to_string_lossy()); }
        }
        let depth = |mut c: *mut Class| { let mut n = 0; while !c.is_null() { n += 1; c = (*c).sup; } n };
        loads.sort_by_key(|l| depth(l.0 as *mut Class));
        loads.extend(late);
        loads
    }
    /// Calls +load methods, then startup functions, as macOS does before main().
    pub unsafe fn start(&self, loads: Vec<(usize, usize)>, call: impl Fn(usize)) {
        for (c, code) in loads {
            let f: unsafe extern "sysv64" fn(usize, Sel) = std::mem::transmute(code);
            f(c, sel(c"load"));
        }
        for s in &self.sections {
            match s.kind {
                0x9 => for i in 0..s.size / 8 { call(self.read(s.addr + i * 8)) },
                0x16 => for i in 0..s.size / 4 { call(self.start + self.read::<u32>(s.addr + i * 4) as usize) },
                _ => {}
            }
        }
    }
}
