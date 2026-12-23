// Mac interface classes (NSWindow, NSButton, ...) backed by real Windows controls.
use crate::objc::*;
use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering::Relaxed};

type Hwnd = usize;
#[repr(C)] struct WndClass { style: u32, proc_: usize, a: i32, b: i32, inst: usize, icon: usize, cursor: usize, brush: usize, menu: *const u16, name: *const u16 }
#[repr(C)] struct Msg { hwnd: Hwnd, msg: u32, w: usize, l: isize, time: u32, x: i32, y: i32, private: u32 }
#[repr(C)] #[derive(Default)] struct WinRect { l: i32, t: i32, r: i32, b: i32 }

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, text: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: usize, inst: usize, p: *const c_void) -> Hwnd;
    fn DefWindowProcW(h: Hwnd, m: u32, w: usize, l: isize) -> isize;
    fn GetMessageW(m: *mut Msg, h: Hwnd, a: u32, b: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn IsDialogMessageW(h: Hwnd, m: *const Msg) -> i32;
    fn GetAncestor(h: Hwnd, f: u32) -> Hwnd;
    fn PostQuitMessage(c: i32);
    fn ShowWindow(h: Hwnd, c: i32) -> i32;
    fn SetForegroundWindow(h: Hwnd) -> i32;
    fn SetWindowTextW(h: Hwnd, t: *const u16) -> i32;
    fn SetWindowPos(h: Hwnd, after: Hwnd, x: i32, y: i32, w: i32, c: i32, f: u32) -> i32;
    fn GetWindowRect(h: Hwnd, r: *mut WinRect) -> i32;
    fn SetWindowLongPtrW(h: Hwnd, i: i32, v: isize) -> isize;
    fn GetWindowLongPtrW(h: Hwnd, i: i32) -> isize;
    fn SendMessageW(h: Hwnd, m: u32, w: usize, l: isize) -> isize;
    fn LoadCursorW(i: usize, n: usize) -> usize;
    fn GetSystemMetrics(i: i32) -> i32;
    fn GetDpiForSystem() -> u32;
    fn SetProcessDpiAwarenessContext(c: isize) -> i32;
    fn AdjustWindowRectExForDpi(r: *mut WinRect, style: u32, menu: i32, ex: u32, dpi: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(i: i32) -> usize;
    fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, face: *const u16) -> usize;
}
#[link(name = "comctl32")]
extern "system" { fn InitCommonControls(); }

static APP: AtomicUsize = AtomicUsize::new(0);
static OPEN_WINDOWS: AtomicIsize = AtomicIsize::new(0);
const USERDATA: i32 = -21;
const STYLE: i32 = -16;

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
unsafe fn text(o: Id) -> String { if o.is_null() { String::new() } else { (*o).text.to_string_lossy().into_owned() } }
fn px(v: f64) -> i32 { (v * unsafe { GetDpiForSystem() } as f64 / 96.0).round() as i32 }

