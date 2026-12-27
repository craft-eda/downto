//! Native operations: the subprograms of the bundled packages TEXTIO and
//! ENV (LRM 16.4, 16.5), whose bodies the bundled sources leave to the
//! implementation, the predefined file operations (LRM 5.5.2) and the
//! string conversions TO_STRING, TO_OSTRING and TO_HSTRING (LRM 5.2.6,
//! 5.3.2.4, 5.7).
//!
//! A native subprogram is bound to one declaration, as an intrinsic is: a
//! subprogram declared at the top of package TEXTIO or ENV of library STD
//! whose source is the bundled file, with the designator and profile of a
//! row of [`lookup`]. Files are read from the files the host supplied to
//! the session, never from the file system; what an evaluation writes is
//! recorded as effects ([`Effect`]) and never performed.
use super::direct::{Ev, parse_real};
use super::interp::Place;
use super::literal;
use super::ops::{Fault, code};
use super::store::{EFFECTS, Effect, FileState, Mode, latin1};
use super::subtype::Sub;
use super::value::{ArrayData, ArrayVal, Bounds, Dir, Value};
use super::{Stop, Why};
use crate::db::{Db, Origin};
use crate::hir::ExprId;
use crate::index::UnitKind;
use crate::ir::{Actual, ImplicitCall};
use crate::resolve::{Arena, DeclKey};
use crate::ty::{self, Lang, Ty, TypeKind};
use std::sync::Arc;

type R<T> = Result<T, Stop>;

/// The file object OUTPUT of TEXTIO, by [`Value::File`] index: open in
/// WRITE_MODE on the external file STD_OUTPUT (LRM 16.4).
const OUTPUT: u32 = u32::MAX;
/// The external name of OUTPUT.
const STD_OUTPUT: &str = "STD_OUTPUT";

/// The type of the VALUE parameter of a READ or WRITE of TEXTIO.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Text {
    Bit,
    BitVector,
    Boolean,
    Character,
    Integer,
    Real,
    String,
    Time,
}

/// A native subprogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Native {
    Readline,
    Writeline,
    Tee,
    /// READ, with a GOOD parameter or without.
    Read(Text, bool),
    Sread,
    /// OREAD (3 bits a digit) or HREAD (4), with GOOD or without.
    Digits(u32, bool),
    Write(Text),
    WriteFormat,
    /// OWRITE (3) or HWRITE (4).
    WriteDigits(u32),
    Justify,
    ResolutionLimit,
    /// STOP or FINISH: they end the simulation (LRM 16.5).
    Halt,
}

impl Native {
    /// The parameters every call of the operation has.
    fn arity(self) -> usize {
        match self {
            Self::ResolutionLimit | Self::Halt | Self::WriteFormat => 0,
            Self::Readline | Self::Writeline | Self::Tee => 2,
            Self::Justify | Self::Sread => 3,
            Self::Read(_, good) | Self::Digits(_, good) => 2 + usize::from(good),
            Self::Write(_) | Self::WriteDigits(_) => 4,
        }
    }
}

/// The package of library STD that declares `key` at its top, if `key` is
/// a declaration of the bundled source.
fn std_package(db: &dyn Db, key: &DeclKey) -> Option<Arc<str>> {
    if key.instance.is_some() || !key.region.is_empty() {
        return None;
    }
    let Arena::Unit(unit) = key.arena else {
        return None;
    };
    if !matches!(unit.file.origin(db), Origin::Bundled(_)) {
        return None;
    }
    let id = crate::resolve::unit_id(db, unit)?;
    if id.kind != UnitKind::Package || id.library.as_str() != "std" {
        return None;
    }
    Some(id.primary.as_str().into())
}

fn text_kind(mark: &str) -> Option<Text> {
    Some(match mark {
        "bit" => Text::Bit,
        "bit_vector" => Text::BitVector,
        "boolean" => Text::Boolean,
        "character" => Text::Character,
        "integer" => Text::Integer,
        "real" => Text::Real,
        "string" => Text::String,
        "time" => Text::Time,
        _ => return None,
    })
}

/// The native subprogram the declaration `key` denotes, if it has one.
pub(super) fn lookup(db: &dyn Db, key: &DeclKey) -> Option<Native> {
    let package = std_package(db, key)?;
    let profile = key.which.profile.as_ref();
    let name = key.name.as_str();
    if &*package == "env" {
        return match (name, profile) {
            ("resolution_limit", "function()delay_length") => Some(Native::ResolutionLimit),
            ("stop" | "finish", "procedure()" | "procedure(integer)") => Some(Native::Halt),
            _ => None,
        };
    }
    if &*package != "textio" {
        return None;
    }
    if name == "justify" {
        return (profile == "function(string,side,width)string").then_some(Native::Justify);
    }
    let params: Vec<&str> = profile
        .strip_prefix("procedure(")?
        .strip_suffix(')')?
        .split(',')
        .collect();
    match (name, params.as_slice()) {
        ("readline", ["text", "line"]) => Some(Native::Readline),
        ("writeline", ["text", "line"]) => Some(Native::Writeline),
        ("tee", ["text", "line"]) => Some(Native::Tee),
        ("read", ["line", v]) => Some(Native::Read(text_kind(v)?, false)),
        ("read", ["line", v, "boolean"]) => Some(Native::Read(text_kind(v)?, true)),
        ("sread", ["line", "string", "natural"]) => Some(Native::Sread),
        ("oread", ["line", "bit_vector"]) => Some(Native::Digits(3, false)),
        ("oread", ["line", "bit_vector", "boolean"]) => Some(Native::Digits(3, true)),
        ("hread", ["line", "bit_vector"]) => Some(Native::Digits(4, false)),
        ("hread", ["line", "bit_vector", "boolean"]) => Some(Native::Digits(4, true)),
        ("write", ["line", "real", "string"]) => Some(Native::WriteFormat),
        ("write", ["line", v, "side", "width", ..]) => Some(Native::Write(text_kind(v)?)),
        ("owrite", ["line", "bit_vector", "side", "width"]) => Some(Native::WriteDigits(3)),
        ("hwrite", ["line", "bit_vector", "side", "width"]) => Some(Native::WriteDigits(4)),
        _ => None,
    }
}

/// Whether `key` is the file object `name` (INPUT or OUTPUT) of TEXTIO.
fn textio_file(db: &dyn Db, key: &DeclKey, name: &str) -> bool {
    key.name.as_str() == name && std_package(db, key).is_some_and(|p| &*p == "textio")
}

/// One actual of a native call: its value, and for a variable parameter
/// of mode out or inout the place it names.
pub(super) struct Arg {
    at: ExprId,
    value: Value,
    place: Option<Place>,
}

/// The index range of a value of a one-dimensional array type.
fn first_dim(a: &ArrayVal) -> Result<Bounds, Stop> {
    a.dims.first().copied().ok_or(Stop::NotStatic(Why::Typing))
}

/// Whitespace for READ: SPACE, NBSP and HT (LRM 16.4).
fn blank(c: u8) -> bool {
    matches!(c, b' ' | 0xa0 | b'\t')
}

fn skip_blanks(s: &[u8]) -> usize {
    s.iter().take_while(|c| blank(**c)).count()
}

