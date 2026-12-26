//! The mod's own variables: a field that only converted code changes becomes a `static` of the port, and one that
//! never changes is its value. One that anything else changes too stays Java, since the port's would be wrong.

use super::classes::{Ready, Used};
use super::java::kinds::{Kind, is_same};
use super::mixin::annotations;
use super::own::{Own, is, simple};
use super::{Finder, text, walk};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

/// A field: its class in [`Own`], and its name.
pub(super) type Field<'t> = (usize, &'t str);
/// Where a piece of code starts: its file and byte.
pub(super) type At = (usize, usize);

/// What became of the code that translators have written.
#[derive(Clone, Default)]
pub(super) struct Written {
    /// The changes of fields, the calls and the method references that are Rust now.
    pub converted: Vec<At>,
    /// The code that stayed Java, by its file: that wins, since code can be written in more than one place.
    pub kept: Vec<(usize, std::ops::Range<usize>)>,
    /// What it uses of the mod's classes.
    pub used: Vec<Used>,
    /// The code of the listeners, and what names a method as one.
    pub listeners: Vec<At>,
    pub given: Vec<At>,
}

impl Written {
    /// How much there is, for [`Written::cut`].
    pub fn len(&self) -> (usize, usize, usize) {
        (self.converted.len(), self.kept.len(), self.used.len())
    }

    /// Forgets what came after that: that code is written again, or not at all.
    pub fn cut(&mut self, (converted, kept, used): (usize, usize, usize)) {
        self.used.truncate(used);
        self.converted.truncate(converted);
        self.kept.truncate(kept);
    }

    /// Takes what came after that out of it.
    pub fn split(&mut self, (converted, kept, used): (usize, usize, usize)) -> Written {
        Written {
            converted: self.converted.split_off(converted),
            kept: self.kept.split_off(kept),
            used: self.used.split_off(used),
            ..Written::default()
        }
    }

    pub fn add(&mut self, other: Written) {
        self.converted.extend(other.converted);
        self.kept.extend(other.kept);
        self.used.extend(other.used);
        self.listeners.extend(other.listeners);
        self.given.extend(other.given);
    }
}

/// A variable of the port.
struct Variable {
    rust: String,
    /// `AtomicBool`, and what it starts as.
    ty: &'static str,
    initial: String,
    /// The Java class and field.
    java: String,
}

#[derive(Default)]
pub(super) struct State<'t> {
    variables: BTreeMap<Field<'t>, Variable>,
    constants: BTreeMap<Field<'t>, (String, Option<Kind>)>,
}

/// A number, `true` or `false`, or a sum of numbers, as Rust and whether it is a fraction. None for anything else.
fn value(e: Node, src: &str, levels: usize) -> Option<(String, bool)> {
    let t = text(e, src);
    let part = |name: &str| value(e.child_by_field_name(name)?, src, levels.checked_sub(1)?);
    match e.kind() {
        "true" | "false" => Some((t.to_string(), false)),
        "decimal_integer_literal" => Some((t.trim_end_matches(['L', 'l']).to_string(), false)),
        "decimal_floating_point_literal" => {
            let n = t.trim_end_matches(['f', 'F', 'd', 'D']);
            let n = if n.contains(['.', 'e', 'E']) { n.to_string() } else { format!("{n}.0") };
            (!n.starts_with('.') && !n.ends_with('.')).then_some((n, true))
        }
        "parenthesized_expression" => value(e.named_child(0)?, src, levels.checked_sub(1)?),
        "unary_expression" if text(e.child_by_field_name("operator")?, src) == "-" => {
            let (n, fraction) = part("operand")?;
            n.starts_with(|c: char| c.is_ascii_digit()).then(|| (format!("-{n}"), fraction))
        }
        "binary_expression" => {
            let op = text(e.child_by_field_name("operator")?, src);
            let ((a, x), (b, y)) = (part("left")?, part("right")?);
            // Beside a fraction, Java makes one of a whole number; and `true` is no number.
            let fits =
                matches!(op, "+" | "-" | "*") && x == y && ![&a, &b].iter().any(|n| matches!(n.as_str(), "true" | "false"));
            fits.then(|| (format!("({a} {op} {b})"), x))
        }
        _ => None,
    }
}

