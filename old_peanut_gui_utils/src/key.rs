use std::any::TypeId;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// An untyped 128-bit identity: 16 bytes, `Copy`, cheap to hash and compare.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RawKey(u128);

impl fmt::Debug for RawKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:032x}", self.0)
    }
}

// Domain separators: names, explicit numbers, automatic numbers and types
// can never alias each other.
const NAME: u64 = 0x6e61_6d65_6e61_6d65;
const ITEM: u64 = 0x6974_656d_6974_656d;
const TYPE: u64 = 0x7479_7065_7479_7065;
const AUTO_CHILD: u64 = 0x6175_746f_6368_696c;
const AUTO_KEY: u64 = 0x6175_746f_6b65_7973;

const fn mix64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// FNV-1a over the bytes. Usable in const contexts.
const fn hash_str(s: &str) -> u64 {
    let bytes = s.as_bytes();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;

    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }

    hash
}

/// Folds one path element into a 128-bit parent value.
/// Not cryptographic: it only needs to make accidental collisions negligible.
const fn combine(parent: u128, domain: u64, part: u64) -> u128 {
    let lo = parent as u64;
    let hi = (parent >> 64) as u64;
    let p = mix64(part ^ domain);

    let a = mix64(lo ^ p).wrapping_add(hi.rotate_left(23));
    let b = mix64(hi ^ p.rotate_left(32) ^ 0x9e37_79b9_7f4a_7c15).wrapping_add(lo.rotate_left(41));

    ((b as u128) << 64) | (a as u128)
}

/// Mixes the type of `T` into an already-folded path.
fn tag<T: 'static>(folded: u128) -> Key<T> {
    let mut hasher = DefaultHasher::new();
    TypeId::of::<T>().hash(&mut hasher);

    Key {
        raw: RawKey(combine(folded, TYPE, hasher.finish())),
        _type: PhantomData,
    }
}

// ---------- parts: strings or numbers ----------

/// Anything that can name one step of a path: a `&str` or any integer.
pub trait Part {
    /// Folds this step into the parent value.
    fn fold(self, parent: u128) -> u128;
}

impl Part for &str {
    fn fold(self, parent: u128) -> u128 {
        combine(parent, NAME, hash_str(self))
    }
}

impl Part for &String {
    fn fold(self, parent: u128) -> u128 {
        self.as_str().fold(parent)
    }
}

impl Part for String {
    fn fold(self, parent: u128) -> u128 {
        self.as_str().fold(parent)
    }
}

macro_rules! numeric_parts {
    ($($int:ty),*) => {
        $(
            impl Part for $int {
                fn fold(self, parent: u128) -> u128 {
                    combine(parent, ITEM, self as u64)
                }
            }
        )*
    };
}

numeric_parts!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

// ---------- scope: an address ----------

/// A namespace. `Copy`, so it can travel in messages. Deriving a child
/// returns a new value, so there is nothing to push, pop or forget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scope(u128);

impl Scope {
    pub const fn root() -> Self {
        Scope(0x243f_6a88_85a3_08d3_1319_8a2e_0370_7344)
    }

    /// A child namespace named by a string or a number:
    /// `scope.child("settings")`, `scope.child(row.id)`.
    pub fn child(self, part: impl Part) -> Scope {
        Scope(part.fold(self.0))
    }

    /// A key for state of type `T`, named by a string or a number. The type
    /// is part of the identity, so the same name with two types gives two
    /// different keys.
    pub fn key<T: 'static>(self, part: impl Part) -> Key<T> {
        tag(part.fold(self.0))
    }

    /// A key identified by this scope and the state type alone.
    pub fn typed<T: 'static>(self) -> Key<T> {
        tag(self.0)
    }

    /// Starts handing out automatically numbered children and keys.
    pub fn cursor(self) -> Cursor {
        Cursor {
            scope: self,
            children: 0,
            keys: 0,
        }
    }
}

// ---------- cursor: an address plus counters ----------

/// A scope plus counters. Local to one `view` call: the counters start at
/// zero every time, so the same state always produces the same numbers.
pub struct Cursor {
    scope: Scope,
    children: u64,
    keys: u64,
}

impl Cursor {
    pub fn scope(&self) -> Scope {
        self.scope
    }

    /// Explicit child, same as on `Scope`.
    pub fn child(&self, part: impl Part) -> Scope {
        self.scope.child(part)
    }

    /// Explicit key, same as on `Scope`.
    pub fn key<T: 'static>(&self, part: impl Part) -> Key<T> {
        self.scope.key(part)
    }

    /// The next automatic folder: 0, then 1, then 2... in its own number
    /// space, so it never collides with `child(0)` or `child("name")`.
    pub fn next_child(&mut self) -> Scope {
        let n = self.children;
        self.children += 1;
        Scope(combine(self.scope.0, AUTO_CHILD, n))
    }

    /// The next automatic destination for state of type `T`.
    pub fn next_key<T: 'static>(&mut self) -> Key<T> {
        let n = self.keys;
        self.keys += 1;
        tag(combine(self.scope.0, AUTO_KEY, n))
    }
}

// ---------- typed keys ----------

/// A key that can only be used with state of type `T`.
pub struct Key<T> {
    raw: RawKey,
    _type: PhantomData<fn() -> T>,
}

impl<T> Key<T> {
    pub(crate) fn raw(self) -> RawKey {
        self.raw
    }
}

// Manual impls so `T` doesn't need to be Clone, Debug, etc.
impl<T> Clone for Key<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Key<T> {}

impl<T> PartialEq for Key<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl<T> Eq for Key<T> {}

impl<T> Hash for Key<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

impl<T> fmt::Debug for Key<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Key<{}>({:?})", std::any::type_name::<T>(), self.raw)
    }
}

// ---------- slots: state types that name their own key ----------

/// Implement this for a state type to get `MyState::key(scope)` without
/// writing the type twice.
pub trait Slot: Default + 'static {
    fn key(scope: Scope) -> Key<Self> {
        scope.typed::<Self>()
    }

    /// The next automatic key of this type from a cursor.
    fn next(cursor: &mut Cursor) -> Key<Self> {
        cursor.next_key::<Self>()
    }
}
