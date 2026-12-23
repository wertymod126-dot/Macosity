// A macOS program whose Objective-C classes are stored in the file, the way Apple's
// compiler does it. The tables are written by hand; they stand for this source:
//
//   @interface Animal : NSObject { int legs; NSString *name; } @end
//   @interface Dog : Animal { int tricks; } @end
//   @interface Dog (Extras) - (void)roll; @end
#![feature(no_core, auto_traits, lang_items)]
#![no_core]
#![no_main]
#![allow(internal_features, clashing_extern_declarations, non_upper_case_globals, dead_code)]
#[macro_use] mod mini;
use mini::Sync;

type Id = *mut u8;
type Sel = *const u8;
type Ptr = *const u8;

// ---- Apple's table layouts
#[repr(C)] pub struct Class { isa: *const Class, sup: *const Class, cache: Ptr, vtable: Ptr, ro: *const Ro }
#[repr(C)] pub struct Ro { flags: u32, start: u32, size: u32, pad: u32, layout: Ptr, name: Ptr, methods: Ptr, protocols: Ptr, ivars: Ptr, weak: Ptr, props: Ptr }
#[repr(C)] pub struct Method { name: Ptr, types: Ptr, code: Ptr }
#[repr(C)] pub struct Methods<const N: usize> { step: u32, count: u32, list: [Method; N] }
#[repr(C)] pub struct Ivar { offset: *const i32, name: Ptr, types: Ptr, align: u32, size: u32 }
#[repr(C)] pub struct Ivars<const N: usize> { step: u32, count: u32, list: [Ivar; N] }
#[repr(C)] pub struct Category { name: Ptr, class: *const Class, methods: Ptr, class_methods: Ptr, protocols: Ptr, props: Ptr, class_props: Ptr, size: u32, pad: u32 }
#[repr(C)] pub struct Text { isa: Ptr, flags: u32, pad: u32, data: Ptr, len: usize }
#[repr(C)] pub struct Super { object: Id, class: *const Class }
#[repr(transparent)] pub struct Ref<T>(T);
unsafe impl Sync for Class {}
unsafe impl Sync for Ro {}
unsafe impl<const N: usize> Sync for Methods<N> {}
unsafe impl<const N: usize> Sync for Ivars<N> {}
unsafe impl Sync for Category {}
unsafe impl Sync for Text {}
unsafe impl<T> Sync for Ref<T> {}
unsafe impl Sync for i32 {}
unsafe impl<const N: usize> Sync for [u8; N] {}

extern "C" {
    fn printf(f: Ptr, ...) -> i32;
    fn objc_msgSend(o: Id, s: Sel) -> Id;
    fn objc_alloc_init(c: *const Class) -> Id;
    fn objc_opt_class(o: Id) -> *const Class;
    fn objc_opt_isKindOfClass(o: Id, c: *const Class) -> bool;
    fn objc_retain(o: Id) -> Id;
    fn objc_release(o: Id);
    fn objc_storeStrong(slot: *mut Id, o: Id);
    fn objc_autoreleasePoolPush() -> Id;
    fn objc_autoreleasePoolPop(p: Id);
    fn object_getClass(o: Id) -> *const Class;
    fn class_getName(c: *const Class) -> Ptr;
    #[link_name = "objc_msgSendSuper2"] fn send_super(p: *const Super, s: Sel) -> Id;
    // Modern compilers call these names, and the linker builds the stubs behind them.
    #[link_name = "objc_msgSend$kind"] fn send_kind(o: *const Class) -> Ptr;
    #[link_name = "objc_msgSend$speak"] fn send_speak(o: Id);
    #[link_name = "objc_msgSend$learn:"] fn send_learn(o: Id, s: Sel, n: i32) -> i32;
    #[link_name = "objc_msgSend$roll"] fn send_roll(o: Id);
    #[link_name = "objc_msgSend$length"] fn send_length(o: Id) -> usize;
    #[link_name = "objc_msgSend$UTF8String"] fn send_utf8(o: Id) -> Ptr;
    #[link_name = "OBJC_CLASS_$_NSObject"] static NSObject: Class;
    #[link_name = "OBJC_METACLASS_$_NSObject"] static NSObjectMeta: Class;
    #[link_name = "_objc_empty_cache"] static CACHE: Ptr;
    #[link_name = "__CFConstantStringClassReference"] static STRING_CLASS: Ptr;
}

