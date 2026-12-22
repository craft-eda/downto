//! The storage of one evaluation: the objects its allocators create (LRM
//! 5.4.3, 9.3.7), its file objects (LRM 5.5) and the effects it has.
//!
//! An evaluation of one declaration owns its storage; nothing in it
//! outlives that evaluation, because no constant has an access, file or
//! protected type or such a subelement (LRM 5.4.1, 5.5.1, 5.6.1, 6.4.2.2).
//! Access values name a slot and the generation of the slot when the
//! object was created, so an access value kept after DEALLOCATE designates
//! nothing even when the slot is used again. Slots are taken in a fixed
//! order, so values, step counts and diagnostics do not depend on the
//! host.
//!
//! The objects held at once are charged against [`HEAP`] scalar elements
//! before each is created; DEALLOCATE returns the charge, and the end of
//! the evaluation returns the rest. The same budget holds the state of
//! protected objects and file objects, returned when the scope that
//! declares them ends, and the text of collected effects, which stays.
//! At most [`EFFECTS`] effects are collected.
use super::subtype::Sub;
use super::value::{Ptr, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Scalar elements the objects created by allocators of one evaluation
/// may hold at once.
pub const HEAP: u64 = 1 << 24;

/// Effects one evaluation may collect.
pub const EFFECTS: usize = 1 << 16;

/// The number of scalar elements of a value: what holding it costs.
pub fn scalars(v: &Value) -> u64 {
    match v {
        Value::Array(a) => match &a.data {
            super::value::ArrayData::Boxed(items) => {
                items.iter().map(scalars).fold(0, u64::saturating_add)
            }
            d => d.len() as u64,
        },
        Value::Record(r) => r.iter().map(scalars).fold(0, u64::saturating_add),
        _ => 1,
    }
}

/// An object created by an allocator, with its subtype: fully constrained
/// for an array or record (LRM 9.3.7).
#[derive(Debug, Clone)]
pub(super) struct Obj {
    pub value: Value,
    pub sub: Sub,
    size: u64,
    /// Elements at the front of a line that READ has consumed but not yet
    /// removed; [`Heap::settle`] removes them before the object is read
    /// in any other way.
    pub front: usize,
}

#[derive(Debug, Clone, Default)]
struct Cell {
    generation: u32,
    obj: Option<Obj>,
}

/// Why an access value designates no object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Bad {
    /// The null value (LRM 8.1).
    Null,
    /// The object was deallocated (LRM 5.4.3).
    Gone,
}

/// The objects created by allocators.
#[derive(Debug, Clone, Default)]
pub(crate) struct Heap {
    cells: Vec<Cell>,
    free: Vec<u32>,
    /// Scalar elements held by the live objects.
    pub held: u64,
}

impl Heap {
    pub(super) fn get(&self, p: Option<Ptr>) -> Result<&Obj, Bad> {
        let p = p.ok_or(Bad::Null)?;
        match self.cells.get(p.slot as usize) {
            Some(c) if c.generation == p.generation => c.obj.as_ref().ok_or(Bad::Gone),
            _ => Err(Bad::Gone),
        }
    }

    pub(super) fn get_mut(&mut self, p: Option<Ptr>) -> Result<&mut Obj, Bad> {
        let p = p.ok_or(Bad::Null)?;
        match self.cells.get_mut(p.slot as usize) {
            Some(c) if c.generation == p.generation => c.obj.as_mut().ok_or(Bad::Gone),
            _ => Err(Bad::Gone),
        }
    }

    /// The live object in heap slot `slot`.
    pub(super) fn at(&self, slot: u32) -> Option<&Obj> {
        self.cells.get(slot as usize)?.obj.as_ref()
    }

    pub(super) fn at_mut(&mut self, slot: u32) -> Option<&mut Obj> {
        self.cells.get_mut(slot as usize)?.obj.as_mut()
    }

    /// Whether holding `size` more scalar elements stays within [`HEAP`].
    pub(super) fn fits(&self, size: u64) -> bool {
        self.held.saturating_add(size) <= HEAP
    }

    /// Create an object; the caller has checked [`Self::fits`].
    pub(super) fn alloc(&mut self, value: Value, sub: Sub) -> Ptr {
        let size = scalars(&value);
        self.held = self.held.saturating_add(size);
        let obj = Some(Obj {
            value,
            sub,
            size,
            front: 0,
        });
        match self.free.pop() {
            Some(slot) => {
                let c = &mut self.cells[slot as usize];
                c.obj = obj;
                Ptr {
                    slot,
                    generation: c.generation,
                }
            }
            None => {
                self.cells.push(Cell { generation: 0, obj });
                Ptr {
                    slot: (self.cells.len() - 1) as u32,
                    generation: 0,
                }
            }
        }
    }

