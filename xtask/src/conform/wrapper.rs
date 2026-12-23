//! The wrapper pass: VHDL text that reads the generics of an elaborated
//! design through external names (LRM 8.7), and the reader of what it
//! reports.
//!
//! A tool's dump does not give the value of every generic, so after a first
//! elaboration has given the hierarchy, the top is elaborated again inside a
//! generated wrapper. The wrapper `conform_wrap` instantiates the top as
//! `conform_dut`, with one constant per generic of the top, holding the
//! value the manifest gives or the declared default, and one signal per port,
//! so that every port is associated. For each instance of a design entity it
//! instantiates one probe entity `conform_probe_N`. The probe has the context
//! clause of the entity it reads, and in one block it declares, for each
//! generic of that entity in order, a subtype with the generic's subtype
//! indication as written and a constant of that subtype whose value is the
//! external constant name of the generic. The indication is evaluated in the
//! probe as in the entity: a generic whose subtype depends on an earlier one
//! finds that one as a constant of the block. An external name of a scalar
//! subtype must have the bounds and direction of the object (LRM 8.7), which
//! the same indication evaluated with the same values has. A concurrent
//! assertion of severity note reports each value on one line:
//!
//! ```text
//! conform-generic PATH NAME VALUE
//! ```
//!
//! where PATH and NAME are in the fact form and VALUE is `T'IMAGE` of the
//! value for a scalar, whose form 16.2.2 fixes for enumeration literals, or
//! for a one-dimensional array of a character type the image of each element
//! with its apostrophes removed, in quotation marks (LRM 5.7): `"0101"`.
//! An element whose image is not a character literal, such as `NUL`, makes
//! the value `?`. The values of other composite types and of reals have no
//! exact string representation, so they are not reported.
use crate::tool_facts::facts::{
    find_outside, fold, parenthesised_source, split_source, split_top, value,
};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The name of the generated top.
pub const WRAP: &str = "conform_wrap";
/// The label of the instance of the design's top in the wrapper.
pub const DUT: &str = "conform_dut";
/// The text that starts each reported value.
pub const MARK: &str = "conform-generic ";

/// One interface declaration of an entity header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// The identifiers declared, basic ones in lower case.
    pub names: Vec<String>,
    /// A constant generic or a port; otherwise a generic type, subprogram or
    /// package, which a probe cannot declare.
    pub object: bool,
    /// The subtype indication as written, without mode or `bus`.
    pub subtype: String,
    /// The default expression as written.
    pub default: Option<String>,
}

/// The generic and port clauses of an entity declaration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Header {
    pub generics: Vec<Item>,
    pub ports: Vec<Item>,
}

impl Header {
    /// Whether every generic is a constant, so that the header can be
    /// declared again as objects.
    pub fn objects_only(&self) -> bool {
        self.generics.iter().all(|g| g.object)
    }

    /// The constant generics a probe can declare again, in order, and the
    /// names of the other constants. A generic type, subprogram or package
    /// cannot be declared in a probe, so a constant whose subtype
    /// indication names one of them, or names a constant that cannot be
    /// declared, cannot be either. A subtype indication in a generic clause
    /// can name only the context and the generics declared before it, as
    /// the header starts the entity (LRM 3.2.2, 12.2), so one that names no
    /// generic the probe leaves out denotes the same subtype in the probe.
    pub fn declarable(&self) -> (Vec<Item>, Vec<String>) {
        let mut blocked: Vec<String> = Vec::new();
        let mut kept = Vec::new();
        let mut excluded = Vec::new();
        for g in &self.generics {
            if !g.object {
                blocked.extend(g.names.iter().cloned());
            } else if identifiers(&g.subtype).any(|w| blocked.contains(&w)) {
                blocked.extend(g.names.iter().cloned());
                excluded.extend(g.names.iter().cloned());
            } else {
                kept.push(g.clone());
            }
        }
        (kept, excluded)
    }
}

