//! The deviations from the literal text of IEEE 1076-2008 that downto makes
//! on purpose, and the strict mode that reports them (decision 0033).
//!
//! Every stage reports the place of a deviation as an error with the code
//! of its row, whatever the mode, so no query result depends on the mode.
//! The API then gives each such diagnostic the severity its row has in the
//! session's mode, or drops it where the row accepts the form silently.
//! Strict mode therefore only adds diagnostics, or raises warnings of the
//! table to errors; it changes no type, value, resolution or other fact.
use super::{Diagnostic, Severity};
use std::sync::Arc;

/// One row of the deviation table (docs/spec.md, DT-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deviation {
    /// The code of every diagnostic of the row, from the reserved range.
    pub code: &'static str,
    /// A stable name for the row.
    pub name: &'static str,
    /// The clauses whose text the form departs from.
    pub clause: &'static str,
    /// The severity outside strict mode; `None` accepts the form silently.
    pub default: Option<Severity>,
}

/// The first code of the range reserved for deviations.
pub const FIRST: &str = "DT0900";

/// An aggregate given positionally, or with one discrete range choice, in
/// an aggregate of a one-dimensional array of composites.
pub const NESTED_AGGREGATE: &str = "DT0900";
/// An aggregate with `others` as the expression of an element association
/// of another aggregate.
pub const ELEMENT_OTHERS: &str = "DT0901";
/// The default expression of an interface object that is not static.
pub const DYNAMIC_DEFAULT: &str = "DT0902";
/// A qualified expression or a conversion with a type mark that is not fully
/// constrained, counted as static by its operand where a static
/// expression is required.
pub const OPEN_MARK_STATIC: &str = "DT0903";
/// An attribute specification for a port or generic of an entity in the
/// declarative part of an architecture of the entity.
pub const PORT_SPEC_IN_ARCHITECTURE: &str = "DT0904";
/// The reserved word `pure` in one of a subprogram declaration and its
/// body only.
pub const PURE_CONFORMANCE: &str = "DT0905";
/// An array aggregate with an `others` choice enclosed in parentheses, in
/// a place where the aggregate itself would determine its index range.
pub const PAREN_OTHERS: &str = "DT0906";
/// A call into the body of a subprogram instance or package instance
/// declared immediately in a package, while that package or its body is
/// elaborated, before the end of the package body where the instance's body
/// is.
pub const INSTANCE_EARLY_CALL: &str = "DT0907";
/// A name in the block configuration of an external block, or in its
/// configuration items, that denotes a declaration visible there only
/// through a block that an enclosing block configuration configures.
pub const OUTER_BLOCK_NAME: &str = "DT0908";
/// A subaggregate of a multidimensional aggregate, or a string or bit string
/// literal in its place, enclosed in parentheses.
pub const PAREN_SUBAGGREGATE: &str = "DT0909";
/// An alias of an incomplete type, or an attribute specification whose
/// entity designator names one, itself or through an alias, before the end
/// of its full declaration.
pub const INCOMPLETE_ALIAS: &str = "DT0910";
/// An external name, or an alias of one, read in the declarative part of
/// a process before its object is elaborated.
pub const PROCESS_EARLY_EXTERNAL: &str = "DT0911";
/// An external constant name, or an alias of one, where a static or
/// globally static expression is required.
pub const EXTERNAL_STATIC: &str = "DT0912";
/// An array or record constraint imposed on a type mark whose subtype is
/// already constrained, counted as forming a static subtype where a static
/// expression, range or subtype is required.
pub const SECOND_STEP_STATIC: &str = "DT0913";
/// The name of an object alias that is a simple or selected name denoting
/// an object of an access type or of a protected type.
pub const ALIAS_NONSTATIC_OBJECT: &str = "DT0914";
/// A deferred constant named before the end of its full declaration in a
/// form common practice accepts: the default of a formal generic, the
/// prefix of an attribute name or an entity designator of an attribute
/// specification.
pub const DEFERRED_EARLY_ACCEPTED: &str = "DT0915";
/// A package instantiation inside an uninstantiated package or its body
/// whose instance holds an instance of that package again.
pub const MUTUAL_INSTANCES: &str = "DT0916";
/// A read of a declaration of a library package before its elaboration gives
/// it a value, by the evaluation of a declaration that comes first in every
/// order of the packages.
pub const EARLY_READ: &str = "DT0917";
/// Choices for the parameter of a loop that give the values of its locally
/// static discrete range and not the others of its type.
pub const LOOP_PARAMETER_CHOICES: &str = "DT0918";
/// A file type whose type mark denotes a subtype that gives the ranges its
/// base type leaves open.
pub const FILE_OF_CONSTRAINED: &str = "DT0919";
/// A process with the sensitivity list `all` in an architecture that is a
/// parent of a subprogram which its entity declares and which reads a signal.
pub const ENTITY_READER: &str = "DT0920";
/// A signal in an index expression that the rule for an implicit sensitivity
/// set leaves out, as it is in the prefix of a selected name or a slice name,
/// and that the process waits for all the same.
pub const INDEX_IN_PREFIX: &str = "DT0921";
/// A variable that a process without an edge reads before it assigns it, where
/// the words have the value that it has once the process has run again.
pub const EARLY_VARIABLE: &str = "DT0922";