impl<'t> State<'t> {
    /// The fields of all classes that can be variables or constants of the port.
    pub fn new(own: &Own<'t>, nodes: &[Vec<Node<'t>>]) -> Self {
        let mut made: BTreeMap<&str, Vec<Node>> = BTreeMap::new();
        // Classes that code looks into by name: `Config.class`, but not for its logger.
        let mut looked_into = BTreeSet::new();
        for (file, nodes) in own.files.iter().zip(nodes) {
            for n in nodes {
                if n.kind() == "object_creation_expression" {
                    let ty = n.child_by_field_name("type").map_or("", |t| text(t, file.text));
                    made.entry(simple(ty)).or_default().push(*n);
                }
                if n.kind() == "class_literal" {
                    let call = n.parent().and_then(|args| args.parent());
                    let logger = call.and_then(|c| c.child_by_field_name("name")).map(|name| text(name, file.text));
                    if logger != Some("getLogger") {
                        looked_into.extend(n.named_child(0).map(|t| simple(text(t, file.text))));
                    }
                }
            }
        }
        let mut out = State::default();
        for (index, class) in own.classes().iter().enumerate() {
            let src = own.files[class.place.file].text;
            for (name, (field, declared)) in &class.declared {
                let ty = class.fields[name];
                let first = declared.child_by_field_name("value");
                // A mixin's `@Unique` says that it is the mod's own; others, that something else sets it.
                let annotated = annotations(*field, src).iter().any(|(name, _)| *name != "Unique");
                let (of_class, never_changes) = (class.interface || is(*field, "static"), class.interface || is(*field, "final"));
                if of_class && never_changes {
                    // Minecraft's own, which only stands in for that.
                    if annotations(*field, src).iter().any(|(name, _)| *name == "Shadow") {
                        continue;
                    }
                    let Some(first) = first else { continue };
                    let constant = match (ty, value(first, src, 8)) {
                        ("String", _) if first.kind() == "string_literal" && is_same(text(first, src)) => {
                            Some((text(first, src).to_string(), Some(Kind::String)))
                        }
                        ("int" | "long" | "boolean", Some((v, false))) => Some((v, None)),
                        ("float" | "double", Some((v, true))) => Some((v, Some(Kind::Fraction))),
                        ("float" | "double", Some((v, false))) if v.parse::<i64>().is_ok() => {
                            Some((format!("{v}.0"), Some(Kind::Fraction)))
                        }
                        _ => None,
                    };
                    out.constants.extend(constant.map(|c| ((index, *name), c)));
                    continue;
                }
                // Each instance has its own: only where there is one. A mod's main class, or one kept for good.
                let one = || {
                    let made = made.get(class.written).map_or(&[][..], Vec::as_slice);
                    let kept = |n: &Node| {
                        let field = n.parent().filter(|p| p.kind() == "variable_declarator").and_then(|p| p.parent());
                        field.is_some_and(|f| f.kind() == "field_declaration" && is(f, "static") && is(f, "final"))
                    };
                    !class.open && if class.main { made.is_empty() } else { matches!(made, [n] if kept(n)) }
                };
                if never_changes || annotated || looked_into.contains(class.written) || !(of_class || one()) {
                    continue;
                }
                let first = first.map(|f| value(f, src, 8).filter(|(_, fraction)| !fraction).map(|(v, _)| v));
                let (ty, initial) = match (ty, first) {
                    (_, Some(None)) => continue,
                    ("boolean", first) => ("AtomicBool", first.flatten().unwrap_or("false".into())),
                    ("int", first) => ("AtomicI32", first.flatten().unwrap_or("0".into())),
                    ("long", first) => ("AtomicI64", first.flatten().unwrap_or("0".into())),
                    _ => continue,
                };
                let java = format!("{}.{name}", class.written);
                out.variables.insert((index, *name), Variable { rust: constant_name(name), ty, initial, java });
            }
        }
        // Two of one name get their classes' names too.
        let mut names: BTreeMap<String, usize> = BTreeMap::new();
        out.variables.values().for_each(|v| *names.entry(v.rust.clone()).or_default() += 1);
        let mut taken = BTreeSet::new();
        for v in out.variables.values_mut() {
            if names[&v.rust] > 1 || v.rust == "ID" {
                v.rust = constant_name(&v.java.replace('.', "_"));
            }
            while !taken.insert(v.rust.clone()) {
                v.rust.push('_');
            }
        }
        out
    }

    pub fn constant(&self, field: Field<'t>) -> Option<&(String, Option<Kind>)> {
        self.constants.get(&field)
    }

    /// The port's variable for a field.
    pub fn variable(&self, field: Field<'t>) -> Option<&str> {
        self.variables.get(&field).map(|v| v.rust.as_str())
    }

    /// The type of a variable for a number.
    pub fn cast(&self, field: Field<'t>) -> Option<&'static str> {
        match self.variables.get(&field)?.ty {
            "AtomicI32" => Some("i32"),
            "AtomicI64" => Some("i64"),
            _ => None,
        }
    }

    /// Each variable's name, and its declaration.
    pub fn declarations(&self) -> impl Iterator<Item = (String, String)> + '_ {
        self.variables.values().map(|Variable { rust, ty, initial, java }| {
            (rust.clone(), format!("/// `{java}` in the original.\nstatic {rust}: {ty} = {ty}::new({initial});"))
        })
    }

    /// Leaves out the variables that something else than converted code may change. Whether there were any.
    pub fn check(&mut self, own: &'t Own<'t>, nodes: &[Vec<Node<'t>>], written: &Written) -> bool {
        let check = Check::new(own, nodes, written);
        let before = self.variables.len();
        self.variables.retain(|field, _| check.only_converted(*field));
        self.variables.len() < before
    }

    /// The fields among what the hooks use of the mod's classes that code changes which nobody calls yet. What
    /// they are, the port doesn't know.
    pub fn stale(own: &'t Own<'t>, nodes: &[Vec<Node<'t>>], written: &Written, classes: &Ready<'t>) -> BTreeSet<Field<'t>> {
        let fields = classes.changing(written.used.iter().copied());
        if fields.is_empty() {
            return BTreeSet::new();
        }
        let mut check = Check::new(own, nodes, written);
        check.methods = classes.methods().collect();
        let runs = |(file, node): &(usize, Node<'t>)| {
            check.is_converted(*file, *node) && check.runs_converted(*file, *node, &mut BTreeSet::new())
        };
        fields.into_iter().filter(|(_, sites)| !sites.iter().all(runs)).map(|(field, _)| field).collect()
    }

    /// None is left: each stays Java.
    pub fn give_up(&mut self) {
        self.variables.clear();
    }
}

