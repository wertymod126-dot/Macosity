// The few language basics Rust needs when built with no library at all.
#![allow(dead_code)]
#[lang = "pointee_sized"] pub trait PointeeSized {}
#[lang = "meta_sized"] pub trait MetaSized: PointeeSized {}
#[lang = "sized"] pub trait Sized: MetaSized {}
#[lang = "legacy_receiver"] pub trait LegacyReceiver {}
impl<T: PointeeSized> LegacyReceiver for &T {}
#[lang = "copy"] pub trait Copy {}
impl Copy for i32 {}
impl Copy for u8 {}
impl Copy for f64 {}
impl Copy for usize {}
impl<T: Copy, const N: usize> Copy for [T; N] {}
impl<T: PointeeSized> Copy for *const T {}
impl<T: PointeeSized> Copy for *mut T {}
#[lang = "sync"] pub unsafe trait Sync {}
#[lang = "freeze"] pub unsafe auto trait Freeze {}
#[lang = "add"] pub trait Add<R = Self> { type Output; fn add(self, r: R) -> Self::Output; }
impl Add for i32 { type Output = i32; fn add(self, r: i32) -> i32 { self + r } }
#[lang = "mul"] pub trait Mul<R = Self> { type Output; fn mul(self, r: R) -> Self::Output; }
impl Mul for i32 { type Output = i32; fn mul(self, r: i32) -> i32 { self * r } }
#[lang = "eq"] pub trait PartialEq<R: PointeeSized = Self>: PointeeSized { fn eq(&self, o: &R) -> bool; fn ne(&self, o: &R) -> bool; }
impl PartialEq for i32 { fn eq(&self, o: &i32) -> bool { *self == *o } fn ne(&self, o: &i32) -> bool { *self != *o } }

#[lang = "drop_glue"] unsafe fn drop_glue<T: PointeeSized>(_: *mut T) {}

macro_rules! s { ($x:literal) => { $x as *const _ as *const u8 } }