/// The table, one row per deviation, in code order.
pub const TABLE: &[Deviation] = &[
    Deviation {
        code: NESTED_AGGREGATE,
        name: "nested-positional-aggregate",
        clause: "9.3.3.1, 9.3.3.3, 12.5",
        default: None,
    },
    Deviation {
        code: ELEMENT_OTHERS,
        name: "others-in-element-aggregate",
        clause: "9.3.3.3",
        default: None,
    },
    Deviation {
        code: DYNAMIC_DEFAULT,
        name: "non-static-interface-default",
        clause: "6.5.2, 9.4",
        default: Some(Severity::Warning),
    },
    Deviation {
        code: OPEN_MARK_STATIC,
        name: "open-type-mark-static",
        clause: "9.4.2 i, j; 9.4.3 n, o",
        default: None,
    },
    Deviation {
        code: PORT_SPEC_IN_ARCHITECTURE,
        name: "port-attribute-in-architecture",
        clause: "7.1, 7.2",
        default: None,
    },
    Deviation {
        code: PURE_CONFORMANCE,
        name: "pure-in-one-specification",
        clause: "4.3, 4.10",
        default: None,
    },
    Deviation {
        code: PAREN_OTHERS,
        name: "parenthesised-others-aggregate",
        clause: "9.3.3.3",
        default: None,
    },
    Deviation {
        code: INSTANCE_EARLY_CALL,
        name: "early-call-into-instance-body",
        clause: "4.4, 4.9, 14.4.2.1, 14.4.2.2, 14.4.2.9",
        default: None,
    },
    Deviation {
        code: OUTER_BLOCK_NAME,
        name: "outer-block-name-in-external-configuration",
        clause: "3.4.2, 12.2, 12.3",
        default: None,
    },
    Deviation {
        code: PAREN_SUBAGGREGATE,
        name: "parenthesised-subaggregate",
        clause: "9.3.3.3",
        default: None,
    },
    Deviation {
        code: INCOMPLETE_ALIAS,
        name: "alias-of-incomplete-type",
        clause: "5.4.2, 6.6.1, 6.6.3, 7.2",
        default: None,
    },
    Deviation {
        code: PROCESS_EARLY_EXTERNAL,
        name: "early-external-name-in-process",
        clause: "14.2, 14.5.5",
        default: None,
    },
    Deviation {
        code: EXTERNAL_STATIC,
        name: "external-name-as-static",
        clause: "9.4.3; 6.5.2, 7.4, 8.7, 11.8, 16.2.4",
        default: None,
    },
    Deviation {
        code: SECOND_STEP_STATIC,
        name: "constraint-on-constrained-mark-static",
        clause: "5.1, 9.4.2, 9.4.3",
        default: None,
    },
    Deviation {
        code: ALIAS_NONSTATIC_OBJECT,
        name: "alias-of-access-or-protected-object",
        clause: "6.6.2, 8.1",
        default: None,
    },
    Deviation {
        code: DEFERRED_EARLY_ACCEPTED,
        name: "deferred-constant-named-early",
        clause: "4.8, 7.2",
        default: None,
    },
    Deviation {
        code: MUTUAL_INSTANCES,
        name: "packages-instantiating-each-other",
        clause: "4.9",
        default: None,
    },
    Deviation {
        code: EARLY_READ,
        name: "declaration-read-before-elaborated",
        clause: "14.2, 14.4.1, 14.4.2.1",
        default: Some(Severity::Warning),
    },
    Deviation {
        code: LOOP_PARAMETER_CHOICES,
        name: "loop-parameter-choices-of-its-range",
        clause: "10.9, 10.10",
        default: None,
    },
    Deviation {
        code: FILE_OF_CONSTRAINED,
        name: "file-of-constrained-subtype",
        clause: "5.5.1",
        default: None,
    },
    Deviation {
        code: ENTITY_READER,
        name: "signal-reader-of-the-entity",
        clause: "11.3, 13.1",
        default: None,
    },
    Deviation {
        code: INDEX_IN_PREFIX,
        name: "index-in-prefix-of-sensitivity",
        clause: "10.2, 11.3 to 11.6",
        default: None,
    },
    Deviation {
        code: EARLY_VARIABLE,
        name: "variable-read-before-assigned",
        clause: "6.4.2.4, 11.3",
        default: Some(Severity::Warning),
    },
];