/// Creates the built-in classes. Must run before the Mac program starts.
pub unsafe fn install() {
    macro_rules! class {
        ($name:literal : $sup:expr, { $($k:ident $s:literal => $f:expr),* $(,)? }) => {{
            let c = make_class($name, $sup);
            $( $k(c, $s, $f as *const ()); )*
            publish(c);
            c
        }};
    }
    let object = class!("NSObject": std::ptr::null_mut(), {
        class_method c"alloc" => alloc, class_method c"new" => alloc, class_method c"class" => same,
        method c"init" => same, method c"retain" => same, method c"autorelease" => same, method c"release" => nothing,
        method c"respondsToSelector:" => responds,
    });
    class!("NSString": object, {
        class_method c"stringWithUTF8String:" => string_with, method c"UTF8String" => utf8, method c"length" => length,
    });
    class!("NSFont": object, { class_method c"systemFontOfSize:" => font_of_size });
    class!("NSApplication": object, {
        class_method c"sharedApplication" => shared_app, method c"run" => run, method c"terminate:" => terminate,
        method c"setActivationPolicy:" => yes, method c"activateIgnoringOtherApps:" => nothing,
        method c"setDelegate:" => set_target,
    });
    let view = class!("NSView": object, {
        method c"initWithFrame:" => init_frame, method c"setFrame:" => set_frame, method c"addSubview:" => add_subview,
    });
    class!("NSWindow": object, {
        method c"initWithContentRect:styleMask:backing:defer:" => init_window, method c"setTitle:" => set_text,
        method c"contentView" => content_view, method c"center" => center,
        method c"makeKeyAndOrderFront:" => show, method c"close" => close,
    });
    let control = class!("NSControl": view, {
        method c"setTarget:" => set_target, method c"setAction:" => set_action, method c"setFont:" => set_font,
        method c"setStringValue:" => set_text, method c"stringValue" => string_value, method c"setAlignment:" => set_align,
    });
    class!("NSButton": control, { class_method c"buttonWithTitle:target:action:" => button_with, method c"setTitle:" => set_text });
    class!("NSTextField": control, { class_method c"labelWithString:" => label_with });
}

// ---- NSObject, NSString, NSFont
unsafe extern "sysv64" fn alloc(c: *mut Class, _: Sel) -> Id { new_object(c) }
unsafe extern "sysv64" fn same(o: Id, _: Sel) -> Id { o }
unsafe extern "sysv64" fn nothing(_: Id, _: Sel) {}
unsafe extern "sysv64" fn yes(_: Id, _: Sel) -> bool { true }
unsafe extern "sysv64" fn responds(o: Id, _: Sel, s: Sel) -> bool { find(o, s).is_some() }
unsafe extern "sysv64" fn string_with(c: *mut Class, _: Sel, p: *const c_char) -> Id {
    let o = new_object(c); (*o).text = CStr::from_ptr(p).to_owned(); o
}
unsafe extern "sysv64" fn utf8(o: Id, _: Sel) -> *const c_char { (*o).text.as_ptr() }
unsafe extern "sysv64" fn length(o: Id, _: Sel) -> usize { text(o).encode_utf16().count() }
unsafe extern "sysv64" fn font_of_size(c: *mut Class, _: Sel, size: f64) -> Id { let o = new_object(c); (*o).font = size; o }

