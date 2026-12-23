//! Facts from GHDL 6.1.0: the output of one
//! `ghdl --elab-run ... TOP --disp-tree=port --dump-rti --stop-time=0fs`,
//! which prints the design tree with port modes, then the run-time
//! information (RTI) of every elaborated scope.
//!
//! The tree gives the port modes. The RTI gives everything else: one line per
//! scope or object, nested by indentation. A root `architecture` line holds
//! its `entity` line, which holds the generics and ports; an `instance` holds
//! an `architecture`, or a `component` that holds one when the component is
//! bound; a `for_generate` holds one `generate_body` per value with an
//! `iterator` line giving it; an `if_generate` or `case_generate` holds the
//! one generated body, named by its alternative label, or `B<n>` when the
//! alternative has none. Objects read `KIND, D=n, sloc=l:c; name: subtype :=
//! value`, and subtypes and types `KIND: name is definition`.
use super::facts::{self, Facts, Kind, UNBOUND, UNKNOWN, literal, parenthesised, range, split_top};

/// The facts in `output`, or why there are none.
pub fn facts(output: &str) -> Result<Facts, String> {
    let (tree, rti) = output
        .split_once("DISP_RTI.Disp_All:")
        .ok_or("no RTI dump in the output")?;
    let nodes = parse_rti(rti);
    let root = nodes
        .iter()
        .position(|n| n.indent == 0 && n.kind == "architecture")
        .ok_or("no root architecture in the RTI dump")?;
    let mut out = Facts::default();
    let walker = Walker { nodes: &nodes };
    let entity = walker
        .entity_of(root)
        .ok_or("root architecture without entity")?;
    let path = format!(":{}", nodes[entity].name);
    walker.design_entity(root, &path, &mut out);
    for (path, name, mode) in port_modes(tree) {
        if out.get(Kind::Port, &path, &name).is_some() {
            out.add(Kind::Port, &path, &name, &mode);
        }
    }
    Ok(out)
}

#[derive(Debug)]
struct Node {
    indent: usize,
    /// `architecture`, `signal`, `subtype_array`... without `ghdl_rtik_`.
    kind: String,
    /// The label or simple name, in lower case as GHDL prints it.
    name: String,
    /// The subtype of an object, or the definition of a type or subtype.
    ty: String,
    /// The value of an object after `:=`.
    value: String,
    parent: Option<usize>,
    children: Vec<usize>,
}

fn parse_rti(text: &str) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for line in text.lines() {
        let indent = line.len() - line.trim_start_matches(' ').len();
        let Some(rest) = line[indent..].strip_prefix("ghdl_rtik_") else {
            continue;
        };
        let (kind, rest) = match rest.find([',', ':']) {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, ""),
        };
        let (mut name, mut ty, mut value) = (String::new(), String::new(), String::new());
        if let Some((_, object)) = rest.split_once("; ") {
            // `name: subtype := value`
            let (n, rest) = object.split_once(": ").unwrap_or((object, ""));
            let (t, v) = rest.split_once(" := ").unwrap_or((rest, ""));
            (name, ty, value) = (n.to_string(), t.to_string(), v.to_string());
        } else if let Some(i) = rest.find(": ") {
            // `, D=1, sloc=l:c: label` or `: name is definition`
            let tail = &rest[i + 2..];
            match tail.split_once(" is ") {
                Some((n, d)) if kind.contains("type") => {
                    (name, ty) = (n.to_string(), d.to_string());
                }
                _ => name = tail.to_string(),
            }
        } else if let Some(tail) = rest.strip_prefix(": ") {
            name = tail.to_string();
        }
        while stack.last().is_some_and(|&top| nodes[top].indent >= indent) {
            stack.pop();
        }
        let id = nodes.len();
        let parent = stack.last().copied();
        if let Some(p) = parent {
            nodes[p].children.push(id);
        }
        nodes.push(Node {
            indent,
            kind: kind.to_string(),
            name: name.trim().to_string(),
            ty,
            value,
            parent,
            children: Vec::new(),
        });
        stack.push(id);
    }
    nodes
}

struct Walker<'a> {
    nodes: &'a [Node],
}