/// The length of the longest prefix of `s` that can begin an abstract
/// literal, optionally signed (LRM 15.5): where READ stops composing the
/// string representation of a number (LRM 16.4).
fn literal_prefix(s: &[u8], point: bool) -> usize {
    #[derive(Clone, Copy, PartialEq)]
    enum St {
        Start,
        Sign,
        Int,
        IntUnder,
        Point,
        Frac,
        FracUnder,
        Hash,
        Based,
        BasedUnder,
        BasedPoint,
        BasedFrac,
        BasedFracUnder,
        Close,
        E,
        ESign,
        Exp,
        ExpUnder,
    }
    let digit = |c: u8| c.is_ascii_digit();
    let ext = |c: u8| c.is_ascii_hexdigit();
    let mut st = St::Start;
    let mut n = 0;
    for &c in s {
        let next = match (st, c) {
            (St::Start, b'+' | b'-') => St::Sign,
            (St::Start | St::Sign | St::Int | St::IntUnder, c) if digit(c) => St::Int,
            (St::Int, b'_') => St::IntUnder,
            (St::Int, b'.') if point => St::Point,
            (St::Int, b'#') => St::Hash,
            (St::Point | St::Frac | St::FracUnder, c) if digit(c) => St::Frac,
            (St::Frac, b'_') => St::FracUnder,
            (St::Hash | St::Based | St::BasedUnder, c) if ext(c) => St::Based,
            (St::Based, b'_') => St::BasedUnder,
            (St::Based, b'.') if point => St::BasedPoint,
            (St::Based | St::BasedFrac, b'#') => St::Close,
            (St::BasedPoint | St::BasedFrac | St::BasedFracUnder, c) if ext(c) => St::BasedFrac,
            (St::BasedFrac, b'_') => St::BasedFracUnder,
            (St::Int | St::Frac | St::Close, b'e' | b'E') => St::E,
            (St::E, b'+' | b'-') => St::ESign,
            (St::E | St::ESign | St::Exp | St::ExpUnder, c) if digit(c) => St::Exp,
            (St::Exp, b'_') => St::ExpUnder,
            _ => break,
        };
        st = next;
        n += 1;
    }
    n
}

/// The length of the identifier at the start of `s`, letters, digits and
/// underlines (LRM 15.4.2).
fn identifier_prefix(s: &[u8]) -> usize {
    if !s.first().is_some_and(u8::is_ascii_alphabetic) {
        return 0;
    }
    s.iter()
        .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
        .count()
}

/// The digits a READ of BIT_VECTOR, OREAD or HREAD takes from `s`: up to
/// `want` digits of radix `bits`, an underline removed where it follows a
/// digit and no other underline (LRM 16.4). Returns the digit values and
/// the characters removed.
fn digits_prefix(s: &[u8], bits: u32, want: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut n = 0;
    let mut after_digit = false;
    for &c in s {
        if out.len() == want {
            break;
        }
        if c == b'_' && after_digit {
            after_digit = false;
            n += 1;
            continue;
        }
        let d = match (c as char).to_digit(1 << bits) {
            Some(d) => d as u8,
            None => break,
        };
        out.push(d);
        after_digit = true;
        n += 1;
    }
    (out, n)
}

/// A REAL value in the standard form of TO_STRING: a normalized mantissa
/// with a point and the shortest digits that read back as the same value,
/// and an exponent with its sign (LRM 5.7). None for a value that is not
/// finite.
pub(super) fn real_standard(x: f64) -> Option<String> {
    if !x.is_finite() {
        return None;
    }
    let x = if x == 0.0 { 0.0 } else { x };
    let s = format!("{x:e}");
    let (m, e) = s.split_once('e')?;
    let m = if m.contains('.') {
        m.to_owned()
    } else {
        format!("{m}.0")
    };
    let e = if e.starts_with('-') {
        e.to_owned()
    } else {
        format!("+{e}")
    };
    Some(format!("{m}e{e}"))
}

/// Digits after the point that hold the whole decimal expansion of every
/// finite binary64 value: the last nonzero one of 2**-1074 is its 1,074th.
const EXACT: usize = 1074;

/// A REAL value with `digits` digits after the point and no exponent (LRM
/// 5.2.6, 16.4).
pub(super) fn real_fixed(x: f64, digits: usize) -> Option<String> {
    if !x.is_finite() {
        return None;
    }
    #[cfg(test)]
    LONGEST.with(|c| c.set(c.get().max(digits)));
    // The decimal expansion of a finite binary64 value ends within
    // [`EXACT`] digits after the point, so formatting to that many digits
    // is exact, and every further digit is 0. Formatting itself takes at
    // most 65,535 digits.
    let p = digits.min(EXACT);
    let mut s = format!("{x:.p$}");
    s.extend(std::iter::repeat_n('0', digits - p));
    // LRM 5.7 does not settle the sign of a negative value that rounds to
    // zero; it is written with none.
    Some(match s.strip_prefix('-') {
        Some(t) if t.bytes().all(|c| c == b'0' || c == b'.') => t.to_owned(),
        _ => s,
    })
}