// ---- NSApplication
unsafe extern "sysv64" fn shared_app(c: *mut Class, _: Sel) -> Id {
    if APP.load(Relaxed) == 0 { APP.store(new_object(c) as usize, Relaxed); }
    APP.load(Relaxed) as Id
}
unsafe extern "sysv64" fn terminate(_: Id, _: Sel, _sender: Id) { crate::libsystem::quit(0) }
unsafe extern "sysv64" fn run(app: Id, _: Sel) {
    let (delegate, launched) = ((*app).target as Id, sel(c"applicationDidFinishLaunching:"));
    if !delegate.is_null() && find(delegate, launched).is_some() { send(delegate, launched, std::ptr::null_mut()); }
    let mut m: Msg = std::mem::zeroed();
    while GetMessageW(&mut m, 0, 0, 0) > 0 {
        // IsDialogMessage gives us Tab and Space keyboard control of buttons.
        if m.hwnd != 0 && IsDialogMessageW(GetAncestor(m.hwnd, 2), &m) != 0 { continue; }
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    crate::libsystem::quit(0)
}

// ---- NSWindow
unsafe extern "sysv64" fn init_window(o: Id, _: Sel, r: Rect, mask: usize, _backing: usize, _defer: bool) -> Id {
    static ONCE: std::sync::Once = std::sync::Once::new();
    let name = wide("MacLayerWindow");
    ONCE.call_once(|| {
        SetProcessDpiAwarenessContext(-2);
        InitCommonControls();
        let c = WndClass { style: 0, proc_: window_proc as *const () as usize, a: 0, b: 0, inst: 0, icon: 0,
            cursor: LoadCursorW(0, 32512), brush: GetStockObject(0), menu: std::ptr::null(), name: name.as_ptr() };
        RegisterClassW(&c);
    });
    // Title bar and close button, plus minimise if asked for. Resizing is not supported yet.
    let style = 0x00C8_0000 | if mask & 4 != 0 { 0x0002_0000 } else { 0 };
    let mut w = WinRect { l: 0, t: 0, r: px(r.w), b: px(r.h) };
    AdjustWindowRectExForDpi(&mut w, style, 0, 0, GetDpiForSystem());
    let d = i32::MIN; // let Windows choose the position
    let title = wide(&text(o));
    (*o).hwnd = CreateWindowExW(0, name.as_ptr(), title.as_ptr(), style, d, d, w.r - w.l, w.b - w.t, 0, 0, 0, std::ptr::null());
    if (*o).hwnd == 0 { fail(format!("could not create window: {}", std::io::Error::last_os_error())); }
    SetWindowLongPtrW((*o).hwnd, USERDATA, o as isize);
    OPEN_WINDOWS.fetch_add(1, Relaxed);
    let v = new_object(class("NSView"));
    (*v).hwnd = (*o).hwnd;
    (*v).frame = Rect { x: 0.0, y: 0.0, ..r };
    (*o).content = v as usize;
    o
}
unsafe extern "sysv64" fn content_view(o: Id, _: Sel) -> Id { (*o).content as Id }
unsafe extern "sysv64" fn center(o: Id, _: Sel) {
    let mut r = WinRect::default();
    GetWindowRect((*o).hwnd, &mut r);
    let (x, y) = ((GetSystemMetrics(0) - (r.r - r.l)) / 2, (GetSystemMetrics(1) - (r.b - r.t)) / 2);
    SetWindowPos((*o).hwnd, 0, x, y.max(0), 0, 0, 1 | 4);
}
unsafe extern "sysv64" fn show(o: Id, _: Sel, _sender: Id) { ShowWindow((*o).hwnd, 5); SetForegroundWindow((*o).hwnd); }
unsafe extern "sysv64" fn close(o: Id, _: Sel) { SendMessageW((*o).hwnd, 0x10, 0, 0); }

unsafe extern "system" fn window_proc(h: Hwnd, m: u32, w: usize, l: isize) -> isize {
    match m {
        // A button was clicked: send its action message to its target.
        0x111 if l != 0 && (w >> 16) & 0xffff == 0 => {
            let b = GetWindowLongPtrW(l as Hwnd, USERDATA) as Id;
            if !b.is_null() && (*b).action != 0 { send((*b).target as Id, (*b).action as Sel, b); }
            0
        }
        0x138 => GetStockObject(0) as isize, // white background behind labels
        // Mac apps can stay open with no windows. Here nothing would be visible, so we quit.
        0x02 => {
            let o = GetWindowLongPtrW(h, USERDATA) as Id;
            if !o.is_null() && is_kind(o, "NSWindow") && OPEN_WINDOWS.fetch_sub(1, Relaxed) == 1 { PostQuitMessage(0); }
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}

// ---- NSView and controls
unsafe extern "sysv64" fn init_frame(o: Id, _: Sel, r: Rect) -> Id { (*o).frame = r; o }
unsafe extern "sysv64" fn add_subview(parent: Id, _: Sel, child: Id) {
    if child.is_null() { return; }
    (*parent).children.push(child as usize);
    if (*parent).hwnd != 0 { realize(child, parent); }
}
// Macs measure up from the bottom left corner, Windows down from the top left.
unsafe fn place(o: Id, parent_height: f64) -> [i32; 4] {
    let r = (*o).frame;
    [px(r.x), px(parent_height - r.y - r.h), px(r.w), px(r.h)]
}
unsafe fn realize(o: Id, parent: Id) {
    let (kind, style) = if is_kind(o, "NSButton") { ("BUTTON", 0x0001_0000) }
        else if is_kind(o, "NSTextField") { ("STATIC", 0x80) }
        else { ("MacLayerWindow", 0) };
    let [x, y, w, h] = place(o, (*parent).frame.h);
    let (kind, label) = (wide(kind), wide(&shown_text(o)));
    (*o).hwnd = CreateWindowExW(0, kind.as_ptr(), label.as_ptr(), 0x5000_0000 | style, x, y, w, h, (*parent).hwnd, 0, 0, std::ptr::null());
    if (*o).hwnd == 0 { fail(format!("could not create control: {}", std::io::Error::last_os_error())); }
    SetWindowLongPtrW((*o).hwnd, USERDATA, o as isize);
    (*o).content = parent as usize;
    apply_font(o);
    apply_align(o);
    for i in 0..(*o).children.len() { let c = (&(*o).children)[i] as Id; realize(c, o); }
}
// Windows buttons treat & as a shortcut marker, so it has to be doubled.
unsafe fn shown_text(o: Id) -> String { let t = text(o); if is_kind(o, "NSButton") { t.replace('&', "&&") } else { t } }
unsafe fn apply_font(o: Id) {
    let face = wide("Segoe UI");
    let f = CreateFontW(-px((*o).font), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
    SendMessageW((*o).hwnd, 0x30, f, 1);
}
unsafe fn apply_align(o: Id) {
    if !is_kind(o, "NSTextField") { return; }
    let win = match (*o).align { 1 => 2, 2 => 1, _ => 0 }; // Intel Mac: 1 right, 2 centre. Windows: the reverse.
    SetWindowLongPtrW((*o).hwnd, STYLE, (GetWindowLongPtrW((*o).hwnd, STYLE) & !3) | win);
}
unsafe extern "sysv64" fn set_frame(o: Id, _: Sel, r: Rect) {
    (*o).frame = r;
    let parent = (*o).content as Id;
    if (*o).hwnd != 0 && !parent.is_null() {
        let [x, y, w, h] = place(o, (*parent).frame.h);
        SetWindowPos((*o).hwnd, 0, x, y, w, h, 4);
    }
}
unsafe extern "sysv64" fn set_text(o: Id, _: Sel, s: Id) {
    if s.is_null() { return; }
    (*o).text = (*s).text.clone();
    if (*o).hwnd != 0 { let t = wide(&shown_text(o)); SetWindowTextW((*o).hwnd, t.as_ptr()); }
}
unsafe extern "sysv64" fn string_value(o: Id, _: Sel) -> Id { let s = new_object(class("NSString")); (*s).text = (*o).text.clone(); s }
unsafe extern "sysv64" fn set_target(o: Id, _: Sel, t: Id) { (*o).target = t as usize; }
unsafe extern "sysv64" fn set_action(o: Id, _: Sel, a: Sel) { (*o).action = a as usize; }
unsafe extern "sysv64" fn set_font(o: Id, _: Sel, f: Id) { if !f.is_null() { (*o).font = (*f).font; if (*o).hwnd != 0 { apply_font(o); } } }
unsafe extern "sysv64" fn set_align(o: Id, _: Sel, a: isize) { (*o).align = a; if (*o).hwnd != 0 { apply_align(o); } }
unsafe extern "sysv64" fn button_with(c: *mut Class, _: Sel, title: Id, target: Id, action: Sel) -> Id {
    let o = new_object(c);
    if !title.is_null() { (*o).text = (*title).text.clone(); }
    (*o).target = target as usize; (*o).action = action as usize; o
}
unsafe extern "sysv64" fn label_with(c: *mut Class, _: Sel, s: Id) -> Id {
    let o = new_object(c); if !s.is_null() { (*o).text = (*s).text.clone(); } o
}