/// The row of a code, if it is a deviation's.
pub fn row(code: &str) -> Option<&'static Deviation> {
    if !code.starts_with("DT09") {
        return None;
    }
    TABLE.iter().find(|d| d.code == code)
}

/// The severity of a diagnostic in the given mode, or `None` where the
/// mode accepts its form silently. Diagnostics outside the table keep
/// theirs.
pub fn severity(d: &Diagnostic, strict: bool) -> Option<Severity> {
    match row(d.code) {
        None => Some(d.severity),
        Some(_) if strict => Some(Severity::Error),
        Some(r) => r.default,
    }
}

/// Give every deviation of `list` its severity in the mode, dropping those
/// the mode accepts silently.
pub fn apply(list: &mut Vec<(Arc<str>, Diagnostic)>, strict: bool) {
    if !list.iter().any(|(_, d)| d.code.starts_with("DT09")) {
        return;
    }
    list.retain_mut(|(_, d)| match severity(d, strict) {
        Some(s) => {
            d.severity = s;
            true
        }
        None => false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_holds_one_row_per_code_of_the_reserved_range() {
        for (i, d) in TABLE.iter().enumerate() {
            assert_eq!(d.code, format!("DT{:04}", 900 + i), "{d:?}");
            assert_eq!(row(d.code), Some(d));
            assert_ne!(d.default, Some(Severity::Error), "{d:?}");
        }
        assert_eq!(TABLE[0].code, FIRST);
        assert_eq!(row("DT0386"), None);
    }

    #[test]
    fn strict_mode_raises_every_row_to_an_error() {
        let span = crate::Span {
            source: crate::SourceId(0),
            range: 0..0,
        };
        let d = |code| Diagnostic::error(code, span.clone(), "x");
        for r in TABLE {
            assert_eq!(severity(&d(r.code), true), Some(Severity::Error));
            assert_eq!(severity(&d(r.code), false), r.default);
        }
        let other = d("DT0302");
        assert_eq!(severity(&other, false), Some(Severity::Error));
        assert_eq!(severity(&other, true), Some(Severity::Error));
    }
}
