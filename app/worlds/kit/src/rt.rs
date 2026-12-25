//! Runtime for converted worlds: JS value semantics on static types, and the bridge to [`World`].
//! Shared cells hand out clones; the crate-internal `r()`/`at()` borrows are only emitted where nothing can write before they end.
//! Every `Rc` a world creates stays inside that world: nothing here is global, and nothing leaves it except bytes and numbers.
pub use crate::events::{Act, EvDef, EvQ};
use crate::gfx::canvas::Canvas;
use crate::rng::Rand;
use crate::world::{Fx, Tod, World, WorldOpts, ASYNC_INIT};
pub use crate::world::{Sky, Wx};
use std::any::Any;
use std::cell::{Cell, RefCell, UnsafeCell};
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};

/// JS `Math`. Everything that rounds differently between C libraries goes through [`crate::m`] / `libm`.
pub mod m {
    pub use crate::m::{atan2, cbrt, cos, exp, ln as log, pow, sin};
    pub use libm::{acos, asin, atan, hypot, tan};
    /// pow(x, 2)
    #[inline(always)]
    pub fn sq(x: f64) -> f64 {
        x * x
    }
    #[inline(always)]
    pub fn sqrt(x: f64) -> f64 {
        x.sqrt()
    }
    #[inline(always)]
    pub fn floor(x: f64) -> f64 {
        x.floor()
    }
    #[inline(always)]
    pub fn ceil(x: f64) -> f64 {
        x.ceil()
    }
    #[inline(always)]
    pub fn round(x: f64) -> f64 {
        let r = x.floor();
        if x - r >= 0.5 {
            r + 1.0
        } else {
            r
        }
    }
    #[inline(always)]
    pub fn trunc(x: f64) -> f64 {
        x.trunc()
    }
    #[inline(always)]
    pub fn abs(x: f64) -> f64 {
        x.abs()
    }
    #[inline(always)]
    pub fn sign(x: f64) -> f64 {
        if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            x
        }
    }
    /// NaN in either argument gives NaN, as in JS.
    #[inline(always)]
    pub fn min(a: f64, b: f64) -> f64 {
        if a < b {
            a
        } else if b <= a {
            b
        } else {
            f64::NAN
        }
    }
    #[inline(always)]
    pub fn max(a: f64, b: f64) -> f64 {
        if a > b {
            a
        } else if b >= a {
            b
        } else {
            f64::NAN
        }
    }
}
/// Float to integer, towards zero. aarch64 `as` is one instruction; on x86 the plain instruction gives i64::MIN for NaN and overflow, whose low 32 bits are 0 as in JS.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub fn i64f(x: f64) -> i64 {
    use std::arch::x86_64::*;
    unsafe { _mm_cvttsd_si64(_mm_set_sd(x)) }
}
#[cfg(not(target_arch = "x86_64"))]
#[inline(always)]
pub fn i64f(x: f64) -> i64 {
    x as i64
}
/// JS ToInt32.
#[inline(always)]
pub fn i32f(x: f64) -> i64 {
    i64f(x) as i32 as i64
}
#[inline(always)]
pub fn i32i(x: i64) -> i64 {
    x as i32 as i64
}
#[inline(always)]
pub fn u32i(x: i64) -> i64 {
    x as u32 as i64
}
#[inline(always)]
pub fn tr(x: f64) -> bool {
    x.abs() > 0.0
}
#[inline(always)]
pub fn vg<const N: usize>(v: &[f64; N], i: i64) -> f64 {
    if (i as u64) < N as u64 {
        v[i as usize]
    } else {
        f64::NAN
    }
}

#[inline(always)]
pub fn vgf<const N: usize>(v: &[f64; N], i: f64) -> f64 {
    let k = i64f(i);
    if k as f64 == i {
        vg(v, k)
    } else {
        f64::NAN
    }
}

/// A colour used as a cache key.
#[inline(always)]
pub fn ckey(c: &[f64; 3]) -> f64 {
    c[0] * 65536.0 + c[1] * 256.0 + c[2]
}
impl Arr<f64> {
    /// `new Int16Array(list)` where the list stays a plain array: convert once.
    pub fn conv<E: El>(&self) -> Self {
        Arr::of(self.v().iter().map(|x| E::of(*x).f()).collect())
    }
    pub fn arr3(&self) -> [f64; 3] {
        [self.get(0), self.get(1), self.get(2)]
    }
}