impl Walker<'_> {
    fn children(&self, id: usize) -> impl Iterator<Item = &Node> + '_ {
        self.nodes[id].children.iter().map(|&c| &self.nodes[c])
    }

    /// The first node of `kind` below `id`, depth first.
    fn first_descendant(&self, id: usize, kind: &str) -> Option<usize> {
        self.nodes[id].children.iter().find_map(|&c| {
            if self.nodes[c].kind == kind {
                Some(c)
            } else {
                self.first_descendant(c, kind)
            }
        })
    }

    fn entity_of(&self, arch: usize) -> Option<usize> {
        self.nodes[arch]
            .children
            .iter()
            .copied()
            .find(|&c| self.nodes[c].kind == "entity")
    }

    /// An architecture `arch` and its entity bound at `path`.
    fn design_entity(&self, arch: usize, path: &str, out: &mut Facts) {
        out.add(Kind::Scope, path, "", "");
        let Some(entity) = self.entity_of(arch) else {
            out.add(
                Kind::Instance,
                path,
                "",
                &format!("?({})", unit_name(&self.nodes[arch].name)),
            );
            return;
        };
        let e = &self.nodes[entity];
        out.add(
            Kind::Instance,
            path,
            "",
            &format!(
                "{}({})",
                unit_name(&e.name),
                unit_name(&self.nodes[arch].name)
            ),
        );
        for &c in &e.children {
            let n = &self.nodes[c];
            match n.kind.as_str() {
                "generic" => {
                    // GHDL prints a real of integral value without a point.
                    let v = if self.is_float(&n.ty, c, 0) {
                        UNKNOWN.to_string()
                    } else {
                        value(&n.value)
                    };
                    out.add(Kind::Generic, path, &n.name, &v);
                }
                "port" => {
                    out.add(Kind::Port, path, &n.name, UNKNOWN);
                    out.add(Kind::Bounds, path, &n.name, &self.bounds(&n.ty, c));
                }
                _ => {}
            }
        }
        self.statements(arch, path, out);
    }

    /// The declarations and statements of the scope `id` at `path`.
    fn statements(&self, id: usize, path: &str, out: &mut Facts) {
        for &c in &self.nodes[id].children {
            let n = &self.nodes[c];
            match n.kind.as_str() {
                "signal" => {
                    out.add(Kind::Signal, path, &n.name, "");
                    out.add(Kind::Bounds, path, &n.name, &self.bounds(&n.ty, c));
                }
                "block" => {
                    let inner = format!("{path}:{}", n.name);
                    out.add(Kind::Scope, &inner, "", "");
                    self.statements(c, &inner, out);
                }
                "instance" => {
                    let inner = format!("{path}:{}", n.name);
                    self.instance(c, &inner, out);
                }
                "for_generate" => {
                    for &body in &n.children {
                        let index = self
                            .children(body)
                            .find(|b| b.kind == "iterator")
                            .map_or(UNKNOWN.to_string(), |i| literal(&i.value));
                        let inner = format!("{path}:{}({index})", n.name);
                        out.add(Kind::Scope, &inner, "", "");
                        self.statements(body, &inner, out);
                    }
                }
                "if_generate" | "case_generate" => {
                    let inner = format!("{path}:{}", n.name);
                    for &body in &n.children {
                        out.add(Kind::Scope, &inner, "", "");
                        if let Some(label) = alternative_label(&self.nodes[body].name) {
                            out.add(Kind::Alternative, &inner, "", label);
                        }
                        self.statements(body, &inner, out);
                    }
                }
                _ => {}
            }
        }
    }

    /// A component or entity instantiation statement `id` at `path`.
    fn instance(&self, id: usize, path: &str, out: &mut Facts) {
        for &c in &self.nodes[id].children {
            match self.nodes[c].kind.as_str() {
                "architecture" => return self.design_entity(c, path, out),
                "component" => {
                    // GHDL indents the bound architecture one column deeper
                    // than the component's generics and ports, so it nests
                    // under the last of them.
                    let arch = self.first_descendant(c, "architecture");
                    match arch {
                        Some(arch) => return self.design_entity(arch, path, out),
                        None => {
                            // An unbound component instance has no block
                            // (LRM 14.5.4); GHDL keeps the component's ports.
                            out.add(Kind::Instance, path, "", UNBOUND);
                            return;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The definition of the type or subtype `name` visible from node `from`:
    /// declared in an enclosing scope or, failing that, in any package.
    fn definition(&self, name: &str, from: usize) -> Option<&Node> {
        let is_type = |n: &&Node| n.kind.contains("type") && n.name == name;
        let mut at = self.nodes[from].parent;
        while let Some(id) = at {
            if let Some(n) = self.children(id).find(is_type) {
                return Some(n);
            }
            at = self.nodes[id].parent;
        }
        let mut found = self.nodes.iter().filter(is_type);
        let first = found.next()?;
        // Two packages declaring the name differently leave it unknown.
        found.all(|n| n.ty == first.ty).then_some(first)
    }

    /// Whether the subtype indication `ty` of the object `from` denotes a
    /// floating-point subtype: a scalar subtype whose bounds GHDL prints
    /// with a point or an exponent, as for REAL. A user floating type with
    /// integral bounds is not recognised; its values with a fractional part
    /// are unknown by [`value`] all the same.
    fn is_float(&self, ty: &str, from: usize, depth: usize) -> bool {
        let ty = ty.trim();
        if depth > 16 || ty.contains('(') {
            return false;
        }
        let mark = ty.split(' ').next().unwrap_or(ty);
        let Some(def) = self.definition(mark, from) else {
            return false;
        };
        if def.kind.starts_with("type_f") {
            return true;
        }
        if def.kind != "subtype_scalar" {
            return false;
        }
        match def.ty.split_once(" range ") {
            Some((base, _)) if base.trim() != mark => self.is_float(base, from, depth + 1),
            _ => def
                .ty
                .split(" to ")
                .next()
                .is_some_and(|l| l.contains('.') || l.contains("e+") || l.contains("e-")),
        }
    }

    /// The normalised bounds of subtype indication `ty` of the object `from`.
    fn bounds(&self, ty: &str, from: usize) -> String {
        self.bounds_depth(ty, from, 0)
    }

    fn bounds_depth(&self, ty: &str, from: usize, depth: usize) -> String {
        if depth > 16 {
            return UNKNOWN.to_string();
        }
        let ty = ty.trim();
        // `integer range 0 to 9` is a scalar subtype.
        if ty.contains(" range ") && !ty.contains('(') {
            return "-".to_string();
        }
        let (mark, groups, element) = split_indication(ty);
        if !groups.is_empty() {
            // `mark (r1) (r2) of element`: one group per array level, the
            // later ones constraining the element subtypes of `mark`.
            let mut levels = String::new();
            for g in &groups {
                match index_ranges(g) {
                    Some(r) => levels.push_str(&format!("({r})")),
                    None => return UNKNOWN.to_string(),
                }
            }
            let mut element = match element {
                Some(e) => Some(e.to_string()),
                None => self.element_of(mark, from, depth),
            };
            for _ in 1..groups.len() {
                element = element.and_then(|e| self.element_of(&e, from, depth + 1));
            }
            return match element {
                Some(e) => match self.bounds_depth(&e, from, depth + 1).as_str() {
                    "-" => levels,
                    inner => format!("{levels}{inner}"),
                },
                None => UNKNOWN.to_string(),
            };
        }
        let Some(def) = self.definition(mark, from) else {
            return UNKNOWN.to_string();
        };
        match def.kind.as_str() {
            "type_record" | "subtype_record" => "record".to_string(),
            "type_array" | "subtype_unbounded_array" | "subtype_unbounded_record" => {
                UNKNOWN.to_string()
            }
            k if k.starts_with("type_") || k == "subtype_scalar" => "-".to_string(),
            "subtype_alias" if def.ty.trim() != mark => self.bounds_depth(&def.ty, from, depth + 1),
            "subtype_array" if def.ty.trim() != mark => self.bounds_depth(&def.ty, from, depth + 1),
            _ => UNKNOWN.to_string(),
        }
    }

    /// The element subtype of the array type or subtype `mark`.
    fn element_of(&self, mark: &str, from: usize, depth: usize) -> Option<String> {
        if depth > 16 {
            return None;
        }
        let def = self.definition(mark, from)?;
        let (inner, _, element) = split_indication(&def.ty);
        if let Some(e) = element {
            return Some(e.to_string());
        }
        // `std_logic_vector is std_ulogic_vector`: the element of the base.
        (inner != mark).then(|| self.element_of(inner, from, depth + 1))?
    }
}

/// Splits `mark (ranges) (ranges) of element`, or `array (ranges) of
/// element`, into the mark, the parenthesised groups and the element.
fn split_indication(ty: &str) -> (&str, Vec<&str>, Option<&str>) {
    let ty = ty.trim();
    let (head, element) = match ty.find(") of ") {
        Some(i) => (&ty[..=i], Some(ty[i + 5..].trim())),
        None => (ty, None),
    };
    let Some(open) = head.find(" (") else {
        return (head, Vec::new(), element);
    };
    let mut groups = Vec::new();
    let mut at = open + 1;
    while let Some((inner, end)) = parenthesised(head, at) {
        groups.push(inner);
        match head[end..].find('(') {
            Some(next) if head[end..end + next].trim().is_empty() => at = end + next,
            _ => break,
        }
    }
    (head[..open].trim(), groups, element)
}

/// `27 downto 0, 'U' to '-'` in normal form; `None` for an unconstrained
/// index (`natural range <>`).
fn index_ranges(text: &str) -> Option<String> {
    let mut out = Vec::new();
    for part in split_top(text, ',') {
        if part.ends_with("<>") {
            return None;
        }
        let (l, dir, r) = if let Some((l, r)) = part.split_once(" downto ") {
            (l, "downto", r)
        } else {
            let (l, r) = part.split_once(" to ")?;
            (l, "to", r)
        };
        out.push(range(l, dir, r));
    }
    Some(out.join(", "))
}

/// The alternative label of a generated body: GHDL prints the user's label
/// in lower case and names an unlabelled alternative `B<n>`.
fn alternative_label(name: &str) -> Option<&str> {
    let unlabelled = name.is_empty()
        || (name.starts_with('B')
            && name.len() > 1
            && name[1..].bytes().all(|b| b.is_ascii_digit()));
    (!unlabelled).then_some(name)
}

/// A generic value in normal form. GHDL prints an array of characters as a
/// string literal, other composite values as an aggregate or a chain of `&`;
/// those have no normal form yet and are unknown. Scalars are in the form of
/// [`facts::value`](super::facts::value).
fn value(text: &str) -> String {
    let text = text.trim();
    let string = text.starts_with('"') && text.ends_with('"');
    if text.is_empty() || (!string && (text.starts_with('(') || text.contains(" & "))) {
        return UNKNOWN.to_string();
    }
    facts::value(text)
}

/// The name of an entity or architecture as written. GHDL 6.1.0 copies a
/// design entity that has a generic type for each instance and names the
/// copies `leafO1(rtlO2)`, in the RTI dump and the tree alike. It prints
/// basic identifiers in lower case, so a capital `O` followed by digits at
/// the end of a basic identifier is such a suffix.
fn unit_name(name: &str) -> &str {
    if name.ends_with('\\') {
        return name;
    }
    let digits = name.trim_end_matches(|c: char| c.is_ascii_digit());
    match digits.strip_suffix('O') {
        Some(base) if digits.len() < name.len() && !base.is_empty() => base,
        _ => name,
    }
}

/// `(path, port, mode)` for every port of a design entity in the
/// `--disp-tree=port` output: lines `+-name [kind]` nested two columns per
/// level. Entity and architecture lines add no path element.
fn port_modes(tree: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    // (depth, path element or None, kind)
    let mut stack: Vec<(usize, Option<String>, String)> = Vec::new();
    let mut root_seen = false;
    for line in tree.lines() {
        let body = line.trim_start_matches(['|', ' ', '+', '`', '-']);
        let depth = (line.len() - body.len()) / 2;
        let Some((name, kind)) = body.strip_suffix(']').and_then(|b| b.split_once(" [")) else {
            continue;
        };
        // Diagnostics before the tree can end in `[-Wbinding]`.
        // An extended identifier may hold a space.
        if facts::find_outside(name, ' ').is_some()
            || (!root_seen && (depth != 0 || kind != "entity"))
        {
            continue;
        }
        if depth == 0 {
            if root_seen {
                break; // the package list after the tree
            }
            root_seen = true;
        }
        while stack.last().is_some_and(|(d, _, _)| *d >= depth) {
            stack.pop();
        }
        let path = || -> String {
            let mut p = String::new();
            for (_, element, _) in &stack {
                if let Some(e) = element {
                    p.push(':');
                    p.push_str(e);
                }
            }
            p
        };
        if let Some(mode) = kind.strip_prefix("port ") {
            if stack.last().is_some_and(|(_, _, k)| k == "entity") {
                out.push((path(), name.to_string(), mode.to_string()));
            }
            continue;
        }
        let element = match kind {
            "arch" => None,
            "entity" if depth == 0 => Some(name.to_string()),
            "entity" => None,
            _ => Some(name.to_string()),
        };
        stack.push((depth, element, kind.to_string()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANE_ARRAY: &str = include_str!("testdata/lane_array.ghdl.txt");
    const CHECKSUM_FAST: &str = include_str!("testdata/checksum_fast.ghdl.txt");

    #[test]
    fn lane_array_hierarchy_generics_and_bounds() {
        let f = facts(LANE_ARRAY).unwrap();
        let has = |line: &str| f.lines().iter().any(|l| l == line);
        for line in [
            "instance :lane_array lane_array(structural)",
            "generic :lane_array lanes 3",
            "generic :lane_array base_width 4",
            "port :lane_array data_in in",
            "port :lane_array checksum out",
            "bounds :lane_array data_in (27 downto 0)",
            "bounds :lane_array amount (7 downto 0)",
            "bounds :lane_array checksum -",
            "signal :lane_array lane_parity",
            "bounds :lane_array lane_parity (0 to 2)",
            "scope :lane_array:lane(2)",
            "instance :lane_array:lane(1):unit rotator(rtl)",
            "generic :lane_array:lane(1):unit width 8",
            "generic :lane_array:lane(1):unit kind barrel",
            "generic :lane_array:lane(2):unit pipeline 2",
            "bounds :lane_array:lane(0):unit amount (1 downto 0)",
            "bounds :lane_array:lane(0):unit levels (0 to 2)(3 downto 0)",
            "alternative :lane_array:lane(0):unit:impl log_impl",
            "alternative :lane_array:lane(1):unit:impl mux_impl",
            "alternative :lane_array:lane(2):unit:out_stage deep",
            "scope :lane_array:lane(0):unit:impl:level(1):bits(3)",
            "signal :lane_array:lane(2):unit:out_stage pipe",
            "bounds :lane_array:lane(2):unit:out_stage pipe (1 to 2)(15 downto 0)",
            "scope :lane_array:lane(2):unit:out_stage:shift(2)",
            "scope :lane_array:multi",
        ] {
            assert!(has(line), "missing {line}\n{}", f.lines().join("\n"));
        }
        // The unlabelled alternatives (`B1`, `B3`) give no alternative fact.
        assert!(
            f.get(Kind::Alternative, ":lane_array:lane(2):unit:impl", "")
                .is_none()
        );
        assert!(f.get(Kind::Alternative, ":lane_array:multi", "").is_none());
        assert!(
            f.get(Kind::Scope, ":lane_array:lane(1):unit:impl:level(0)", "")
                .is_none()
        );
        assert_eq!(f.unknown(), 0, "{}", f.lines().join("\n"));
    }

    #[test]
    fn component_instances_take_the_configured_entity() {
        let f = facts(CHECKSUM_FAST).unwrap();
        let get = |kind, path: &str, name: &str| f.get(kind, path, name).map(str::to_string);
        let inst = |path: &str| get(Kind::Instance, path, "");
        assert_eq!(inst(":checksum").as_deref(), Some("checksum(structural)"));
        assert_eq!(
            inst(":checksum:stage(1):add").as_deref(),
            Some("adder(lookahead)")
        );
        assert_eq!(
            inst(":checksum:stage(2):add").as_deref(),
            Some("adder_rev(gates)")
        );
        assert_eq!(
            inst(":checksum:stage(3):add").as_deref(),
            Some("adder_rev(gates)")
        );
        assert_eq!(
            inst(":checksum:stage(4):add").as_deref(),
            Some("adder(ripple)")
        );
        assert_eq!(
            inst(":checksum:post:flagger").as_deref(),
            Some("status_flags(rtl)")
        );
        assert_eq!(
            get(Kind::Generic, ":checksum:stage(2):add", "n").as_deref(),
            Some("12")
        );
        assert_eq!(
            get(Kind::Bounds, ":checksum:stage(2):add", "total").as_deref(),
            Some("(11 downto 0)")
        );
        assert_eq!(
            get(Kind::Bounds, ":checksum", "acc").as_deref(),
            Some("(0 to 4)(11 downto 0)")
        );
        assert_eq!(
            get(Kind::Port, ":checksum:stage(2):add", "carry_in").as_deref(),
            Some("in")
        );
        assert_eq!(
            get(Kind::Bounds, ":checksum", "tally").as_deref(),
            Some("-")
        );
        assert!(
            f.get(Kind::Scope, ":checksum:stage(2):add:carries(11)", "")
                .is_some()
        );
    }

    /// Lines of GHDL 6.1.0's output for corpus top `tree_adder` 4, cut down
    /// to one object whose element subtype is constrained by a second group.
    #[test]
    fn a_second_constraint_group_bounds_the_element() {
        let output = "popcount_sum [entity]\n`-rtl [arch]\n  +-words [signal]\n\
            DISP_RTI.Disp_All: ghdl_rtik_top\n\
            ghdl_rtik_package, D=1, sloc=1:1: standard\n \
            ghdl_rtik_type_e8: std_ulogic is ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-')\n \
            ghdl_rtik_type_array: std_ulogic_vector is array (natural range <>) of std_ulogic\n\
            ghdl_rtik_package, D=1, sloc=3:9: tree_pkg\n \
            ghdl_rtik_type_array: word_array is array (natural range <>) of std_ulogic_vector\n\
            ghdl_rtik_architecture, D=1, sloc=61:14: rtl\n \
            ghdl_rtik_entity, D=1, sloc=50:8: popcount_sum\n \
            ghdl_rtik_signal, D=1, sloc=63:10; words: word_array (0 to 11) (5 downto 0) := (\"UUUUUU\")\n";
        let f = facts(output).unwrap();
        assert_eq!(
            f.get(Kind::Bounds, ":popcount_sum", "words"),
            Some("(0 to 11)(5 downto 0)")
        );
    }

    /// An unbound component instance, as GHDL 6.1.0 prints it for corpus top
    /// `soc_config` 2: the component and its ports, with no architecture.
    #[test]
    fn an_unbound_component_instance_is_reported() {
        let output = "soc_top [entity]\n`-rtl [arch]\n  `-u_trace [instance]\n\
            DISP_RTI.Disp_All: ghdl_rtik_top\n\
            ghdl_rtik_architecture, D=1, sloc=60:14: rtl\n \
            ghdl_rtik_entity, D=1, sloc=5:8: soc_top\n \
            ghdl_rtik_instance, sloc=101:3: u_trace\n  \
            ghdl_rtik_component: trace_port_c\n   \
            ghdl_rtik_port, D=2, sloc=46:11; clk: std_ulogic := 'U'\n";
        let f = facts(output).unwrap();
        assert_eq!(
            f.get(Kind::Instance, ":soc_top:u_trace", ""),
            Some("unbound")
        );
        assert!(f.get(Kind::Scope, ":soc_top:u_trace", "").is_none());
        assert!(f.get(Kind::Port, ":soc_top:u_trace", "clk").is_none());
    }

    /// GHDL 6.1.0's output for `testdata/probe.vhd`: generics of every kind,
    /// string, record and array-of-record signals, an unbound instance, a
    /// case generate block without statements and a block with a header.
    #[test]
    fn probe_values_and_bounds() {
        let f = facts(include_str!("testdata/probe.ghdl.txt")).unwrap();
        let get = |kind, path: &str, name: &str| f.get(kind, path, name).map(str::to_string);
        let g = |path: &str, name: &str| get(Kind::Generic, path, name);
        let b = |path: &str, name: &str| get(Kind::Bounds, path, name);
        // Reals, also those printed without a point, are unknown.
        for name in ["r", "r2", "r3"] {
            assert_eq!(g(":probe_top:de", name).as_deref(), Some("?"));
            assert_eq!(g(":probe_top:df", name).as_deref(), Some("?"));
        }
        assert_eq!(g(":probe_top:de", "t").as_deref(), Some("2000000000 fs"));
        assert_eq!(g(":probe_top:df", "t").as_deref(), Some("5000000 fs"));
        assert_eq!(g(":probe_top:de", "s").as_deref(), Some("\"xy\""));
        assert_eq!(g(":probe_top:de", "n").as_deref(), Some("1"));
        assert_eq!(b(":probe_top:de", "str").as_deref(), Some("(1 to 3)"));
        assert_eq!(b(":probe_top:de", "rts").as_deref(), Some("(3 downto 1)"));
        assert_eq!(b(":probe_top:de", "sc").as_deref(), Some("-"));
        assert_eq!(b(":probe_top:de", "o").as_deref(), Some("record"));
        assert_eq!(b(":probe_top:de", "pa").as_deref(), Some("(0 to 1)record"));
        assert_eq!(
            get(Kind::Instance, ":probe_top:um", "").as_deref(),
            Some("unbound")
        );
        assert!(get(Kind::Scope, ":probe_top:um", "").is_none());
        assert_eq!(
            get(Kind::Alternative, ":probe_top:cg", "").as_deref(),
            Some("c_one")
        );
        assert!(get(Kind::Scope, ":probe_top:blk", "").is_some());
        // The generics and ports of a block header are not extracted.
        assert!(g(":probe_top:blk", "bg").is_none());
        assert!(get(Kind::Port, ":probe_top:blk", "bp").is_none());
    }

    /// GHDL 6.1.0's output for `testdata/probe2.vhd`: extended identifiers
    /// keep their case, and a string printed `"a"b"` is unknown.
    #[test]
    fn probe2_extended_identifiers_and_quotes() {
        let f = facts(include_str!("testdata/probe2.ghdl.txt")).unwrap();
        let get = |kind, path: &str, name: &str| f.get(kind, path, name).map(str::to_string);
        let (up, low) = (":probe2_top:\\U1\\", ":probe2_top:\\u1\\");
        assert_eq!(get(Kind::Generic, up, "m").as_deref(), Some("\\Ext\\"));
        assert_eq!(get(Kind::Generic, low, "m").as_deref(), Some("\\ext\\"));
        assert_eq!(get(Kind::Generic, up, "s").as_deref(), Some("?"));
        assert_eq!(get(Kind::Generic, up, "t").as_deref(), Some("-3000 fs"));
        assert_eq!(
            get(Kind::Instance, up, "").as_deref(),
            Some("\\Leaf\\(\\Arch\\)")
        );
        assert_eq!(get(Kind::Port, low, "\\D\\").as_deref(), Some("in"));
        assert_eq!(
            get(Kind::Bounds, up, "\\Sig\\").as_deref(),
            Some("(2 downto 0)")
        );
        assert_eq!(
            get(Kind::Bounds, up, "\\sig\\").as_deref(),
            Some("(3 downto 0)")
        );
        assert!(get(Kind::Scope, ":probe2_top:\\Blk\\", "").is_some());
    }

    /// A generic of a floating type declared by the design (`type_f64`) is
    /// unknown, also when GHDL prints its value without a point.
    #[test]
    fn a_user_floating_type_is_unknown() {
        let output = "t [entity]\n`-rtl [arch]\n\
            DISP_RTI.Disp_All: ghdl_rtik_top\n\
            ghdl_rtik_package, D=1, sloc=1:1: p\n \
            ghdl_rtik_type_f64: ratio is 0 to 1\n \
            ghdl_rtik_subtype_scalar, D=0: count is 0 to 9\n\
            ghdl_rtik_architecture, D=1, sloc=5:14: rtl\n \
            ghdl_rtik_entity, D=1, sloc=4:8: t\n  \
            ghdl_rtik_generic, D=1, sloc=4:20; r: ratio := 1\n  \
            ghdl_rtik_generic, D=1, sloc=4:40; c: count := 1\n";
        let f = facts(output).unwrap();
        assert_eq!(f.get(Kind::Generic, ":t", "r"), Some("?"));
        assert_eq!(f.get(Kind::Generic, ":t", "c"), Some("1"));
    }

    /// Scalar subtypes with a range constraint are scalars; a type that two
    /// packages declare differently has unknown bounds.
    #[test]
    fn scalar_ranges_and_conflicting_package_types() {
        let output = "t [entity]\n`-rtl [arch]\n\
            DISP_RTI.Disp_All: ghdl_rtik_top\n\
            ghdl_rtik_package, D=1, sloc=1:1: standard\n \
            ghdl_rtik_subtype_scalar, D=0: integer is -2147483648 to 2147483647\n \
            ghdl_rtik_type_e8: bit is ('0', '1')\n \
            ghdl_rtik_type_array: bit_vector is array (natural range <>) of bit\n\
            ghdl_rtik_package, D=1, sloc=1:1: p1\n \
            ghdl_rtik_subtype_array: word is bit_vector (7 downto 0)\n\
            ghdl_rtik_package, D=1, sloc=1:1: p2\n \
            ghdl_rtik_subtype_array: word is bit_vector (3 downto 0)\n\
            ghdl_rtik_package, D=1, sloc=1:1: p3\n \
            ghdl_rtik_subtype_array: half is bit_vector (1 downto 0)\n\
            ghdl_rtik_architecture, D=1, sloc=5:14: rtl\n \
            ghdl_rtik_entity, D=1, sloc=4:8: t\n \
            ghdl_rtik_signal, D=1, sloc=6:10; sc: integer range 0 to 9 := 0\n \
            ghdl_rtik_signal, D=1, sloc=7:10; w: word := \"00000000\"\n \
            ghdl_rtik_signal, D=1, sloc=8:10; h: half := \"00\"\n";
        let f = facts(output).unwrap();
        assert_eq!(f.get(Kind::Bounds, ":t", "sc"), Some("-"));
        assert_eq!(f.get(Kind::Bounds, ":t", "w"), Some("?"));
        assert_eq!(f.get(Kind::Bounds, ":t", "h"), Some("(1 downto 0)"));
    }

    /// The start of GHDL 6.1.0's output for corpus top `soc_config` 2: a
    /// binding warning ending in `]` precedes the tree.
    #[test]
    fn port_modes_skip_diagnostics_before_the_tree() {
        let tree = "periph_bus.vhd:93:5:warning: instance \"u_mon\" of component \
            \"monitor_c\" is not bound [-Wbinding]\n    u_mon : component monitor_c;\n    ^\n\
            soc_top [entity]\n+-clk [port in]\n+-rdata [port out]\n`-rtl [arch]\n  \
            +-u_main [instance]\n  | +-tock [port in]\n  | +-tick [port in]\n  \
            | `-timer [entity]\n  |   +-tick [port out]\n  \
            |   `-rtl [arch]\n  `-u_off [instance]\n    +-x [port in]\n\
            std.standard [package]\n";
        assert_eq!(
            port_modes(tree),
            [
                (":soc_top".to_string(), "clk".to_string(), "in".to_string()),
                (
                    ":soc_top".to_string(),
                    "rdata".to_string(),
                    "out".to_string()
                ),
                (
                    ":soc_top:u_main".to_string(),
                    "tick".to_string(),
                    "out".to_string()
                ),
            ]
        );
    }

    /// Recorded from corpus top lexical_zoo 3: ports named by extended
    /// identifiers that hold a space.
    #[test]
    fn port_modes_of_extended_identifiers_with_spaces() {
        let tree = "periph [entity]\n+-clk [port in]\n+-\\bus addr\\ [port in]\n\
            +-\\bus rdata\\ [port out]\n`-rtl [arch]\n  +-\\tick count\\ [signal]\n";
        assert_eq!(
            port_modes(tree),
            [
                (":periph".to_string(), "clk".to_string(), "in".to_string()),
                (":periph".into(), "\\bus addr\\".into(), "in".into()),
                (":periph".into(), "\\bus rdata\\".into(), "out".into()),
            ]
        );
    }

    /// GHDL 6.1.0 names the copy of an entity with a generic type
    /// `dp_ramO1(rtlO2)` (corpus design dp_ram).
    #[test]
    fn copies_of_units_take_the_name_as_written() {
        assert_eq!(unit_name("dp_ramO1"), "dp_ram");
        assert_eq!(unit_name("rtlO50"), "rtl");
        assert_eq!(unit_name("rtl"), "rtl");
        assert_eq!(unit_name("o2"), "o2");
        assert_eq!(unit_name("O12"), "O12");
        assert_eq!(unit_name("\\AO1\\"), "\\AO1\\");
        assert_eq!(unit_name("leafO"), "leafO");
    }

    #[test]
    fn indications_and_labels() {
        assert_eq!(
            split_indication("level_array (0 to 2) of word"),
            ("level_array", vec!["0 to 2"], Some("word"))
        );
        assert_eq!(
            split_indication("array (natural range <>) of std_ulogic"),
            ("array", vec!["natural range <>"], Some("std_ulogic"))
        );
        assert_eq!(split_indication("word"), ("word", vec![], None));
        assert_eq!(
            split_indication("word_array (0 to 11) (5 downto 0)"),
            ("word_array", vec!["0 to 11", "5 downto 0"], None)
        );
        assert_eq!(
            index_ranges("'U' to '-', 3 downto 0").as_deref(),
            Some("'U' to '-', 3 downto 0")
        );
        assert_eq!(index_ranges("natural range <>"), None);
        assert_eq!(value("slot_gpio & slot_timer"), UNKNOWN);
        assert_eq!(value("(a => 1)"), UNKNOWN);
        assert_eq!(value("\"a & b\""), "\"a & b\"");
        assert_eq!(value("FWFT"), "fwft");
        assert_eq!(alternative_label("B12"), None);
        assert_eq!(alternative_label("b1"), Some("b1"));
        assert_eq!(alternative_label(""), None);
    }
}