macro_rules! at { ($x:expr) => { &raw const $x as Ptr } }
macro_rules! names { ($($id:ident = $s:literal, $n:literal;)*) => { $(
    #[used] #[link_section = "__TEXT,__objc_methname,cstring_literals"] static $id: [u8; $n] = *$s;
)* } }
names! {
    n_init = b"init\0", 5; n_speak = b"speak\0", 6; n_kind = b"kind\0", 5; n_load = b"load\0", 5;
    n_learn = b"learn:\0", 7; n_roll = b"roll\0", 5; n_legs = b"legs\0", 5; n_name = b"name\0", 5; n_tricks = b"tricks\0", 7;
}
// "mut" because the runtime rewrites these at startup, so the compiler must not assume their value.
macro_rules! selref { ($id:ident, $n:ident) => {
    #[used] #[link_section = "__DATA,__objc_selrefs,literal_pointers,no_dead_strip"] static mut $id: Ref<Ptr> = Ref(at!($n));
} }
selref!(s_init, n_init);
selref!(s_speak, n_speak);
macro_rules! text { ($id:ident, $s:literal, $n:literal) => {
    #[link_section = "__DATA,__cfstring"] static $id: Text = Text { isa: at!(STRING_CLASS), flags: 0x7c8, pad: 0, data: s!($s), len: $n };
} }
text!(REX, b"Rex\0", 3);
text!(SOMEONE, b"someone\0", 7);

// ---- Fields
#[export_name = "OBJC_IVAR_$_Animal.legs"] #[link_section = "__DATA,__objc_ivar"] static o_legs: i32 = 8;
#[export_name = "OBJC_IVAR_$_Animal.name"] #[link_section = "__DATA,__objc_ivar"] static o_name: i32 = 16;
#[export_name = "OBJC_IVAR_$_Dog.tricks"] #[link_section = "__DATA,__objc_ivar"] static o_tricks: i32 = 24;
#[repr(C)] pub struct Animal { isa: Ptr, legs: i32, pad: i32, name: Id }
#[repr(C)] pub struct Dog { base: Animal, tricks: i32 }

#[export_name = "_OBJC_$_INSTANCE_VARIABLES_Animal"] #[link_section = "__DATA,__objc_const"]
static animal_ivars: Ivars<2> = Ivars { step: 32, count: 2, list: [
    Ivar { offset: &raw const o_legs, name: at!(n_legs), types: s!(b"i\0"), align: 2, size: 4 },
    Ivar { offset: &raw const o_name, name: at!(n_name), types: s!(b"@\0"), align: 3, size: 8 }] };
#[export_name = "_OBJC_$_INSTANCE_VARIABLES_Dog"] #[link_section = "__DATA,__objc_const"]
static dog_ivars: Ivars<1> = Ivars { step: 32, count: 1, list: [
    Ivar { offset: &raw const o_tricks, name: at!(n_tricks), types: s!(b"i\0"), align: 2, size: 4 }] };

// ---- Methods
unsafe extern "C" fn animal_load(_c: Id, _s: Sel) { printf(s!(b"+load ran before main\n\0")); }
unsafe extern "C" fn animal_kind(_c: Id, _s: Sel) -> Ptr { s!(b"living thing\0") }
unsafe extern "C" fn animal_init(me: Id, _s: Sel) -> Id {
    let sup = Super { object: me, class: &raw const ANIMAL };
    let me = send_super(&raw const sup, s_init.0);
    (*(me as *mut Animal)).legs = 4;
    objc_storeStrong(&raw mut (*(me as *mut Animal)).name, at!(SOMEONE) as Id);
    me
}
unsafe extern "C" fn animal_speak(me: Id, _s: Sel) {
    printf(s!(b"  I am %s, a %s with %d legs\n\0"), send_utf8((*(me as *mut Animal)).name), class_getName(object_getClass(me)), (*(me as *mut Animal)).legs);
}
unsafe extern "C" fn dog_speak(me: Id, _s: Sel) {
    let sup = Super { object: me, class: &raw const DOG };
    send_super(&raw const sup, s_speak.0);
    printf(s!(b"  Woof! I know %d tricks\n\0"), (*(me as *mut Dog)).tricks);
}
unsafe extern "C" fn dog_learn(me: Id, _s: Sel, n: i32) -> i32 { let d = me as *mut Dog; (*d).tricks = (*d).tricks + n; (*d).tricks }
unsafe extern "C" fn dog_roll(_me: Id, _s: Sel) { printf(s!(b"  *rolls over* (method added by a category)\n\0")); }

macro_rules! methods { ($id:ident, $sym:literal, $n:literal, [$($m:ident: $t:literal => $f:ident),*]) => {
    #[export_name = $sym] #[link_section = "__DATA,__objc_const"]
    static $id: Methods<$n> = Methods { step: 24, count: $n, list: [$(Method { name: at!($m), types: s!($t), code: $f as *const u8 }),*] };
} }
methods!(animal_methods, "_OBJC_$_INSTANCE_METHODS_Animal", 2, [n_init: b"@16@0:8\0" => animal_init, n_speak: b"v16@0:8\0" => animal_speak]);
methods!(animal_class_methods, "_OBJC_$_CLASS_METHODS_Animal", 2, [n_load: b"v16@0:8\0" => animal_load, n_kind: b"*16@0:8\0" => animal_kind]);
methods!(dog_methods, "_OBJC_$_INSTANCE_METHODS_Dog", 2, [n_speak: b"v16@0:8\0" => dog_speak, n_learn: b"i20@0:8i16\0" => dog_learn]);
methods!(extra_methods, "_OBJC_$_CATEGORY_INSTANCE_METHODS_Dog_$_Extras", 1, [n_roll: b"v16@0:8\0" => dog_roll]);