/// `v` / `unit` as an integer literal, or as a decimal literal with a
/// point when the quotient is not an integer, without insignificant
/// zeros; None when the quotient has no finite decimal expansion.
fn quotient_text(v: i64, unit: i64) -> Option<String> {
    let neg = v < 0;
    let a = i128::from(v).unsigned_abs();
    let u = i128::from(unit).unsigned_abs();
    if u == 0 {
        return None;
    }
    let mut s = String::new();
    if neg {
        s.push('-');
    }
    s.push_str(&(a / u).to_string());
    let mut r = a % u;
    if r != 0 {
        // A finite expansion exists when the reduced denominator has no
        // prime factor but 2 and 5; it then has at most 128 digits.
        let mut d = u / gcd(r, u);
        while d.is_multiple_of(2) {
            d /= 2;
        }
        while d.is_multiple_of(5) {
            d /= 5;
        }
        if d != 1 {
            return None;
        }
        s.push('.');
        while r != 0 {
            r *= 10;
            s.push(char::from(b'0' + (r / u) as u8));
            r %= u;
        }
    }
    Some(s)
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
thread_local! {
    /// The longest text padding or a fixed-point REAL has formed on this
    /// thread, in characters: what a test bounds.
    pub(crate) static LONGEST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What a READ may look at, from the front of its line.
#[derive(Clone, Copy)]
enum Window {
    /// At most this many characters.
    Chars(usize),
    /// This many runs of whitespace each followed by a run of other
    /// characters.
    Tokens(usize),
    /// Whitespace, then at most this many other characters.
    Word(usize),
}

/// Consumed characters at the front of a line are removed once there are
/// at least this many and at least as many as remain.
const SETTLE: usize = 64;

/// The length of `len` characters in a field of `field` characters (LRM
/// 16.4): what padding them allocates, charged before it is done.
fn padded(len: usize, field: i64) -> u64 {
    (len as u64).max(u64::try_from(field).unwrap_or(0))
}

/// `text` in a field of `field` characters, padded with spaces on the left
/// when `right`, else on the right (LRM 16.4, JUSTIFY). The caller has
/// charged [`padded`] first.
fn justify(text: &mut Vec<u8>, right: bool, field: i64) {
    let pad = usize::try_from(field)
        .unwrap_or(0)
        .saturating_sub(text.len());
    #[cfg(test)]
    LONGEST.with(|c| c.set(c.get().max(text.len() + pad)));
    if pad == 0 {
        return;
    }
    if right {
        text.splice(0..0, std::iter::repeat_n(b' ', pad));
    } else {
        text.extend(std::iter::repeat_n(b' ', pad));
    }
}

/// The octal or hexadecimal digits of a BIT_VECTOR, '0' elements added on
/// the left to a multiple of `bits` (LRM 5.3.2.4).
fn radix_digits(bits: &[u8], radix_bits: usize) -> Vec<u8> {
    let pad = (radix_bits - bits.len() % radix_bits) % radix_bits;
    let all: Vec<u8> = std::iter::repeat_n(0, pad)
        .chain(bits.iter().copied())
        .collect();
    all.chunks(radix_bits)
        .map(|c| {
            let d = c.iter().fold(0u32, |v, b| v * 2 + u32::from(*b));
            char::from_digit(d, 16).map_or(b'?', |c| c.to_ascii_uppercase() as u8)
        })
        .collect()
}

impl Ev<'_> {
    fn native_of(&mut self, key: &DeclKey) -> Option<Native> {
        if let Some(n) = self.run.natives.get(key) {
            return *n;
        }
        let n = lookup(self.db, key);
        self.run.natives.insert(key.clone(), n);
        n
    }

    /// A call of `key` at `e` answered by a native subprogram: Some with the
    /// result of a function, or None for a procedure; None when `key` has
    /// no native implementation.
    pub(super) fn native_site(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        actuals: &[Actual],
    ) -> R<Option<Option<Value>>> {
        let Some(n) = self.native_of(key) else {
            return Ok(None);
        };
        let files: &[usize] = match n {
            Native::Readline | Native::Writeline | Native::Tee => &[0],
            _ => &[],
        };
        let mut args = Vec::with_capacity(actuals.len());
        for (i, a) in actuals.iter().enumerate() {
            args.push(self.arg(e, Some(key), i, *a, files.contains(&i))?);
        }
        self.native(e, n, &args).map(Some)
    }

    /// The actual `i` of a call at `e`.
    fn arg(&mut self, e: ExprId, key: Option<&DeclKey>, i: usize, a: Actual, file: bool) -> R<Arg> {
        Ok(match a {
            Actual::Value(x) if file => Arg {
                at: x,
                value: self.file_actual(x)?,
                place: None,
            },
            Actual::Value(x) => Arg {
                at: x,
                value: self.expr_in(x, None)?,
                place: None,
            },
            Actual::Place(x) => {
                let p = self.place(x)?;
                Arg {
                    at: x,
                    value: self.read_known(&p)?,
                    place: Some(p),
                }
            }
            Actual::Default => {
                let value = match key {
                    Some(k) => match self.default_of(k, k.arena, i)? {
                        Some((arena, d)) => self.within(arena, |ev| ev.expr_in(d, None))?,
                        None => return Err(Stop::NotStatic(Why::Typing)),
                    },
                    // The OPEN_KIND of FILE_OPEN defaults to READ_MODE.
                    None => Value::Int(0),
                };
                Arg {
                    at: e,
                    value,
                    place: None,
                }
            }
        })
    }

    /// The file object a file actual denotes: OUTPUT of TEXTIO, or a file
    /// object of the evaluation. INPUT and file objects declared outside
    /// the call are left to elaboration.
    pub(super) fn file_actual(&mut self, x: ExprId) -> R<Value> {
        if let Some(k) = self.decl_of(x) {
            if textio_file(self.db, &k, "output") {
                return Ok(Value::File(OUTPUT));
            }
            if textio_file(self.db, &k, "input") {
                return Err(Stop::NotStatic(Why::File));
            }
        }
        match self.expr_in(x, None) {
            Ok(v @ Value::File(_)) => Ok(v),
            Ok(_) => Err(Stop::NotStatic(Why::Typing)),
            Err(Stop::NotStatic(Why::Object)) => Err(Stop::NotStatic(Why::File)),
            Err(s) => Err(s),
        }
    }

    /// Write `v` to the actual of a variable parameter.
    fn put(&mut self, a: &Arg, v: Value) -> R<()> {
        let Some(p) = &a.place else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let v = self.conform(a.at, v, &p.sub)?;
        self.count(a.at, super::direct::elements(&v))?;
        self.write(p, v);
        Ok(())
    }

    fn native(&mut self, e: ExprId, n: Native, args: &[Arg]) -> R<Option<Value>> {
        // The profile [`lookup`] matched fixes the parameters; every
        // actual indexed below exists.
        if args.len() < n.arity() {
            return Err(Stop::NotStatic(Why::Typing));
        }
        match n {
            Native::Justify => {
                let mut text = self.chars(&args[0].value)?;
                let right = args[1].value.int() == Some(0);
                let field = args[2].value.int().unwrap_or(0);
                // The result is charged before it is padded.
                let n = padded(text.len(), field);
                self.charge(e, n)?;
                self.allocate(e, u128::from(n))?;
                justify(&mut text, right, field);
                Ok(Some(self.string_made(&text)?))
            }
            // The resolution limit is the primary unit of TIME (LRM 5.2.4.2,
            // 16.3).
            Native::ResolutionLimit => Ok(Some(Value::Int(1))),
            Native::Halt => Err(Stop::NotStatic(Why::Call)),
            Native::Readline => self.readline(e, args).map(|()| None),
            Native::Writeline | Native::Tee => {
                self.writeline(e, args, n == Native::Tee).map(|()| None)
            }
            Native::Write(t) => {
                let text = self.write_text(e, t, args)?;
                self.write_field(e, args, text).map(|()| None)
            }
            Native::WriteDigits(bits) => {
                let v = self.bits(&args[1].value)?;
                let text = radix_digits(&v, bits as usize);
                self.write_field(e, args, text).map(|()| None)
            }
            // The FORMAT of TO_STRING is not evaluated in this slice.
            Native::WriteFormat => Err(Stop::NotStatic(Why::Unsupported)),
            Native::Read(t, good) => self.read_text(e, t, good, args).map(|()| None),
            Native::Sread => self.sread(e, args).map(|()| None),
            Native::Digits(bits, good) => self.read_digits(e, bits, good, args).map(|()| None),
        }
    }

    // ---------------------------------------------------------------
    // Strings and lines

    /// The characters of a STRING value, by position.
    fn chars(&mut self, v: &Value) -> R<Vec<u8>> {
        let a = v.array().ok_or(Stop::NotStatic(Why::Typing))?;
        a.data
            .iter()
            .map(|x| x.int().and_then(|c| u8::try_from(c).ok()))
            .collect::<Option<Vec<u8>>>()
            .ok_or(Stop::NotStatic(Why::Typing))
    }

    /// The elements of a BIT_VECTOR value, 0 or 1.
    fn bits(&mut self, v: &Value) -> R<Vec<u8>> {
        self.chars(v)
    }

    /// The subtype STRING.
    fn string_sub(&mut self) -> R<Arc<super::subtype::ArraySub>> {
        let k = self
            .lang
            .key(Lang::String)
            .cloned()
            .ok_or(Stop::NotStatic(Why::Typing))?;
        match &self.info(&Ty::Decl(k))?.first {
            Some(Sub::Array(a)) => Ok(a.clone()),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }

    /// A STRING value with index range 1 to the length of `text`, counted
    /// against the limit on array elements.
    fn string_value(&mut self, at: ExprId, text: &[u8]) -> R<Value> {
        self.allocate(at, text.len() as u128)?;
        self.string_made(text)
    }

    /// A STRING value of `text`, already counted.
    fn string_made(&mut self, text: &[u8]) -> R<Value> {
        let a = self.string_sub()?;
        let data = ArrayData::pack(
            a.element.packing(),
            text.iter().map(|c| Value::Int(i64::from(*c))),
        );
        Ok(Value::array1(
            Bounds::new(1, Dir::To, text.len() as i64),
            data,
        ))
    }

    /// The characters of the line an access value of type LINE designates;
    /// none for null.
    fn line(&mut self, at: ExprId, v: &Value) -> R<Vec<u8>> {
        match v {
            Value::Access(None) => Ok(Vec::new()),
            _ => {
                let (s, _) = self.designated(at, v)?;
                self.chars(&s)
            }
        }
    }

    /// WRITE of `text` to the line of `args[0]` in the field JUSTIFIED and
    /// FIELD give (LRM 16.4): the padded text is charged and held before
    /// it is padded.
    fn write_field(&mut self, e: ExprId, args: &[Arg], mut text: Vec<u8>) -> R<()> {
        let right = args[2].value.int() == Some(0);
        let field = args[3].value.int().unwrap_or(0);
        let n = padded(text.len(), field);
        self.charge(e, n)?;
        self.hold(e, n)?;
        justify(&mut text, right, field);
        self.append_held(e, &args[0], &text)
    }

    /// Append `text`, already charged and held, to the line the variable
    /// `l` designates (LRM 16.4). The line grows in place, so appending one
    /// character at a time takes time linear in the length of the line; a
    /// null line becomes a new one. Either way the line has index range 1
    /// to its length.
    fn append_held(&mut self, at: ExprId, l: &Arg, text: &[u8]) -> R<()> {
        if let Value::Access(Some(p)) = l.value {
            self.run.store.heap.settle(p);
            let a = self.string_sub()?;
            let Some(obj) = self
                .run
                .store
                .heap
                .get_mut(Some(p))
                .ok()
                .filter(|o| matches!(o.value, Value::Array(_)))
            else {
                let b = match self.run.store.heap.get(Some(p)) {
                    Err(b) => b,
                    Ok(_) => return Err(Stop::NotStatic(Why::Typing)),
                };
                return self.bad_access(l.at, b);
            };
            let Value::Array(arr) = &mut obj.value else {
                return Err(Stop::NotStatic(Why::Typing));
            };
            let arr = Arc::make_mut(arr);
            for c in text {
                arr.data.push(Value::Int(i64::from(*c)));
            }
            let n = arr.data.len();
            arr.dims = vec![Bounds::new(1, Dir::To, n as i64)];
            obj.sub = Sub::constrained(&a, arr.dims.clone());
            self.run.store.heap.resize(p, n as u64);
            return Ok(());
        }
        let v = self.string_value(at, text)?;
        let a = self.string_sub()?;
        let sub = Sub::constrained(&a, vec![Bounds::new(1, Dir::To, text.len() as i64)]);
        let p = self.run.store.heap.alloc(v, sub);
        self.put(l, Value::Access(Some(p)))
    }

    /// The front of the line `l` designates that a READ may look at, as
    /// [`Window`] selects it: one character past what the READ can
    /// consume, so a READ takes the same characters from the window as
    /// from the whole line. The window is charged, so a READ costs what it
    /// looks at, not the length of the line.
    fn window(&mut self, at: ExprId, l: &Arg, w: Window) -> R<Vec<u8>> {
        let p = match l.value {
            Value::Access(None) => {
                self.charge(at, 1)?;
                return Ok(Vec::new());
            }
            Value::Access(Some(p)) => p,
            _ => return Err(Stop::NotStatic(Why::Typing)),
        };
        let obj = match self.run.store.heap.get(Some(p)) {
            Ok(o) => o,
            Err(b) => return self.bad_access(l.at, b),
        };
        let Value::Array(a) = &obj.value else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let data = &a.data;
        let at_ = |i: usize| -> u8 {
            match data.bytes() {
                Some(b) => b.get(i).copied().unwrap_or(0),
                None => data
                    .get(i)
                    .int()
                    .and_then(|c| u8::try_from(c).ok())
                    .unwrap_or(0),
            }
        };
        let (from, end) = (obj.front, data.len());
        let mut i = from;
        match w {
            Window::Chars(n) => i = i.saturating_add(n).min(end),
            Window::Tokens(k) => {
                for _ in 0..k {
                    while i < end && blank(at_(i)) {
                        i += 1;
                    }
                    while i < end && !blank(at_(i)) {
                        i += 1;
                    }
                }
            }
            Window::Word(n) => {
                while i < end && blank(at_(i)) {
                    i += 1;
                }
                let stop = i.saturating_add(n).min(end);
                while i < stop && !blank(at_(i)) {
                    i += 1;
                }
            }
        }
        let to = (i + 1).min(end);
        let text: Vec<u8> = (from..to).map(at_).collect();
        self.charge(at, text.len() as u64 + 1)?;
        Ok(text)
    }

    /// Remove the first `n` characters of the line `l` designates, which a
    /// READ has consumed. The characters are only marked consumed, and
    /// removed once they are at least as many as those left, so reading a
    /// line from the front takes time linear in its length.
    fn consume(&mut self, l: &Arg, n: usize) -> R<()> {
        if n == 0 {
            return Ok(());
        }
        let Value::Access(Some(p)) = l.value else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let a = self.string_sub()?;
        let heap = &mut self.run.store.heap;
        let Ok(obj) = heap.get_mut(Some(p)) else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let Value::Array(arr) = &obj.value else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let total = arr.data.len();
        obj.front = (obj.front + n).min(total);
        let left = total - obj.front;
        obj.sub = Sub::constrained(&a, vec![Bounds::new(1, Dir::To, left as i64)]);
        let settle = obj.front >= SETTLE && obj.front >= left;
        heap.resize(p, left as u64);
        if settle {
            heap.settle(p);
        }
        Ok(())
    }

    /// Make the line the variable `l` designates `text`, in place when the
    /// line exists. The caller has charged and counted `text`.
    fn set_line(&mut self, at: ExprId, l: &Arg, text: &[u8]) -> R<()> {
        let v = self.string_made(text)?;
        let a = self.string_sub()?;
        let sub = Sub::constrained(&a, vec![Bounds::new(1, Dir::To, text.len() as i64)]);
        match l.value {
            Value::Access(Some(p)) if self.run.store.heap.get(Some(p)).is_ok() => {
                let old = self.run.store.heap.size(p);
                self.hold(at, (text.len() as u64).saturating_sub(old))?;
                self.run.store.heap.replace(p, v, sub);
                Ok(())
            }
            _ => {
                self.hold(at, text.len() as u64)?;
                let p = self.run.store.heap.alloc(v, sub);
                self.put(l, Value::Access(Some(p)))
            }
        }
    }

    // ---------------------------------------------------------------
    // WRITE (LRM 16.4)

    fn write_text(&mut self, e: ExprId, t: Text, args: &[Arg]) -> R<Vec<u8>> {
        let v = &args[1].value;
        Ok(match t {
            Text::Bit => vec![if v.int() == Some(1) { b'1' } else { b'0' }],
            Text::Boolean => {
                if v.int() == Some(1) {
                    b"true".to_vec()
                } else {
                    b"false".to_vec()
                }
            }
            Text::Character => vec![
                v.int()
                    .and_then(|c| u8::try_from(c).ok())
                    .ok_or(Stop::NotStatic(Why::Typing))?,
            ],
            Text::Integer => v.int().unwrap_or(0).to_string().into_bytes(),
            Text::String => self.chars(v)?,
            Text::BitVector => self
                .bits(v)?
                .into_iter()
                .map(|b| if b == 1 { b'1' } else { b'0' })
                .collect(),
            Text::Real => {
                let x = v.real().ok_or(Stop::NotStatic(Why::Typing))?.get();
                let digits = args.get(4).and_then(|a| a.value.int()).unwrap_or(0);
                self.real_text(e, x, digits)?.into_bytes()
            }
            Text::Time => {
                let unit = args
                    .get(4)
                    .and_then(|a| a.value.int())
                    .ok_or(Stop::NotStatic(Why::Typing))?;
                let at = args.get(4).map_or(e, |a| a.at);
                self.time_text(at, v.int().unwrap_or(0), unit)?.into_bytes()
            }
        })
    }

    /// A REAL value in standard form when `digits` is 0, else with that
    /// many digits after the point (LRM 5.2.6, 5.7, 16.4).
    fn real_text(&mut self, at: ExprId, x: f64, digits: i64) -> R<String> {
        let text = if digits <= 0 {
            real_standard(x)
        } else {
            // The digits are charged before they are formed.
            self.allocate(at, digits as u128)?;
            real_fixed(
                x,
                usize::try_from(digits).map_err(|_| Stop::NotStatic(Why::Unsupported))?,
            )
        };
        text.ok_or(Stop::NotStatic(Why::Unsupported))
    }

    /// A TIME value as a multiple of `unit`, then a space and the unit's
    /// name in lowercase (LRM 5.2.6, 16.4). It is an error if
    /// `unit` is no unit of TIME.
    fn time_text(&mut self, at: ExprId, v: i64, unit: i64) -> R<String> {
        let tk = self
            .lang
            .key(Lang::Time)
            .cloned()
            .ok_or(Stop::NotStatic(Why::Typing))?;
        let time = Ty::Decl(tk);
        let units = match ty::type_def(self.db, self.project, &time).map(|d| d.kind) {
            Some(TypeKind::Physical { units }) => units,
            _ => return Err(Stop::NotStatic(Why::Typing)),
        };
        let mut name = None;
        for u in units.iter() {
            let Some(k) = self.unit_key(&time, u) else {
                continue;
            };
            if let super::DeclVal::Unit(Ok(p)) = self.decl_val(&k)
                && p == unit
            {
                name = Some(u.as_str().to_ascii_lowercase());
                break;
            }
        }
        let Some(name) = name else {
            let shown = self.show(&Value::Int(unit), &time)?;
            return self.fail(
                at,
                Fault::new(
                    code::UNIT,
                    format!("UNIT {shown} is not one of the units of TIME"),
                ),
            );
        };
        let q = quotient_text(v, unit).ok_or(Stop::NotStatic(Why::Unsupported))?;
        Ok(format!("{q} {name}"))
    }

    // ---------------------------------------------------------------
    // READ (LRM 16.4)

    /// Report a READ, SREAD, OREAD or HREAD without a GOOD parameter that did
    /// not succeed.
    fn read_failed<T>(&mut self, at: ExprId, what: &str) -> R<T> {
        self.fail(
            at,
            Fault::new(code::TEXT_READ, format!("cannot read {what} from the line")),
        )
    }

    /// The outcome of a READ: on success the value and the characters
    /// removed from the line; on failure the line and the VALUE actual are
    /// left as they were, GOOD is FALSE, and without GOOD it is an error.
    fn finish_read(
        &mut self,
        e: ExprId,
        args: &[Arg],
        good: bool,
        got: Option<(Value, usize)>,
        what: &str,
    ) -> R<()> {
        match got {
            Some((v, n)) => {
                self.put(&args[1], v)?;
                self.consume(&args[0], n)?;
                if good {
                    self.put(&args[2], Value::boolean(true))?;
                }
                Ok(())
            }
            None if good => self.put(&args[2], Value::boolean(false)),
            None => self.read_failed(e, what),
        }
    }

    fn read_text(&mut self, e: ExprId, t: Text, good: bool, args: &[Arg]) -> R<()> {
        let window = match t {
            Text::Character => Window::Chars(1),
            Text::String => Window::Chars(args[1].value.array().map_or(0, ArrayVal::len)),
            Text::Time => Window::Tokens(2),
            _ => Window::Tokens(1),
        };
        let line = self.window(e, &args[0], window)?;
        let lead = match t {
            Text::Character | Text::String => 0,
            _ => skip_blanks(&line),
        };
        let s = &line[lead..];
        let got = match t {
            Text::Character => s.first().map(|c| (Value::Int(i64::from(*c)), 1)),
            Text::String => {
                let len = args[1].value.array().map_or(0, ArrayVal::len);
                match (s.len() >= len, args[1].value.array()) {
                    (true, Some(a)) => {
                        let data = ArrayData::pack(
                            a.data.packing(),
                            s[..len].iter().map(|c| Value::Int(i64::from(*c))),
                        );
                        Some((Value::array1(first_dim(a)?, data), len))
                    }
                    _ => None,
                }
            }
            Text::Bit => match s.first() {
                Some(b'0') => Some((Value::Int(0), 1)),
                Some(b'1') => Some((Value::Int(1), 1)),
                _ => None,
            },
            Text::BitVector => {
                let Some(a) = args[1].value.array() else {
                    return Err(Stop::NotStatic(Why::Typing));
                };
                let d0 = first_dim(a)?;
                let (digits, n) = digits_prefix(s, 1, a.len());
                (digits.len() == a.len()).then(|| {
                    let data = ArrayData::pack(
                        a.data.packing(),
                        digits.into_iter().map(|d| Value::Int(i64::from(d))),
                    );
                    (Value::array1(d0, data), n)
                })
            }
            Text::Boolean => {
                let n = identifier_prefix(s);
                match s[..n].to_ascii_lowercase().as_slice() {
                    b"true" => Some((Value::Int(1), n)),
                    b"false" => Some((Value::Int(0), n)),
                    _ => None,
                }
            }
            Text::Integer => {
                let n = literal_prefix(s, false);
                let text = String::from_utf8_lossy(&s[..n]).into_owned();
                literal::integer_value(&text)
                    .filter(|v| i32::try_from(*v).is_ok())
                    .map(|v| (Value::Int(v), n))
            }
            Text::Real => {
                let n = literal_prefix(s, true);
                let text = String::from_utf8_lossy(&s[..n]).into_owned();
                // A based real literal is a string representation this
                // slice does not read.
                if text.contains('#') {
                    return Err(Stop::NotStatic(Why::Unsupported));
                }
                parse_real(&text).map(|x| (Value::Real(super::value::Real::new(x)), n))
            }
            Text::Time => self.read_time(s)?,
        };
        let what = match t {
            Text::Bit => "a BIT",
            Text::BitVector => "a BIT_VECTOR",
            Text::Boolean => "a BOOLEAN",
            Text::Character => "a CHARACTER",
            Text::Integer => "an INTEGER",
            Text::Real => "a REAL",
            Text::String => "a STRING",
            Text::Time => "a TIME",
        };
        let got = got.map(|(v, n)| (v, lead + n));
        self.finish_read(e, args, good, got, what)
    }

    /// A physical literal of TIME at the start of `s`: an optional abstract
    /// literal, whitespace, and the name of a unit of TIME.
    fn read_time(&mut self, s: &[u8]) -> R<Option<(Value, usize)>> {
        let n = literal_prefix(s, true);
        let num = String::from_utf8_lossy(&s[..n]).into_owned();
        let gap = skip_blanks(&s[n..]);
        if n > 0 && gap == 0 {
            return Ok(None);
        }
        let at = n + gap;
        let len = identifier_prefix(&s[at..]);
        if len == 0 {
            return Ok(None);
        }
        let unit = String::from_utf8_lossy(&s[at..at + len]).to_ascii_lowercase();
        let tk = self
            .lang
            .key(Lang::Time)
            .cloned()
            .ok_or(Stop::NotStatic(Why::Typing))?;
        let time = Ty::Decl(tk);
        let Some(k) = self.unit_key(&time, &crate::base::Name::new(&unit)) else {
            return Ok(None);
        };
        let super::DeclVal::Unit(Ok(pos)) = self.decl_val(&k) else {
            return Err(Stop::NotStatic(Why::Unsupported));
        };
        let base = self.info(&time)?.base;
        let v = if n == 0 {
            Some(pos)
        } else {
            match literal::physical(&num, pos, base) {
                Some(Ok(v)) => Some(v),
                _ => None,
            }
        };
        Ok(v.map(|v| (Value::Int(v), at + len)))
    }

    /// SREAD (LRM 16.4): after leading whitespace, the characters up to the
    /// next whitespace or VALUE'LENGTH of them. The elements of VALUE to
    /// the right of those read keep their values.
    fn sread(&mut self, e: ExprId, args: &[Arg]) -> R<()> {
        let Some(a) = args[1].value.array() else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let line = self.window(e, &args[0], Window::Word(a.len()))?;
        let lead = skip_blanks(&line);
        let taken: Vec<u8> = line[lead..]
            .iter()
            .copied()
            .take_while(|c| !blank(*c))
            .take(a.len())
            .collect();
        let mut data = a.data.clone();
        for (i, c) in taken.iter().enumerate() {
            data.set(i, Value::Int(i64::from(*c)));
        }
        let v = Value::array1(first_dim(a)?, data);
        self.put(&args[1], v)?;
        self.put(&args[2], Value::Int(taken.len() as i64))?;
        self.consume(&args[0], lead + taken.len())
    }

    /// OREAD or HREAD (LRM 16.4).
    fn read_digits(&mut self, e: ExprId, bits: u32, good: bool, args: &[Arg]) -> R<()> {
        let line = self.window(e, &args[0], Window::Tokens(1))?;
        let lead = skip_blanks(&line);
        let Some(a) = args[1].value.array() else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let len = a.len();
        let want = len.div_ceil(bits as usize);
        let (digits, n) = digits_prefix(&line[lead..], bits, want);
        let mut got = None;
        if digits.len() == want {
            let mut all = Vec::with_capacity(want * bits as usize);
            for d in digits {
                for i in (0..bits).rev() {
                    all.push((d >> i) & 1);
                }
            }
            let unused = all.len() - len;
            // The digits fail when a bit left of the VALUE'LENGTH used is 1.
            if all[..unused].iter().all(|b| *b == 0) {
                let data = ArrayData::pack(
                    a.data.packing(),
                    all[unused..].iter().map(|b| Value::Int(i64::from(*b))),
                );
                got = Some((Value::array1(first_dim(a)?, data), lead + n));
            }
        }
        let what = if bits == 3 {
            "octal digits"
        } else {
            "hexadecimal digits"
        };
        self.finish_read(e, args, good, got, what)
    }

    // ---------------------------------------------------------------
    // Files (LRM 5.5.2, 6.4.2.5, 16.4)

    fn file_fault<T>(&mut self, at: ExprId, message: String) -> R<T> {
        self.fail(at, Fault::new(code::FILE, message))
    }

    /// File object `f` for messages: by its external name once it has been
    /// opened.
    fn file_name(&self, f: u32) -> String {
        if f == OUTPUT {
            return "file OUTPUT".into();
        }
        match self.run.store.io.files.get(f as usize) {
            Some(s) if !s.name.is_empty() => format!("file \"{}\"", s.name),
            _ => "a file object".into(),
        }
    }

    /// The state of file object `f` of this evaluation.
    fn file_ref(&self, f: u32) -> R<&FileState> {
        self.run
            .store
            .io
            .files
            .get(f as usize)
            .ok_or(Stop::NotStatic(Why::Typing))
    }

    fn file_mut(&mut self, f: u32) -> R<&mut FileState> {
        self.run
            .store
            .io
            .files
            .get_mut(f as usize)
            .ok_or(Stop::NotStatic(Why::Typing))
    }

    /// Whether file object `f` is open, and in which mode.
    fn file_mode(&self, f: u32) -> Option<Mode> {
        if f == OUTPUT {
            return Some(Mode::Write);
        }
        self.run.store.io.files.get(f as usize)?.mode
    }

    /// A new file object, not open, declared at `at`: it holds one element
    /// of storage until its scope ends.
    pub(super) fn new_file(&mut self, at: ExprId) -> R<Value> {
        self.hold(at, 1)?;
        self.run.store.heap.reserve(1);
        let state = FileState {
            name: Arc::from(""),
            mode: None,
            data: Arc::from(Vec::new()),
            pos: 0,
            held: 1,
        };
        let io = &mut self.run.store.io;
        let f = match io.free.pop() {
            Some(f) => {
                match io.files.get_mut(f as usize) {
                    Some(slot) => *slot = state,
                    None => return Err(Stop::NotStatic(Why::Typing)),
                }
                f
            }
            None => {
                io.files.push(state);
                (io.files.len() - 1) as u32
            }
        };
        Ok(Value::File(f))
    }

    /// Close file object `f` and give back the storage its contents held;
    /// with `end`, its scope has ended and the object is free for reuse.
    pub(super) fn release_file(&mut self, f: u32, end: bool) {
        let Some(s) = self.run.store.io.files.get_mut(f as usize) else {
            return;
        };
        let keep = u64::from(!end);
        let given = s.held.saturating_sub(keep);
        s.held = keep.min(s.held);
        s.mode = None;
        s.data = Arc::from(Vec::new());
        s.pos = 0;
        self.run.store.heap.unreserve(given);
        if end {
            self.run.store.io.free.push(f);
        }
    }

    /// FILE_OPEN at `at` of file object `f` (LRM 5.5.2): the status, by
    /// position of FILE_OPEN_STATUS. A file opened for reading is one the
    /// host supplied, or one this evaluation wrote; any other is left to
    /// elaboration. A copy of what the evaluation wrote is held against
    /// the storage limit while the file is open.
    fn open(&mut self, at: ExprId, f: u32, name: &[u8], kind: i64) -> R<i64> {
        // OUTPUT is opened by the elaboration of the design (LRM 16.4).
        if f == OUTPUT {
            return Err(Stop::NotStatic(Why::File));
        }
        if self.file_mode(f).is_some() {
            // STATUS_ERROR.
            return Ok(1);
        }
        let name = latin1(name);
        let mode = match kind {
            0 => Mode::Read,
            1 => Mode::Write,
            _ => Mode::Append,
        };
        let mut held = 0;
        let data: Arc<[u8]> = match mode {
            Mode::Read => match self.run.store.io.written.get(&name) {
                Some(Some(w)) => {
                    held = w.len() as u64;
                    self.hold(at, held)?;
                    let Some(Some(w)) = self.run.store.io.written.get(&name) else {
                        return Err(Stop::NotStatic(Why::File));
                    };
                    w.as_slice().into()
                }
                Some(None) => return Err(Stop::NotStatic(Why::File)),
                // A supplied file is shared, not copied.
                None => match self.project.virtual_files(self.db).get(&name) {
                    Some(d) => d.clone(),
                    None => return Err(Stop::NotStatic(Why::File)),
                },
            },
            Mode::Write => {
                self.effect(at, 0, || Effect::Open {
                    file: name.clone(),
                    append: false,
                })?;
                self.run
                    .store
                    .io
                    .written
                    .insert(name.clone(), Some(Vec::new()));
                Arc::from(Vec::new())
            }
            Mode::Append => {
                if !self.run.store.io.written.contains_key(&name) {
                    let known = self.project.virtual_files(self.db).get(&name).cloned();
                    let n = known.as_ref().map_or(0, |d| d.len() as u64);
                    // The copy that later lines extend stays with the
                    // effects.
                    self.hold(at, n)?;
                    self.run.store.heap.reserve(n);
                    self.run
                        .store
                        .io
                        .written
                        .insert(name.clone(), known.map(|d| d.to_vec()));
                }
                self.effect(at, 0, || Effect::Open {
                    file: name.clone(),
                    append: true,
                })?;
                Arc::from(Vec::new())
            }
        };
        self.run.store.heap.reserve(held);
        let s = self.file_mut(f)?;
        s.name = name;
        s.mode = Some(mode);
        s.data = data;
        s.pos = 0;
        s.held = s.held.saturating_add(held);
        Ok(0)
    }

    /// Collect effect `fx` of a call at `at`, whose text holds `text`
    /// elements: a step and an element of storage for the effect, and
    /// its text, charged before it is kept (LRM 16.4). At most
    /// [`EFFECTS`] are collected.
    fn effect(&mut self, at: ExprId, text: usize, fx: impl FnOnce() -> Effect) -> R<()> {
        let n = (text as u64).saturating_add(1);
        self.charge(at, n)?;
        if self.run.store.io.effects.len() >= EFFECTS {
            return self.limit(at, format!("more than {EFFECTS} effects"));
        }
        self.hold(at, n)?;
        self.run.store.heap.reserve(n);
        let fx = fx();
        self.run.store.io.effects.push(fx);
        Ok(())
    }

    /// The file object declared by a file declaration of a body, at its
    /// subtype indication `at`, opened when the declaration has file open
    /// information (LRM 6.4.2.5, 14.4.2.5).
    pub(super) fn file_decl(
        &mut self,
        at: ExprId,
        open_kind: Option<ExprId>,
        name: Option<ExprId>,
    ) -> R<Value> {
        let Some(n) = name else {
            return self.new_file(at);
        };
        let f = self.new_file(at)?;
        let kind = match open_kind {
            Some(k) => self.expr_in(k, None)?.int().unwrap_or(0),
            None => 0,
        };
        let text = self.expr_in(n, None)?;
        let text = self.chars(&text)?;
        let Value::File(i) = f else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        let status = self.open(n, i, &text, kind)?;
        if status != 0 {
            return self.file_fault(n, format!("FILE_OPEN of \"{}\" fails", latin1(&text)));
        }
        Ok(f)
    }

    /// Record `text`, a line written at `at` to file object `f`: an effect,
    /// and the contents a later READ_MODE open of the file reads, each
    /// held against the storage limit.
    fn emit_line(&mut self, at: ExprId, f: u32, text: &[u8]) -> R<()> {
        let file: Arc<str> = if f == OUTPUT {
            STD_OUTPUT.into()
        } else {
            self.file_ref(f)?.name.clone()
        };
        self.effect(at, text.len(), || Effect::Line {
            file: file.clone(),
            text: latin1(text),
        })?;
        if let Some(Some(_)) = self.run.store.io.written.get(&file) {
            let n = text.len() as u64 + 1;
            self.hold(at, n)?;
            self.run.store.heap.reserve(n);
            if let Some(Some(w)) = self.run.store.io.written.get_mut(&file) {
                w.extend_from_slice(text);
                w.push(b'\n');
            }
        }
        Ok(())
    }

    /// READLINE (LRM 16.4): the next line of the file, without its end. A
    /// line ends at LF, a CR right before the LF belonging to the end, or
    /// at the end of the file, where a last CR is part of the line: 16.4
    /// leaves the form of a line end to the implementation.
    fn readline(&mut self, e: ExprId, args: &[Arg]) -> R<()> {
        let Value::File(f) = args[0].value else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        if self.file_mode(f) != Some(Mode::Read) {
            let name = self.file_name(f);
            return self.file_fault(
                args[0].at,
                format!("READLINE reads {name}, which is not open for reading"),
            );
        }
        let s = self.file_ref(f)?;
        if s.pos >= s.data.len() {
            let name = self.file_name(f);
            return self.file_fault(args[0].at, format!("READLINE reads past the end of {name}"));
        }
        let rest = &s.data[s.pos..];
        let (len, next) = match rest.iter().position(|c| *c == b'\n') {
            Some(i) if i > 0 && rest[i - 1] == b'\r' => (i - 1, i + 1),
            Some(i) => (i, i + 1),
            None => (rest.len(), rest.len()),
        };
        // The line is charged before it is copied.
        self.charge(e, next as u64 + 1)?;
        self.allocate(e, len as u128)?;
        let s = self.file_ref(f)?;
        let text = s.data[s.pos..s.pos + len].to_vec();
        self.file_mut(f)?.pos += next;
        self.set_line(e, &args[1], &text)
    }

    /// WRITELINE or TEE (LRM 16.4): the line is written, and L then
    /// designates a null string. TEE writes it to OUTPUT as well, so TEE
    /// on OUTPUT writes it there twice.
    fn writeline(&mut self, e: ExprId, args: &[Arg], tee: bool) -> R<()> {
        let Value::File(f) = args[0].value else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        if !matches!(self.file_mode(f), Some(Mode::Write | Mode::Append)) {
            let name = self.file_name(f);
            let what = if tee { "TEE" } else { "WRITELINE" };
            return self.file_fault(
                args[0].at,
                format!("{what} writes {name}, which is not open for writing"),
            );
        }
        let text = self.line(args[1].at, &args[1].value)?;
        self.emit_line(e, f, &text)?;
        if tee {
            self.emit_line(e, OUTPUT, &text)?;
        }
        self.set_line(e, &args[1], &[])
    }

    /// ENDFILE (LRM 5.5.2): TRUE for a file open for writing, or one open
    /// for reading with no value left.
    pub(super) fn endfile(&mut self, at: ExprId, v: &Value) -> R<Value> {
        let Value::File(f) = *v else {
            return Err(Stop::NotStatic(Why::Typing));
        };
        match self.file_mode(f) {
            None => {
                let name = self.file_name(f);
                self.file_fault(at, format!("ENDFILE of {name}, which is not open"))
            }
            Some(Mode::Read) => {
                let s = self.file_ref(f)?;
                Ok(Value::boolean(s.pos >= s.data.len()))
            }
            Some(_) => Ok(Value::boolean(true)),
        }
    }

    /// A call of a predefined procedure of an access or file type (LRM
    /// 5.4.3, 5.5.2).
    pub(super) fn implicit_call(&mut self, c: &ImplicitCall) -> R<()> {
        let actuals = c
            .actuals
            .as_ref()
            .map_err(|_| Stop::NotStatic(Why::Unsupported))?;
        let ops = ty::implicit_ops(self.db, self.project, &c.ty);
        let op = ops
            .get(c.index as usize)
            .cloned()
            .ok_or(Stop::NotStatic(Why::Typing))?;
        let mut args = Vec::with_capacity(actuals.len());
        for (i, a) in actuals.iter().enumerate() {
            let file = op
                .params
                .get(i)
                .is_some_and(|p| p.class == crate::hir::ObjectClass::File);
            args.push(self.arg(c.e, None, i, *a, file)?);
        }
        let file_at = |args: &[Arg], i: usize| match args.get(i).map(|a| &a.value) {
            Some(Value::File(f)) => Ok(*f),
            _ => Err(Stop::NotStatic(Why::Typing)),
        };
        match (op.name.as_str(), args.len()) {
            ("deallocate", 1) => {
                self.deallocate(args[0].at, &args[0].value)?;
                self.put(&args[0], Value::Access(None))
            }
            ("file_open", 3) => {
                let f = file_at(&args, 0)?;
                let name = self.chars(&args[1].value)?;
                let kind = args[2].value.int().unwrap_or(0);
                if self.open(args[1].at, f, &name, kind)? != 0 {
                    return self.file_fault(
                        args[1].at,
                        format!(
                            "FILE_OPEN of \"{}\" with a file object that is already open",
                            latin1(&name)
                        ),
                    );
                }
                Ok(())
            }
            ("file_open", 4) => {
                let f = file_at(&args, 1)?;
                let name = self.chars(&args[2].value)?;
                let kind = args[3].value.int().unwrap_or(0);
                let status = self.open(args[2].at, f, &name, kind)?;
                self.put(&args[0], Value::Int(status))
            }
            ("file_close", 1) => {
                let f = file_at(&args, 0)?;
                // OUTPUT is closed by the design, not by an evaluated call.
                if f == OUTPUT {
                    return Err(Stop::NotStatic(Why::File));
                }
                self.release_file(f, false);
                Ok(())
            }
            ("flush", 1) => {
                let f = file_at(&args, 0)?;
                if matches!(self.file_mode(f), Some(Mode::Write | Mode::Append)) {
                    return Ok(());
                }
                let name = self.file_name(f);
                self.file_fault(
                    args[0].at,
                    format!("FLUSH of {name}, which is not open for writing"),
                )
            }
            // The external form of the values of a file is not defined by
            // the language (LRM 5.5.1); READ and WRITE of a file are left
            // to elaboration.
            ("read" | "write", _) => Err(Stop::NotStatic(Why::File)),
            _ => Err(Stop::NotStatic(Why::Unsupported)),
        }
    }

    // ---------------------------------------------------------------
    // String conversions (LRM 5.2.6, 5.3.2.4, 5.7)

    /// TO_STRING, TO_BSTRING, TO_OSTRING, TO_HSTRING and their aliases, of
    /// the values `vs`; None for another operation.
    pub(super) fn conversion_op(
        &mut self,
        e: ExprId,
        name: &str,
        params: &[Ty],
        result: &Ty,
        vs: &[ExprId],
    ) -> R<Option<Value>> {
        let radix = match name {
            "to_string" => 1,
            "to_bstring" | "to_binary_string" => 1,
            "to_ostring" | "to_octal_string" => 3,
            "to_hstring" | "to_hex_string" => 4,
            _ => return Ok(None),
        };
        let v = self.expr_in(vs[0], None)?;
        if let Value::Array(a) = &v {
            self.charge(e, a.len() as u64)?;
            let text: Vec<u8> = if radix == 1 {
                // Each element is a character literal (LRM 5.7).
                let el = self.element_type(&params[0])?;
                let info = self.info(&el)?;
                let mut out = Vec::with_capacity(a.len());
                for x in a.data.iter() {
                    let n = info
                        .literals
                        .get(
                            x.int()
                                .and_then(|i| usize::try_from(i).ok())
                                .unwrap_or(usize::MAX),
                        )
                        .ok_or(Stop::Failed)?;
                    // A character literal of ISO 8859-1, whose character
                    // is the CHARACTER of the same position.
                    let c = n.as_str().chars().nth(1).map_or(0, u32::from);
                    out.push(u8::try_from(c).map_err(|_| Stop::NotStatic(Why::Unsupported))?);
                }
                out
            } else {
                let bits = self.bits(&v)?;
                radix_digits(&bits, radix)
            };
            return self.string_value(e, &text).map(Some);
        }
        match (params, &v) {
            ([_], Value::Real(x)) => {
                let t = self.real_text(e, x.get(), 0)?;
                self.string_value(e, t.as_bytes()).map(Some)
            }
            ([_], _) => self.string_of(&params[0], result, v).map(Some),
            ([_, second], Value::Real(x)) => {
                let w = self.expr_in(vs[1], None)?;
                match w {
                    Value::Int(digits) if self.is_lang(second, Lang::Natural, Lang::Integer) => {
                        let t = self.real_text(e, x.get(), digits)?;
                        self.string_value(e, t.as_bytes()).map(Some)
                    }
                    // TO_STRING with FORMAT is not evaluated in this slice.
                    _ => Err(Stop::NotStatic(Why::Unsupported)),
                }
            }
            ([_, _], Value::Int(t)) => {
                let unit = self.expr_in(vs[1], None)?.int().unwrap_or(0);
                let text = self.time_text(vs[1], *t, unit)?;
                self.string_value(e, text.as_bytes()).map(Some)
            }
            _ => Ok(None),
        }
    }

    fn is_lang(&self, t: &Ty, a: Lang, b: Lang) -> bool {
        matches!(t, Ty::Decl(k) if matches!(self.lang.of(k), Some(l) if l == a || l == b))
    }

    /// The element type of a one-dimensional array type.
    fn element_type(&mut self, t: &Ty) -> R<Ty> {
        match ty::type_def(self.db, self.project, t).map(|d| d.kind) {
            Some(TypeKind::Array { element, .. }) => Ok(element.base),
            _ => Err(Stop::NotStatic(Why::Typing)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// The hook of [`LONGEST`] sees the padded text.
    #[test]
    fn the_padding_hook_sees_what_is_formed() {
        LONGEST.with(|c| c.set(0));
        let mut text = b"a".to_vec();
        justify(&mut text, true, 5);
        assert_eq!(LONGEST.with(Cell::get), 5);
    }

    #[test]
    fn standard_form() {
        assert_eq!(real_standard(1.5).as_deref(), Some("1.5e+0"));
        assert_eq!(real_standard(1.0).as_deref(), Some("1.0e+0"));
        assert_eq!(real_standard(-1234.5).as_deref(), Some("-1.2345e+3"));
        assert_eq!(real_standard(1.0e-7).as_deref(), Some("1.0e-7"));
        assert_eq!(real_standard(0.0).as_deref(), Some("0.0e+0"));
        assert_eq!(real_standard(-0.0).as_deref(), Some("0.0e+0"));
        assert_eq!(real_standard(f64::NAN), None);
    }

    #[test]
    fn fixed_form() {
        assert_eq!(real_fixed(1.23456, 2).as_deref(), Some("1.23"));
        assert_eq!(real_fixed(-0.001, 2).as_deref(), Some("0.00"));
        assert_eq!(real_fixed(2.5, 0).as_deref(), Some("2"));
    }

    #[test]
    fn quotients() {
        assert_eq!(
            quotient_text(5_000_000, 1_000_000_000).as_deref(),
            Some("0.005")
        );
        assert_eq!(quotient_text(5_000_000, 1_000_000).as_deref(), Some("5"));
        assert_eq!(quotient_text(-1_500, 1_000).as_deref(), Some("-1.5"));
        assert_eq!(quotient_text(1, 60), None);
    }

    #[test]
    fn literal_prefixes() {
        assert_eq!(literal_prefix(b"123 abc", false), 3);
        assert_eq!(literal_prefix(b"-1_000,", false), 6);
        assert_eq!(literal_prefix(b"1__0", false), 2);
        assert_eq!(literal_prefix(b"1.5e-3x", true), 6);
        assert_eq!(literal_prefix(b"1.5", false), 1);
        assert_eq!(literal_prefix(b"16#ff#", false), 6);
        assert_eq!(literal_prefix(b"abc", false), 0);
    }

    #[test]
    fn digit_prefixes() {
        assert_eq!(digits_prefix(b"1_01x", 1, 8), (vec![1, 0, 1], 4));
        assert_eq!(digits_prefix(b"_1", 1, 8), (vec![], 0));
        assert_eq!(digits_prefix(b"1__0", 1, 8), (vec![1], 2));
        assert_eq!(digits_prefix(b"fF7", 4, 2), (vec![15, 15], 2));
    }

    #[test]
    fn radix() {
        assert_eq!(radix_digits(&[1, 0, 1, 1, 1], 3), b"27".to_vec());
        assert_eq!(radix_digits(&[1, 1, 1, 1, 1], 4), b"1F".to_vec());
        assert_eq!(radix_digits(&[], 4), b"".to_vec());
    }
}