pub trait Js: Clone {
    fn u() -> Self;
    fn some(&self) -> bool;
}
impl Js for f64 {
    fn u() -> f64 {
        f64::NAN
    }
    fn some(&self) -> bool {
        tr(*self)
    }
}
impl Js for i64 {
    fn u() -> i64 {
        0
    }
    fn some(&self) -> bool {
        *self != 0
    }
}
impl Js for bool {
    fn u() -> bool {
        false
    }
    fn some(&self) -> bool {
        *self
    }
}
impl Js for u16 {
    fn u() -> u16 {
        u16::MAX
    }
    fn some(&self) -> bool {
        *self != u16::MAX
    }
}
impl<const N: usize> Js for [f64; N] {
    fn u() -> Self {
        [f64::NAN; N]
    }
    fn some(&self) -> bool {
        !self[0].is_nan()
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Sym(pub u32);
impl Js for Sym {
    fn u() -> Sym {
        Sym(0)
    }
    fn some(&self) -> bool {
        self.0 > 1
    }
}

/// A shared mutable place for values that are not `Copy`.
pub struct JC<T>(UnsafeCell<T>);
impl<T: Clone> JC<T> {
    #[inline(always)]
    pub fn new(v: T) -> Self {
        JC(UnsafeCell::new(v))
    }
    #[inline(always)]
    pub fn get(&self) -> T {
        unsafe { (*self.0.get()).clone() }
    }
    #[inline(always)]
    pub fn set(&self, v: T) {
        let o = unsafe { std::mem::replace(&mut *self.0.get(), v) };
        drop(o)
    }
    #[inline(always)]
    pub fn r(&self) -> &T {
        unsafe { &*self.0.get() }
    }
}

/// `===` of two numbers that may both be undefined.
#[inline(always)]
pub fn same(a: f64, b: f64) -> bool {
    a == b || a.is_nan() && b.is_nan()
}
/// JS array with one element type; `None` is undefined/null.
pub struct Arr<T>(Option<Rc<UnsafeCell<Vec<T>>>>);
impl<T> Clone for Arr<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        Arr(self.0.clone())
    }
}
impl<T: Js> Js for Arr<T> {
    fn u() -> Self {
        Arr(None)
    }
    #[inline(always)]
    fn some(&self) -> bool {
        self.0.is_some()
    }
}
#[cold]
#[inline(never)]
fn undef_use() -> ! {
    panic!("read of undefined")
}
impl<T: Js> Arr<T> {
    #[inline(always)]
    pub fn of(v: Vec<T>) -> Self {
        Arr(Some(Rc::new(UnsafeCell::new(v))))
    }
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    fn v(&self) -> &mut Vec<T> {
        match &self.0 {
            Some(r) => unsafe { &mut *r.get() },
            None => undef_use(),
        }
    }
    #[inline(always)]
    pub fn len(&self) -> i64 {
        self.v().len() as i64
    }
    #[inline(always)]
    pub fn get(&self, i: i64) -> T {
        match self.v().get(i as usize) {
            Some(x) => x.clone(),
            None => T::u(),
        }
    }
    #[inline(always)]
    pub fn getf(&self, i: f64) -> T {
        let k = i64f(i);
        if k as f64 == i {
            self.get(k)
        } else {
            T::u()
        }
    }
    #[inline(always)]
    pub fn at(&self, i: i64) -> &T {
        match self.v().get(i as usize) {
            Some(x) => x,
            None => undef_use(),
        }
    }
    #[inline(always)]
    pub fn atf(&self, i: f64) -> &T {
        let k = i64f(i);
        if k as f64 != i {
            undef_use()
        }
        self.at(k)
    }
    #[inline(always)]
    pub fn set(&self, i: i64, x: T) {
        let v = self.v();
        let i = i as usize;
        if i < v.len() {
            let o = std::mem::replace(&mut v[i], x);
            drop(o)
        } else {
            self.grow(i, x)
        }
    }
    #[inline(always)]
    pub fn setf(&self, i: f64, x: T) {
        let k = i64f(i);
        if k as f64 == i {
            self.set(k, x)
        }
    }
    #[cold]
    fn grow(&self, i: usize, x: T) {
        if i > 1 << 24 {
            return;
        }
        let v = self.v();
        while v.len() < i {
            v.push(T::u())
        }
        v.push(x)
    }
    pub fn push(&self, x: T) -> i64 {
        let v = self.v();
        v.push(x);
        v.len() as i64
    }
    pub fn pop(&self) -> T {
        self.v().pop().unwrap_or_else(T::u)
    }
    pub fn shift(&self) -> T {
        let v = self.v();
        if v.is_empty() {
            T::u()
        } else {
            v.remove(0)
        }
    }
    pub fn unshift(&self, x: T) -> i64 {
        let v = self.v();
        v.insert(0, x);
        v.len() as i64
    }
    pub fn set_len(&self, n: f64) {
        self.v().resize_with(n as usize, T::u)
    }
    pub fn fill(&self, x: T) -> Self {
        for e in self.v().iter_mut() {
            *e = x.clone()
        }
        self.clone()
    }
    fn rng(&self, a: f64, b: f64) -> (usize, usize) {
        let n = self.len() as f64;
        let f = |x: f64, d: f64| {
            let x = if x.is_nan() { d } else { x.trunc() };
            (if x < 0.0 { (n + x).max(0.0) } else { x.min(n) }) as usize
        };
        let (s, e) = (f(a, 0.0), f(b, n));
        (s, e.max(s))
    }
    pub fn slice(&self, a: f64, b: f64) -> Self {
        let (s, e) = self.rng(a, b);
        Arr::of(self.v()[s..e].to_vec())
    }
    pub fn splice(&self, a: f64, n: f64, ins: Vec<T>) -> Self {
        let (s, l) = self.rng(a, f64::NAN);
        let n = if n.is_nan() {
            l - s
        } else {
            n.max(0.0) as usize
        };
        Arr::of(self.v().splice(s..(s + n).min(l), ins).collect())
    }
    pub fn concat(&self, o: &Self) -> Self {
        let mut v = self.v().clone();
        v.extend(o.v().iter().cloned());
        Arr::of(v)
    }
    pub fn reverse(&self) -> Self {
        self.v().reverse();
        self.clone()
    }
    pub fn for_each(&self, mut f: impl FnMut(T, i64)) {
        let n = self.len();
        let mut i = 0;
        while i < n && i < self.len() {
            f(self.get(i), i);
            i += 1
        }
    }
    pub fn map<U: Js>(&self, mut f: impl FnMut(T, i64) -> U) -> Arr<U> {
        let n = self.len();
        Arr::of((0..n).map(|i| f(self.get(i), i)).collect())
    }
    pub fn mapv<U: Js, const N: usize>(&self, mut f: impl FnMut(T, i64) -> U) -> [U; N] {
        std::array::from_fn(|i| f(self.get(i as i64), i as i64))
    }
    pub fn filter(&self, mut f: impl FnMut(T, i64) -> bool) -> Self {
        let n = self.len();
        Arr::of(
            (0..n)
                .filter_map(|i| {
                    let x = self.get(i);
                    if f(x.clone(), i) {
                        Some(x)
                    } else {
                        None
                    }
                })
                .collect(),
        )
    }
    pub fn any(&self, mut f: impl FnMut(T, i64) -> bool) -> bool {
        let n = self.len();
        (0..n).any(|i| f(self.get(i), i))
    }
    pub fn all(&self, mut f: impl FnMut(T, i64) -> bool) -> bool {
        let n = self.len();
        (0..n).all(|i| f(self.get(i), i))
    }
    pub fn reduce<U>(&self, mut f: impl FnMut(U, T, i64) -> U, z: U) -> U {
        let n = self.len();
        let mut a = z;
        for i in 0..n {
            a = f(a, self.get(i), i)
        }
        a
    }
    pub fn sort(&self, mut f: impl FnMut(T, T) -> f64) -> Self {
        let mut v = self.v().clone();
        v.sort_by(|a, b| {
            let c = f(a.clone(), b.clone());
            if c < 0.0 {
                std::cmp::Ordering::Less
            } else if c > 0.0 {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        *self.v() = v;
        self.clone()
    }
    pub fn index_by(&self, f: impl Fn(&T) -> bool) -> i64 {
        self.v().iter().position(f).map_or(-1, |i| i as i64)
    }
    pub fn same(&self, o: &Self) -> bool {
        match (&self.0, &o.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

pub trait El: Copy + 'static {
    fn f(self) -> f64;
    fn i(self) -> i64;
    fn of(x: f64) -> Self;
    fn oi(x: i64) -> Self;
    const Z: Self;
    fn rd(b: &[u8]) -> Self;
}
macro_rules! el { ($($t:ident),*) => { $(impl El for $t { #[inline(always)] fn f(self) -> f64 { self as f64 } #[inline(always)] fn i(self) -> i64 { self as i64 } #[inline(always)] fn of(x: f64) -> $t { i64f(x) as $t } #[inline(always)] fn oi(x: i64) -> $t { x as $t } const Z: $t = 0; fn rd(b: &[u8]) -> $t { $t::from_le_bytes(b.try_into().unwrap()) } })* } }
el!(u8, i8, i16, u16, i32, u32);
macro_rules! elf { ($($t:ident),*) => { $(impl El for $t { #[inline(always)] fn f(self) -> f64 { self as f64 } #[inline(always)] fn i(self) -> i64 { self as i64 } #[inline(always)] fn of(x: f64) -> $t { x as $t } #[inline(always)] fn oi(x: i64) -> $t { x as $t } const Z: $t = 0.0; fn rd(b: &[u8]) -> $t { $t::from_le_bytes(b.try_into().unwrap()) } })* } }
elf!(f32, f64);
/// JS typed array: fixed length, stores convert.
pub struct Ta<E>(Option<Rc<[Cell<E>]>>);
impl<E> Clone for Ta<E> {
    #[inline(always)]
    fn clone(&self) -> Self {
        Ta(self.0.clone())
    }
}
impl<E: El> Js for Ta<E> {
    fn u() -> Self {
        Ta(None)
    }
    #[inline(always)]
    fn some(&self) -> bool {
        self.0.is_some()
    }
}
impl<E: El> Ta<E> {
    pub fn new(n: f64) -> Self {
        Ta(Some((0..n as usize).map(|_| Cell::new(E::Z)).collect()))
    }
    pub fn from(a: &Arr<f64>) -> Self {
        Ta(Some(a.v().iter().map(|x| Cell::new(E::of(*x))).collect()))
    }
    pub fn to_arr(&self) -> Arr<f64> {
        Arr::of(self.s().iter().map(|x| x.get().f()).collect())
    }
    pub fn conv<F: El>(a: &Ta<F>) -> Self {
        Ta(Some(
            a.s()
                .iter()
                .map(|x| Cell::new(E::of(x.get().f())))
                .collect(),
        ))
    }
    #[inline(always)]
    pub fn s(&self) -> &[Cell<E>] {
        match &self.0 {
            Some(r) => r,
            None => undef_use(),
        }
    }
    #[inline(always)]
    pub fn len(&self) -> i64 {
        self.s().len() as i64
    }
    #[inline(always)]
    pub fn get(&self, i: i64) -> f64 {
        match self.s().get(i as usize) {
            Some(x) => x.get().f(),
            None => f64::NAN,
        }
    }
    #[inline(always)]
    pub fn getf(&self, i: f64) -> f64 {
        let k = i64f(i);
        if k as f64 == i {
            self.get(k)
        } else {
            f64::NAN
        }
    }
    #[inline(always)]
    pub fn geti(&self, i: i64) -> i64 {
        match self.s().get(i as usize) {
            Some(x) => x.get().i(),
            None => oob(),
        }
    }
    #[inline(always)]
    pub fn getif(&self, i: f64) -> i64 {
        let k = i64f(i);
        if k as f64 == i {
            self.geti(k)
        } else {
            oob()
        }
    }
    #[inline(always)]
    pub fn set(&self, i: i64, v: f64) {
        if let Some(x) = self.s().get(i as usize) {
            x.set(E::of(v))
        }
    }
    #[inline(always)]
    pub fn setf(&self, i: f64, v: f64) {
        let k = i64f(i);
        if k as f64 == i {
            self.set(k, v)
        }
    }
    #[inline(always)]
    pub fn seti(&self, i: i64, v: i64) {
        if let Some(x) = self.s().get(i as usize) {
            x.set(E::oi(v))
        }
    }
    #[inline(always)]
    pub fn setif(&self, i: f64, v: i64) {
        let k = i64f(i);
        if k as f64 == i {
            self.seti(k, v)
        }
    }
    fn rng(&self, a: f64, b: f64) -> (usize, usize) {
        let n = self.len() as f64;
        let f = |x: f64, d: f64| {
            let x = if x.is_nan() { d } else { x.trunc() };
            (if x < 0.0 { (n + x).max(0.0) } else { x.min(n) }) as usize
        };
        let (s, e) = (f(a, 0.0), f(b, n));
        (s, e.max(s))
    }
    pub fn fill(&self, v: f64, a: f64, b: f64) -> Self {
        let (s, e) = self.rng(a, b);
        let v = E::of(v);
        for x in &self.s()[s..e] {
            x.set(v)
        }
        self.clone()
    }
    pub fn slice(&self, a: f64, b: f64) -> Self {
        let (s, e) = self.rng(a, b);
        Ta(Some(self.s()[s..e].iter().cloned().collect()))
    }
    pub fn copy_within(&self, t: f64, a: f64, b: f64) {
        let (s, e) = self.rng(a, b);
        let (t, n) = self.rng(t, f64::NAN);
        let v: Vec<E> = self.s()[s..e].iter().map(|x| x.get()).collect();
        for (d, x) in self.s()[t..n].iter().zip(v) {
            d.set(x)
        }
    }
    pub fn put<F: El>(&self, o: &Ta<F>, at: f64) {
        let at = if at.is_nan() { 0 } else { at as usize };
        for (d, x) in self.s()[at..].iter().zip(o.s()) {
            d.set(E::of(x.get().f()))
        }
    }
    pub fn put_arr(&self, o: &Arr<f64>, at: f64) {
        let at = if at.is_nan() { 0 } else { at as usize };
        for (d, x) in self.s()[at..].iter().zip(o.v()) {
            d.set(E::of(*x))
        }
    }
    pub fn for_each(&self, mut f: impl FnMut(f64, i64)) {
        for (i, x) in self.s().iter().enumerate() {
            f(x.get().f(), i as i64)
        }
    }
    pub fn map(&self, mut f: impl FnMut(f64, i64) -> f64) -> Self {
        Ta(Some(
            self.s()
                .iter()
                .enumerate()
                .map(|(i, x)| Cell::new(E::of(f(x.get().f(), i as i64))))
                .collect(),
        ))
    }
    pub fn same(&self, o: &Self) -> bool {
        match (&self.0, &o.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}
#[inline(always)]
fn oob() -> i64 {
    0
}

/// Reference to a record.
pub struct R<T>(Option<Rc<T>>);
impl<T> Clone for R<T> {
    #[inline]
    fn clone(&self) -> Self {
        R(self.0.clone())
    }
}
impl<T> Js for R<T> {
    fn u() -> Self {
        R(None)
    }
    #[inline]
    fn some(&self) -> bool {
        self.0.is_some()
    }
}
impl<T> R<T> {
    #[inline]
    pub fn new(v: T) -> Self {
        R(Some(Rc::new(v)))
    }
    pub fn same(&self, o: &Self) -> bool {
        match (&self.0, &o.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}
impl<T> Deref for R<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        match &self.0 {
            Some(r) => r,
            None => undef_use(),
        }
    }
}

/// Object used as an open map; keys are numbers (or string ids), kept in the order they were added.
pub struct NMap<T>(Option<Rc<RefCell<(HashMap<u64, usize>, Vec<(f64, T)>)>>>);
impl<T> Clone for NMap<T> {
    fn clone(&self) -> Self {
        NMap(self.0.clone())
    }
}
impl<T: Js> Js for NMap<T> {
    fn u() -> Self {
        NMap(None)
    }
    fn some(&self) -> bool {
        self.0.is_some()
    }
}
impl<T: Js> NMap<T> {
    pub fn of() -> Self {
        NMap(Some(Rc::new(RefCell::new((HashMap::new(), Vec::new())))))
    }
    fn m(&self) -> &RefCell<(HashMap<u64, usize>, Vec<(f64, T)>)> {
        match &self.0 {
            Some(m) => m,
            None => undef_use(),
        }
    }
    pub fn get(&self, k: f64) -> T {
        let m = self.m().borrow();
        match m.0.get(&(k + 0.0).to_bits()) {
            Some(i) => m.1[*i].1.clone(),
            None => T::u(),
        }
    }
    pub fn set(&self, k: f64, v: T) {
        let q = (k + 0.0).to_bits();
        let mut b = self.m().borrow_mut();
        let b = &mut *b;
        match b.0.get(&q) {
            Some(i) => {
                let o = std::mem::replace(&mut b.1[*i].1, v);
                let _keep = o;
            }
            None => {
                b.0.insert(q, b.1.len());
                b.1.push((k, v))
            }
        }
    }
    /// Key order of a JS object: whole numbers ascending, strings as added.
    pub fn keys(&self, num: bool) -> Vec<f64> {
        let v: Vec<f64> = self.m().borrow().1.iter().map(|e| e.0).collect();
        if !num {
            return v;
        }
        let int = |k: &f64| *k >= 0.0 && k.fract() == 0.0;
        let mut a: Vec<f64> = v.iter().copied().filter(int).collect();
        a.sort_by(f64::total_cmp);
        a.extend(v.into_iter().filter(|k| !int(k)));
        a
    }
    pub fn r(&self) -> &Self {
        self
    }
}

/// Interned strings. 0 undefined, 1 "", 2..130 single ASCII characters.
/// Texts made after loading. They are never freed, so this must not keep growing while a world runs; `check` prints it.
pub static NEW_STRINGS: AtomicU32 = AtomicU32::new(0);
pub struct Strs {
    v: RefCell<Vec<Rc<str>>>,
    m: RefCell<HashMap<Rc<str>, u32>>,
}
impl Strs {
    pub fn new(r: &mut Rd) -> Self {
        let s = Strs {
            v: RefCell::new(Vec::new()),
            m: RefCell::default(),
        };
        s.add("\u{0}undefined");
        s.add("");
        for c in 0u8..128 {
            s.add(std::str::from_utf8(&[c]).unwrap());
        }
        for _ in 0..r.n() {
            let n = r.n();
            if n & 1 == 1 {
                let b = r.blob();
                s.add(std::str::from_utf8(&b).unwrap());
            } else {
                s.add(std::str::from_utf8(r.take(n / 2)).unwrap());
            }
        }
        NEW_STRINGS.fetch_sub(s.v.borrow().len() as u32, Ordering::Relaxed);
        s
    }
    fn add(&self, s: &str) -> u32 {
        NEW_STRINGS.fetch_add(1, Ordering::Relaxed);
        let r: Rc<str> = s.into();
        let mut v = self.v.borrow_mut();
        v.push(r.clone());
        self.m.borrow_mut().insert(r, v.len() as u32 - 1);
        v.len() as u32 - 1
    }
    pub fn str(&self, s: Sym) -> Rc<str> {
        self.v.borrow()[s.0 as usize].clone()
    }
    pub fn sym(&self, s: &str) -> Sym {
        if let Some(i) = self.m.borrow().get(s) {
            return Sym(*i);
        }
        Sym(self.add(s))
    }
    pub fn cat(&self, a: Sym, b: Sym) -> Sym {
        let s = format!("{}{}", self.str(a), self.str(b));
        self.sym(&s)
    }
    pub fn split_re(&self, s: Sym, p: &str) -> Arr<Sym> {
        let t = self.str(s).to_string();
        Arr::of(
            t.split(|c: char| re_test(p, c.encode_utf8(&mut [0; 4])))
                .map(|x| self.sym(x))
                .collect(),
        )
    }
    pub fn hex(&self, c: &[f64; 3]) -> Sym {
        self.sym(&format!(
            "#{:02x}{:02x}{:02x}",
            c[0] as u8, c[1] as u8, c[2] as u8
        ))
    }
    pub fn num(&self, x: f64) -> Sym {
        if x.is_nan() {
            self.sym("NaN")
        } else {
            self.sym(&format!("{}", x))
        }
    }
    pub fn char_at(&self, s: Sym, i: f64) -> Sym {
        match self.v.borrow()[s.0 as usize].as_bytes().get(i as usize) {
            Some(c) if i >= 0.0 => Sym(2 + *c as u32),
            _ => Sym(1),
        }
    }
    pub fn code_at(&self, s: Sym, i: f64) -> f64 {
        match self.v.borrow()[s.0 as usize].as_bytes().get(i as usize) {
            Some(c) if i >= 0.0 => *c as f64,
            _ => f64::NAN,
        }
    }
    pub fn to_num(&self, s: Sym) -> f64 {
        let t = self.str(s);
        let t = t.trim();
        if t.is_empty() {
            0.0
        } else {
            t.parse().unwrap_or(f64::NAN)
        }
    }
    pub fn len(&self, s: Sym) -> i64 {
        self.v.borrow()[s.0 as usize].len() as i64
    }
    pub fn index_of(&self, s: Sym, t: Sym) -> i64 {
        let a = self.str(s);
        let b = self.str(t);
        a.find(&*b).map_or(-1, |i| i as i64)
    }
    pub fn slice(&self, s: Sym, a: f64, b: f64) -> Sym {
        let t = self.str(s);
        let n = t.len() as f64;
        let f = |x: f64, d: f64| {
            let x = if x.is_nan() { d } else { x };
            (if x < 0.0 { (n + x).max(0.0) } else { x.min(n) }) as usize
        };
        let (p, q) = (f(a, 0.0), f(b, n));
        self.sym(&t[p..q.max(p)])
    }
    pub fn replace(&self, s: Sym, a: &str, b: &str) -> Sym {
        let t = self.str(s).replacen(a, b, 1);
        self.sym(&t)
    }
    pub fn upper(&self, s: Sym) -> Sym {
        let t = self.str(s).to_uppercase();
        self.sym(&t)
    }
    pub fn parse_int(&self, s: Sym, radix: u32) -> f64 {
        let t = self.str(s);
        let t = t.trim();
        let (neg, t) = match t.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, t),
        };
        let e = t.find(|c: char| !c.is_digit(radix)).unwrap_or(t.len());
        match i64::from_str_radix(&t[..e], radix) {
            Ok(v) => {
                if neg {
                    -(v as f64)
                } else {
                    v as f64
                }
            }
            Err(_) => f64::NAN,
        }
    }
    pub fn join(&self, a: &Arr<Sym>, d: Sym) -> Sym {
        let v: Vec<Rc<str>> = (0..a.len()).map(|i| self.str(a.get(i))).collect();
        let t = v.join(&*self.str(d));
        self.sym(&t)
    }
    pub fn joinf(&self, a: &Arr<f64>, d: Sym) -> Sym {
        let v: Vec<Rc<str>> = (0..a.len())
            .map(|i| {
                let x = a.get(i);
                self.str(if x.is_nan() { Sym(1) } else { self.num(x) })
            })
            .collect();
        let t = v.join(&*self.str(d));
        self.sym(&t)
    }
    pub fn split(&self, s: Sym, d: Sym) -> Arr<Sym> {
        let t = self.str(s);
        let d = self.str(d);
        Arr::of(if d.is_empty() {
            t.bytes().map(|c| Sym(2 + c as u32)).collect()
        } else {
            t.split(&*d).map(|p| self.sym(p)).collect()
        })
    }
}

/// Reader for the file-level state that the JS init code produced.
pub struct Rd<'a> {
    pub b: &'a [u8],
    pub p: usize,
    bl: &'static [&'static [u8]],
    pub seen: Vec<Option<Rc<dyn Any>>>,
}
impl<'a> Rd<'a> {
    pub fn new(b: &'a [u8], bl: &'static [&'static [u8]]) -> Self {
        Rd {
            b,
            p: 0,
            bl,
            seen: Vec::new(),
        }
    }
    #[inline(never)]
    pub fn u8(&mut self) -> u8 {
        self.p += 1;
        self.b[self.p - 1]
    }
    #[inline(never)]
    pub fn n(&mut self) -> usize {
        let mut r = 0;
        let mut s = 0;
        loop {
            let c = self.u8();
            r |= ((c & 127) as usize) << s;
            if c < 128 {
                return r;
            }
            s += 7
        }
    }
    /// A big table or string, kept in a file of its own that worlds can share.
    fn blob(&mut self) -> Vec<u8> {
        let i = self.n();
        inflate(self.bl[i])
    }
    pub fn take(&mut self, n: usize) -> &'a [u8] {
        self.p += n;
        &self.b[self.p - n..self.p]
    }
}
/// The state file is raw deflate.
pub fn inflate(b: &[u8]) -> Vec<u8> {
    miniz_oxide::inflate::decompress_to_vec(b).expect("state file")
}
pub trait Ld: Sized {
    fn ld(r: &mut Rd) -> Self;
}
impl Ld for f64 {
    #[inline(never)]
    fn ld(r: &mut Rd) -> f64 {
        match r.u8() {
            0 => f64::NAN,
            1 => i16::from_le_bytes(r.take(2).try_into().unwrap()) as f64,
            2 => f32::from_le_bytes(r.take(4).try_into().unwrap()) as f64,
            3 => f64::from_le_bytes(r.take(8).try_into().unwrap()),
            4 => {
                let v = i32::from_le_bytes(r.take(4).try_into().unwrap());
                v as f64 / 1000.0
            }
            k => (k as f64) - 40.0,
        }
    }
}
impl Ld for i64 {
    #[inline(never)]
    fn ld(r: &mut Rd) -> i64 {
        f64::ld(r) as i64
    }
}
impl Ld for bool {
    fn ld(r: &mut Rd) -> bool {
        f64::ld(r) == 1.0
    }
}
impl Ld for u16 {
    fn ld(r: &mut Rd) -> u16 {
        r.n() as u16
    }
}
impl Ld for Sym {
    fn ld(r: &mut Rd) -> Sym {
        Sym(r.n() as u32)
    }
}
impl<const N: usize> Ld for [f64; N] {
    fn ld(r: &mut Rd) -> Self {
        if r.u8() == 0 {
            return [f64::NAN; N];
        }
        std::array::from_fn(|_| f64::ld(r))
    }
}
/// 0 null, 1 new, 2 new and shared later, 3 seen before
fn obj<T: 'static>(r: &mut Rd, mk: impl FnOnce(&mut Rd) -> Rc<T>) -> Option<Rc<T>> {
    match r.u8() {
        0 => None,
        1 => Some(mk(r)),
        2 => {
            let i = r.seen.len();
            r.seen.push(None);
            let o = mk(r);
            r.seen[i] = Some(o.clone());
            Some(o)
        }
        _ => {
            let i = r.n();
            Some(
                r.seen[i]
                    .clone()
                    .expect("cyclic data")
                    .downcast::<T>()
                    .expect("one type per object"),
            )
        }
    }
}
impl<T: Ld + Js + 'static> Ld for Arr<T> {
    fn ld(r: &mut Rd) -> Self {
        Arr(obj(r, |r| {
            let n = r.n();
            Rc::new(UnsafeCell::new((0..n).map(|_| T::ld(r)).collect()))
        }))
    }
}
impl<T: Ld + 'static> Ld for R<T> {
    fn ld(r: &mut Rd) -> Self {
        R(obj(r, |r| Rc::new(T::ld(r))))
    }
}
impl<T: Ld + Js + 'static> Ld for NMap<T> {
    fn ld(r: &mut Rd) -> Self {
        NMap(obj(r, |r| {
            let n = r.n();
            let m = NMap::<T>::of();
            for _ in 0..n {
                let k = f64::ld(r);
                let v = T::ld(r);
                m.set(k, v)
            }
            m.0.unwrap()
        }))
    }
}
/// Table bytes, which are stored lowest bytes first, then the next ones, ...
#[inline(never)]
fn table(r: &mut Rd, n: usize, w: usize) -> Vec<u8> {
    let k = r.u8();
    if k == 0 {
        return Vec::new();
    }
    let own;
    let b: &[u8] = if k == 2 {
        own = r.blob();
        &own
    } else {
        r.take(n * w)
    };
    let mut o = vec![0; n * w];
    for i in 0..n {
        for k in 0..w {
            o[i * w + k] = b[k * n + i]
        }
    }
    o
}
impl<E: El> Ld for Ta<E> {
    fn ld(r: &mut Rd) -> Self {
        let o = obj(r, |r| {
            let n = r.n();
            let w = std::mem::size_of::<E>();
            let b = table(r, n, w);
            let v: Rc<[Cell<E>]> = if b.is_empty() {
                (0..n).map(|_| Cell::new(E::Z)).collect()
            } else {
                b.chunks(w).map(|c| Cell::new(E::rd(c))).collect()
            };
            Rc::new(v)
        });
        Ta(o.map(|x| (*x).clone()))
    }
}
impl<T: Ld + Clone> Ld for JC<T> {
    fn ld(r: &mut Rd) -> Self {
        JC::new(T::ld(r))
    }
}
impl<T: Ld + Copy> Ld for Cell<T> {
    fn ld(r: &mut Rd) -> Self {
        Cell::new(T::ld(r))
    }
}

type Src = Cell<Option<*mut (dyn Rand + 'static)>>;
/// The two random streams, lent to the world for the length of one call.
#[derive(Default)]
pub struct Rng {
    ev: Src,
    amb: Src,
}
impl Rng {
    fn src(p: &Src) -> &mut dyn Rand {
        match p.get() {
            Some(r) => unsafe { &mut *r },
            None => panic!("random number outside a frame"),
        }
    }
    /// `Math.random()`
    #[inline]
    pub fn next(&self) -> f64 {
        Self::src(&self.amb).frac()
    }
    /// The simulator's `rU()`.
    #[inline]
    pub fn u(&self) -> f64 {
        Self::src(&self.ev).u()
    }
    /// Runs `f` with both streams; a missing `amb` falls back to `ev`.
    fn with<T>(&self, ev: &mut dyn Rand, amb: Option<&mut dyn Rand>, f: impl FnOnce() -> T) -> T {
        struct Off<'a>(&'a Rng);
        impl Drop for Off<'_> {
            fn drop(&mut self) {
                self.0.ev.set(None);
                self.0.amb.set(None)
            }
        }
        // SAFETY: the pointers are cleared before the borrows end, also on panic.
        let e: *mut (dyn Rand + 'static) = unsafe { std::mem::transmute(ev as *mut dyn Rand) };
        self.ev.set(Some(e));
        self.amb.set(Some(
            amb.map_or(e, |a| unsafe { std::mem::transmute(a as *mut dyn Rand) }),
        ));
        let _off = Off(self);
        f()
    }
}

/// Keys that only dynamic writes create.
pub struct Extra<T>(RefCell<Vec<(Sym, T)>>);
impl<T> Default for Extra<T> {
    fn default() -> Self {
        Extra(RefCell::default())
    }
}
impl<T: Js> Extra<T> {
    pub fn get(&self, k: Sym) -> T {
        self.0
            .borrow()
            .iter()
            .find(|e| e.0 == k)
            .map_or_else(T::u, |e| e.1.clone())
    }
    pub fn set(&self, k: Sym, v: T) {
        let mut b = self.0.borrow_mut();
        match b.iter_mut().find(|e| e.0 == k) {
            Some(e) => {
                let o = std::mem::replace(&mut e.1, v);
                drop(b);
                drop(o)
            }
            None => b.push((k, v)),
        }
    }
}

/// Key order of a record that is looped over by key.
pub struct Ord_(RefCell<Vec<Sym>>);
impl Ord_ {
    pub fn of(v: Vec<Sym>) -> Self {
        Ord_(RefCell::new(v))
    }
    pub fn add(&self, k: Sym) {
        let mut v = self.0.borrow_mut();
        if !v.contains(&k) {
            v.push(k)
        }
    }
    pub fn keys(&self, all: &[Sym]) -> Vec<Sym> {
        let mut v = self.0.borrow().clone();
        for k in all {
            if !v.contains(k) {
                v.push(*k)
            }
        }
        v
    }
}
impl Ld for Ord_ {
    fn ld(r: &mut Rd) -> Self {
        let n = r.n();
        Ord_::of((0..n).map(|_| Sym::ld(r)).collect())
    }
}

/// The simulator's `rng(seed)`: a closure over its seed.
pub struct RngF(Option<Rc<Cell<u32>>>);
impl Clone for RngF {
    fn clone(&self) -> Self {
        RngF(self.0.clone())
    }
}
impl Js for RngF {
    fn u() -> Self {
        RngF(None)
    }
    fn some(&self) -> bool {
        self.0.is_some()
    }
}
impl RngF {
    pub fn of(seed: f64) -> Self {
        RngF(Some(Rc::new(Cell::new(i32f(seed) as u32))))
    }
    pub fn next(&self) -> f64 {
        let c = match &self.0 {
            Some(c) => c,
            None => undef_use(),
        };
        let s = c.get().wrapping_add(0x6D2B79F5);
        c.set(s);
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}
impl Ld for RngF {
    fn ld(r: &mut Rd) -> Self {
        r.n();
        RngF(None)
    }
}

/// Borrowed view of a typed array that is never replaced; keeps its address in registers inside a function.
#[derive(Clone, Copy)]
pub struct Sl<'a, E>(&'a [Cell<E>]);
impl<E: El> Ta<E> {
    #[inline]
    pub fn sl(&self) -> Sl<'_, E> {
        Sl(match &self.0 {
            Some(r) => r,
            None => &[],
        })
    }
}
impl<E: El> Sl<'_, E> {
    #[inline]
    pub fn get(self, i: i64) -> f64 {
        match self.0.get(i as usize) {
            Some(x) => x.get().f(),
            None => f64::NAN,
        }
    }
    #[inline]
    pub fn getf(self, i: f64) -> f64 {
        let k = i64f(i);
        if k as f64 == i {
            self.get(k)
        } else {
            f64::NAN
        }
    }
    #[inline]
    pub fn geti(self, i: i64) -> i64 {
        match self.0.get(i as usize) {
            Some(x) => x.get().i(),
            None => oob(),
        }
    }
    #[inline]
    pub fn getif(self, i: f64) -> i64 {
        let k = i64f(i);
        if k as f64 == i {
            self.geti(k)
        } else {
            oob()
        }
    }
    #[inline]
    pub fn set(self, i: i64, v: f64) {
        if let Some(x) = self.0.get(i as usize) {
            x.set(E::of(v))
        }
    }
    #[inline]
    pub fn setf(self, i: f64, v: f64) {
        let k = i64f(i);
        if k as f64 == i {
            self.set(k, v)
        }
    }
    #[inline]
    pub fn seti(self, i: i64, v: i64) {
        if let Some(x) = self.0.get(i as usize) {
            x.set(E::oi(v))
        }
    }
    #[inline]
    pub fn setif(self, i: f64, v: i64) {
        let k = i64f(i);
        if k as f64 == i {
            self.seti(k, v)
        }
    }
}

/// A function value that captured something; may be undefined.
pub struct FnV<F: ?Sized>(Option<Rc<F>>);
impl<F: ?Sized> Clone for FnV<F> {
    fn clone(&self) -> Self {
        FnV(self.0.clone())
    }
}
impl<F: ?Sized> Js for FnV<F> {
    fn u() -> Self {
        FnV(None)
    }
    fn some(&self) -> bool {
        self.0.is_some()
    }
}
impl<F: ?Sized> Ld for FnV<F> {
    fn ld(r: &mut Rd) -> Self {
        let n = r.n();
        assert!(n == 65535, "function {n} in the data needs a closure");
        FnV(None)
    }
}
impl<F: ?Sized> FnV<F> {
    pub fn of(f: Rc<F>) -> Self {
        FnV(Some(f))
    }
    #[inline]
    pub fn f(&self) -> &F {
        match &self.0 {
            Some(f) => f,
            None => undef_use(),
        }
    }
}

/// What a converted world provides.
pub trait Core: Sized + 'static {
    const ID: &'static str;
    /// Try all skies while building in the background.
    const ALL_WARM: bool = true;
    fn new() -> Self;
    fn events() -> &'static [EvDef];
    fn fb(&self) -> &[Cell<u8>];
    fn wfloor(&self) -> f64;
    fn rng(&self) -> &Rng;
    fn sym(&self, s: &str) -> Sym;
    /// `skip` and `dur` after an event start.
    fn started(&self) -> (bool, f64);
    /// `op`: 0 draw, 1 start event `k`, 2 draw the event, 3 end it, 9 forget the drawing state.
    #[allow(clippy::too_many_arguments)]
    fn call(
        &self,
        op: f64,
        t: f64,
        dt: f64,
        tod: Sym,
        wx: Sym,
        wind: f64,
        page: Sym,
        haze: f64,
        lights: bool,
        k: f64,
        tt: f64,
        p: f64,
    );
}

#[derive(Clone, Copy)]
struct Inp {
    t: f64,
    dt: f64,
    tod: Tod,
    wx: Wx,
    wind: f64,
    sky: Sky,
    haze: f64,
    lights: bool,
}
impl Inp {
    fn new(t: f64, dt: f64, o: &WorldOpts) -> Inp {
        Inp {
            t,
            dt,
            tod: o.tod,
            wx: o.wx,
            wind: o.wind,
            sky: o.sky,
            haze: o.haze,
            lights: o.lights,
        }
    }
}
struct Built<T>(Box<T>);
// SAFETY: a world owns every `Rc` it can reach and hands none out, so moving the whole world moves all owners together.
unsafe impl<T: Core> Send for Built<T> {}
enum Slot<T> {
    Ready(Built<T>),
    Empty,
    Building(Receiver<Built<T>>),
    Failed,
}

/// A converted world as a [`World`].
pub struct Live<T: Core> {
    w: Slot<T>,
    sky: Sky,
    cap: f64,
}
/// What a world built in the background places at random; 0: by the clock.
pub static SEED: AtomicU32 = AtomicU32::new(0);
static BUILDING: AtomicBool = AtomicBool::new(false);
struct BuildSlot;
impl Drop for BuildSlot {
    fn drop(&mut self) {
        BUILDING.store(false, Ordering::Release)
    }
}
struct Quiet(u32, u64);
impl Rand for Quiet {
    fn next_u32(&mut self) -> u32 {
        self.1 += 1;
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }
    fn draws(&self) -> u64 {
        self.1
    }
}

fn go<T: Core>(w: &T, op: f64, i: &Inp, k: f64, tt: f64, p: f64) {
    let tod = match i.tod {
        Tod::Day => "day",
        Tod::Dusk => "dusk",
        Tod::Night => "night",
    };
    let wx = match i.wx {
        Wx::Clear => "clear",
        Wx::Cloudy => "cloudy",
        Wx::Rain => "rain",
        Wx::Snow => "snow",
        Wx::Storm => "storm",
    };
    w.call(
        op,
        i.t,
        i.dt,
        w.sym(tod),
        w.sym(wx),
        i.wind,
        w.sym(i.sky.name()),
        i.haze,
        i.lights,
        k,
        tt,
        p,
    );
}
impl<T: Core> Built<T> {
    fn make() -> Self {
        Built(Box::new(T::new()))
    }
    /// Everything a world builds on its first frames is file-level state that every instance shares in the mockup, so a few
    /// throw-away frames fill it and the drawing state starts afresh. The first frame of that is drawn here as well,
    /// for worlds that set out their whole scene in it; `seed` places what stands at random.
    fn warm(i: &Inp, seed: u32) -> Self {
        let b = Self::make();
        b.0.rng().with(&mut Quiet(7, 0), None, || {
            go(&*b.0, 0.0, i, -1.0, 0.0, 0.0);
            // the other skies too, so that their tables do not cost a slow frame later
            for n in 0..if T::ALL_WARM { 48u32 } else { 0 } {
                let sky = Sky::ALL[n as usize / 4];
                go(
                    &*b.0,
                    0.0,
                    &Inp {
                        t: i.t + 0.25 * n as f64,
                        dt: 0.25,
                        sky,
                        wx: sky.wx(),
                        wind: sky_wind(sky),
                        ..*i
                    },
                    -1.0,
                    0.0,
                    0.0,
                )
            }
            go(&*b.0, 9.0, i, -1.0, 0.0, 0.0)
        });
        b.0.fb().iter().for_each(|c| c.set(0));
        b.0.rng()
            .with(&mut Quiet(seed, 0), Some(&mut Quiet(seed, 0)), || {
                go(&*b.0, 0.0, i, -1.0, 0.0, 0.0)
            });
        b
    }
}
fn sky_wind(s: Sky) -> f64 {
    match s {
        Sky::Windy => 28.0,
        Sky::Storm => 30.0,
        Sky::Fog => 3.0,
        _ => 10.0,
    }
}
/// `true` while a world is being built in the background.
pub fn building() -> bool {
    BUILDING.load(Ordering::Acquire)
}
fn load(w: &[Cell<u8>], cv: &Canvas) {
    for (d, s) in w.iter().zip(&cv.fb) {
        d.set(*s)
    }
}
fn store(w: &[Cell<u8>], cv: &mut Canvas) {
    for (s, d) in w.iter().zip(&mut cv.fb) {
        *d = s.get()
    }
}

impl<T: Core> Default for Live<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: Core> Live<T> {
    pub fn new() -> Self {
        Live {
            w: Slot::Empty,
            sky: Sky::Clear,
            cap: 1.0,
        }
    }
    /// Built as in the background (tests).
    pub fn warmed(t: f64, dt: f64, o: &WorldOpts) -> Self {
        let mut s = Self::new();
        s.w = Slot::Ready(Built::warm(
            &Inp {
                t,
                dt,
                tod: o.tod,
                wx: o.sky.wx(),
                wind: o.wind,
                sky: o.sky,
                haze: o.haze,
                lights: o.lights,
            },
            7,
        ));
        s
    }
    fn ready(&mut self, i: impl FnOnce() -> Inp) -> bool {
        match &self.w {
            Slot::Ready(_) => return true,
            Slot::Empty if !ASYNC_INIT.load(Ordering::Relaxed) => {
                self.w = Slot::Ready(Built::make());
                return true;
            }
            Slot::Empty => {
                if BUILDING
                    .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
                {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let i = i();
                    std::thread::spawn(move || {
                        let _free = BuildSlot;
                        let _ = tx.send(Built::warm(
                            &i,
                            match SEED.load(Ordering::Relaxed) {
                                0 => std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map_or(7, |d| d.subsec_nanos()),
                                n => n,
                            },
                        ));
                    });
                    self.w = Slot::Building(rx);
                }
            }
            Slot::Building(rx) => match rx.try_recv() {
                Ok(b) => {
                    self.w = Slot::Ready(b);
                    return true;
                }
                Err(TryRecvError::Empty) => {}
                Err(_) => self.w = Slot::Failed,
            },
            Slot::Failed => {}
        }
        false
    }
    fn q(&self, q: &EvQ) -> Inp {
        Inp {
            t: q.t,
            dt: q.dt,
            tod: q.tod,
            wx: q.wx,
            wind: q.wind,
            sky: q.sky,
            haze: q.haze,
            lights: q.lights,
        }
    }
}
impl<T: Core> World for Live<T> {
    fn id(&self) -> &'static str {
        T::ID
    }
    fn all_skies(&self) -> bool {
        true
    }
    fn floor_cap(&self) -> f64 {
        self.cap
    }
    fn prepare(&mut self, t: f64, dt: f64, o: &WorldOpts) -> bool {
        // built in `draw` when not in the background; a failed build is not waited for
        !ASYNC_INIT.load(Ordering::Relaxed)
            || self.ready(|| Inp::new(t, dt, o))
            || matches!(self.w, Slot::Failed)
    }
    fn events(&self) -> &'static [EvDef] {
        T::events()
    }
    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        self.sky = o.sky;
        let i = || Inp::new(f.t, f.dt, o);
        if !self.ready(i) {
            // tables being built: a plain sky in the colours of the hour
            let (a, b) = match o.tod {
                Tod::Day => ([40, 70, 110], [90, 120, 140]),
                Tod::Dusk => ([30, 20, 60], [120, 60, 50]),
                Tod::Night => ([2, 4, 14], [8, 12, 28]),
            };
            for (n, p) in cv.fb.chunks_exact_mut(3).enumerate() {
                let y = (n / 128) as i32;
                for c in 0..3 {
                    p[c] = (a[c] + (b[c] - a[c]) * y / 63) as u8
                }
            }
            self.cap = 0.0;
            return;
        }
        let i = i();
        let Slot::Ready(Built(w)) = &self.w else {
            return;
        };
        load(w.fb(), cv);
        let (tt, p) = f.act.map_or((0.0, 0.0), |a| (a.tt, a.p));
        w.rng().with(&mut *f.ev, Some(&mut *f.amb), || {
            go(&**w, 0.0, &i, -1.0, tt, p)
        });
        store(w.fb(), cv);
        self.cap = w.wfloor();
    }
    fn ev_start(&mut self, a: &mut Act, q: &EvQ, ev: &mut dyn Rand) {
        let i = self.q(q);
        let k = T::events().iter().position(|d| d.id == a.id).unwrap_or(0) as f64;
        if !self.ready(|| self_q(&i)) {
            a.skip = true;
            return;
        }
        let Slot::Ready(Built(w)) = &self.w else {
            return;
        };
        w.rng().with(ev, None, || go(&**w, 1.0, &i, k, a.dur, 0.0));
        let (skip, dur) = w.started();
        a.skip = skip;
        a.dur = dur;
    }
    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, f: &mut Fx) {
        let i = self.q(q);
        let Slot::Ready(Built(w)) = &self.w else {
            return;
        };
        load(w.fb(), cv);
        w.rng().with(&mut *f.ev, Some(&mut *f.amb), || {
            go(&**w, 2.0, &i, -1.0, a.tt, a.p)
        });
        store(w.fb(), cv);
    }
    fn ev_end(&mut self, a: &Act) {
        let Slot::Ready(Built(w)) = &self.w else {
            return;
        };
        let i = Inp {
            t: a.t0 + a.tt,
            dt: 0.05,
            tod: Tod::Day,
            wx: Wx::Clear,
            wind: 7.0,
            sky: self.sky,
            haze: 0.1,
            lights: false,
        };
        w.rng()
            .with(&mut Quiet(7, 0), None, || go(&**w, 3.0, &i, -1.0, 0.0, 0.0));
    }
}
fn self_q(i: &Inp) -> Inp {
    Inp { ..*i }
}

