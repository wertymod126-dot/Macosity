// A macOS app with a window, a label and two buttons, written against Apple's
// AppKit through the Objective-C runtime.
#![feature(no_core, auto_traits, lang_items)]
#![no_core]
#![no_main]
#![allow(internal_features, clashing_extern_declarations, static_mut_refs)]
#[macro_use] mod mini;

type Id = *mut u8;
type Sel = *const u8;
#[repr(C)] pub struct Rect { x: f64, y: f64, w: f64, h: f64 }

extern "C" {
    fn printf(f: *const u8, ...) -> i32;
    fn snprintf(b: *mut u8, n: usize, f: *const u8, ...) -> i32;
    fn objc_getClass(n: *const u8) -> Id;
    fn sel_registerName(n: *const u8) -> Sel;
    fn objc_allocateClassPair(sup: Id, n: *const u8, extra: usize) -> Id;
    fn objc_registerClassPair(c: Id);
    fn class_addMethod(c: Id, s: Sel, f: *const u8, types: *const u8) -> bool;
    // The same function, once for each set of argument types we send.
    #[link_name = "objc_msgSend"] fn send(o: Id, s: Sel) -> Id;
    #[link_name = "objc_msgSend"] fn send_id(o: Id, s: Sel, a: Id) -> Id;
    #[link_name = "objc_msgSend"] fn send_str(o: Id, s: Sel, a: *const u8) -> Id;
    #[link_name = "objc_msgSend"] fn send_int(o: Id, s: Sel, a: usize) -> Id;
    #[link_name = "objc_msgSend"] fn send_f64(o: Id, s: Sel, a: f64) -> Id;
    #[link_name = "objc_msgSend"] fn send_rect(o: Id, s: Sel, a: Rect) -> Id;
    #[link_name = "objc_msgSend"] fn send_window(o: Id, s: Sel, r: Rect, mask: usize, backing: usize, defer: bool) -> Id;
    #[link_name = "objc_msgSend"] fn send_button(o: Id, s: Sel, title: Id, target: Id, action: Sel) -> Id;
}
macro_rules! sel { ($x:literal) => { sel_registerName(s!($x)) } }
macro_rules! class { ($x:literal) => { objc_getClass(s!($x)) } }

static mut COUNT: i32 = 0;
static mut LABEL: Id = 0 as Id;
static mut BUFFER: [u8; 64] = [0; 64];

unsafe fn string(p: *const u8) -> Id { send_str(class!(b"NSString\0"), sel!(b"stringWithUTF8String:\0"), p) }
unsafe fn refresh() {
    let b = &raw mut BUFFER as *mut u8;
    snprintf(b, 64, s!(b"Taps: %d\0"), COUNT);
    send_id(LABEL, sel!(b"setStringValue:\0"), string(b as *const u8));
    printf(s!(b"%s\n\0"), b);
}
unsafe extern "C" fn tapped(_me: Id, _s: Sel, _sender: Id) { COUNT = COUNT + 1; refresh(); }
unsafe extern "C" fn reset(_me: Id, _s: Sel, _sender: Id) { COUNT = 0; refresh(); }

unsafe extern "C" fn launched(me: Id, _s: Sel, _note: Id) {
    let w = send_window(send(class!(b"NSWindow\0"), sel!(b"alloc\0")), sel!(b"initWithContentRect:styleMask:backing:defer:\0"),
        Rect { x: 0.0, y: 0.0, w: 320.0, h: 520.0 }, 7, 2, false);
    send_id(w, sel!(b"setTitle:\0"), string(s!(b"Mac Counter\0")));
    let view = send(w, sel!(b"contentView\0"));

    LABEL = send_id(class!(b"NSTextField\0"), sel!(b"labelWithString:\0"), string(s!(b"Taps: 0\0")));
    send_id(LABEL, sel!(b"setFont:\0"), send_f64(class!(b"NSFont\0"), sel!(b"systemFontOfSize:\0"), 40.0));
    send_int(LABEL, sel!(b"setAlignment:\0"), 2);
    send_rect(LABEL, sel!(b"setFrame:\0"), Rect { x: 20.0, y: 320.0, w: 280.0, h: 60.0 });
    send_id(view, sel!(b"addSubview:\0"), LABEL);

    let tap = send_button(class!(b"NSButton\0"), sel!(b"buttonWithTitle:target:action:\0"), string(s!(b"Tap me\0")), me, sel!(b"tapped:\0"));
    send_rect(tap, sel!(b"setFrame:\0"), Rect { x: 60.0, y: 210.0, w: 200.0, h: 44.0 });
    send_id(view, sel!(b"addSubview:\0"), tap);

    let clear = send_button(class!(b"NSButton\0"), sel!(b"buttonWithTitle:target:action:\0"), string(s!(b"Reset\0")), me, sel!(b"reset:\0"));
    send_rect(clear, sel!(b"setFrame:\0"), Rect { x: 60.0, y: 154.0, w: 200.0, h: 44.0 });
    send_id(view, sel!(b"addSubview:\0"), clear);

    send(w, sel!(b"center\0"));
    send_id(w, sel!(b"makeKeyAndOrderFront:\0"), 0 as Id);
}

#[no_mangle]
pub unsafe extern "C" fn main() -> i32 {
    // Define our own class with three methods.
    let c = objc_allocateClassPair(class!(b"NSObject\0"), s!(b"CounterController\0"), 0);
    class_addMethod(c, sel!(b"applicationDidFinishLaunching:\0"), launched as *const u8, s!(b"v@:@\0"));
    class_addMethod(c, sel!(b"tapped:\0"), tapped as *const u8, s!(b"v@:@\0"));
    class_addMethod(c, sel!(b"reset:\0"), reset as *const u8, s!(b"v@:@\0"));
    objc_registerClassPair(c);

    let app = send(class!(b"NSApplication\0"), sel!(b"sharedApplication\0"));
    send_int(app, sel!(b"setActivationPolicy:\0"), 0);
    send_id(app, sel!(b"setDelegate:\0"), send(send(c, sel!(b"alloc\0")), sel!(b"init\0")));
    send(app, sel!(b"run\0"));
    0
}
