//! Writes one method, constructor or constant of a class that needs little of the game, with the type of
//! every value known.

use super::game::Game;
use super::{
    All, Array, Bool, Builder, Byte, Double, Enum, Field, Float, Info, Int, Item, List, Long, Map, Maybe, Res, Set, Shape, Short,
    Str, Ty, Value, all_nodes, children, field_method, inner, link, no, part, variable,
};
use crate::convert::java::has_word;
use crate::convert::own::simple;
use crate::convert::text;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

/// The most expressions that are looked at for one method.
const MAX_LOOKS: usize = 50_000;

/// How a value that isn't copied is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::convert) enum Form {
    /// New: nothing else has it.
    New,
    /// In a variable or a field.
    Kept,
    /// Behind a reference: a parameter, a text in quotes.
    Lent,
    /// A list in a static field, as it is now.
    Read,
}

/// How tight an expression's outermost operator binds in Rust.
const ATOM: u8 = 20;
const UNARY: u8 = 15;
const CAST: u8 = 14;
const MUL: u8 = 13;
const ADD: u8 = 12;
const SHIFT: u8 = 11;
const AND: u8 = 10;
const XOR: u8 = 9;
const OR: u8 = 8;
const COMPARE: u8 = 7;
const BOTH: u8 = 6;
const EITHER: u8 = 5;
const LOOSE: u8 = 0;

#[derive(Debug, Clone)]
pub(in crate::convert) struct Ex {
    pub code: String,
    pub ty: Ty,
    tight: u8,
    pub form: Form,
    /// A number as it is written, which can still be of another type.
    pub literal: bool,
}

impl Ex {
    pub fn new(code: impl Into<String>, ty: Ty, tight: u8) -> Self {
        Ex { code: code.into(), ty, tight, form: Form::New, literal: false }
    }

    pub fn atom(code: impl Into<String>, ty: Ty) -> Self {
        Ex::new(code, ty, ATOM)
    }

    pub fn number(code: impl Into<String>, ty: Ty) -> Self {
        Ex { literal: true, ..Ex::atom(code, ty) }
    }

    pub fn form(mut self, form: Form) -> Self {
        self.form = form;
        self
    }

    /// Code that something else has written, with its type.
    pub fn known(code: String, ty: Ty) -> Self {
        // `a == b` or `!a`: in parentheses it is safe anywhere.
        let word = !code.starts_with('!') && !code.contains(' ') || code.starts_with('(') && code.ends_with(')');
        Ex::new(code, ty, if word { ATOM } else { LOOSE })
    }

    /// In parentheses, if it binds less than `tight`.
    pub fn at(&self, tight: u8) -> String {
        if self.tight < tight { format!("({})", self.code) } else { self.code.clone() }
    }

    /// With its type, where Rust would take a number's for another.
    pub fn typed(&self) -> Ex {
        let mut out = self.clone();
        if self.literal && !matches!(self.ty, Int | Double) {
            out.code = format!("{}_{}", self.code, self.ty.rust());
        }
        out.literal = false;
        out
    }

    /// In front of `.name()`: Rust must know a number's type there.
    pub fn object(&self) -> String {
        if self.literal { format!("({}_{})", self.code, self.ty.rust()) } else { self.at(ATOM) }
    }

    /// Its `.name(args)`.
    pub fn method(&self, name: &str, args: &str) -> String {
        if self.tight == ATOM {
            return format!("{}.{name}({args})", self.object());
        }
        let args = if args.is_empty() { String::new() } else { format!(", {args}") };
        format!("{}::{name}({}{args})", self.ty.rust(), self.code)
    }

    /// With `.name()` after it.
    pub fn then(self, code: &str) -> Ex {
        Ex { code: format!("{}{code}", self.object()), tight: ATOM, literal: false, ..self }
    }

    /// What is there of one that can be `null`. Java stops too where it isn't.
    pub fn there(&self) -> Ex {
        let Maybe(of) = &self.ty else { return self.clone() };
        let copied = of.is_copy() || self.form == Form::New;
        let look = match **of {
            _ if copied => "",
            Str | List(_) | Array(_) => ".as_deref()",
            _ => ".as_ref()",
        };
        let code = format!("{}{look}.unwrap()", self.object());
        Ex::atom(code, (**of).clone()).form(if copied { Form::New } else { Form::Lent })
    }

    /// Only to look at.
    pub fn lent(&self) -> String {
        if self.ty.is_copy() || self.form == Form::Lent { self.code.clone() } else { format!("&{}", self.at(UNARY)) }
    }

    /// To look something up with.
    fn key(&self) -> String {
        if self.ty == Str { self.lent() } else { format!("&{}", self.typed().at(UNARY)) }
    }
}

/// What a hook has that the classes don't: the game's side of an expression.
pub(in crate::convert) trait Hook<'t> {
    fn value(&mut self, e: Node<'t>) -> Option<Ex>;

    /// The name of what draws there, if something does.
    fn graphics(&self) -> Option<&'static str>;
}

/// Variables, by their names in Java.
pub(in crate::convert) type Vars<'t> = BTreeMap<&'t str, Var>;

#[derive(Clone)]
pub(in crate::convert) struct Var {
    pub rust: String,
    pub ty: Ty,
    form: Form,
    /// It can be `null`, but isn't here.
    there: bool,
}

/// The methods of Java's lists, sets, maps and builders that change them.
const CHANGE: &[&str] = &[
    "add",
    "addAll",
    "addFirst",
    "addLast",
    "append",
    "clear",
    "compute",
    "computeIfAbsent",
    "delete",
    "deleteCharAt",
    "insert",
    "merge",
    "put",
    "putAll",
    "putIfAbsent",
    "remove",
    "removeAll",
    "removeFirst",
    "removeIf",
    "removeLast",
    "replaceAll",
    "retainAll",
    "reverse",
    "set",
    "setLength",
    "sort",
];

/// The variables that a method's code compares with `null`, or gives it.
pub(super) fn nullable<'s>(nodes: &[Node], src: &'s str) -> BTreeSet<&'s str> {
    nodes.iter().filter(|n| n.kind() == "identifier" && nulls(**n, src)).map(|n| text(*n, src)).collect()
}

/// Whether `e == null`, `e != null` or `e = null` is written here.
pub(super) fn nulls(e: Node, src: &str) -> bool {
    let Some(up) = e.parent() else { return false };
    let other = |name: &str| up.child_by_field_name(name).filter(|o| *o != e).is_some_and(|o| gives(inner(o)));
    match up.kind() {
        "binary_expression" => {
            let op = up.child_by_field_name("operator").map_or("", |o| text(o, src));
            matches!(op, "==" | "!=") && (other("left") || other("right"))
        }
        "assignment_expression" => other("right"),
        "variable_declarator" => up.child_by_field_name("name") == Some(e) && other("value"),
        _ => false,
    }
}

/// Whether a value is `null`, or is where a condition doesn't hold.
fn gives(e: Node) -> bool {
    match e.kind() {
        "null_literal" => true,
        "ternary_expression" => {
            ["consequence", "alternative"].iter().any(|side| e.child_by_field_name(side).is_some_and(|s| gives(inner(s))))
        }
        _ => false,
    }
}

/// Whether a method has a `return null;`, or gives back one of the variables and fields that can be `null`.
pub(super) fn gives_null(nodes: &[Node], src: &str, missing: &dyn Fn(&str) -> bool) -> bool {
    let null = |e: Node| match e.kind() {
        "identifier" => missing(text(e, src)),
        "field_access" => text(e, src).strip_prefix("this.").is_some_and(missing),
        _ => gives(e),
    };
    nodes.iter().any(|n| n.kind() == "return_statement" && children(*n).into_iter().any(|e| null(inner(e))))
}

/// What Java throws where the code was called in a wrong way: it stops there, as Rust's `panic!` does.
const THROWN: &[&str] = &[
    "AssertionError",
    "IllegalArgumentException",
    "IllegalStateException",
    "IndexOutOfBoundsException",
    "RuntimeException",
    "UnsupportedOperationException",
];

/// The variable, list or field at the start of `a[i]` and `a.add(x)`.
fn root(mut e: Node) -> Node {
    loop {
        e = inner(e);
        e = match (e.child_by_field_name("array"), e.kind()) {
            (Some(array), "array_access") => array,
            _ => return e,
        };
    }
}

/// What a statement or expression changes, and whether that gets another value, or is changed inside.
fn change<'t>(n: Node<'t>, src: &str) -> Option<(Node<'t>, bool)> {
    let to = match n.kind() {
        "assignment_expression" => n.child_by_field_name("left")?,
        "update_expression" => children(n).into_iter().next()?,
        "method_invocation" => {
            let mut object = inner(n.child_by_field_name("object")?);
            if !CHANGE.contains(&text(n.child_by_field_name("name")?, src)) {
                return None;
            }
            while object.kind() == "method_invocation" {
                object = inner(object.child_by_field_name("object")?);
            }
            return Some((root(object), false));
        }
        _ => return None,
    };
    let to = inner(to);
    Some((root(to), to.kind() != "array_access"))
}

/// The names that code gives a new value (`whole`), or whose list, map or array it changes.
fn changed<'s>(nodes: &[Node], src: &'s str, whole: bool) -> BTreeSet<&'s str> {
    let changes = nodes.iter().filter_map(|n| change(*n, src)).filter(|(to, all)| *all == whole && to.kind() == "identifier");
    changes.map(|(to, _)| text(to, src)).collect()
}

/// The names that a method's code declares.
fn declared<'s>(nodes: &[Node], src: &'s str) -> BTreeSet<&'s str> {
    let kinds = ["variable_declarator", "enhanced_for_statement", "formal_parameter", "catch_formal_parameter"];
    let names = nodes.iter().filter(|n| kinds.contains(&n.kind())).filter_map(|n| n.child_by_field_name("name"));
    names.map(|n| text(n, src)).collect()
}

/// Whether a method changes a field of its object, or calls a method that does.
pub(super) fn changes(all: &All, method: &super::Method) -> bool {
    let src = all.src(method.class);
    let fields = &all.classes[method.class].fields;
    let nodes = all_nodes(method.body);
    let mut locals = declared(&nodes, src);
    locals.extend(method.params.iter().flatten().map(|p| p.0));
    let of_object = |e: Node| match e.kind() {
        "field_access" => e.child_by_field_name("object").is_some_and(|o| o.kind() == "this"),
        "identifier" => {
            let name = text(e, src);
            !locals.contains(name) && fields.iter().any(|f| !f.of_class && f.java == name)
        }
        _ => false,
    };
    let calls = |n: &Node| {
        let own = n.child_by_field_name("object").is_none_or(|o| o.kind() == "this");
        let name = n.child_by_field_name("name").map_or("", |n| text(n, src));
        let mut same = all.classes[method.class].methods.iter().map(|m| &all.methods[*m]);
        n.kind() == "method_invocation" && own && same.any(|m| m.java == name && m.changes)
    };
    nodes.iter().any(|n| calls(n) || change(*n, src).is_some_and(|(to, _)| of_object(to)))
}

/// The type that Java works with two numbers in.
fn promoted(a: &Ty, b: &Ty) -> Res<Ty> {
    if !a.is_number() || !b.is_number() {
        return no("a cast");
    }
    Ok(a.max(b).max(&Int).clone())
}

pub(super) fn indent(line: String) -> String {
    line.split('\n').map(|l| if l.is_empty() { String::new() } else { format!("    {l}") }).collect::<Vec<_>>().join("\n")
}

/// `all.push(x)` for the list in a static field. What it is given is worked out before, as that may look at
/// the same field.
fn change_kept(of: &str, change: &str) -> Option<String> {
    let calls = |code: &str| code.contains("::") || code.contains('\u{1}') || code.contains("self.");
    if !calls(change) {
        return Some(format!("{of}.change(|all| {change});"));
    }
    let (call, args) = match change.strip_prefix("all[") {
        Some(set) => {
            let (at, value) = set.split_once("] = ")?;
            ("all[a] = b".to_string(), vec![at, value])
        }
        None => {
            let (name, args) = change.split_once('(')?;
            let args = arguments(args.strip_suffix(')')?);
            (format!("{name}({})", ["a", "b"].get(..args.len())?.join(", ")), args)
        }
    };
    // What a value is only lent from would be gone.
    if args.iter().any(|a| !a.starts_with('&') && [".trim_matches(", ".namespace()", ".path()"].iter().any(|n| a.ends_with(n))) {
        return None;
    }
    let lets: String = ["a", "b"].iter().zip(args).map(|(name, arg)| format!("    let {name} = {arg};\n")).collect();
    Some(format!("{{\n{lets}    {of}.change(|all| {call});\n}}"))
}