// ---- Classes
const NONE: Ptr = 0 as Ptr;
macro_rules! ro { ($id:ident, $sym:literal, $flags:literal, $start:literal, $size:literal, $name:literal, $methods:expr, $ivars:expr) => {
    #[export_name = $sym] #[link_section = "__DATA,__objc_const"]
    static $id: Ro = Ro { flags: $flags, start: $start, size: $size, pad: 0, layout: NONE, name: s!($name), methods: $methods, protocols: NONE, ivars: $ivars, weak: NONE, props: NONE };
} }
ro!(animal_ro, "_OBJC_CLASS_RO_$_Animal", 0, 8, 24, b"Animal\0", at!(animal_methods), at!(animal_ivars));
ro!(animal_meta_ro, "_OBJC_METACLASS_RO_$_Animal", 1, 40, 40, b"Animal\0", at!(animal_class_methods), NONE);
ro!(dog_ro, "_OBJC_CLASS_RO_$_Dog", 0, 24, 28, b"Dog\0", at!(dog_methods), at!(dog_ivars));
ro!(dog_meta_ro, "_OBJC_METACLASS_RO_$_Dog", 1, 40, 40, b"Dog\0", NONE, NONE);
macro_rules! class { ($id:ident, $sym:literal, $isa:expr, $sup:expr, $ro:ident) => {
    #[export_name = $sym] #[link_section = "__DATA,__objc_data"]
    static $id: Class = Class { isa: &raw const $isa, sup: &raw const $sup, cache: at!(CACHE), vtable: NONE, ro: &raw const $ro };
} }
class!(ANIMAL, "OBJC_CLASS_$_Animal", ANIMAL_META, NSObject, animal_ro);
class!(ANIMAL_META, "OBJC_METACLASS_$_Animal", NSObjectMeta, NSObjectMeta, animal_meta_ro);
class!(DOG, "OBJC_CLASS_$_Dog", DOG_META, ANIMAL, dog_ro);
class!(DOG_META, "OBJC_METACLASS_$_Dog", NSObjectMeta, ANIMAL_META, dog_meta_ro);

// ---- The lists the runtime reads. Dog is first on purpose: order must not matter.
#[used] #[link_section = "__DATA,__objc_classlist,regular,no_dead_strip"] static CLASS_LIST: Ref<[*const Class; 2]> = Ref([&raw const DOG, &raw const ANIMAL]);
#[export_name = "_OBJC_$_CATEGORY_Dog_$_Extras"] #[link_section = "__DATA,__objc_const"]
static EXTRAS: Category = Category { name: s!(b"Extras\0"), class: &raw const DOG, methods: at!(extra_methods), class_methods: NONE, protocols: NONE, props: NONE, class_props: NONE, size: 64, pad: 0 };
#[used] #[link_section = "__DATA,__objc_catlist,regular,no_dead_strip"] static CATEGORY_LIST: Ref<*const Category> = Ref(&raw const EXTRAS);
#[used] #[link_section = "__DATA,__objc_imageinfo,regular,no_dead_strip"] static IMAGE_INFO: Ref<[u32; 2]> = Ref([0, 64]);

unsafe extern "C" fn startup() { printf(s!(b"startup function ran before main\n\0")); }
#[used] #[link_section = "__DATA,__mod_init_func,mod_init_funcs"] static STARTUP: Ref<unsafe extern "C" fn()> = Ref(startup);

#[no_mangle]
pub unsafe extern "C" fn main() -> i32 {
    let pool = objc_autoreleasePoolPush();
    printf(s!(b"main: an Animal is a %s\n\0"), send_kind(&raw const ANIMAL));
    send_speak(objc_alloc_init(&raw const ANIMAL));

    let rex = objc_retain(objc_alloc_init(&raw const DOG));
    objc_storeStrong(&raw mut (*(rex as *mut Animal)).name, at!(REX) as Id);
    send_learn(rex, NONE, 2);
    let total = send_learn(rex, NONE, 3);
    send_speak(rex);
    send_roll(rex);
    printf(s!(b"tricks=%d name length=%ld\n\0"), total, send_length(at!(REX) as Id));
    printf(s!(b"Dog is Animal: %d, Animal is Dog: %d, class: %s\n\0"),
        objc_opt_isKindOfClass(rex, &raw const ANIMAL) as i32,
        objc_opt_isKindOfClass(objc_alloc_init(&raw const ANIMAL), &raw const DOG) as i32,
        class_getName(objc_opt_class(rex)));
    printf(s!(b"message to nil returns %ld\n\0"), send_length(0 as Id));
    objc_release(rex);
    objc_autoreleasePoolPop(pool);
    0
}