/// The identifiers of `text` outside literals, basic ones in lower case.
fn identifiers(text: &str) -> impl Iterator<Item = String> + '_ {
    let b = text.as_bytes();
    let mut i = 0;
    let mut prev = b' ';
    std::iter::from_fn(move || {
        while i < b.len() {
            let c = b[i];
            match c {
                b'"' => {
                    i += 1 + text[i + 1..].find('"').map_or(b.len(), |e| e + 1);
                }
                b'\\' => {
                    let end = text[i + 1..].find('\\').map_or(b.len(), |e| i + e + 2);
                    let word = text[i..end].to_string();
                    i = end;
                    prev = b'\\';
                    return Some(word);
                }
                b'\''
                    if b.get(i + 2) == Some(&b'\'')
                        && !(prev.is_ascii_alphanumeric() || prev == b')') =>
                {
                    i += 3
                }
                c if c.is_ascii_alphabetic() => {
                    let end = text[i..]
                        .find(|d: char| !(d.is_ascii_alphanumeric() || d == '_'))
                        .map_or(b.len(), |e| i + e);
                    // A based or decimal literal's letters are no name.
                    let number = i > 0 && (b[i - 1].is_ascii_digit() || b[i - 1] == b'#');
                    let word = text[i..end].to_ascii_lowercase();
                    i = end;
                    prev = b'a';
                    if !number {
                        return Some(word);
                    }
                }
                _ => {
                    if !c.is_ascii_whitespace() {
                        prev = c;
                    }
                    i += 1;
                }
            }
        }
        None
    })
}