/// The arguments in a call's code.
fn arguments(code: &str) -> Vec<&str> {
    let (mut out, mut open, mut start, mut skip) = (Vec::new(), 0, 0, 0);
    for (i, c) in code.char_indices() {
        if i < skip {
            continue;
        }
        match c {
            '"' => skip = i + 2 + end_of_text(&code[i + 1..]).unwrap_or(code.len()),
            '(' | '[' | '{' => open += 1,
            ')' | ']' | '}' => open -= 1,
            ',' if open == 0 => {
                out.push(code[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(code[start..].trim());
    out
}

/// The parts of `list[at] = x;`.
fn placed(line: &str) -> Option<(&str, &str, &str)> {
    let (list, rest) = line.split_once('[')?;
    if !list.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.')) {
        return None;
    }
    let mut open = 1;
    let end = rest.find(|c| {
        open += i32::from(c == '[') - i32::from(c == ']');
        open == 0
    })?;
    Some((list, &rest[..end], &rest[end + 1..]))
}

/// Whether code always ends with leaving what it is in.
fn leaves(code: Node) -> bool {
    match code.kind() {
        "block" => children(code).last().is_some_and(|last| leaves(*last)),
        kind => matches!(kind, "return_statement" | "throw_statement" | "continue_statement" | "break_statement"),
    }
}

/// `if a { b } else { c }` and `Point { x: 1 }` can't be a condition as they are.
fn in_condition(code: String) -> String {
    if code.contains(" { ") { format!("({code})") } else { code }
}

/// Where a text in quotes ends.
fn end_of_text(code: &str) -> Option<usize> {
    let mut skip = false;
    let mut letters = code.char_indices();
    letters.find_map(|(i, c)| {
        let end = !skip && c == '"';
        skip = !skip && c == '\\';
        end.then_some(i)
    })
}

/// Minecraft's own screens that have the whole window: `width` is its width there.
const SCREENS: &[&str] =
    &["net.minecraft.client.gui.screens.Screen", "net.minecraft.client.gui.screens.inventory.AbstractContainerScreen"];

pub(in crate::convert) struct Writer<'w, 'a, 't> {
    all: &'w All<'a, 't>,
    class: usize,
    src: &'t str,
    /// The object's name in Rust, where there is one.
    pub this: Option<&'static str>,
    pub vars: Vars<'t>,
    /// The hook that the code is in, if it is in one.
    pub hook: Option<&'w mut dyn Hook<'t>>,
    pub gives: Option<Ty>,
    pub constructor: bool,
    /// Writing a `static`, where `Self` means nothing.
    pub outside: bool,
    /// Whole numbers start again after their largest here, as a hash's do.
    pub wraps: bool,
    /// What `continue` does first, in each loop around; none in a `switch`, whose `break` is another.
    loops: Vec<Option<Vec<String>>>,
    /// What this needs.
    pub(super) needs: BTreeSet<Item>,
    /// The call that may change the object, by where it starts and ends: nothing else is looked at with it.
    alone: Option<(usize, usize)>,
    /// How many more expressions it looks at: a call in the arguments of a call may be looked at again.
    left: usize,
    /// The variables that get another value, and the ones changed inside.
    assigned: BTreeSet<&'t str>,
    changed: BTreeSet<&'t str>,
    /// The ones that can be `null`.
    missing: BTreeSet<&'t str>,
}

impl<'w, 'a, 't> Writer<'w, 'a, 't> {
    pub(super) fn new(all: &'w All<'a, 't>, class: usize, nodes: &[Node<'t>]) -> Self {
        let src = all.src(class);
        let wraps = nodes.iter().any(|n| match n.kind() {
            "hex_integer_literal" => true,
            "decimal_integer_literal" => {
                text(*n, src).trim_end_matches(['l', 'L']).replace('_', "").parse().is_ok_and(|n: i64| n > 65535)
            }
            "binary_expression" | "assignment_expression" => {
                let op = n.child_by_field_name("operator").map_or("", |op| text(op, src));
                matches!(op, "<<" | ">>>" | "^" | "<<=" | ">>>=" | "^=")
            }
            _ => false,
        });
        Writer {
            all,
            class,
            src,
            this: None,
            vars: BTreeMap::new(),
            hook: None,
            gives: None,
            constructor: false,
            outside: false,
            wraps,
            loops: Vec::new(),
            needs: BTreeSet::new(),
            alone: None,
            left: MAX_LOOKS,
            assigned: changed(nodes, src, true),
            changed: changed(nodes, src, false),
            missing: nullable(nodes, src),
        }
    }

    /// Notes variables that other code changes later: they are written as `mut`.
    pub fn changing(&mut self, names: &BTreeSet<&'t str>) {
        self.assigned.extend(names);
    }

    pub fn t(&self, node: Node) -> &'t str {
        text(node, self.src)
    }

    fn info(&self) -> &'w Info<'t> {
        &self.all.classes[self.class]
    }

    // Values.

    /// As a value of its own of type `ty`.
    pub fn as_type(&self, e: &Ex, ty: &Ty) -> Res<Ex> {
        if ty.is_lent() || e.ty.is_lent() {
            return no("another name for what draws");
        }
        if let Maybe(of) = ty
            && e.ty != *ty
        {
            let e = if e.ty.is_number() && **of != e.ty { return no("a cast") } else { self.as_type(e, of)? };
            return Ok(Ex::atom(format!("Some({})", e.typed().code), ty.clone()));
        }
        // Java stops too where a number is wanted and there is none.
        if let Maybe(of) = &e.ty
            && (of.is_number() || **of == Bool)
        {
            return self.as_type(&e.there(), ty);
        }
        if e.ty == *ty {
            return match e.form {
                _ if ty.is_copy() => Ok(e.clone()),
                Form::New => Ok(e.clone()),
                _ if self.is_changed_text(e) => no("a shared text"),
                // Two would have the same list.
                _ if ty.is_shared() => no("a shared list"),
                Form::Lent | Form::Read if *ty == Str => Ok(Ex::atom(format!("{}.to_string()", e.at(ATOM)), Str)),
                _ => Ok(Ex::atom(format!("{}.clone()", e.at(ATOM)), ty.clone())),
            };
        }
        if !(e.ty.is_number() && ty.is_number() && e.ty < *ty) {
            return no("a cast");
        }
        self.cast(e, ty)
    }

    /// Whether a value is a text that the code still adds to: another one of it would not get that.
    fn is_changed_text(&self, e: &Ex) -> bool {
        let is = |(java, var): (&&str, &Var)| var.rust == e.code && self.changed.contains(java);
        e.ty == Ty::Game(Game::Text) && e.form == Form::Kept && self.vars.iter().any(is)
    }

    pub fn give(&self, e: &Ex, ty: &Ty) -> Res<String> {
        Ok(self.as_type(e, ty)?.code)
    }

    /// A number as another type of number.
    pub fn cast(&self, e: &Ex, ty: &Ty) -> Res<Ex> {
        if e.literal && e.ty.is_whole() && !e.code.contains('x') {
            let fits = match ty {
                Byte => e.code.parse::<i8>().is_ok(),
                Short => e.code.parse::<i16>().is_ok(),
                Int => e.code.parse::<i32>().is_ok(),
                _ => true,
            };
            if fits {
                let code = if ty.is_whole() { e.code.clone() } else { format!("{}.0", e.code) };
                return Ok(Ex { code, ty: ty.clone(), ..e.clone() });
            }
        }
        // Rust would take the digits of `0x89 as i8` for an `i8`'s.
        if e.literal && e.ty.is_whole() {
            return Ok(Ex::new(format!("{}_{} as {}", e.code, e.ty.rust(), ty.rust()), ty.clone(), CAST));
        }
        // `(byte) 1.5f` is `(byte) (int) 1.5f`.
        let e = if !e.ty.is_whole() && matches!(ty, Byte | Short) { self.cast(e, &Int)? } else { e.typed() };
        Ok(Ex::new(format!("{} as {}", e.at(CAST), ty.rust()), ty.clone(), CAST))
    }

    pub fn expr(&mut self, e: Node<'t>) -> Res<Ex> {
        self.left = self.left.checked_sub(1).ok_or("code too long")?;
        let value = self.value(e);
        if value.is_err()
            && matches!(e.kind(), "identifier" | "field_access" | "method_invocation" | "binary_expression")
            && let Some(of_game) = self.hook.as_mut().and_then(|hook| hook.value(e))
        {
            return Ok(of_game);
        }
        value
    }

    fn value(&mut self, e: Node<'t>) -> Res<Ex> {
        match e.kind() {
            "parenthesized_expression" => self.expr(inner(e)),
            "decimal_integer_literal" | "hex_integer_literal" => self.whole(e),
            "decimal_floating_point_literal" => {
                let written = self.t(e).replace('_', "").to_ascii_lowercase();
                let (digits, ty) = match written.strip_suffix('f') {
                    Some(digits) => (digits, Float),
                    None => (written.strip_suffix('d').unwrap_or(&written), Double),
                };
                let (number, power) = digits.split_once('e').map_or((digits, None), |(n, p)| (n, Some(p)));
                let (whole, rest) = number.split_once('.').unwrap_or((number, ""));
                let or_zero = |digits: &str| if digits.is_empty() { "0".to_string() } else { digits.to_string() };
                let power = power.map_or(String::new(), |p| format!("e{p}"));
                Ok(Ex::number(format!("{}.{}{power}", or_zero(whole), or_zero(rest)), ty))
            }
            "true" | "false" => Ok(Ex::atom(self.t(e), Bool)),
            "string_literal" => self.quoted(e),
            "identifier" => self.name(self.t(e)),
            "field_access" => self.field(e),
            "array_access" => {
                let array = self.expr(part(e, "array")?)?.there();
                let Array(of) = array.ty.clone() else { return no("[]") };
                let index = self.index(part(e, "index")?)?;
                Ok(Ex::atom(format!("{}[{index}]", array.at(ATOM)), *of).form(Form::Kept))
            }
            "unary_expression" => self.unary(e),
            "binary_expression" => {
                let op = self.t(part(e, "operator")?);
                let (a, b) = (part(e, "left")?, part(e, "right")?);
                // `a == null`
                let null = |e: Node| inner(e).kind() == "null_literal";
                if matches!(op, "==" | "!=") && (null(a) || null(b)) {
                    let of = self.expr(if null(a) { b } else { a })?;
                    // One that is there by now.
                    let var = self.vars.get(self.t(inner(if null(a) { b } else { a }))).filter(|v| v.there);
                    let code = match (&of.ty, var) {
                        (_, Some(var)) => var.rust.clone(),
                        (Maybe(_), _) => of.object(),
                        _ => return no("null"),
                    };
                    return Ok(Ex::atom(format!("{code}.{}()", if op == "==" { "is_none" } else { "is_some" }), Bool));
                }
                let left = self.expr(a)?;
                let known = if matches!(op, "&&" | "||") { self.known(a, op == "&&", &[b]) } else { Vec::new() };
                let right = self.with(&known, |w| w.expr(b))?;
                self.operate(op, left, right)
            }
            "ternary_expression" => {
                let test = part(e, "condition")?;
                let condition = in_condition(self.truth(test)?);
                let (a, b) = (part(e, "consequence")?, part(e, "alternative")?);
                let (yes, not) = (self.known(test, true, &[a]), self.known(test, false, &[b]));
                let (a, b) = (self.with(&yes, |w| w.expr(a))?, self.with(&not, |w| w.expr(b))?);
                let lent = a.ty == Str && b.ty == Str && a.form == Form::Lent && b.form == Form::Lent;
                let (a, b, ty) = if lent {
                    (a.code, b.code, Str)
                } else {
                    let ty = if a.ty == b.ty { a.ty.clone() } else { promoted(&a.ty, &b.ty)? };
                    if a.ty != b.ty && [&a.ty, &b.ty].iter().any(|t| matches!(t, Byte | Short)) {
                        return no("a cast");
                    }
                    (self.as_type(&a, &ty)?.typed().code, self.as_type(&b, &ty)?.typed().code, ty)
                };
                let form = if lent { Form::Lent } else { Form::New };
                Ok(Ex::new(format!("if {condition} {{ {a} }} else {{ {b} }}"), ty, LOOSE).form(form))
            }
            "cast_expression" => {
                let ty = self.all.ty(self.class, part(e, "type")?)?;
                let value = self.expr(part(e, "value")?)?;
                if value.ty == ty {
                    return Ok(value);
                }
                if !value.ty.is_number() || !ty.is_number() {
                    return no("a cast");
                }
                self.cast(&value, &ty)
            }
            "switch_expression" => self.switch_value(e),
            "object_creation_expression" => self.creation(e),
            "array_creation_expression" => {
                let mut ty = self.all.ty(self.class, part(e, "type")?)?;
                let parts = children(e);
                let open =
                    parts.iter().filter(|c| c.kind() == "dimensions").map(|d| self.t(*d).matches('[').count()).sum::<usize>();
                if let Some(value) = e.child_by_field_name("value") {
                    for _ in 0..open {
                        ty = Array(Box::new(ty));
                    }
                    return self.array(value, &ty);
                }
                if open > 0 {
                    return no("[]");
                }
                let zero = ty.zero().ok_or("null")?;
                let mut code = Ex { literal: ty.is_number(), ..Ex::atom(zero, ty.clone()) }.typed().code;
                for size in parts.into_iter().filter(|c| c.kind() == "dimensions_expr").rev() {
                    let size = children(size).into_iter().next().ok_or("[]")?;
                    code = format!("vec![{code}; {}]", self.index(size)?);
                    ty = Array(Box::new(ty));
                }
                Ok(Ex::atom(code, ty))
            }
            "method_invocation" => self.call(e)?.ok_or_else(|| "nothing".into()),
            "this" => match self.info().shape {
                Shape::Enum => Ok(Ex::atom(self.this.ok_or("this")?, Enum(self.class))),
                Shape::Value if !self.constructor => Ok(Ex::atom(self.this.ok_or("this")?, Value(self.class)).form(Form::Lent)),
                _ => no("this"),
            },
            "null_literal" => no("null"),
            "character_literal" => no("char"),
            "lambda_expression" | "method_reference" => no("->"),
            kind => no(kind.trim_end_matches("_expression").replace('_', " ")),
        }
    }

    /// The variables that aren't `null` where a condition holds, or doesn't, and in `code` stay what they are.
    fn known(&self, condition: Node<'t>, holds: bool, code: &[Node<'t>]) -> Vec<&'t str> {
        let e = inner(condition);
        let sides = || Some((e.child_by_field_name("left")?, e.child_by_field_name("right")?));
        match (e.kind(), sides()) {
            ("binary_expression", Some((a, b))) => {
                let op = e.child_by_field_name("operator").map_or("", |op| self.t(op));
                if op == if holds { "&&" } else { "||" } {
                    return [self.known(a, holds, code), self.known(b, holds, code)].concat();
                }
                let var = match (inner(a).kind(), inner(b).kind()) {
                    ("identifier", "null_literal") => self.t(inner(a)),
                    ("null_literal", "identifier") => self.t(inner(b)),
                    _ => return Vec::new(),
                };
                let nodes: Vec<Node> = code.iter().flat_map(|n| all_nodes(*n)).collect();
                let fits = op == if holds { "!=" } else { "==" } && !changed(&nodes, self.src, true).contains(var);
                if fits { vec![var] } else { Vec::new() }
            }
            ("unary_expression", _) if self.t(e).starts_with('!') => {
                e.child_by_field_name("operand").map_or(Vec::new(), |operand| self.known(operand, !holds, code))
            }
            _ => Vec::new(),
        }
    }

    /// Writes code in which these variables aren't `null`.
    fn with<T>(&mut self, known: &[&'t str], write: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        let before = self.there(known);
        let done = write(self);
        for name in before {
            self.vars.entry(name).and_modify(|var| var.there = false);
        }
        done
    }

    /// Notes that these variables aren't `null` from here on. Gives the ones that weren't known.
    fn there(&mut self, known: &[&'t str]) -> Vec<&'t str> {
        let mut new = Vec::new();
        for name in known {
            if let Some(var) = self.vars.get_mut(name).filter(|var| !var.there && matches!(var.ty, Maybe(_))) {
                var.there = true;
                new.push(*name);
            }
        }
        new
    }

    fn whole(&self, e: Node) -> Res<Ex> {
        let written = self.t(e).replace('_', "");
        let (digits, ty) = match written.strip_suffix(['l', 'L']) {
            Some(digits) => (digits, Long),
            None => (written.as_str(), Int),
        };
        if let Some(hex) = digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")) {
            let value = u64::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
            let (most, wide) = if ty == Int { (i32::MAX as u64, "u32") } else { (i64::MAX as u64, "u64") };
            return Ok(if value <= most {
                Ex::number(format!("0x{hex}"), ty)
            } else {
                Ex::new(format!("0x{hex}_{wide} as {}", ty.rust()), ty, CAST)
            });
        }
        // `010` is 8.
        let octal = digits.len() > 1 && digits.starts_with('0');
        let fits = if ty == Int { digits.parse::<i32>().is_ok() } else { digits.parse::<i64>().is_ok() };
        if octal || !fits { no(digits) } else { Ok(Ex::number(digits, ty)) }
    }

    fn quoted(&self, e: Node) -> Res<Ex> {
        let written = self.t(e);
        let plain = written.strip_prefix('"').and_then(|w| w.strip_suffix('"')).filter(|_| !written.starts_with("\"\"\""));
        let mut out = String::new();
        let mut letters = plain.ok_or("a text block")?.chars();
        while let Some(c) = letters.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match letters.next() {
                Some(c @ ('n' | 't' | 'r' | '"' | '\\')) => out.extend(['\\', c]),
                Some('\'') => out.push('\''),
                Some('u') => {
                    let hex: String = letters.by_ref().take(4).collect();
                    let c = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).ok_or("\\u")?;
                    if c.is_control() { out.extend(c.escape_default()) } else { out.push(c) }
                }
                _ => return no("\\"),
            }
        }
        Ok(Ex::atom(format!("\"{out}\""), Str).form(Form::Lent))
    }

    /// `{1, 2}`, of an array type.
    fn array(&mut self, value: Node<'t>, ty: &Ty) -> Res<Ex> {
        let Array(of) = ty else { return no("{}") };
        let mut items = Vec::new();
        for item in children(value) {
            items.push(self.value_for(item, of)?.code);
        }
        let code = if items.is_empty() { "Vec::new()".into() } else { format!("vec![{}]", items.join(", ")) };
        Ok(Ex::atom(code, ty.clone()))
    }

    fn truth(&mut self, e: Node<'t>) -> Res<String> {
        let e = self.expr(e)?.there();
        if e.ty == Bool { Ok(e.code) } else { no("a condition") }
    }

    /// A whole number as Rust counts with. One below zero is far too large then, and stops the code as in Java.
    fn index(&mut self, e: Node<'t>) -> Res<String> {
        let e = self.expr(e)?.there();
        self.place(&e)
    }

    fn place(&self, e: &Ex) -> Res<String> {
        match e.ty {
            Int | Short | Byte if e.literal && !e.code.starts_with('-') => Ok(e.code.clone()),
            Int | Short | Byte => Ok(format!("{} as usize", e.typed().at(CAST))),
            _ => no("an index"),
        }
    }

    fn name(&mut self, name: &'t str) -> Res<Ex> {
        if let Some(var) = self.vars.get(name) {
            let value = Ex::atom(var.rust.clone(), var.ty.clone()).form(var.form);
            return Ok(if var.there { value.there() } else { value });
        }
        // A field of this class, or of one around it.
        let mut class = Some(self.class);
        while let Some(at) = class {
            if let Some(i) = self.all.classes[at].fields.iter().position(|f| f.java == name) {
                return self.own_field(at, i, None);
            }
            // One of an enum's own values.
            let info = &self.all.classes[at];
            if let Some(value) = info.values.iter().find(|v| v.0 == name && info.shape == Shape::Enum) {
                return Ok(Ex::atom(format!("{}::{}", self.path(at), value.1), Enum(at)));
            }
            let of = &self.all.own.classes()[at];
            if of.node.child_by_field_name("superclass").is_some() || of.fields.contains_key(name) {
                break;
            }
            class = of.place.class;
        }
        self.inherited(name)
    }

    /// What a screen or a widget has of Minecraft's class.
    fn inherited(&mut self, name: &str) -> Res<Ex> {
        // Up to the first one that is no class of the mod.
        let (own, mut at, mut above) = (self.all.own, self.class, "");
        for _ in 0..own.classes().len() {
            let of = &own.classes()[at];
            let named = of.node.child_by_field_name("superclass").and_then(|s| children(s).into_iter().next());
            let Some(named) = named.filter(|_| self.this.is_some()).map(|s| text(s, self.all.src(at))) else { break };
            match own.class(self.all.place(at), named) {
                Some(next) if own.classes()[next].declared.contains_key(name) => break,
                Some(next) => at = next,
                None => {
                    above = own.imports[of.place.file].get(named).map_or("", String::as_str);
                    break;
                }
            }
        }
        let screen = SCREENS.contains(&above);
        match name {
            "font" if screen => Ok(Ex::atom(Game::Font.rust(), Ty::Game(Game::Font))),
            "minecraft" if screen => Ok(Ex::atom(Game::Client.rust(), Ty::Game(Game::Client))),
            "width" if screen => Ok(Ex::atom(format!("{}.gui_width()", self.graphics()?), Int)),
            "height" if screen => Ok(Ex::atom(format!("{}.gui_height()", self.graphics()?), Int)),
            _ => no(name),
        }
    }

    /// A field: of `object`, or of the object the code is in.
    fn own_field(&mut self, class: usize, i: usize, object: Option<Ex>) -> Res<Ex> {
        let info = &self.all.classes[class];
        let field = &info.fields[i];
        let ty = field.ty.clone()?;
        if ty.is_known() {
            return Ok(Ex::atom(ty.rust(), ty));
        }
        if field.of_class {
            self.needs.insert(Item::Field(class, i));
            if !field.constant {
                let of = format!("{}::{}()", self.path(class), field_method(self.all, class, field));
                let shared = ty.is_shared();
                let value = Ex::atom(format!("{of}.{}()", if shared { "read" } else { "get" }), ty);
                return Ok(value.form(if shared { Form::Read } else { Form::New }));
            }
            return Ok(Ex::atom(format!("{}::{}", self.path(class), field.rust), ty).form(Form::Lent));
        }
        let object = match object {
            Some(object) => object.at(ATOM),
            None if class == self.class => self.this.ok_or(field.java)?.to_string(),
            None => return no(field.java),
        };
        match info.shape {
            Shape::Statics => no(field.java),
            Shape::Enum => {
                self.needs.insert(Item::Field(class, i));
                Ok(Ex::atom(format!("{object}.{}()", field_method(self.all, class, field)), ty).form(Form::Lent))
            }
            _ => Ok(Ex::atom(format!("{object}.{}", field.rust), ty).form(Form::Kept)),
        }
    }

    fn path(&self, class: usize) -> String {
        if class == self.class && !self.outside { "Self".into() } else { link(class) }
    }

    /// The mod's class that a name in front of a dot is.
    fn class_named(&self, e: Node<'t>) -> Option<usize> {
        let name = self.t(e);
        let hidden = self.vars.contains_key(name) || self.info().fields.iter().any(|f| f.java == name);
        let plain = matches!(e.kind(), "identifier" | "field_access") && !hidden;
        plain.then(|| self.all.own.class(self.all.place(self.class), name)).flatten()
    }

    /// The game's value whose class a name in front of a dot is.
    fn game(&self, e: Node<'t>) -> Option<Game> {
        let name = self.t(e);
        let hidden = self.vars.contains_key(name) || self.class_named(e).is_some();
        if hidden { None } else { self.all.game(self.class, name) }
    }

    fn field(&mut self, e: Node<'t>) -> Res<Ex> {
        let (object, name) = (part(e, "object")?, self.t(part(e, "field")?));
        let find = |info: &Info, of_class: bool| info.fields.iter().position(|f| f.java == name && f.of_class == of_class);
        if object.kind() == "this" {
            return match find(self.info(), false) {
                Some(i) => self.own_field(self.class, i, None),
                None => self.inherited(name),
            };
        }
        if let Some(class) = self.class_named(object) {
            let info = &self.all.classes[class];
            if let Some(value) = info.values.iter().find(|v| v.0 == name) {
                if info.shape != Shape::Enum {
                    return no(self.t(object));
                }
                return Ok(Ex::atom(format!("{}::{}", self.path(class), value.1), Enum(class)));
            }
            return self.own_field(class, find(info, true).ok_or(self.t(e))?, None);
        }
        if let Some(kind) = self.game(object) {
            return self.game_constant(kind, name);
        }
        match (self.t(object), name) {
            ("Math", "PI") => return Ok(Ex::atom("std::f64::consts::PI", Double)),
            ("Math", "E") => return Ok(Ex::atom("std::f64::consts::E", Double)),
            ("Mth", "PI") => return Ok(Ex::atom("std::f32::consts::PI", Float)),
            ("Integer", "MAX_VALUE") => return Ok(Ex::atom("i32::MAX", Int)),
            ("Integer", "MIN_VALUE") => return Ok(Ex::atom("i32::MIN", Int)),
            ("Long", "MAX_VALUE") => return Ok(Ex::atom("i64::MAX", Long)),
            ("Long", "MIN_VALUE") => return Ok(Ex::atom("i64::MIN", Long)),
            ("Float", "MAX_VALUE") => return Ok(Ex::atom("f32::MAX", Float)),
            ("Double", "MAX_VALUE") => return Ok(Ex::atom("f64::MAX", Double)),
            _ => {}
        }
        let object = self.expr(object)?.there();
        match object.ty {
            Ty::Game(kind) => self.game_field(kind, &object, name),
            Array(_) if name == "length" => Ok(Ex::new(format!("{}.len() as i32", object.at(ATOM)), Int, CAST)),
            Value(class) | Enum(class) => {
                let i = find(&self.all.classes[class], false).ok_or(name)?;
                self.own_field(class, i, Some(object))
            }
            _ => no(name),
        }
    }

    fn unary(&mut self, e: Node<'t>) -> Res<Ex> {
        let (op, operand) = (self.t(part(e, "operator")?), inner(part(e, "operand")?));
        if op == "-" && self.t(operand) == "2147483648" {
            return Ok(Ex::atom("i32::MIN", Int));
        }
        let value = self.expr(operand)?;
        if op == "!" && value.ty == Bool {
            return Ok(Ex::new(format!("!{}", value.at(UNARY)), Bool, UNARY));
        }
        let ty = promoted(&value.ty, &Int)?;
        let value = self.as_type(&value, &ty)?;
        match op {
            "~" if ty.is_whole() => Ok(Ex::new(format!("!{}", value.typed().at(UNARY)), ty, UNARY)),
            "+" => Ok(value),
            "-" if value.code.starts_with('-') => Ok(Ex::new(format!("-({})", value.typed().code), ty, UNARY)),
            "-" if ty.is_whole() && self.wraps && !value.literal => Ok(Ex::atom(value.method("wrapping_neg", ""), ty)),
            "-" => Ok(Ex { literal: value.literal, ..Ex::new(format!("-{}", value.at(UNARY)), ty, UNARY) }),
            _ => no(op),
        }
    }

    fn operate(&mut self, op: &str, a: Ex, b: Ex) -> Res<Ex> {
        let number = |e: Ex| if matches!(&e.ty, Maybe(of) if of.is_number() || **of == Bool) { e.there() } else { e };
        // Of a number and a text, Java writes `null`.
        let is_text = |e: &Ex| e.ty == Str || e.ty == Maybe(Box::new(Str));
        let (a, b) = if is_text(&a) || is_text(&b) { (a, b) } else { (number(a), number(b)) };
        let (numbers, whole) = (a.ty.is_number() && b.ty.is_number(), a.ty.is_whole() && b.ty.is_whole());
        match op {
            "&&" | "||" if a.ty == Bool && b.ty == Bool => {
                let tight = if op == "&&" { BOTH } else { EITHER };
                Ok(Ex::new(format!("{} {op} {}", a.at(tight), b.at(tight + 1)), Bool, tight))
            }
            "+" if is_text(&a) || is_text(&b) => self.join(&[a, b]),
            "<<" | ">>" | ">>>" if whole => self.shift(op, a, b),
            "&" | "|" | "^" if a.ty == Bool && b.ty == Bool || whole => {
                let ty = if a.ty == Bool { Bool } else { promoted(&a.ty, &b.ty)? };
                let (a, b) = self.pair(&a, &b, &ty)?;
                let tight = match op {
                    "&" => AND,
                    "^" => XOR,
                    _ => OR,
                };
                Ok(Ex::new(format!("{} {op} {}", a.at(tight), b.at(tight + 1)), ty, tight))
            }
            "+" | "-" | "*" | "/" | "%" if numbers => {
                let ty = promoted(&a.ty, &b.ty)?;
                let wrapping = match op {
                    "+" => Some("wrapping_add"),
                    "-" => Some("wrapping_sub"),
                    "*" => Some("wrapping_mul"),
                    _ => None,
                };
                if let Some(name) = wrapping.filter(|_| self.wraps && ty.is_whole()) {
                    let (a, b) = (self.as_type(&a, &ty)?, self.as_type(&b, &ty)?);
                    return Ok(Ex::atom(a.method(name, &b.code), ty));
                }
                let (a, b) = self.pair(&a, &b, &ty)?;
                let tight = if matches!(op, "+" | "-") { ADD } else { MUL };
                Ok(Ex::new(format!("{} {op} {}", a.at(tight), b.at(tight + 1)), ty, tight))
            }
            "<" | ">" | "<=" | ">=" | "==" | "!=" if numbers => {
                let ty = promoted(&a.ty, &b.ty)?;
                let (a, b) = self.pair(&a, &b, &ty)?;
                // `a as i32 < b` would start type arguments.
                let left = if op.starts_with('<') && a.code.contains(" as ") { ATOM } else { COMPARE + 1 };
                Ok(Ex::new(format!("{} {op} {}", a.at(left), b.at(COMPARE + 1)), Bool, COMPARE))
            }
            "==" | "!=" if a.ty == b.ty && matches!(a.ty, Bool | Enum(_) | Ty::Game(Game::Direction)) => {
                Ok(Ex::new(format!("{} {op} {}", a.at(COMPARE + 1), b.at(COMPARE + 1)), Bool, COMPARE))
            }
            // Of texts, Java asks whether they are the same object.
            _ => no(op),
        }
    }

    fn shift(&mut self, op: &str, a: Ex, b: Ex) -> Res<Ex> {
        let ty = promoted(&a.ty, &Int)?;
        let a = self.as_type(&a, &ty)?;
        let (bits, unsigned) = if ty == Int { (32, "u32") } else { (64, "u64") };
        let zeros = op == ">>>";
        let from = if zeros { Ex::new(format!("{} as {unsigned}", a.typed().at(CAST)), ty.clone(), CAST) } else { a };
        // Java shifts by the lowest bits of a number that is too large.
        let shifted = match b.code.parse::<u32>().ok().filter(|n| b.literal && *n < bits) {
            Some(n) => {
                let from = from.typed().at(if from.code.contains(" as ") { ATOM } else { SHIFT });
                Ex::new(format!("{from} {} {n}", if op == "<<" { "<<" } else { ">>" }), ty.clone(), SHIFT)
            }
            None => {
                let name = if op == "<<" { "wrapping_shl" } else { "wrapping_shr" };
                let bits = format!("{} as u32", b.typed().at(CAST));
                // `x as u32` has that type already.
                let code = if zeros { format!("({}).{name}({bits})", from.code) } else { from.method(name, &bits) };
                Ex::atom(code, ty.clone())
            }
        };
        Ok(if zeros { Ex::new(format!("{} as {}", shifted.at(CAST), ty.rust()), ty, CAST) } else { shifted })
    }

    /// Both as values of a type. A number that is only digits takes the other's.
    fn pair(&self, a: &Ex, b: &Ex, ty: &Ty) -> Res<(Ex, Ex)> {
        let (a, b) = (self.as_type(a, ty)?, self.as_type(b, ty)?);
        Ok(if a.literal && b.literal { (a.typed(), b.typed()) } else { (a, b) })
    }

    /// Texts and other values joined by `+`.
    pub fn join(&mut self, parts: &[Ex]) -> Res<Ex> {
        let (mut format, mut args) = (String::new(), String::new());
        for e in parts {
            // What is joined already goes on.
            let joined = e.code.strip_prefix("format!(\"").filter(|_| e.ty == Str && e.tight == ATOM);
            if let Some(inside) = joined.and_then(|j| j.strip_suffix(')'))
                && let Some(end) = end_of_text(inside)
            {
                format += &inside[..end];
                args += &inside[end + 1..];
                continue;
            }
            let quoted = e.code.strip_prefix('"').and_then(|c| c.strip_suffix('"'));
            if let Some(text) = quoted.filter(|_| e.ty == Str && e.form == Form::Lent) {
                format += &text.replace('{', "{{").replace('}', "}}");
                continue;
            }
            format += "{}";
            args += &format!(", {}", self.shown(e)?);
        }
        Ok(Ex::atom(format!("format!(\"{format}\"{args})"), Str))
    }

    /// A value that `{}` writes as Java does.
    fn shown(&self, e: &Ex) -> Res<String> {
        match e.ty {
            Str | Builder | Bool | Byte | Short | Int | Long | Ty::Game(Game::Id) => Ok(e.typed().code),
            Enum(class) if !self.has_method(class, "toString") => Ok(format!("{}.name()", e.at(ATOM))),
            Maybe(ref of) if **of == Str => Ok(format!("{}.as_deref().unwrap_or(\"null\")", e.at(ATOM))),
            // Java has its own way: `1.0E10`.
            Float | Double => no("a fraction as text"),
            _ => no("toString"),
        }
    }

    fn has_method(&self, class: usize, name: &str) -> bool {
        self.all.own.classes()[class].has_method(name)
    }

    pub fn arguments(&self, e: Node<'t>) -> Vec<Node<'t>> {
        e.child_by_field_name("arguments").map(children).unwrap_or_default()
    }

    fn creation(&mut self, e: Node<'t>) -> Res<Ex> {
        if children(e).iter().any(|c| c.kind() == "class_body") {
            return no("a class without a name");
        }
        let (ty, args) = (part(e, "type")?, self.arguments(e));
        let name = simple(self.t(ty));
        if let Some(kind) = self.game(ty) {
            return self.new_game(kind, &args);
        }
        let class = self.all.own.class(self.all.place(self.class), self.t(ty)).ok_or_else(|| format!("new {name}"))?;
        let info = &self.all.classes[class];
        if info.shape != Shape::Value {
            return no(name);
        }
        let made: Vec<usize> = info.methods.iter().copied().filter(|m| self.all.methods[*m].constructor).collect();
        let path = self.path(class);
        if info.record && info.plain {
            let fields: Vec<&Field> = info.fields.iter().filter(|f| !f.of_class).collect();
            if fields.len() != args.len() {
                return no(name);
            }
            let mut parts = Vec::new();
            for (field, arg) in fields.iter().zip(args) {
                let value = self.value_for(arg, field.ty.as_ref().map_err(String::clone)?)?.code;
                parts.push(if value == field.rust { value } else { format!("{}: {value}", field.rust) });
            }
            return Ok(Ex::atom(format!("{path} {{ {} }}", parts.join(", ")), Value(class)));
        }
        if info.plain && args.is_empty() {
            self.needs.insert(Item::New(class));
            return Ok(Ex::atom(format!("{path}::new()"), Value(class)));
        }
        let method = self.pick(&made, &args)?.ok_or(name)?;
        let args = self.given(method, &args)?;
        Ok(Ex::atom(format!("{path}::{}({args})", self.all.methods[method].rust), Value(class)))
    }

    /// `new ArrayList<>()` and others that take their type from where they go.
    fn made(&mut self, e: Node<'t>, ty: &Ty) -> Res<Option<Ex>> {
        let e = inner(e);
        if e.kind() == "array_initializer" {
            return self.array(e, ty).map(Some);
        }
        if e.kind() == "method_invocation" {
            let (object, name) = (e.child_by_field_name("object").map(|o| self.t(o)), self.t(part(e, "name")?));
            let of = match (object, name, ty) {
                (Some("List"), "of", List(of)) | (Some("Set"), "of", Set(of)) => of,
                _ => return Ok(None),
            };
            let mut items = Vec::new();
            for arg in self.arguments(e) {
                // Of an array, it has the array's items: that is no value for one.
                items.push(self.value_for(arg, of)?.code);
            }
            let items = items.join(", ");
            return Ok(Some(match ty {
                List(_) if items.is_empty() => Ex::atom("Vec::new()", ty.clone()),
                List(_) => Ex::atom(format!("vec![{items}]"), ty.clone()),
                _ => Ex::atom(format!("std::collections::HashSet::from([{items}])"), ty.clone()),
            }));
        }
        if e.kind() != "object_creation_expression" || children(e).iter().any(|c| c.kind() == "class_body") {
            return Ok(None);
        }
        let name = simple(self.t(part(e, "type")?));
        let empty = match (name, ty) {
            ("ArrayList", List(_)) => "Vec::new()",
            ("HashSet", Set(_)) => "std::collections::HashSet::new()",
            ("HashMap", Map(..)) => "std::collections::HashMap::new()",
            ("StringBuilder", Builder) => "String::new()",
            _ => return Ok(None),
        };
        let empty = Ex::atom(empty, ty.clone());
        let from = match self.arguments(e)[..] {
            [] => return Ok(Some(empty)),
            [from] => self.expr(from)?,
            _ => return no(name),
        };
        match (&from.ty, ty) {
            // How much room to make.
            (Int, _) => Ok(Some(empty)),
            (Str, Builder) => Ok(Some(Ex { ty: Builder, ..self.as_type(&from, &Str)? })),
            (a, b) if a == b && !a.has_shared() => {
                let copy = if matches!(from.form, Form::Lent | Form::Read) && matches!(a, List(_)) { "to_vec" } else { "clone" };
                let of = if from.form == Form::Read && copy == "clone" { format!("(*{})", from.code) } else { from.at(ATOM) };
                Ok(Some(Ex::atom(format!("{of}.{copy}()"), ty.clone())))
            }
            _ => no(name),
        }
    }

    /// A value for something of a type.
    pub fn value_for(&mut self, e: Node<'t>, ty: &Ty) -> Res<Ex> {
        if let Maybe(of) = ty {
            let e = inner(e);
            if e.kind() == "null_literal" {
                return Ok(Ex::atom("None", ty.clone()));
            }
            // `found ? value : null`
            if e.kind() == "ternary_expression" {
                let test = part(e, "condition")?;
                let condition = in_condition(self.truth(test)?);
                let (a, b) = (part(e, "consequence")?, part(e, "alternative")?);
                let (yes, not) = (self.known(test, true, &[a]), self.known(test, false, &[b]));
                let a = self.with(&yes, |w| w.value_for(a, ty))?.code;
                let b = self.with(&not, |w| w.value_for(b, ty))?.code;
                return Ok(Ex::new(format!("if {condition} {{ {a} }} else {{ {b} }}"), ty.clone(), LOOSE));
            }
            if let Some(made) = self.made(e, of)? {
                return self.as_type(&made, ty);
            }
        }
        if let Some(made) = self.made(e, ty)? {
            return Ok(made);
        }
        let value = self.expr(e)?;
        // `byte b = 5;`
        if value.literal && matches!((&value.ty, ty), (Int, Byte | Short)) {
            return self.cast(&value, ty);
        }
        self.as_type(&value, ty)
    }

    /// The method that a call with these arguments is of.
    pub fn pick(&mut self, among: &[usize], args: &[Node<'t>]) -> Res<Option<usize>> {
        let fits = |m: &usize| {
            let params = self.all.methods[*m].node.child_by_field_name("parameters").map(children).unwrap_or_default();
            params.len() == args.len() || params.iter().any(|p| p.kind() == "spread_parameter")
        };
        let fit: Vec<usize> = among.iter().copied().filter(fits).collect();
        if let [one] = fit[..] {
            return Ok(Some(one));
        }
        // Of several, the one with just these types.
        let alone = self.alone.take();
        let types = args.iter().map(|a| Ok(self.expr(*a)?.ty)).collect::<Res<Vec<Ty>>>()?;
        self.alone = alone;
        let same = |m: &usize| self.all.methods[*m].params.as_ref().is_ok_and(|p| p.iter().map(|p| &p.1).eq(&types));
        Ok(fit.into_iter().find(same))
    }

    /// The arguments of a call of a method of the mod.
    pub fn given(&mut self, method: usize, args: &[Node<'t>]) -> Res<String> {
        let (args, draws) = self.given_parts(method, args)?;
        if draws.is_some() { no("what draws") } else { Ok(args.join(", ")) }
    }

    /// The arguments, and the name of the one that draws.
    fn given_parts(&mut self, method: usize, args: &[Node<'t>]) -> Res<(Vec<String>, Option<String>)> {
        let of = &self.all.methods[method];
        let params = of.params.as_ref().map_err(String::clone)?;
        if params.len() != args.len() {
            return no(of.java);
        }
        self.needs.insert(Item::Method(method));
        let (mut out, mut draws) = (Vec::new(), None);
        for (arg, (_, ty)) in args.iter().zip(params) {
            if ty.is_lent() {
                let value = self.expr(*arg)?;
                if value.ty != *ty || draws.is_some() {
                    return no("what draws");
                }
                draws = Some(value.code.clone());
                out.push(value.code);
                continue;
            }
            if inner(*arg).kind() == "null_literal" {
                out.push(self.value_for(*arg, ty)?.lent());
                continue;
            }
            let value = match self.made(*arg, ty)? {
                Some(made) => made,
                None => self.expr(*arg)?,
            };
            if self.is_changed_text(&value) {
                return no("a shared text");
            }
            out.push(if value.ty != *ty {
                let given = Ex::atom(self.give(&value, ty)?, ty.clone());
                if matches!(ty, Maybe(_)) { given.lent() } else { given.code }
            } else if of.changes && !ty.is_copy() && self.this.is_some_and(|this| value.code.contains(this)) {
                // The call has the whole object for itself.
                format!("&{}", self.give(&value, ty)?)
            } else {
                value.lent()
            });
        }
        Ok((out, draws))
    }

    /// The class of the method that a call without an object is of: the nearest around that has one of that name.
    fn nearest(&self, name: &str) -> Option<usize> {
        let mut at = self.class;
        loop {
            let of = &self.all.own.classes()[at];
            if of.has_method(name) || self.all.classes[at].record && self.all.classes[at].fields.iter().any(|f| f.java == name) {
                return Some(at);
            }
            if of.node.child_by_field_name("superclass").is_some() {
                return None;
            }
            // An enum's own `ordinal()`.
            if self.all.classes[at].shape == Shape::Enum && matches!(name, "values" | "ordinal" | "name" | "toString") {
                return Some(at);
            }
            at = of.place.class?;
        }
    }

    /// A call; none for one that gives nothing.
    fn call(&mut self, e: Node<'t>) -> Res<Option<Ex>> {
        let alone = self.alone.take() == Some((e.start_byte(), e.end_byte()));
        let (name, args) = (self.t(part(e, "name")?), self.arguments(e));
        let unknown = || format!("{name}()");
        // The object, or the class alone.
        let (class, receiver, by_class) = match e.child_by_field_name("object") {
            None => (self.nearest(name).ok_or_else(unknown)?, None, false),
            Some(o) if o.kind() == "this" => (self.class, None, false),
            Some(object) => match self.class_named(object) {
                Some(class) => (class, None, true),
                None => {
                    if let Some(kind) = self.game(object) {
                        return self.game_static(kind, name, &args).map(Some);
                    }
                    if let Some(done) = self.of_java(self.t(object), name, &args)? {
                        return Ok(Some(done));
                    }
                    let of = self.expr(object)?.there();
                    let (Enum(class) | Value(class)) = of.ty else { return self.of_value(of, name, &args).map(Some) };
                    (class, Some(of), false)
                }
            },
        };
        let info = &self.all.classes[class];
        let this = if receiver.is_none() && !by_class && class == self.class { self.this } else { None };
        let among: Vec<usize> = info.methods.iter().copied().filter(|m| self.all.methods[*m].java == name).collect();
        if among.is_empty() {
            if info.shape == Shape::Enum && name == "values" && args.is_empty() && receiver.is_none() {
                return Ok(Some(Ex::atom(format!("{}::ALL", self.path(class)), Array(Box::new(Enum(class)))).form(Form::Lent)));
            }
            if self.has_method(class, name) || !args.is_empty() {
                return no(unknown());
            }
            let object = receiver.or(this.map(|this| Ex::atom(this, Enum(class)))).ok_or_else(unknown)?;
            return Ok(Some(match name {
                "ordinal" if info.shape == Shape::Enum => Ex::new(format!("{} as i32", object.at(CAST)), Int, CAST),
                "name" | "toString" if info.shape == Shape::Enum => {
                    Ex::atom(format!("{}.name()", object.at(ATOM)), Str).form(Form::Lent)
                }
                // A record's `x()`.
                _ if info.record => {
                    let i = info.fields.iter().position(|f| f.java == name && !f.of_class).ok_or_else(unknown)?;
                    self.own_field(class, i, Some(object))?
                }
                _ => return no(unknown()),
            }));
        }
        let method = self.pick(&among, &args)?.ok_or_else(unknown)?;
        let of = &self.all.methods[method];
        if of.changes && !alone {
            return no("a call that changes the object, inside another");
        }
        let before = if of.of_class {
            format!("{}::", self.path(class))
        } else {
            if info.shape == Shape::Statics {
                return no(unknown());
            }
            let object = receiver.or(this.map(|this| Ex::atom(this, Bool)));
            format!("{}.", object.ok_or_else(unknown)?.at(ATOM))
        };
        // Another class may have its own version.
        if !of.of_class && self.all.own.classes()[class].open && !super::is(of.node, "private") && !super::is(of.node, "final") {
            return no(unknown());
        }
        let gives = of.gives.clone()?;
        let (args, draws) = self.given_parts(method, &args)?;
        if gives.is_none() && !alone {
            return no(unknown());
        }
        let call = format!("{before}{}", of.rust);
        let gives = gives.unwrap_or(Bool);
        Ok(Some(match draws {
            Some(graphics) => {
                let code = self.apart(&graphics, &call, args, false);
                let tight = if code.starts_with('{') { LOOSE } else { ATOM };
                Ex::new(code, gives, tight)
            }
            None => Ex::atom(format!("{call}({})", args.join(", ")), gives),
        }))
    }

    /// Minecraft's `ARGB`: a colour from its parts, or a part of one.
    fn color(&self, name: &str, given: &[Ex]) -> Res<Ex> {
        let whole = |e: &Ex| self.as_type(e, &Int).map(|e| e.at(CAST + 1));
        // Seen, by a number from 0 to 1.
        let alpha = |e: &Ex| match e.ty {
            Float => Ok(format!("(f32::floor({} * 255.0) as i32)", e.typed().at(CAST + 1))),
            _ => whole(e),
        };
        let part = |by: u8, e: &Ex| Ok(Ex::new(format!("({} >> {by}) & 255", whole(e)?), Int, LOOSE));
        let code = match (name, given) {
            ("color", [r, g, b]) => {
                format!("-0x1000000 | (({} & 255) << 16) | (({} & 255) << 8) | ({} & 255)", whole(r)?, whole(g)?, whole(b)?)
            }
            ("color", [a, r, g, b]) => format!(
                "({} << 24) | (({} & 255) << 16) | (({} & 255) << 8) | ({} & 255)",
                whole(a)?,
                whole(r)?,
                whole(g)?,
                whole(b)?
            ),
            ("color", [a, rgb]) => format!("({} << 24) | ({} & 0xFFFFFF)", alpha(a)?, whole(rgb)?),
            ("white", [a]) => format!("({} << 24) | 0xFFFFFF", alpha(a)?),
            ("black", [a]) => format!("{} << 24", alpha(a)?),
            ("opaque", [rgb]) => format!("{} | -0x1000000", whole(rgb)?),
            ("alpha", [c]) => return part(24, c),
            ("red", [c]) => return part(16, c),
            ("green", [c]) => return part(8, c),
            ("blue", [c]) => format!("{} & 255", whole(c)?),
            _ => return no(format!("ARGB.{name}")),
        };
        Ok(Ex::new(code, Int, LOOSE))
    }

    /// `Math.max(a, b)` and other static methods of Java, and a few of Minecraft's `Mth`.
    fn of_java(&mut self, class: &str, name: &str, args: &[Node<'t>]) -> Res<Option<Ex>> {
        const KNOWN: &[&str] =
            &["Math", "StrictMath", "Mth", "String", "Integer", "Long", "Boolean", "Float", "Double", "Objects", "ARGB"];
        if self.vars.contains_key(class) || !KNOWN.contains(&class) {
            return Ok(None);
        }
        let unknown = || no(format!("{class}.{name}"));
        let given = args.iter().map(|arg| self.expr(*arg)).collect::<Res<Vec<Ex>>>()?;
        if class == "ARGB" {
            return self.color(name, &given).map(Some);
        }
        let (math, mth) = (matches!(class, "Math" | "StrictMath"), class == "Mth");
        // `f64::sqrt(x)`: Rust knows a number's type then.
        let plain = |ty: &Ty, name: &str, args: &[&Ex]| -> Res<Ex> {
            let args = args.iter().map(|a| self.give(a, ty)).collect::<Res<Vec<_>>>()?;
            Ok(Ex::atom(format!("{}::{name}({})", ty.rust(), args.join(", ")), ty.clone()))
        };
        // Used twice in what is written.
        let simple = |e: &Ex| e.tight == ATOM && !e.code.contains('(');
        let numbers = given.iter().all(|e| e.ty.is_number());
        let widest = given.iter().try_fold(Int, |ty, e| promoted(&ty, &e.ty));
        Ok(Some(match (name, &given[..]) {
            ("max" | "min", [a, b]) if numbers => {
                let ty = match class {
                    "Integer" => Int,
                    "Long" => Long,
                    "Float" => Float,
                    "Double" => Double,
                    _ if math => widest?,
                    _ => return unknown(),
                };
                plain(&ty, name, &[a, b])?
            }
            ("abs", [a]) if (math || mth) && numbers => {
                let ty = widest?;
                plain(&ty, if ty.is_whole() { "wrapping_abs" } else { "abs" }, &[a])?
            }
            ("sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "exp" | "floor" | "ceil" | "cbrt" | "log10", [a])
                if math && numbers =>
            {
                plain(&Double, name, &[a])?
            }
            ("log", [a]) if math && numbers => plain(&Double, "ln", &[a])?,
            ("pow", [a, b]) if math && numbers => plain(&Double, "powf", &[a, b])?,
            ("atan2" | "hypot", [a, b]) if math && numbers => plain(&Double, name, &[a, b])?,
            ("round", [a]) if math && matches!(a.ty, Float | Double) => {
                // Halves go up, also below zero.
                let to = if a.ty == Double { Long } else { Int };
                let half = self.operate("+", a.typed(), Ex::number("0.5", a.ty.clone()))?;
                Ex::new(format!("{}::floor({}) as {}", a.ty.rust(), half.code, to.rust()), to, CAST)
            }
            ("clamp", [v, low, high]) if math && v.ty == low.ty && low.ty == high.ty && matches!(v.ty, Int | Float | Double) => {
                Ex::atom(format!("{}::clamp({}, {}, {})", v.ty.rust(), v.code, low.code, high.code), v.ty.clone())
            }
            ("clamp", [v, low, high]) if mth && numbers => {
                let ty = widest?;
                let raised = plain(&ty, "max", &[v, low])?;
                plain(&ty, "min", &[&raised, high])?
            }
            ("floor" | "ceil", [a]) if mth && matches!(a.ty, Float | Double) => {
                Ex::new(format!("{} as i32", plain(&a.ty, name, &[a])?.code), Int, CAST)
            }
            ("sqrt", [a]) if mth && numbers && a.ty != Double => plain(&Float, name, &[a])?,
            ("lerp", [part, from, to]) if mth && numbers && simple(from) => {
                let ty = widest?.max(Float);
                let (part, from, to) = (self.as_type(part, &ty)?, self.as_type(from, &ty)?, self.as_type(to, &ty)?);
                let way = self.operate("-", to, from.clone())?;
                let way = self.operate("*", part, way)?;
                self.operate("+", from, way)?
            }
            ("square", [a]) if mth && numbers && simple(a) && !matches!(a.ty, Byte | Short) => {
                self.operate("*", a.clone(), a.clone())?
            }
            ("valueOf" | "toString", [a]) => {
                let known = match class {
                    "String" => matches!(a.ty, Int | Long | Bool) && name == "valueOf",
                    "Integer" => a.ty == Int && name == "toString",
                    "Long" => matches!(a.ty, Int | Long) && name == "toString",
                    "Boolean" => a.ty == Bool && name == "toString",
                    _ => false,
                };
                if !known {
                    return unknown();
                }
                Ex::atom(format!("{}.to_string()", a.object()), Str)
            }
            ("join", [with, parts]) if class == "String" && with.ty == Str && parts.ty == List(Box::new(Str)) => {
                Ex::atom(format!("{}.join({})", parts.at(ATOM), with.lent()), Str)
            }
            ("format", [format, rest @ ..]) if class == "String" => self.formatted(format, rest)?,
            ("equals", [a, b]) if class == "Objects" => self.same(a, b)?,
            _ => return unknown(),
        }))
    }

    pub fn same(&self, a: &Ex, b: &Ex) -> Res<Ex> {
        if let Ty::Game(kind) = a.ty
            && a.ty == b.ty
        {
            return self.same_game(kind, a, b).ok_or_else(|| "equals()".into());
        }
        if a.ty != b.ty || !a.ty.is_key() {
            return no("equals()");
        }
        if a.ty != Str {
            let (a, b) = self.pair(a, b, &a.ty)?;
            return Ok(Ex::new(format!("{} == {}", a.at(COMPARE + 1), b.at(COMPARE + 1)), Bool, COMPARE));
        }
        let side = |e: &Ex| if e.form == Form::Lent { e.at(COMPARE + 1) } else { format!("{}.as_str()", e.at(ATOM)) };
        Ok(Ex::new(format!("{} == {}", side(a), side(b)), Bool, COMPARE))
    }

    /// `String.format("%d of %s", a, b)`.
    fn formatted(&mut self, format: &Ex, rest: &[Ex]) -> Res<Ex> {
        let why = "String.format";
        let written = format.code.strip_prefix('"').and_then(|c| c.strip_suffix('"')).ok_or(why)?;
        let (mut out, mut args) = (String::new(), String::new());
        let (mut letters, mut next) = (written.chars(), rest.iter());
        while let Some(c) = letters.next() {
            match c {
                '{' => out += "{{",
                '}' => out += "}}",
                '%' => {
                    let mut width = String::new();
                    let kind = loop {
                        match letters.next().ok_or(why)? {
                            c if c.is_ascii_digit() => width.push(c),
                            c => break c,
                        }
                    };
                    if kind == '%' && width.is_empty() {
                        out.push('%');
                        continue;
                    }
                    let arg = next.next().ok_or(why)?;
                    let padded = width.is_empty() || width.starts_with('0') && width.len() == 2;
                    match kind {
                        's' if width.is_empty() => out += "{}",
                        'd' if arg.ty.is_whole() && width.is_empty() => out += "{}",
                        'd' if arg.ty.is_whole() && padded => out += &format!("{{:{width}}}"),
                        // Of a fraction, a half goes up in Java and to the even digit in Rust.
                        _ => return no(why),
                    }
                    args += &format!(", {}", self.shown(arg)?);
                }
                c => out.push(c),
            }
        }
        if next.next().is_some() {
            return no(why);
        }
        Ok(Ex::atom(format!("format!(\"{out}\"{args})"), Str))
    }

    /// A method of a text, list, set, map or builder that only looks at it.
    fn of_value(&mut self, of: Ex, name: &str, args: &[Node<'t>]) -> Res<Ex> {
        if of.ty == Ty::Game(Game::Text) && name == "withStyle" {
            return self.styled(&of, args);
        }
        let given = args.iter().map(|arg| self.expr(*arg)).collect::<Res<Vec<Ex>>>()?;
        if let Ty::Game(kind) = of.ty {
            return self.of_game(kind, &of, name, &given);
        }
        let o = of.typed().at(ATOM);
        let call = |name: &str, args: String, ty: Ty| Ok(Ex::atom(format!("{o}.{name}({args})"), ty));
        let count = |code: String| Ok(Ex::new(format!("{code} as i32"), Int, CAST));
        let text = given.iter().all(|e| e.ty == Str);
        match (&of.ty, name, &given[..]) {
            (Str | Builder, "length", []) => count(format!("{o}.encode_utf16().count()")),
            (Str | Builder | List(_) | Set(_) | Map(..), "isEmpty", []) => call("is_empty", String::new(), Bool),
            (Str | Enum(_), "equals", [b]) => self.same(&of, b),
            (Str, "contains", [b]) if text => call("contains", b.lent(), Bool),
            (Str, "startsWith", [b]) if text => call("starts_with", b.lent(), Bool),
            (Str, "endsWith", [b]) if text => call("ends_with", b.lent(), Bool),
            (Str, "toLowerCase", []) => call("to_lowercase", String::new(), Str),
            (Str, "toUpperCase", []) => call("to_uppercase", String::new(), Str),
            (Str, "replace", [a, b]) if text => call("replace", format!("{}, {}", a.lent(), b.lent()), Str),
            (Str, "concat", [b]) if text => self.join(&[of.clone(), b.clone()]),
            (Str, "repeat", [n]) => call("repeat", self.place(n)?, Str),
            (Str, "toString", []) => Ok(of.clone()),
            (Builder, "toString", []) => call("clone", String::new(), Str),
            // Java cuts off all up to the space, and no other blanks.
            (Str, "trim", []) => Ok(call("trim_matches", "|c: char| c <= ' '".into(), Str)?.form(Form::Lent)),
            (List(_) | Set(_) | Map(..), "size", []) => count(format!("{o}.len()")),
            (List(item), "get", [i]) => Ok(Ex::atom(format!("{o}[{}]", self.place(i)?), (**item).clone()).form(Form::Kept)),
            (List(item), "contains", [b]) if **item == Str && text => {
                Ok(Ex::atom(format!("{o}.iter().any(|x| x == {})", b.lent()), Bool))
            }
            (List(item) | Set(item), "contains", [b]) if **item == b.ty && b.ty.is_key() => call("contains", b.key(), Bool),
            (Map(key, _), "containsKey", [b]) if **key == b.ty => call("contains_key", b.key(), Bool),
            (Map(key, item), "get", [b]) if **key == b.ty && !item.is_shared() && !matches!(**item, Maybe(_)) => {
                Ok(Ex::atom(format!("{o}.get({}).cloned()", b.key()), Maybe(item.clone())))
            }
            (Map(key, item), "getOrDefault", [b, or]) if **key == b.ty && !item.is_shared() => {
                let or = self.give(or, item)?;
                Ok(Ex::atom(format!("{o}.get({}).cloned().unwrap_or({or})", b.key()), (**item).clone()))
            }
            _ => no(format!(".{name}()")),
        }
    }

    // Statements.

    fn nested(&mut self, node: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        let (vars, mut lines) = (self.vars.clone(), Vec::new());
        let list = if node.kind() == "block" { children(node) } else { vec![node] };
        let done = list.into_iter().try_for_each(|s| self.statement(s, &mut lines));
        self.vars = vars;
        out.extend(lines.into_iter().map(indent));
        done
    }

    /// A name for a variable.
    pub fn declare(&mut self, java: &'t str, ty: Ty, form: Form) -> Res<String> {
        let rust = variable(java);
        if self.vars.iter().any(|(other, var)| *other != java && var.rust == rust) {
            return no(java);
        }
        self.vars.insert(java, Var { rust: rust.clone(), ty, form, there: false });
        Ok(rust)
    }

    /// A parameter, and what must be written for one that the code changes.
    pub fn param(&mut self, java: &'t str, ty: &Ty, lines: &mut Vec<String>) -> Res<String> {
        let form = if ty.is_copy() { Form::Kept } else { Form::Lent };
        let rust = self.declare(java, ty.clone(), form)?;
        if self.assigned.contains(java) {
            if ty.is_copy() {
                lines.push(format!("let mut {rust} = {rust};"));
            } else if *ty == Str {
                lines.push(format!("let mut {rust} = {rust}.to_string();"));
                self.declare(java, Str, Form::Kept)?;
            } else {
                return no(java);
            }
        }
        Ok(format!("{rust}: {}", ty.borrowed()))
    }

    /// What a whole statement gives or takes: a call that changes the object may be that.
    fn whole_value(&mut self, e: Node<'t>, ty: &Ty) -> Res<Ex> {
        let e = inner(e);
        self.alone = Some((e.start_byte(), e.end_byte()));
        let value = self.value_for(e, ty);
        self.alone = None;
        value
    }

    pub fn statement(&mut self, s: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        match s.kind() {
            "local_variable_declaration" => self.local(s, out),
            "expression_statement" => self.done(inner(children(s).into_iter().next().ok_or("nothing")?), out),
            "block" => {
                out.push("{".into());
                self.nested(s, out)?;
                out.push("}".into());
                Ok(())
            }
            "if_statement" => {
                let (first, mut s, mut start) = (s, s, "if");
                loop {
                    let test = part(s, "condition")?;
                    let condition = self.truth(test)?;
                    out.push(format!("{start} {} {{", in_condition(condition)));
                    let then = part(s, "consequence")?;
                    let known = self.known(test, true, &[then]);
                    self.with(&known, |w| w.nested(then, out))?;
                    let Some(other) = s.child_by_field_name("alternative") else { break };
                    if other.kind() != "if_statement" {
                        out.push("} else {".into());
                        let known = self.known(test, false, &[other]);
                        self.with(&known, |w| w.nested(other, out))?;
                        break;
                    }
                    (s, start) = (other, "} else if");
                }
                out.push("}".into());
                // After `if (a == null) return;` it is there.
                if first.child_by_field_name("alternative").is_none() && leaves(part(first, "consequence")?) {
                    let rest: Vec<Node> = std::iter::successors(first.next_named_sibling(), |n| n.next_named_sibling()).collect();
                    let known = self.known(part(first, "condition")?, false, &rest);
                    self.there(&known);
                }
                Ok(())
            }
            "while_statement" => {
                let condition = inner(part(s, "condition")?);
                out.push(match self.t(condition) {
                    "true" => "loop {".into(),
                    _ => format!("while {} {{", in_condition(self.truth(condition)?)),
                });
                self.looped(Vec::new(), part(s, "body")?, out)?;
                out.push("}".into());
                Ok(())
            }
            "do_statement" => {
                let body = part(s, "body")?;
                if all_nodes(body).iter().any(|n| n.kind() == "continue_statement") {
                    return no("continue in do");
                }
                out.push("loop {".into());
                self.looped(Vec::new(), body, out)?;
                let condition = self.expr(part(s, "condition")?)?;
                out.push(format!("    if !{} {{", condition.at(ATOM)));
                out.extend(["        break;".into(), "    }".into(), "}".into()]);
                Ok(())
            }
            "for_statement" => self.counted(s, out),
            "enhanced_for_statement" => self.each(s, out),
            "return_statement" => {
                if self.constructor {
                    return no("return in a constructor");
                }
                let Some(e) = children(s).into_iter().next().map(inner) else {
                    out.push("return;".into());
                    return Ok(());
                };
                let ty = self.gives.clone().ok_or("return")?;
                let text = ty == Ty::Game(Game::Text) && self.changed.contains(self.t(e));
                if (ty.is_shared() || text) && e.kind() == "identifier" {
                    // The method's own list goes to whoever called it.
                    let var = self.vars.get(self.t(e)).filter(|v| v.form == Form::Kept && v.ty == ty).ok_or("a shared list")?;
                    out.push(format!("return {};", var.rust));
                    return Ok(());
                }
                let value = self.whole_value(e, &ty)?;
                out.push(format!("return {};", value.code));
                Ok(())
            }
            "break_statement" | "continue_statement" => {
                if !children(s).is_empty() {
                    return no("a label");
                }
                let next = if s.kind() == "break_statement" {
                    self.loops.last().cloned().flatten().map(|_| Vec::new())
                } else {
                    self.loops.iter().rev().flatten().next().cloned()
                };
                out.extend(next.ok_or("break")?);
                out.push(format!("{};", s.kind().trim_end_matches("_statement")));
                Ok(())
            }
            "switch_expression" => self.switch(s, out),
            "throw_statement" => {
                let e = inner(children(s).into_iter().next().ok_or("throw")?);
                let known = e.kind() == "object_creation_expression" && THROWN.contains(&self.t(part(e, "type")?));
                let args = self.arguments(e);
                if !known || args.len() > 1 {
                    return no("throw");
                }
                let text = args.first().map(|a| self.expr(*a)).transpose()?;
                out.push(match text {
                    None => "panic!();".into(),
                    Some(e) if e.ty != Str => return no("throw"),
                    Some(e) => match e.code.strip_prefix("format!(") {
                        Some(rest) => format!("panic!({rest};"),
                        None => format!("panic!(\"{{}}\", {});", e.code),
                    },
                });
                Ok(())
            }
            ";" => Ok(()),
            kind => no(kind.trim_end_matches("_statement").replace('_', " ")),
        }
    }

    /// Whether an expression is a value that can be `null`, where one of a type is wanted.
    fn made_none(&mut self, e: Node<'t>, ty: &Ty) -> bool {
        self.alone = Some((e.start_byte(), e.end_byte()));
        let none = matches!(e.kind(), "method_invocation" | "identifier" | "field_access")
            && self.expr(e).is_ok_and(|e| matches!(e.ty, Maybe(of) if *of == *ty));
        self.alone = None;
        none
    }

    fn local(&mut self, s: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        let written = part(s, "type")?;
        for own in children(s).into_iter().filter(|c| c.kind() == "variable_declarator") {
            let (java, value) = (self.t(part(own, "name")?), own.child_by_field_name("value"));
            if own.child_by_field_name("dimensions").is_some() {
                return no("[]");
            }
            let ty = match self.t(written) {
                "var" => {
                    let e = inner(value.ok_or("var")?);
                    self.alone = Some((e.start_byte(), e.end_byte()));
                    let ty = self.expr(e).map(|e| e.ty);
                    self.alone = None;
                    ty?
                }
                "StringBuilder" => Builder,
                _ => self.all.ty(self.class, written)?,
            };
            if ty.is_lent() || ty.is_known() {
                let e = self.expr(value.filter(|_| !self.assigned.contains(java)).ok_or(java)?)?;
                if e.ty != ty {
                    return no(java);
                }
                self.vars.insert(java, Var { rust: e.code, ty, form: Form::Lent, there: false });
                continue;
            }
            // It may be `null` by what the code does with it, or by what it starts as.
            let none = self.missing.contains(java) || value.is_some_and(|value| self.made_none(inner(value), &ty));
            let ty = if none { ty.maybe() } else { ty };
            let e = value.map(|value| self.whole_value(value, &ty)).transpose()?;
            // Text that is added to later must be new here.
            let new = |e: &Ex| {
                let code = e.code.trim_start_matches('(');
                code.strip_prefix("{ let mut t = ").unwrap_or(code).starts_with("mod_api::Text::")
            };
            if ty == Ty::Game(Game::Text) && self.changed.contains(java) && !e.as_ref().is_some_and(new) {
                return no("a shared text");
            }
            let mutable = if self.assigned.contains(java) || self.changed.contains(java) { "mut " } else { "" };
            let rust = self.declare(java, ty.clone(), Form::Kept)?;
            // Rust sees what the others are.
            let said = match &e {
                Some(e) => {
                    e.literal && !matches!(ty, Int | Double)
                        || self.wraps && ty.is_whole()
                        || e.code.ends_with("::new()")
                        || e.code.contains("None")
                }
                None => true,
            };
            let said = if said { format!(": {}", ty.rust()) } else { String::new() };
            out.push(format!("let {mutable}{rust}{said}{};", e.map_or(String::new(), |e| format!(" = {}", e.code))));
        }
        Ok(())
    }

    /// The body of a loop.
    fn looped(&mut self, next: Vec<String>, body: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        self.loops.push(Some(next));
        let done = self.nested(body, out);
        self.loops.pop();
        done
    }

    fn each(&mut self, s: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        let (list, java) = (self.expr(part(s, "value")?)?.there(), self.t(part(s, "name")?));
        let (List(of) | Array(of)) = list.ty.clone() else { return no("for over a set") };
        let written = part(s, "type")?;
        let ty = if self.t(written) == "var" { (*of).clone() } else { self.all.boxed(self.class, written)? };
        if ty != *of || of.is_shared() {
            return no("a cast");
        }
        let body = part(s, "body")?;
        let nodes = all_nodes(body);
        // The body may change what the list is in.
        let acts = |n: &Node| matches!(n.kind(), "assignment_expression" | "update_expression" | "method_invocation");
        let own = self.this.is_some_and(|this| list.code.contains(this)) && nodes.iter().any(acts);
        let mutable = if changed(&nodes, self.src, true).contains(java) { "mut " } else { "" };
        let vars = self.vars.clone();
        let rust = self.declare(java, ty.clone(), Form::Kept)?;
        let how = match (own, ty.is_copy()) {
            (true, _) if list.form == Form::Kept => "clone()",
            (true, _) => "to_vec()",
            (false, true) => "iter().copied()",
            (false, false) => "iter().cloned()",
        };
        out.push(format!("for {mutable}{rust} in {}.{how} {{", list.at(ATOM)));
        let done = self.looped(Vec::new(), body, out);
        self.vars = vars;
        out.push("}".into());
        done
    }

    fn counted(&mut self, s: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        let named = |field: &str| -> Vec<Node<'t>> {
            s.children_by_field_name(field, &mut s.walk()).filter(|n| n.is_named() && !n.is_extra()).collect()
        };
        let (init, update) = (named("init"), named("update"));
        let condition = s.child_by_field_name("condition").map(inner);
        let body = part(s, "body")?;
        let vars = self.vars.clone();
        if let ([init], Some(condition), [update]) = (&init[..], condition, &update[..])
            && let Some((java, range)) = self.range(*init, condition, *update, body)?
        {
            let rust = self.declare(java, Int, Form::Kept)?;
            out.push(format!("for {rust} in {range} {{"));
            let done = self.looped(Vec::new(), body, out);
            self.vars = vars;
            out.push("}".into());
            return done;
        }
        let mut lines = Vec::new();
        for init in init {
            if init.kind() == "local_variable_declaration" {
                self.statement(init, &mut lines)?;
            } else {
                self.done(inner(init), &mut lines)?;
            }
        }
        lines.push(match condition {
            Some(condition) => format!("while {} {{", in_condition(self.truth(condition)?)),
            None => "loop {".into(),
        });
        let mut next = Vec::new();
        for update in update {
            self.done(inner(update), &mut next)?;
        }
        self.looped(next.clone(), body, &mut lines)?;
        lines.extend(next.into_iter().map(indent));
        lines.push("}".into());
        self.vars = vars;
        out.push("{".into());
        out.extend(lines.into_iter().map(indent));
        out.push("}".into());
        Ok(())
    }

    /// `for (int i = 0; i < n; i++)`, where nothing in the body changes `i` or `n`.
    fn range(&mut self, init: Node<'t>, end: Node<'t>, update: Node<'t>, body: Node<'t>) -> Res<Option<(&'t str, String)>> {
        let own: Vec<Node> = children(init).into_iter().filter(|c| c.kind() == "variable_declarator").collect();
        let [own] = own[..] else { return Ok(None) };
        if init.child_by_field_name("type").is_none_or(|t| self.t(t) != "int") || end.kind() != "binary_expression" {
            return Ok(None);
        }
        let java = self.t(part(own, "name")?);
        let (left, op, right) = (part(end, "left")?, self.t(part(end, "operator")?), part(end, "right")?);
        let step = self.t(update).replace(' ', "");
        let up = (step == format!("{java}++") || step == format!("++{java}")) && matches!(op, "<" | "<=");
        let down = (step == format!("{java}--") || step == format!("--{java}")) && matches!(op, ">" | ">=");
        let nodes = all_nodes(body);
        let (set, changed) = (changed(&nodes, self.src, true), changed(&nodes, self.src, false));
        if self.t(left) != java || set.contains(java) || !(up || down) {
            return Ok(None);
        }
        // Java looks at the end again each time.
        let steady = all_nodes(right).iter().all(|n| {
            let is = |field: &str| n.parent().is_some_and(|p| p.child_by_field_name(field) == Some(*n));
            let name = self.t(*n);
            match n.kind() {
                "identifier" if is("name") => matches!(name, "size" | "length"),
                "identifier" if is("field") => name == "length",
                "identifier" => self.vars.contains_key(name) && name != java && !set.contains(name) && !changed.contains(name),
                "this" => false,
                _ => true,
            }
        });
        if !steady {
            return Ok(None);
        }
        let (from, to) = (self.expr(part(own, "value")?)?, self.expr(right)?);
        if from.ty != Int || to.ty != Int {
            return Ok(None);
        }
        // Of two that are only digits, Rust must know one's type.
        let to = if self.wraps && to.literal { Ex::new(format!("{}_i32", to.code), Int, to.tight) } else { to };
        let (first, last) = (from.at(EITHER), to.at(EITHER));
        Ok(Some((
            java,
            match op {
                "<" => format!("{first}..{last}"),
                "<=" => format!("{first}..={last}"),
                ">=" => format!("({last}..={first}).rev()"),
                _ => format!("({}..={first}).rev()", self.operate("+", to, Ex::number("1", Int))?.at(EITHER)),
            },
        )))
    }

    /// An expression that is a statement.
    pub fn done(&mut self, e: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        let from = out.len();
        self.act(e, out)?;
        // `a[a.len() - 1] = x;`: Rust wants the place first.
        for line in &mut out[from..] {
            if let Some((list, at, rest)) = placed(line).filter(|(list, at, _)| has_word(at, list)) {
                *line = format!("{{\n    let at = {at};\n    {list}[at]{rest}\n}}");
            }
        }
        Ok(())
    }

    fn act(&mut self, e: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        match e.kind() {
            "assignment_expression" => {
                let (op, value) = (self.t(part(e, "operator")?), part(e, "right")?);
                let left = inner(part(e, "left")?);
                if let Some((of, ty)) = self.kept(left)? {
                    if op == "=" {
                        let value = self.whole_value(value, &ty)?;
                        out.push(format!("{of}.set({});", value.code));
                        return Ok(());
                    }
                    let (now, value) = (self.expr(left)?, self.expr(value)?);
                    return self.combine_kept(&of, now, op.trim_end_matches('='), value, out);
                }
                if left.kind() == "array_access"
                    && let Some((of, Array(item))) = self.kept(part(left, "array")?)?
                {
                    let at = self.index(part(left, "index")?)?;
                    let value = if op == "=" {
                        self.value_for(value, &item)?
                    } else {
                        let (now, value) = (self.expr(left)?, self.expr(value)?);
                        self.combined(&now, op.trim_end_matches('='), value)?
                    };
                    out.push(format!(
                        "{{\n    let (at, value) = ({at}, {});\n    {of}.change(|all| all[at] = value);\n}}",
                        value.typed().code
                    ));
                    return Ok(());
                }
                let to = self.target(inner(part(e, "left")?))?;
                if op == "=" {
                    let value = self.whole_value(value, &to.ty)?;
                    out.push(format!("{} = {};", to.code, value.code));
                    return Ok(());
                }
                let value = self.expr(value)?;
                self.combine(to, op.trim_end_matches('='), value, out)
            }
            "update_expression" => {
                let to = inner(children(e).into_iter().next().ok_or("++")?);
                let op = if self.t(e).contains("++") { "+" } else { "-" };
                let one = |ty: &Ty| if ty.is_whole() { Ex::number("1", Int) } else { Ex::number("1.0", ty.clone()) };
                if let Some((of, ty)) = self.kept(to)? {
                    let now = self.expr(to)?;
                    return self.combine_kept(&of, now, op, one(&ty), out);
                }
                let to = self.target(to)?;
                let one = one(&to.ty);
                self.combine(to, op, one, out)
            }
            "method_invocation" => {
                if self.changes_list(e, out)? {
                    return Ok(());
                }
                if let Some(of) = e.child_by_field_name("object").filter(|of| self.class_named(*of).is_none())
                    && let Ok(Ex { ty: Ty::Game(kind), code, .. }) = self.expr(of)
                    && kind.is_lent()
                {
                    let (name, args) = (self.t(part(e, "name")?), self.arguments(e));
                    let line = self.draw(kind, &Ex::atom(code, Ty::Game(kind)), name, &args)?;
                    let line = line.ok_or_else(|| format!(".{name}()"))?;
                    if !line.is_empty() {
                        out.push(format!("{line};"));
                    }
                    return Ok(());
                }
                self.alone = Some((e.start_byte(), e.end_byte()));
                let call = self.call(e);
                self.alone = None;
                out.push(format!("{};", call?.ok_or("nothing")?.code));
                Ok(())
            }
            kind => no(kind.trim_end_matches("_expression").replace('_', " ")),
        }
    }

    /// The static field that an expression is, as the function that gives it, if that is no constant.
    fn kept(&mut self, e: Node<'t>) -> Res<Option<(String, Ty)>> {
        if !matches!(e.kind(), "identifier" | "field_access") || self.vars.contains_key(self.t(e)) {
            return Ok(None);
        }
        let Ok(value) = self.expr(e) else { return Ok(None) };
        let of = value.code.strip_suffix("().read()").or(value.code.strip_suffix("().get()"));
        Ok(of.map(|of| (format!("{of}()"), value.ty)))
    }

    /// What `now op value` is, in `now`'s type.
    fn combined(&mut self, now: &Ex, op: &str, value: Ex) -> Res<Ex> {
        if now.ty == Str && op == "+" {
            return self.join(&[now.clone(), value]);
        }
        let result = self.operate(op, now.clone(), value)?;
        if result.ty == now.ty { Ok(result) } else { self.cast(&result, &now.ty) }
    }

    fn combine_kept(&mut self, of: &str, now: Ex, op: &str, value: Ex, out: &mut Vec<String>) -> Res<()> {
        let result = self.combined(&now, op, value)?;
        out.push(format!("{of}.set({});", result.code));
        Ok(())
    }

    /// `to += value`, whose result has `to`'s type again.
    fn combine(&mut self, to: Ex, op: &str, value: Ex, out: &mut Vec<String>) -> Res<()> {
        if to.ty == Str && op == "+" {
            let text = if value.ty == Str { value.lent() } else { format!("&{}", self.join(&[value])?.code) };
            out.push(format!("{}.push_str({text});", to.code));
            return Ok(());
        }
        let result = self.operate(op, to.clone(), value.clone())?;
        let narrow = matches!(to.ty, Byte | Short) || matches!(op, "<<" | ">>" | ">>>");
        if result.ty == to.ty && !narrow && !(self.wraps && to.ty.is_whole() && matches!(op, "+" | "-" | "*")) {
            out.push(format!("{} {op}= {};", to.code, self.give(&value, &to.ty)?));
            return Ok(());
        }
        let result = if result.ty == to.ty { result } else { self.cast(&result, &to.ty)? };
        out.push(format!("{} = {};", to.code, result.code));
        Ok(())
    }

    /// Whether a list, map or array may be changed: the method's own, or the object's.
    fn is_own(&mut self, e: Node<'t>) -> Res<bool> {
        let own = e.kind() == "identifier" || e.kind() == "field_access" && part(e, "object")?.kind() == "this";
        Ok(own && self.expr(e)?.form == Form::Kept)
    }

    /// What an assignment changes.
    fn target(&mut self, e: Node<'t>) -> Res<Ex> {
        let to = self.expr(e)?;
        let name = match e.kind() {
            "identifier" => e,
            "field_access" if part(e, "object")?.kind() == "this" => part(e, "field")?,
            "array_access" => return if self.is_own(root(e))? { Ok(to) } else { no("a shared list") },
            _ => return no(self.t(e)),
        };
        let name = self.t(name);
        let var = e.kind() == "identifier" && self.vars.contains_key(name);
        let field = self.info().fields.iter().find(|f| f.java == name && !f.of_class);
        let free = var || field.is_some_and(|f| !f.fixed || self.constructor);
        if !free || !to.ty.is_copy() && to.form != Form::Kept { no(name) } else { Ok(to) }
    }

    /// `list.add(x);` and others, whose result nobody asks for.
    fn changes_list(&mut self, e: Node<'t>, out: &mut Vec<String>) -> Res<bool> {
        let (Some(object), name) = (e.child_by_field_name("object").map(inner), self.t(part(e, "name")?)) else {
            return Ok(false);
        };
        if !CHANGE.contains(&name) || object.kind() == "this" || self.class_named(object).is_some() {
            return Ok(false);
        }
        let args = self.arguments(e);
        // `builder.append(a).append(b)`.
        let mut builder = object;
        if object.kind() == "method_invocation" && name == "append" {
            if !self.changes_list(object, out)? {
                return no(".append()");
            }
            while builder.kind() == "method_invocation" {
                builder = inner(part(builder, "object")?);
            }
        }
        let of = self.expr(builder)?;
        if of.ty == Ty::Game(Game::Text) {
            // `text.append(more);`, of a text that nothing else has: see `Self::local`.
            let own = builder.kind() == "identifier" && self.vars.contains_key(self.t(builder)) && of.form == Form::Kept;
            let ("append", [more], true) = (name, &args[..], own) else { return no("a shared text") };
            let more = self.expr(*more)?;
            out.push(format!("{}.children.push({});", of.code, self.text(&more)?));
            return Ok(true);
        }
        if !of.ty.is_shared() {
            return Ok(false);
        }
        let kept = self.kept(builder)?.filter(|_| of.form == Form::Read && !matches!(of.ty, Maybe(_)));
        if kept.is_none() && !self.is_own(builder)? {
            return no("a shared list");
        }
        let to = if kept.is_some() { "all" } else { &of.code };
        let same = |e: Ex, ty: &Ty| if e.ty == *ty { Ok(e.key()) } else { no(format!(".{name}()")) };
        out.push(match (&of.ty, name, &args[..]) {
            (Builder, "append", [x]) => format!("{to}.{};", self.appended(*x)?),
            (_, "clear", []) => format!("{to}.clear();"),
            (List(item), "add", [x]) => format!("{to}.push({});", self.value_for(*x, item)?.code),
            (List(item), "add", [i, x]) => {
                format!("{to}.insert({}, {});", self.index(*i)?, self.value_for(*x, item)?.code)
            }
            (List(item), "set", [i, x]) => format!("{to}[{}] = {};", self.index(*i)?, self.value_for(*x, item)?.code),
            (List(_), "remove", [i]) => format!("{to}.remove({});", self.index(*i)?),
            (List(item), "addAll", [from]) if !item.is_shared() => {
                let from = self.expr(*from)?;
                if from.ty != of.ty || from.code == *of.code {
                    return no(".addAll()");
                }
                format!("{to}.extend({}.iter().cloned());", from.at(ATOM))
            }
            (Set(item), "add", [x]) => format!("{to}.insert({});", self.value_for(*x, item)?.code),
            (Map(key, item), "put", [k, x]) => {
                format!("{to}.insert({}, {});", self.value_for(*k, key)?.code, self.value_for(*x, item)?.code)
            }
            (Set(key) | Map(key, _), "remove", [k]) => format!("{to}.remove({});", same(self.expr(*k)?, key)?),
            _ => return no(format!(".{name}()")),
        });
        if let Some((of, _)) = kept
            && let Some(line) = out.pop()
        {
            out.push(change_kept(&of, line.trim_end_matches(';')).ok_or(name)?);
        }
        Ok(true)
    }

    /// What `append` puts after a builder's text.
    fn appended(&mut self, x: Node<'t>) -> Res<String> {
        if x.kind() == "character_literal" {
            let letter = self.t(x);
            let known = letter.is_ascii() && (letter.len() == 3 || matches!(letter, "'\\n'" | "'\\t'" | "'\\''" | "'\\\\'"));
            return if known { Ok(format!("push({letter})")) } else { no("char") };
        }
        let x = self.expr(x)?;
        if x.ty == Str {
            return Ok(format!("push_str({})", x.lent()));
        }
        Ok(format!("push_str(&{})", self.join(&[x])?.code))
    }

    /// The values a `case` is for, as a pattern; none for `default`.
    fn pattern(&mut self, label: Node<'t>, of: &Ty) -> Res<Option<String>> {
        let mut out = Vec::new();
        for value in children(label).into_iter().map(inner) {
            out.push(match (of, value.kind()) {
                (Enum(class), "identifier") => {
                    let name = self.t(value);
                    let rust = &self.all.classes[*class].values.iter().find(|v| v.0 == name).ok_or(name)?.1;
                    format!("{}::{rust}", self.path(*class))
                }
                (Ty::Game(Game::Direction), "identifier") => self.game_constant(Game::Direction, self.t(value))?.code,
                (Int | Short | Byte, "decimal_integer_literal" | "unary_expression") | (Str, "string_literal") => {
                    let e = self.expr(value)?;
                    if !e.literal && e.ty != Str {
                        return no("case");
                    }
                    e.code
                }
                _ => return no("case"),
            });
        }
        Ok(if out.is_empty() { None } else { Some(out.join(" | ")) })
    }

    fn switched(&mut self, s: Node<'t>) -> Res<(Ty, String)> {
        let of = self.expr(inner(part(s, "condition")?))?;
        let code = match of.ty {
            Str if of.form != Form::Lent => format!("{}.as_str()", of.at(ATOM)),
            Str | Int | Short | Byte | Enum(_) | Ty::Game(Game::Direction) => in_condition(of.code.clone()),
            _ => return no("switch"),
        };
        Ok((of.ty, code))
    }

    fn switch(&mut self, s: Node<'t>, out: &mut Vec<String>) -> Res<()> {
        let (ty, code) = self.switched(s)?;
        let cases = children(part(s, "body")?);
        out.push(format!("match {code} {{"));
        let mut labels: Vec<Option<String>> = Vec::new();
        let mut rest: Vec<String> = Vec::new();
        let last = cases.len().saturating_sub(1);
        for (i, case) in cases.into_iter().enumerate() {
            let (own, code): (Vec<Node>, Vec<Node>) = children(case).into_iter().partition(|p| p.kind() == "switch_label");
            for label in own {
                labels.push(self.pattern(label, &ty)?);
            }
            let arrow = case.kind() == "switch_rule";
            if code.is_empty() && i != last && !arrow {
                continue;
            }
            let mut lines = Vec::new();
            let vars = self.vars.clone();
            self.loops.push(None);
            let done = if arrow {
                let [s] = code[..] else { return no("switch") };
                let inside = if s.kind() == "block" { children(s) } else { vec![s] };
                inside.into_iter().try_for_each(|s| self.statement(s, &mut lines))
            } else {
                self.group(&code, i == last, &mut lines)
            };
            self.loops.pop();
            self.vars = vars;
            done?;
            let lines = lines.into_iter().map(|l| indent(indent(l)));
            // A `default` with other labels does the same for those.
            if labels.iter().any(Option::is_none) {
                labels.clear();
                rest = lines.collect();
            } else {
                let named: Vec<String> = labels.drain(..).flatten().collect();
                out.push(format!("    {} => {{", named.join(" | ")));
                out.extend(lines);
                out.push("    }".into());
            }
        }
        if rest.is_empty() {
            out.push("    _ => {}".into());
        } else {
            out.push("    _ => {".into());
            out.extend(rest);
            out.push("    }".into());
        }
        out.push("}".into());
        Ok(())
    }

    /// The code after `case x:`, which must not go on into the next.
    fn group(&mut self, code: &[Node<'t>], last: bool, out: &mut Vec<String>) -> Res<()> {
        let mut inside = match code {
            [one] if one.kind() == "block" => children(*one),
            _ => code.to_vec(),
        };
        let end = inside.last().map_or("", |s| s.kind());
        if !matches!(end, "break_statement" | "return_statement" | "continue_statement") && !last {
            return no("a case that goes on");
        }
        if end == "break_statement" && inside.last().is_some_and(|s| children(*s).is_empty()) {
            inside.pop();
        }
        inside.into_iter().try_for_each(|s| self.statement(s, out))
    }

    /// `switch` that is a value.
    fn switch_value(&mut self, s: Node<'t>) -> Res<Ex> {
        let (ty, code) = self.switched(s)?;
        let mut arms: Vec<(Option<String>, Ex)> = Vec::new();
        for case in children(part(s, "body")?) {
            let parts = children(case);
            let ("switch_rule", [label, value]) = (case.kind(), &parts[..]) else { return no("yield") };
            if value.kind() != "expression_statement" {
                return no("yield");
            }
            let value = children(*value).into_iter().next().ok_or("yield")?;
            arms.push((self.pattern(*label, &ty)?, self.expr(value)?));
        }
        let mut gives = arms.first().ok_or("switch")?.1.ty.clone();
        for (_, value) in &arms {
            if value.ty != gives {
                gives = promoted(&gives, &value.ty)?;
            }
        }
        let lent = gives == Str && arms.iter().all(|(_, e)| e.form == Form::Lent);
        // Rust looks at them in turn, so `default` is the last.
        arms.sort_by_key(|(pattern, _)| pattern.is_none());
        let mut lines = vec![format!("match {code} {{")];
        for (pattern, value) in arms {
            let value = if lent { value.code } else { self.as_type(&value, &gives)?.typed().code };
            lines.push(format!("    {} => {value},", pattern.as_deref().unwrap_or("_")));
        }
        lines.push("}".into());
        Ok(Ex::new(lines.join("\n"), gives, LOOSE).form(if lent { Form::Lent } else { Form::New }))
    }

    // Objects.

    /// The object a constructor makes, from the fields' own values and the assignments that it starts with.
    /// Gives the statements after those.
    pub fn begin(&mut self, code: Vec<Node<'t>>, lines: &mut Vec<String>) -> Res<Vec<Node<'t>>> {
        let info = self.info();
        if !info.whole {
            return no("super()");
        }
        let mut values: BTreeMap<&str, String> = BTreeMap::new();
        let params = std::mem::take(&mut self.vars);
        for field in info.fields.iter().filter(|f| !f.of_class) {
            if let Some(value) = field.value {
                values.insert(field.java, self.value_for(value, field.ty.as_ref().map_err(String::clone)?)?.code);
            }
        }
        self.vars = params;
        let own = |name: &str| info.fields.iter().find(|f| f.java == name && !f.of_class);
        let mut rest = code.into_iter().peekable();
        while let Some(s) = rest.peek() {
            let e = children(*s).into_iter().next().map(inner);
            let Some(e) = e.filter(|e| e.kind() == "assignment_expression" && s.kind() == "expression_statement") else { break };
            let (to, value) = (part(e, "left")?, part(e, "right")?);
            let name = match to.kind() {
                "field_access" if part(to, "object")?.kind() == "this" => self.t(part(to, "field")?),
                "identifier" if !self.vars.contains_key(self.t(to)) => self.t(to),
                _ => break,
            };
            let Some(field) =
                own(name).filter(|_| self.t(e).contains('=') && part(e, "operator").is_ok_and(|o| self.t(o) == "="))
            else {
                break;
            };
            // One that looks at the object needs it first.
            let looks = |n: &Node| {
                let name = self.t(*n);
                n.kind() == "this" || n.kind() == "identifier" && !self.vars.contains_key(name) && own(name).is_some()
            };
            if all_nodes(value).iter().any(looks) {
                break;
            }
            values.insert(field.java, self.value_for(value, field.ty.as_ref().map_err(String::clone)?)?.code);
            rest.next();
        }
        let mut parts = Vec::new();
        for field in info.fields.iter().filter(|f| !f.of_class) {
            let ty = field.ty.as_ref().map_err(String::clone)?;
            let value = values.remove(field.java).or(ty.zero().map(String::from)).ok_or("null")?;
            parts.push(if value == field.rust { value } else { format!("{}: {value}", field.rust) });
        }
        let long = parts.iter().map(String::len).sum::<usize>() > 80 || parts.iter().any(|p| p.contains('\n'));
        lines.push(if long {
            let parts: Vec<String> = parts.into_iter().map(|p| indent(p) + ",").collect();
            format!("let mut this = Self {{\n{}\n}};", parts.join("\n"))
        } else if parts.is_empty() {
            "let mut this = Self {};".into()
        } else {
            format!("let mut this = Self {{ {} }};", parts.join(", "))
        });
        self.this = Some("this");
        Ok(rest.collect())
    }
}
