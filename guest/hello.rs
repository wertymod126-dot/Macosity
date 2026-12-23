// A tiny macOS program. Built without Rust's standard library, so the only
// outside code it uses is macOS's libSystem (puts, printf, malloc, ...).
#![feature(no_core, auto_traits, lang_items, intrinsics, rustc_attrs)]
#![no_core]
#![no_main]
#![allow(internal_features)]

#[macro_use] mod mini;
use mini::*;
unsafe impl Sync for Table {}

extern "C" {
    fn puts(s: *const u8) -> i32;
    fn printf(f: *const u8, ...) -> i32;
    fn malloc(n: usize) -> *mut u8;
    fn free(p: *mut u8);
    fn strlen(s: *const u8) -> usize;
    fn getpid() -> i32;
}


// Pointers stored in data: the loader must correct these when it picks an address.
#[repr(C)] pub struct Table { a: *const u8, b: *const u8 }
#[no_mangle] pub static TABLE: Table = Table { a: s!(b"first pointer\0"), b: s!(b"second pointer\0") };

#[no_mangle]
pub unsafe extern "C" fn main(argc: i32, argv: *const *const u8) -> i32 {
    puts(s!(b"Hello from a macOS program!\0"));
    printf(s!(b"argc=%d argv[0]=%s\n\0"), argc, *argv);
    let mut n = 1; let mut sum = 0;
    while n != 11 { sum = sum + n * n; n = n + 1; }
    printf(s!(b"sum of squares 1..10 = %d\n\0"), sum);
    printf(s!(b"pi is about %.4f, hex %x, char %c\n\0"), 3.14159265f64, 48879i32, 77i32);
    printf(s!(b"table: %s / %s\n\0"), TABLE.a, TABLE.b);
    let p = malloc(3);
    *p = 72u8; 
    printf(s!(b"malloc works: %c, strlen=%ld, pid ok=%s\n\0"), *p as i32, strlen(TABLE.a), if getpid() != 0 { s!(b"yes\0") } else { s!(b"no\0") });
    printf(s!(b"many: %d %d %d %d %d %d %d [%5d] [%-5d] [%05d]\n\0"), 1i32, 2i32, 3i32, 4i32, 5i32, 6i32, 7i32, 42i32, 42i32, 42i32);
    free(p);
    7
}