/// JS `/pattern/.test(text)` for the small patterns the worlds use: `^ $ | ( ) [ ] . \d \w ? * +`.
pub fn re_test(p: &str, t: &str) -> bool {
    type K<'a> = &'a mut dyn FnMut(usize) -> bool;
    // end of the group or class that opens at `i`
    fn close(p: &[u8], i: usize) -> usize {
        let (mut d, mut j) = (0, i);
        loop {
            match p[j] {
                b'\\' => j += 1,
                b'(' => d += 1,
                b')' => {
                    d -= 1;
                    if d == 0 {
                        return j;
                    }
                }
                b']' if p[i] == b'[' => return j,
                _ => {}
            }
            j += 1
        }
    }
    fn alt(p: &[u8], t: &[u8], at: usize, k: K) -> bool {
        let (mut i, mut a) = (0, 0);
        while i < p.len() {
            match p[i] {
                b'(' | b'[' => i = close(p, i),
                b'\\' => i += 1,
                b'|' => {
                    if seq(&p[a..i], t, at, k) {
                        return true;
                    }
                    a = i + 1
                }
                _ => {}
            }
            i += 1
        }
        seq(&p[a..], t, at, k)
    }
    fn one(p: &[u8], c: u8) -> bool {
        match p[0] {
            b'.' => true,
            b'\\' => match p[1] {
                b'd' => c.is_ascii_digit(),
                b'w' => c.is_ascii_alphanumeric() || c == b'_',
                x => c == x,
            },
            b'[' => {
                let q = &p[1..p.len() - 1];
                let (neg, q) = if q[0] == b'^' {
                    (true, &q[1..])
                } else {
                    (false, q)
                };
                let (mut i, mut hit) = (0, false);
                while i < q.len() {
                    if i + 2 < q.len() && q[i + 1] == b'-' {
                        hit |= q[i] <= c && c <= q[i + 2];
                        i += 3
                    } else {
                        hit |= q[i] == c;
                        i += 1
                    }
                }
                hit != neg
            }
            x => c == x,
        }
    }
    fn seq(p: &[u8], t: &[u8], at: usize, k: K) -> bool {
        if p.is_empty() {
            return k(at);
        }
        if p[0] == b'^' {
            return at == 0 && seq(&p[1..], t, at, k);
        }
        if p[0] == b'$' {
            return at == t.len() && seq(&p[1..], t, at, k);
        }
        let e = match p[0] {
            b'(' | b'[' => close(p, 0) + 1,
            b'\\' => 2,
            _ => 1,
        };
        let atom = &p[..e];
        let (lo, hi, rest) = match p.get(e) {
            Some(b'?') => (0, 1, &p[e + 1..]),
            Some(b'*') => (0, 99, &p[e + 1..]),
            Some(b'+') => (1, 99, &p[e + 1..]),
            _ => (1, 1, &p[e..]),
        };
        fn rep(atom: &[u8], lo: i32, hi: i32, rest: &[u8], t: &[u8], at: usize, k: K) -> bool {
            if hi > 0 {
                let more = if atom[0] == b'(' {
                    alt(&atom[1..atom.len() - 1], t, at, &mut |q| {
                        rep(atom, lo - 1, hi - 1, rest, t, q, &mut *k)
                    })
                } else {
                    at < t.len()
                        && one(atom, t[at])
                        && rep(atom, lo - 1, hi - 1, rest, t, at + 1, &mut *k)
                };
                if more {
                    return true;
                }
            }
            lo <= 0 && seq(rest, t, at, k)
        }
        rep(atom, lo, hi, rest, t, at, k)
    }
    let (p, t) = (p.as_bytes(), t.as_bytes());
    (0..=t.len()).any(|i| alt(p, t, i, &mut |_| true))
}
