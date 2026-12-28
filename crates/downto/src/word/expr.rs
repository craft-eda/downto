//! The forms of the expressions of a design: their operands, and the same
//! form with other operands.
use crate::design::{Association, Bounds, Call, Choice, DynamicRange, ExprId, ExprKind};

/// Add the expressions of a dynamic range to `out`.
pub(super) fn range_operands(r: &DynamicRange, out: &mut Vec<ExprId>) {
    match r {
        DynamicRange::Bounds { left, right, .. } => out.extend([*left, *right]),
        DynamicRange::Attribute { prefix, .. } => out.push(*prefix),
    }
}

/// Add the operands of an expression to `out`, in the order of the source.
pub(super) fn operands(kind: &ExprKind, out: &mut Vec<ExprId>) {
    match kind {
        ExprKind::Value(_) | ExprKind::Object(_) | ExprKind::Global(_) | ExprKind::Unknown(_) => {}
        ExprKind::Index { prefix, indexes } => {
            out.push(*prefix);
            out.extend(indexes);
        }
        ExprKind::Slice { prefix, range } => {
            out.push(*prefix);
            if let Bounds::Dynamic(r) = range {
                range_operands(r, out);
            }
        }
        ExprKind::Field { prefix, .. } => out.push(*prefix),
        ExprKind::Dereference(x) | ExprKind::Convert(x) | ExprKind::Qualify(x) => out.push(*x),
        ExprKind::Attribute {
            prefix, argument, ..
        } => {
            out.push(*prefix);
            out.extend(argument);
        }
        ExprKind::Call(c) => {
            out.extend(c.object);
            out.extend(c.arguments.iter().flatten());
        }
        ExprKind::Aggregate(list) => {
            for a in list {
                for c in &a.choices {
                    match c {
                        Choice::Expr(x) => out.push(*x),
                        Choice::Dynamic(r) => range_operands(r, out),
                        Choice::Value(_) | Choice::Range(_) | Choice::Field(_) | Choice::Others => {
                        }
                    }
                }
                out.push(a.value);
            }
        }
        ExprKind::Allocate(x) => out.extend(x),
    }
}

fn dynamic(r: &DynamicRange, to: &impl Fn(ExprId) -> ExprId) -> DynamicRange {
    match *r {
        DynamicRange::Bounds {
            left,
            direction,
            right,
        } => DynamicRange::Bounds {
            left: to(left),
            direction,
            right: to(right),
        },
        DynamicRange::Attribute {
            prefix,
            dimension,
            reverse,
        } => DynamicRange::Attribute {
            prefix: to(prefix),
            dimension,
            reverse,
        },
    }
}

/// The expression with the operand `to(x)` in place of each operand `x`.
pub(super) fn renamed(kind: &ExprKind, to: &impl Fn(ExprId) -> ExprId) -> ExprKind {
    match kind {
        ExprKind::Value(_) | ExprKind::Object(_) | ExprKind::Global(_) | ExprKind::Unknown(_) => {
            kind.clone()
        }
        ExprKind::Index { prefix, indexes } => ExprKind::Index {
            prefix: to(*prefix),
            indexes: indexes.iter().map(|i| to(*i)).collect(),
        },
        ExprKind::Slice { prefix, range } => ExprKind::Slice {
            prefix: to(*prefix),
            range: match range {
                Bounds::Static(r) => Bounds::Static(*r),
                Bounds::Dynamic(r) => Bounds::Dynamic(dynamic(r, to)),
            },
        },
        ExprKind::Field { prefix, field } => ExprKind::Field {
            prefix: to(*prefix),
            field: *field,
        },
        ExprKind::Dereference(x) => ExprKind::Dereference(to(*x)),
        ExprKind::Convert(x) => ExprKind::Convert(to(*x)),
        ExprKind::Qualify(x) => ExprKind::Qualify(to(*x)),
        ExprKind::Allocate(x) => ExprKind::Allocate(x.map(to)),
        ExprKind::Attribute {
            prefix,
            attribute,
            argument,
        } => ExprKind::Attribute {
            prefix: to(*prefix),
            attribute: attribute.clone(),
            argument: argument.map(to),
        },
        ExprKind::Call(c) => ExprKind::Call(Call {
            callee: c.callee.clone(),
            object: c.object.map(to),
            arguments: c.arguments.iter().map(|a| a.map(to)).collect(),
        }),
        ExprKind::Aggregate(list) => ExprKind::Aggregate(
            list.iter()
                .map(|a| Association {
                    choices: a
                        .choices
                        .iter()
                        .map(|c| match c {
                            Choice::Expr(x) => Choice::Expr(to(*x)),
                            Choice::Dynamic(r) => Choice::Dynamic(dynamic(r, to)),
                            c => c.clone(),
                        })
                        .collect(),
                    value: to(a.value),
                })
                .collect(),
        ),
    }
}