    /// Return the object `p` designates, if it is live.
    pub(super) fn dealloc(&mut self, p: Ptr) {
        if let Some(c) = self.cells.get_mut(p.slot as usize)
            && c.generation == p.generation
            && let Some(obj) = c.obj.take()
        {
            self.held = self.held.saturating_sub(obj.size);
            c.generation = c.generation.wrapping_add(1);
            self.free.push(p.slot);
        }
    }

    /// Replace the value of the live object `p` designates by `value`,
    /// with `sub`, adjusting the charge; the caller has checked that the
    /// growth fits.
    pub(super) fn replace(&mut self, p: Ptr, value: Value, sub: Sub) {
        let size = scalars(&value);
        if let Ok(obj) = self.get_mut(Some(p)) {
            let old = obj.size;
            obj.value = value;
            obj.sub = sub;
            obj.size = size;
            obj.front = 0;
            self.held = self.held.saturating_sub(old).saturating_add(size);
        }
    }

    /// The charge of the object `p` designates, 0 if none.
    pub(super) fn size(&self, p: Ptr) -> u64 {
        self.get(Some(p)).map_or(0, |o| o.size)
    }

    /// Remove the consumed front of the line `p` designates, so its value
    /// has index range 1 to its length.
    pub(super) fn settle(&mut self, p: Ptr) {
        if let Ok(obj) = self.get_mut(Some(p))
            && obj.front > 0
        {
            if let Value::Array(a) = &mut obj.value {
                let a = Arc::make_mut(a);
                a.data.drop_front(obj.front);
                let n = a.data.len() as i64;
                a.dims = vec![super::value::Bounds::new(1, super::value::Dir::To, n)];
            }
            obj.front = 0;
        }
    }

    /// Hold `n` scalar elements of storage that is not an allocated
    /// object; the caller has checked [`Self::fits`].
    pub(super) fn reserve(&mut self, n: u64) {
        self.held = self.held.saturating_add(n);
    }

    /// Give back storage held by [`Self::reserve`].
    pub(super) fn unreserve(&mut self, n: u64) {
        self.held = self.held.saturating_sub(n);
    }

    /// Set the charge of a live object whose value grew or shrank in place.
    pub(super) fn resize(&mut self, p: Ptr, size: u64) {
        if let Ok(obj) = self.get_mut(Some(p)) {
            let old = obj.size;
            obj.size = size;
            self.held = self.held.saturating_sub(old).saturating_add(size);
        }
    }
}

/// How a file object is open (LRM 5.5.2, 16.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Read,
    Write,
    Append,
}

/// A file object of one evaluation.
#[derive(Debug, Clone)]
pub(super) struct FileState {
    /// The external name it is associated with while open.
    pub name: Arc<str>,
    pub mode: Option<Mode>,
    /// For reading: the contents and the position of the next value.
    pub data: Arc<[u8]>,
    pub pos: usize,
    /// The storage this file object holds against [`HEAP`].
    pub held: u64,
}

/// An effect of an evaluation, in the order it happened. Effects are
/// recorded, never performed: the host decides what to do with them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect {
    /// A file opened for writing (made empty) or appending (LRM 5.5.2).
    Open { file: Arc<str>, append: bool },
    /// A line written by WRITELINE or TEE (LRM 16.4); STD_OUTPUT is the
    /// external name of the file OUTPUT of TEXTIO.
    Line { file: Arc<str>, text: Arc<str> },
}

/// The file objects and effects of one evaluation.
#[derive(Debug, Clone, Default)]
pub(crate) struct Io {
    pub(super) files: Vec<FileState>,
    /// File objects whose scope has ended, free to be used again.
    pub(super) free: Vec<u32>,
    pub(super) effects: Vec<Effect>,
    /// What the evaluation wrote to each external name it opened for
    /// writing, read back by a later READ_MODE open of that name.
    /// None when the evaluation appended to a file whose contents it does
    /// not know.
    pub(super) written: BTreeMap<Arc<str>, Option<Vec<u8>>>,
}

/// The storage of one evaluation.
#[derive(Debug, Clone, Default)]
pub(crate) struct Store {
    pub(super) heap: Heap,
    pub(super) io: Io,
}

/// The characters of a STRING, one byte per CHARACTER position (ISO 8859-1).
pub(super) fn latin1(bytes: &[u8]) -> Arc<str> {
    bytes
        .iter()
        .map(|&b| char::from(b))
        .collect::<String>()
        .into()
}