/// `text` with every comment replaced by spaces, line breaks kept; string
/// and character literals and extended identifiers are kept as written.
pub fn strip_comments(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    // The last byte that was not white space, to tell a character literal
    // from the tick of an attribute name.
    let mut prev = b' ';
    while i < b.len() {
        let c = b[i];
        match c {
            b'-' if b.get(i + 1) == Some(&b'-') => {
                while i < b.len() && b[i] != b'\n' {
                    out.push(b' ');
                    i += 1;
                }
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                let end = text[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2);
                for &d in &b[i..end] {
                    out.push(if d == b'\n' { b'\n' } else { b' ' });
                }
                i = end;
                continue;
            }
            b'"' | b'\\' => {
                // A doubled delimiter inside stands for one.
                let mut j = i + 1;
                while j < b.len() {
                    if b[j] == c {
                        if b.get(j + 1) == Some(&c) {
                            j += 2;
                            continue;
                        }
                        break;
                    }
                    if b[j] == b'\n' {
                        break;
                    }
                    j += 1;
                }
                let end = (j + 1).min(b.len());
                out.extend_from_slice(&b[i..end]);
                prev = c;
                i = end;
                continue;
            }
            b'\''
                if b.get(i + 2) == Some(&b'\'')
                    && !(prev.is_ascii_alphanumeric() || prev == b')' || prev == b']') =>
            {
                out.extend_from_slice(&b[i..i + 3]);
                prev = b'\'';
                i += 3;
                continue;
            }
            _ => {}
        }
        out.push(c);
        if !c.is_ascii_whitespace() {
            prev = c;
        }
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

/// The word at or after byte `from` of `text`, in lower case, with the
/// bytes where it starts and ends.
fn next_word(text: &str, from: usize) -> Option<(String, usize, usize)> {
    let rest = &text[from..];
    let start = from + rest.len() - rest.trim_start().len();
    let end = text[start..]
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map_or(text.len(), |e| start + e);
    (end > start).then(|| (text[start..end].to_ascii_lowercase(), start, end))
}

/// The header of the entity declaration `entity` (comments removed), from
/// the reserved word `entity` on.
pub fn header(entity: &str) -> Option<Header> {
    let (word, _, end) = next_word(entity, 0)?;
    if word != "entity" {
        return None;
    }
    let (_, _, end) = next_word(entity, end)?;
    let (is, _, mut at) = next_word(entity, end)?;
    if is != "is" {
        return None;
    }
    let mut header = Header::default();
    for clause in ["generic", "port"] {
        let Some((word, _, end)) = next_word(entity, at) else {
            break;
        };
        if word != clause {
            continue;
        }
        let open = end + entity[end..].find('(')?;
        if !entity[end..open].trim().is_empty() {
            return None;
        }
        let (inner, after) = parenthesised_source(entity, open)?;
        let items = split_source(inner, ';')
            .into_iter()
            .filter(|i| !i.is_empty())
            .map(item)
            .collect::<Option<Vec<_>>>()?;
        if clause == "generic" {
            header.generics = items;
        } else {
            header.ports = items;
        }
        let semi = entity[after..].find(';')?;
        at = after + semi + 1;
    }
    Some(header)
}

/// One interface declaration.
fn item(text: &str) -> Option<Item> {
    let text = text.trim();
    // An extended identifier is no word.
    let (first, after) = next_word(text, 0)
        .map(|(w, _, e)| (w, e))
        .unwrap_or_default();
    if matches!(
        first.as_str(),
        "type" | "function" | "procedure" | "pure" | "impure" | "package"
    ) {
        // The designator after the reserved words: `pure function f`.
        let mut at = after;
        let mut word = first;
        while matches!(word.as_str(), "pure" | "impure") {
            (word, at) = next_word(text, at).map(|(w, _, e)| (w, e))?;
        }
        let rest = text[at..].trim_start();
        let name = match rest.chars().next() {
            Some('"') => rest[..rest[1..].find('"').map_or(rest.len(), |e| e + 2)].to_string(),
            Some('\\') => rest[..rest[1..].find('\\').map_or(rest.len(), |e| e + 2)].to_string(),
            _ => next_word(rest, 0).map(|(w, _, _)| w).unwrap_or_default(),
        };
        return Some(Item {
            names: vec![name],
            object: false,
            subtype: String::new(),
            default: None,
        });
    }
    let text = if matches!(first.as_str(), "constant" | "signal") {
        text[after..].trim_start()
    } else {
        text
    };
    let colon = find_outside(text, ':')?;
    let names = split_top(&text[..colon], ',')
        .into_iter()
        .map(fold)
        .collect::<Vec<_>>();
    let mut rest = text[colon + 1..].trim_start();
    if let Some((mode, _, end)) = next_word(rest, 0)
        && matches!(mode.as_str(), "in" | "out" | "inout" | "buffer" | "linkage")
    {
        rest = rest[end..].trim_start();
    }
    let (subtype, default) = match find_assign(rest) {
        Some(at) => (rest[..at].trim(), Some(rest[at + 2..].trim().to_string())),
        None => (rest.trim(), None),
    };
    let subtype = match subtype.rsplit_once(char::is_whitespace) {
        Some((head, last)) if last.eq_ignore_ascii_case("bus") => head.trim_end(),
        _ => subtype,
    };
    Some(Item {
        names,
        object: true,
        subtype: subtype.to_string(),
        default,
    })
}

/// The byte index of the first `:=` outside literals and extended
/// identifiers.
fn find_assign(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            // A doubled delimiter inside stands for one.
            c @ (b'"' | b'\\') => {
                i += 1;
                while i < b.len() {
                    if b[i] == c {
                        if b.get(i + 1) == Some(&c) {
                            i += 2;
                            continue;
                        }
                        break;
                    }
                    i += 1;
                }
            }
            b'\''
                if b.get(i + 2) == Some(&b'\'')
                    && !(i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b')')) =>
            {
                i += 2
            }
            b':' if b.get(i + 1) == Some(&b'=') => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// How a probe prints a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    /// A scalar: `T'IMAGE`.
    Image,
    /// A one-dimensional array of a character type.
    Chars,
}

impl Show {
    /// How to print a generic whose value some source gives as `known`, in
    /// the fact form: a string literal is an array of characters, any other
    /// known value a scalar. An unknown value (a real or another composite)
    /// is not printed.
    pub fn of(known: &str) -> Option<Show> {
        if known.contains('?') || known.is_empty() {
            None
        } else if known.starts_with('"') {
            Some(Show::Chars)
        } else {
            Some(Show::Image)
        }
    }
}

/// The external pathname of the object `name` of the block at fact path
/// `path`, with the root of the design at `conform_dut` in the wrapper.
pub fn pathname(path: &str, name: &str) -> Option<String> {
    let mut out = format!(".{WRAP}.{DUT}");
    let segments = segments(path)?;
    for s in segments.iter().skip(1) {
        out.push('.');
        out.push_str(s);
    }
    out.push('.');
    out.push_str(name);
    Some(out)
}

/// The elements of a fact path `:a:b(1):c`, split at colons outside
/// parentheses, literals and extended identifiers.
fn segments(path: &str) -> Option<Vec<&str>> {
    let rest = path.strip_prefix(':')?;
    let parts = split_top(rest, ':');
    (!parts.iter().any(|p| p.is_empty())).then_some(parts)
}

/// A VHDL string literal of `text`.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// One instance whose generics a probe reads.
#[derive(Debug, Clone)]
pub struct Probe {
    /// The fact path of the instance.
    pub path: String,
    /// The library of the entity, into which the probe is analysed.
    pub library: String,
    /// The context clause of the entity, comments removed.
    pub context: String,
    /// The constant generics of the entity, in order.
    pub generics: Vec<Item>,
    /// The generics to print, by name.
    pub show: BTreeMap<String, Show>,
}

/// The design unit pair of probe `n`.
pub fn probe(n: usize, p: &Probe) -> Option<String> {
    let mut decls = String::new();
    let mut asserts = String::new();
    let mut k = 0;
    for g in &p.generics {
        for name in &g.names {
            k += 1;
            let path = pathname(&p.path, name)?;
            let st = format!("conform_s{k}");
            let _ = writeln!(decls, "    subtype {st} is {};", g.subtype);
            let _ = writeln!(
                decls,
                "    constant {name} : {st} := << constant {path} : {st} >>;"
            );
            let image = match p.show.get(name) {
                None => continue,
                Some(Show::Image) => format!("{st}'image({name})"),
                Some(Show::Chars) => {
                    let f = format!("conform_str{k}");
                    let _ = write!(
                        decls,
                        "    function {f}(conform_v : {st}) return string is
      subtype conform_e is {st}'element;
      variable conform_r : string(1 to conform_v'length);
      variable conform_j : natural := 0;
    begin
      for conform_i in conform_v'range loop
        conform_j := conform_j + 1;
        conform_r(conform_j) := conform_char(conform_e'image(conform_v(conform_i)));
        if conform_r(conform_j) = nul then
          return \"?\";
        end if;
      end loop;
      return '\"' & conform_r & '\"';
    end function {f};
"
                    );
                    format!("{f}({name})")
                }
            };
            let _ = writeln!(
                asserts,
                "    assert false report {} & {image} severity note;",
                quoted(&format!("{MARK}{} {name} ", p.path))
            );
        }
    }
    Some(format!(
        "{context}

entity conform_probe_{n} is
end entity conform_probe_{n};

architecture probe of conform_probe_{n} is
  function conform_char(s : string) return character is
  begin
    if s'length /= 3 or s(s'left) /= ''' then
      return nul;
    elsif s'ascending then
      return s(s'left + 1);
    else
      return s(s'left - 1);
    end if;
  end function conform_char;
begin
  conform_b : block
{decls}  begin
{asserts}  end block conform_b;
end architecture probe;
",
        context = p.context.trim_end(),
    ))
}

/// The top of the design as the wrapper instantiates it.
#[derive(Debug, Clone)]
pub struct Root {
    pub library: String,
    /// The entity, or the configuration when `configuration` is set.
    pub unit: String,
    pub configuration: bool,
    /// The architecture of an entity top.
    pub architecture: Option<String>,
    /// The context clause of the entity, comments removed.
    pub context: String,
    pub header: Header,
    /// The value of each generic the manifest sets, as a VHDL expression.
    pub values: BTreeMap<String, String>,
}

/// The wrapper design unit pair, instantiating the probes `probes` (number
/// and library). `None` when the top's header cannot be declared again: it
/// has a generic that is no constant, or one with no value.
pub fn wrapper(root: &Root, probes: &[(usize, &str)]) -> Option<String> {
    if !root.header.objects_only() {
        return None;
    }
    let mut decls = String::new();
    let mut generic_map = Vec::new();
    for g in &root.header.generics {
        for name in &g.names {
            let value = root.values.get(name).or(g.default.as_ref())?;
            let _ = writeln!(decls, "  constant {name} : {} := {value};", g.subtype);
            generic_map.push(format!("{name} => {name}"));
        }
    }
    let mut port_map = Vec::new();
    for p in &root.header.ports {
        for name in &p.names {
            let init = p
                .default
                .as_ref()
                .map(|d| format!(" := {d}"))
                .unwrap_or_default();
            let _ = writeln!(decls, "  signal {name} : {}{init};", p.subtype);
            port_map.push(format!("{name} => {name}"));
        }
    }
    let mut libraries: Vec<&str> = probes
        .iter()
        .map(|(_, l)| *l)
        .filter(|l| !l.eq_ignore_ascii_case("work") && !l.eq_ignore_ascii_case(&root.library))
        .collect();
    libraries.sort_unstable();
    libraries.dedup();
    let libraries: String = libraries
        .iter()
        .map(|l| format!("library {l};\n"))
        .collect();
    let unit = match (&root.architecture, root.configuration) {
        (_, true) => format!("configuration work.{}", root.unit),
        (Some(a), false) => format!("entity work.{}({a})", root.unit),
        (None, false) => format!("entity work.{}", root.unit),
    };
    let mut maps = String::new();
    if !generic_map.is_empty() {
        let _ = write!(maps, "\n    generic map ({})", generic_map.join(", "));
    }
    if !port_map.is_empty() {
        let _ = write!(maps, "\n    port map ({})", port_map.join(", "));
    }
    let mut instances = String::new();
    for (n, l) in probes {
        let lib = if l.eq_ignore_ascii_case(&root.library) {
            "work"
        } else {
            l
        };
        let _ = writeln!(
            instances,
            "  conform_p{n} : entity {lib}.conform_probe_{n};"
        );
    }
    Some(format!(
        "{context}
{libraries}
entity {WRAP} is
end entity {WRAP};

architecture probe of {WRAP} is
{decls}begin
  {DUT} : {unit}{maps};
{instances}end architecture probe;
",
        context = root.context.trim_end(),
    ))
}

/// The value of a generic of the top given as `text` in the manifest, as a
/// VHDL expression, for a generic whose value has the fact form `known`
/// (from any source; empty if none): a string when the generic is an array
/// of characters, a physical literal with a space before its unit, otherwise
/// the text as given.
pub fn override_value(text: &str, known: &str) -> String {
    if known.starts_with('"') {
        return quoted(text);
    }
    let digits = text.trim_start_matches(['-', '+']);
    let split = digits
        .find(|c: char| c.is_ascii_alphabetic())
        .filter(|&i| i > 0 && digits[..i].bytes().all(|b| b.is_ascii_digit() || b == b'.'));
    match split {
        Some(i) => {
            let sign = &text[..text.len() - digits.len()];
            format!("{sign}{} {}", &digits[..i], &digits[i..])
        }
        None => text.to_string(),
    }
}

/// The values reported by probes in a tool's output: `(path, name, value)`,
/// the value in the form of [`value`].
pub fn reports(output: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for line in output.lines() {
        let Some(at) = line.find(MARK) else {
            continue;
        };
        let rest = &line[at + MARK.len()..];
        let Some(space) = find_outside(rest, ' ') else {
            continue;
        };
        let (path, rest) = (&rest[..space], &rest[space + 1..]);
        let Some(space) = find_outside(rest, ' ') else {
            continue;
        };
        let (name, text) = (&rest[..space], &rest[space + 1..]);
        out.push((path.to_string(), name.to_string(), value(text)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROTATOR: &str = "entity Rotator is
  generic (
    WIDTH    : positive     := 16; -- bits, see \"pkg\"
    KIND     : shifter_kind := logarithmic;
    constant PIPELINE : in natural range 0 to 7 := 0;
    MASK, Fill : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
    \\Odd;name\\ : string := \"a;b\"\"c\"
  );
  port (
    clk    : in  std_ulogic;
    signal data : in  std_ulogic_vector(WIDTH - 1 downto 0) := (others => '1');
    result : out std_ulogic_vector bus
  );
end entity Rotator;";

    #[test]
    fn comments_become_spaces_and_literals_stay() {
        let text = "a <= \"--x\"; -- note\nb <= '-'; /* c\n d */ e <= \\x--\\;";
        let stripped = strip_comments(text);
        assert_eq!(stripped.len(), text.len());
        assert_eq!(
            stripped,
            "a <= \"--x\";        \nb <= '-';     \n      e <= \\x--\\;"
        );
        // An attribute tick is no character literal.
        assert_eq!(strip_comments("s'a'b -- c"), "s'a'b     ");
    }

    #[test]
    fn headers_give_generics_and_ports_as_written() {
        let h = header(&strip_comments(ROTATOR)).unwrap();
        let g: Vec<_> = h
            .generics
            .iter()
            .map(|i| (i.names.clone(), i.subtype.as_str(), i.default.as_deref()))
            .collect();
        assert_eq!(
            g,
            [
                (vec!["width".to_string()], "positive", Some("16")),
                (vec!["kind".into()], "shifter_kind", Some("logarithmic")),
                (vec!["pipeline".into()], "natural range 0 to 7", Some("0")),
                (
                    vec!["mask".into(), "fill".into()],
                    "std_ulogic_vector(WIDTH - 1 downto 0)",
                    Some("(others => '0')")
                ),
                (vec!["\\Odd;name\\".into()], "string", Some("\"a;b\"\"c\"")),
            ]
        );
        let p: Vec<_> = h
            .ports
            .iter()
            .map(|i| {
                (
                    i.names[0].as_str(),
                    i.subtype.as_str(),
                    i.default.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            p,
            [
                ("clk", "std_ulogic", None),
                (
                    "data",
                    "std_ulogic_vector(WIDTH - 1 downto 0)",
                    Some("(others => '1')")
                ),
                ("result", "std_ulogic_vector", None),
            ]
        );
        assert!(h.objects_only());
    }

    #[test]
    fn headers_without_clauses_and_with_generic_types() {
        assert_eq!(header("entity tb is end entity;"), Some(Header::default()));
        let h =
            header("entity e is generic (type t; n : natural := 1; function f return t) ; end;")
                .unwrap();
        assert_eq!(h.generics.len(), 3);
        assert!(!h.objects_only());
        let h = header("entity e is port(a : in bit); end;").unwrap();
        assert!(h.generics.is_empty());
        assert_eq!(h.ports[0].subtype, "bit");
        assert_eq!(header("architecture a of e is begin end;"), None);
    }

    /// Headers shaped like those of corpus designs bitonic_sorter, dp_ram
    /// and sat_audio: the constants a probe can declare next to generics
    /// that are no constants.
    #[test]
    fn constants_beside_generic_types_subprograms_and_packages() {
        let h = header(
            "entity e is generic (
               type element_t;
               function less(a, b : element_t) return boolean;
               UP : boolean;
               W : element_t;
               V : bit_vector(0 to 3);
               D : integer_vector(0 to W'length);
               pure function \"+\"(a, b : element_t) return element_t;
               impure function \\Rnd\\ return natural;
               procedure step;
               package fx is new work.fixed_g generic map (<>);
               N : fx.word_t;
               M : natural range 0 to elementx_t'high
             );
             end;",
        )
        .unwrap();
        let names: Vec<&str> = h.generics.iter().map(|g| g.names[0].as_str()).collect();
        assert_eq!(
            names,
            [
                "element_t",
                "less",
                "up",
                "w",
                "v",
                "d",
                "\"+\"",
                "\\Rnd\\",
                "step",
                "fx",
                "n",
                "m"
            ]
        );
        let (kept, excluded) = h.declarable();
        let kept: Vec<&str> = kept.iter().map(|g| g.names[0].as_str()).collect();
        assert_eq!(kept, ["up", "v", "m"]);
        assert_eq!(excluded, ["w", "d", "n"]);
        let only_constants =
            header("entity e is generic (a : natural; b : bit_vector(a downto 0)); end;");
        assert_eq!(only_constants.unwrap().declarable().1, Vec::<String>::new());
    }

    #[test]
    fn identifiers_outside_literals() {
        let words: Vec<String> =
            identifiers("t(\"abc\" & 'x', 16#FF#, 2.0e3, \\Ext\\) range s'high").collect();
        assert_eq!(words, ["t", "\\Ext\\", "range", "s", "high"]);
    }

    #[test]
    fn pathnames_start_at_the_instance_of_the_top() {
        assert_eq!(
            pathname(":lane_array:lane(0):unit", "width").as_deref(),
            Some(".conform_wrap.conform_dut.lane(0).unit.width")
        );
        assert_eq!(
            pathname(":top", "n").as_deref(),
            Some(".conform_wrap.conform_dut.n")
        );
        assert_eq!(
            pathname(":t:g(':'):\\A:b\\", "x").as_deref(),
            Some(".conform_wrap.conform_dut.g(':').\\A:b\\.x")
        );
        assert_eq!(pathname("t:u", "x"), None);
    }

    #[test]
    fn values_choose_how_a_probe_prints() {
        assert_eq!(Show::of("\"0101\""), Some(Show::Chars));
        assert_eq!(Show::of("'1'"), Some(Show::Image));
        assert_eq!(Show::of("5000000 fs"), Some(Show::Image));
        assert_eq!(Show::of("logarithmic"), Some(Show::Image));
        assert_eq!(Show::of("?"), None);
        assert_eq!(Show::of(""), None);
    }

    #[test]
    fn overrides_become_expressions() {
        assert_eq!(override_value("8", "8"), "8");
        assert_eq!(override_value("FWFT", ""), "FWFT");
        assert_eq!(override_value("7ns", "7000000 fs"), "7 ns");
        assert_eq!(override_value("-2us", ""), "-2 us");
        assert_eq!(override_value("97.25", "?"), "97.25");
        assert_eq!(override_value("Zz9(", "\"Zz9(\""), "\"Zz9(\"");
        assert_eq!(override_value("HELLO", "\"HELLO\""), "\"HELLO\"");
        assert_eq!(override_value("a\"b", "\"?\""), "\"a\"\"b\"");
        assert_eq!(override_value("16#FF#", ""), "16#FF#");
    }

    fn rotator_probe() -> Probe {
        let h = header(&strip_comments(ROTATOR)).unwrap();
        Probe {
            path: ":lane_array:lane(0):unit".into(),
            library: "gen_lib".into(),
            context: "library ieee;\nuse ieee.std_logic_1164.all;\nuse work.gen_pkg.all;\n".into(),
            generics: h.generics,
            show: [
                ("width".to_string(), Show::Image),
                ("kind".into(), Show::Image),
                ("mask".into(), Show::Chars),
            ]
            .into(),
        }
    }

    #[test]
    fn a_probe_declares_every_generic_and_reports_the_shown_ones() {
        let text = probe(3, &rotator_probe()).unwrap();
        let expected = include_str!("testdata/probe.vhd");
        assert_eq!(text, expected, "{text}");
    }

    #[test]
    fn the_wrapper_associates_every_generic_and_port() {
        let h = header(&strip_comments(ROTATOR)).unwrap();
        let mut root = Root {
            library: "gen_lib".into(),
            unit: "rotator".into(),
            configuration: false,
            architecture: Some("rtl".into()),
            context: "library ieee;\nuse ieee.std_logic_1164.all;\nuse work.gen_pkg.all;\n".into(),
            header: h,
            values: [("width".to_string(), "4".to_string())].into(),
        };
        let text = wrapper(&root, &[(1, "gen_lib"), (2, "other_lib"), (3, "other_lib")]).unwrap();
        let expected = include_str!("testdata/wrapper.vhd");
        assert_eq!(text, expected, "{text}");
        // A configuration top is instantiated by its configuration.
        root.configuration = true;
        root.unit = "rotator_cfg".into();
        assert!(
            wrapper(&root, &[])
                .unwrap()
                .contains("conform_dut : configuration work.rotator_cfg\n")
        );
        // A generic type cannot be declared again.
        root.header.generics.push(item("type t").unwrap());
        assert_eq!(wrapper(&root, &[]), None);
        // Nor a generic with no value.
        root.header.generics.pop();
        root.header.generics[0].default = None;
        root.values.clear();
        assert_eq!(wrapper(&root, &[]), None);
    }

    /// Reports as both tools print them, recorded from the wrapper and probe
    /// of `testdata/probe_run.vhd`, which this module generated. A string
    /// holding `NUL`, whose image is no character literal, is `?`. NVC
    /// 1.23.1 prints the image of the extended identifier `\Ext\` in lower
    /// case, which LRM 16.2.2 does not allow, as extended identifiers are
    /// distinct by case (LRM 15.4.3).
    #[test]
    fn reports_are_read_from_both_tools() {
        let nvc = include_str!("testdata/probe_run.nvc.txt");
        let ghdl = include_str!("testdata/probe_run.ghdl.txt");
        let expected = |ext| {
            vec![
                (":top:u", "w", "5"),
                (":top:u", "k", "1"),
                (":top:u", "v", "\"11111\""),
                (":top:u", "s", "\"hi\""),
                (":top:u", "t", "3000000 fs"),
                (":top:u", "q", "'Z'"),
                (":top:u", "e", ext),
                (":top:u", "z", "?"),
            ]
        };
        for (output, ext) in [(nvc, "\\ext\\"), (ghdl, "\\Ext\\")] {
            let got = reports(output);
            let got: Vec<_> = got
                .iter()
                .map(|(p, n, v)| (p.as_str(), n.as_str(), v.as_str()))
                .collect();
            assert_eq!(got, expected(ext), "{output}");
        }
        assert_eq!(reports("conform-generic :t\n** Note: x"), []);
    }
}