/// `fooBar`, `foo$bar` and `FOO_BAR` → `FOO_BAR`.
fn constant_name(name: &str) -> String {
    let mut out = String::new();
    let mut lower = false;
    for c in name.replace('$', "_").chars() {
        if c.is_uppercase() && lower {
            out.push('_');
        }
        lower = c.is_lowercase() || c.is_ascii_digit();
        out.extend(c.to_uppercase());
    }
    out
}

struct Check<'o, 't> {
    own: &'t Own<'t>,
    finders: Vec<Finder<'t>>,
    written: &'o Written,
    converted: BTreeSet<At>,
    listeners: BTreeSet<At>,
    given: BTreeSet<At>,
    /// The code that changes something, by the name of that.
    changes: BTreeMap<&'t str, Vec<(usize, Node<'t>, Node<'t>)>>,
    /// The calls and method references, by the method's name.
    calls: BTreeMap<&'t str, Vec<(usize, Node<'t>)>>,
    /// The methods that are Rust in the port's classes.
    methods: Vec<(usize, std::ops::Range<usize>)>,
}

impl<'o, 't> Check<'o, 't> {
    fn new(own: &'t Own<'t>, nodes: &[Vec<Node<'t>>], written: &'o Written) -> Self {
        let (mut changes, mut calls) = (BTreeMap::<_, Vec<_>>::new(), BTreeMap::<_, Vec<_>>::new());
        for (i, (file, nodes)) in own.files.iter().zip(nodes).enumerate() {
            for &n in nodes {
                let changed = match n.kind() {
                    "assignment_expression" => n.child_by_field_name("left"),
                    "update_expression" => n.named_children(&mut n.walk()).find(|c| !c.kind().ends_with("comment")),
                    "method_invocation" => {
                        calls.entry(n.child_by_field_name("name").map_or("", |m| text(m, file.text))).or_default().push((i, n));
                        None
                    }
                    "method_reference" => {
                        let name = text(n, file.text).rsplit("::").next().unwrap_or("").trim();
                        calls.entry(name).or_default().push((i, n));
                        None
                    }
                    _ => None,
                };
                if let Some(to) = changed {
                    let name = text(to, file.text).rsplit('.').next().unwrap_or("").trim();
                    changes.entry(name).or_default().push((i, n, to));
                }
            }
        }
        Check {
            own,
            finders: nodes.iter().enumerate().map(|(i, nodes)| Finder::new(own, i, nodes)).collect(),
            written,
            converted: written.converted.iter().copied().collect(),
            listeners: written.listeners.iter().copied().collect(),
            given: written.given.iter().copied().collect(),
            changes,
            calls,
            methods: Vec::new(),
        }
    }

    fn is_converted(&self, file: usize, node: Node) -> bool {
        let at = node.start_byte();
        if self.methods.iter().any(|(f, range)| *f == file && range.contains(&at)) {
            return true;
        }
        self.converted.contains(&(file, at)) && !self.written.kept.iter().any(|(f, range)| *f == file && range.contains(&at))
    }

    /// Whether something changes a field, and all that does is converted code.
    fn only_converted(&self, field: Field<'t>) -> bool {
        let class = &self.own.classes()[field.0];
        let private = is(class.declared[field.1].0, "private");
        let mut any = false;
        for &(file, change, to) in self.changes.get(field.1).map_or(&[][..], Vec::as_slice) {
            if private && file != class.place.file {
                continue;
            }
            let finder = &self.finders[file];
            match self.own.field(finder.place(to), to, &finder.variables(to)) {
                Some(other) if other != field => continue,
                Some(_) => {}
                // A variable of that name, in a class that hasn't the field.
                None if to.kind() == "identifier" && file != class.place.file && !class.open => continue,
                None => return false,
            }
            if !self.is_converted(file, change) || !self.runs_converted(file, change, &mut BTreeSet::new()) {
                return false;
            }
            any = true;
        }
        any
    }

    /// Whether code runs only as part of a converted listener.
    fn runs_converted(&self, file: usize, code: Node<'t>, seen: &mut BTreeSet<At>) -> bool {
        let mut node = Some(code);
        let mut listener = false;
        while let Some(n) = node {
            listener |= self.listeners.contains(&(file, n.start_byte()));
            match n.kind() {
                "lambda_expression" if listener => return true,
                "method_declaration" => {
                    let known = !seen.insert((file, n.start_byte()));
                    return known || self.called_converted(file, n, listener, seen);
                }
                "class_body" | "enum_body" | "interface_body" => return false,
                _ => {}
            }
            node = n.parent();
        }
        false
    }

    /// Whether something calls a method, and each call is converted code.
    fn called_converted(&self, file: usize, method: Node<'t>, listener: bool, seen: &mut BTreeSet<At>) -> bool {
        let src = self.own.files[file].text;
        let overrides = method.child(0).filter(|m| m.kind() == "modifiers").is_some_and(|m| text(m, src).contains("@Override"));
        if overrides && !listener {
            return false;
        }
        let Some(name) = method.child_by_field_name("name").map(|n| text(n, src)) else { return false };
        let place = self.finders[file].place(method);
        let class = place.class.map_or("", |c| self.own.classes()[c].written);
        let takes = method.child_by_field_name("parameters").map_or(0, args);
        let body = method.child_by_field_name("body").map(|b| (file, b.start_byte()));
        let mut any = listener;
        for &(at, call) in self.calls.get(name).map_or(&[][..], Vec::as_slice) {
            if is(method, "private") && at != file {
                continue;
            }
            let (finder, other) = (&self.finders[at], self.own.files[at].text);
            let place = finder.place(call);
            let found = if call.kind() == "method_reference" {
                self.own.referenced(place, call, None, &finder.variables(call))
            } else {
                self.own.called(place, call, &finder.variables(call))
            };
            if found.is_some_and(|f| Some(f.key()) != body) {
                continue;
            }
            if self.given.contains(&(at, call.start_byte())) {
                any = true;
                continue;
            }
            if found.is_none() {
                let object = match call.kind() {
                    "method_reference" => call.named_child(0),
                    _ if call.child_by_field_name("arguments").map_or(0, args) != takes => continue,
                    _ => call.child_by_field_name("object"),
                };
                // A class's own method is called by the class's name, or without one where it is known.
                let elsewhere = match object {
                    Some(o) => simple(text(o, other)) != class,
                    None => at != file && !other.contains(&format!("{class}.{name}")) && !other.contains(&format!("{class}.*")),
                };
                if is(method, "static") && elsewhere {
                    continue;
                }
            }
            if !self.is_converted(at, call) || !self.runs_converted(at, call, seen) {
                return false;
            }
            any = true;
        }
        any
    }
}

fn args(list: Node) -> usize {
    list.named_children(&mut list.walk()).filter(|a| !a.kind().ends_with("comment")).count()
}

/// All nodes of each file.
pub(super) fn nodes<'t>(own: &Own<'t>) -> Vec<Vec<Node<'t>>> {
    let all = own.files.iter().map(|f| {
        let mut nodes = Vec::new();
        walk(f.tree.root_node(), &mut nodes);
        nodes
    });
    all.collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn constant_names() {
        for (java, rust) in [("fooBar", "FOO_BAR"), ("demo$wasOpen", "DEMO_WAS_OPEN"), ("FOO_BAR", "FOO_BAR")] {
            assert_eq!(super::constant_name(java), rust);
        }
    }
}