impl super::ExprKind {
    /// The expression with the operand `to(x)` in place of each operand `x`.
    pub(super) fn renamed(&self, to: &impl Fn(ExprId) -> ExprId) -> Self {
        match self {
            Self::Design(k) => Self::Design(renamed(k, to)),
            Self::State(_) | Self::Hold => self.clone(),
            Self::Select { arms, otherwise } => Self::Select {
                arms: (arms.iter())
                    .map(|a| super::Arm {
                        condition: to(a.condition),
                        value: to(a.value),
                    })
                    .collect(),
                otherwise: to(*otherwise),
            },
            Self::Case {
                matching,
                selector,
                alternatives,
            } => Self::Case {
                matching: *matching,
                selector: to(*selector),
                alternatives: (alternatives.iter())
                    .map(|a| super::Alternative {
                        choices: a.choices.clone(),
                        value: to(a.value),
                    })
                    .collect(),
            },
            Self::Update { base, part, value } => Self::Update {
                base: to(*base),
                part: (part.iter())
                    .map(|s| match s {
                        super::Step::Index(list) => {
                            super::Step::Index(list.iter().map(|i| to(*i)).collect())
                        }
                        super::Step::Slice(Bounds::Dynamic(r)) => {
                            super::Step::Slice(Bounds::Dynamic(dynamic(r, to)))
                        }
                        s => s.clone(),
                    })
                    .collect(),
                value: to(*value),
            },
        }
    }

    /// Add the expressions this one uses to `out`, in the order in which a
    /// dump gives them.
    pub fn operands(&self, out: &mut Vec<ExprId>) {
        match self {
            Self::Design(k) => operands(k, out),
            Self::State(_) | Self::Hold => {}
            Self::Select { arms, otherwise } => {
                out.extend(arms.iter().flat_map(|a| [a.condition, a.value]));
                out.push(*otherwise);
            }
            Self::Case {
                selector,
                alternatives,
                ..
            } => {
                out.push(*selector);
                out.extend(alternatives.iter().map(|a| a.value));
            }
            Self::Update { base, part, value } => {
                out.push(*base);
                for s in part {
                    match s {
                        super::Step::Index(list) => out.extend(list),
                        super::Step::Slice(Bounds::Dynamic(r)) => range_operands(r, out),
                        super::Step::Slice(Bounds::Static(_)) | super::Step::Field(_) => {}
                    }
                }
                out.push(*value);
            }
        }
    }
}

impl super::Item {
    /// Add the expressions the item uses to `out`, those below them not
    /// included.
    pub fn operands(&self, out: &mut Vec<ExprId>) {
        use super::{ItemKind, Start};
        match &self.kind {
            ItemKind::Assign { data } => out.push(*data),
            ItemKind::Register {
                asynchronous,
                clocks,
                ..
            } => {
                out.extend(asynchronous.iter().flat_map(|a| [a.condition, a.value]));
                out.extend(clocks.iter().flat_map(|c| [c.edge.clock, c.data]));
            }
            ItemKind::Latch { enable, data, .. } | ItemKind::Tristate { enable, data, .. } => {
                out.extend([*enable, *data]);
            }
        }
        if let Start::Wait(on) = &self.start {
            out.extend(on);
        }
    }

    /// Put the expression `to(x)` in place of each expression `x` it uses.
    pub(super) fn rename(&mut self, to: &impl Fn(ExprId) -> ExprId) {
        use super::{ItemKind, Start};
        let set = |x: &mut ExprId| *x = to(*x);
        match &mut self.kind {
            ItemKind::Assign { data } => set(data),
            ItemKind::Register {
                asynchronous,
                clocks,
                ..
            } => {
                for a in asynchronous {
                    set(&mut a.condition);
                    set(&mut a.value);
                }
                for c in clocks {
                    set(&mut c.edge.clock);
                    set(&mut c.data);
                }
            }
            ItemKind::Latch { enable, data, .. } | ItemKind::Tristate { enable, data, .. } => {
                set(enable);
                set(data);
            }
        }
        if let Start::Wait(on) = &mut self.start {
            on.iter_mut().for_each(set);
        }
    }
}
