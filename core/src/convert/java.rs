//! Java statements and expressions to Rust, by rules. Every rule either produces Rust it is sure
//! of or gives up (None): the statement around it is then kept as Java in a TODO comment.

pub(super) mod kinds;

use super::classes::{self, Ex, Game, Hook, Ready, Ty, Vars};
use super::config::{Config, Entry};
use super::mixin::annotations;
use super::own::{Method, Own, Place, simple};
use super::state::{Field, State, Written};
use super::{HookShape, Listener, Role, text, walk};
use crate::builds::Target;
use crate::generate::SettingKind;
use kinds::Kind;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use tree_sitter::Node;

/// The most levels a statement in a listener may have; a deeper one stays Java, since each level takes
/// stack. A debug build has room for 130 in 1 MB, a Windows program's stack.
pub(super) const MAX_HEIGHT: usize = 64;

/// What is known of the whole mod.
#[derive(Clone, Copy)]
pub(super) struct Mod<'a> {
    pub own: &'a Own<'a>,
    /// Variables and fields holding a key mapping → its lang key, by the file they are in.
    pub keys: &'a BTreeMap<String, BTreeMap<usize, String>>,
    pub key_id: &'a dyn Fn(&str) -> String,
    pub state: &'a State<'a>,
    pub config: &'a Config<'a>,
    /// The mod's own classes in Rust, and their fields that the port doesn't know the value of.
    pub classes: Option<(&'a Ready<'a>, &'a BTreeSet<Field<'a>>)>,
}

impl Mod<'_> {
    /// The id of the key mapping kept in `name`, as the code of `file` means it: none when others keep
    /// different ones by that name, and it none itself.
    fn key(&self, name: &str, file: usize) -> Option<String> {
        let kept = self.keys.get(name)?;
        let first = kept.values().next()?;
        let lang = kept.get(&file).or_else(|| kept.values().all(|k| k == first).then_some(first))?;
        Some((self.key_id)(lang))
    }
}

/// A listener, or a method written in place of a call: what its names mean.
#[derive(Clone)]
struct Frame<'a> {
    place: Place,
    src: &'a str,
    /// The variables it can use, and of them the ones declared in it.
    variables: Rc<BTreeSet<&'a str>>,
    declared: Rc<BTreeSet<&'a str>>,
    roles: BTreeMap<String, Role>,
    /// In a mixin, the fields of Minecraft's class that stand for something.
    shadowed: BTreeMap<&'static str, Role>,
    /// Its variables that hold a key mapping → that one's id.
    keys: BTreeMap<String, String>,
    /// Its variables that hold the mod's config → their class.
    configs: BTreeMap<String, usize>,
    /// Locals declared so far (Java name → Rust name, or the value itself).
    locals: BTreeMap<String, String>,
    /// Locals assigned after their declaration, which need `let mut`.
    reassigned: BTreeSet<&'a str>,
    /// What the locals are where that makes a difference, which of them are gone once used, and which are
    /// used again.
    kinds: BTreeMap<String, Kind>,
    moved: BTreeSet<String>,
    read_again: BTreeSet<&'a str>,
    /// Each converted `let`: its Rust name and the Java it came from (none for a parameter), checked once
    /// the body is done.
    lets: Vec<(String, Option<String>)>,
    /// The locals whose Rust type is known, for code that is written with the types of all its values.
    types: Vars<'a>,
    /// Locals that code which stays Java changes: what they hold, only that code knows, so they stay Java too.
    lost: BTreeSet<String>,
    /// The body, for knowing when a statement is the last thing it does.
    body: usize,
    /// The most levels a statement in it may have.
    most: usize,
}

impl<'a> Frame<'a> {
    fn new(own: &Own<'a>, code: &Listener<'a>, most: usize) -> Self {
        let src = own.files[code.place.file].text;
        let mut nodes = Vec::new();
        walk(code.body, &mut nodes);
        Self {
            place: code.place,
            src,
            variables: code.variables.clone(),
            declared: code.declared.clone(),
            roles: BTreeMap::new(),
            shadowed: BTreeMap::new(),
            keys: BTreeMap::new(),
            configs: BTreeMap::new(),
            locals: BTreeMap::new(),
            reassigned: reassigned(&nodes, src),
            kinds: BTreeMap::new(),
            moved: BTreeSet::new(),
            read_again: kinds::read_again(&nodes, src),
            lets: Vec::new(),
            types: Vars::new(),
            lost: BTreeSet::new(),
            body: code.body.id(),
            most,
        }
    }

    /// A local, by its Java name: its Rust, what it is, and whether it is gone once used.
    fn declare(&mut self, name: &str, rust: String, kind: Option<Kind>, moved: bool) {
        self.locals.insert(name.to_string(), rust);
        self.kinds.extend(kind.map(|kind| (name.to_string(), kind)));
        self.moved.extend(moved.then(|| name.to_string()));
    }

    /// Forgets what `name` meant: it is declared again.
    fn forget(&mut self, name: &str) {
        self.types.remove(name);
        self.roles.remove(name);
        self.keys.remove(name);
        self.configs.remove(name);
        self.locals.remove(name);
        self.kinds.remove(name);
        self.moved.remove(name);
    }
}

/// The block of a method or lambda written in place, which a `return` in it leaves.
#[derive(Clone)]
struct Leave {
    label: String,
    used: bool,
    body: usize,
}

pub struct Translator<'a> {
    of: Mod<'a>,
    shape: HookShape,
    /// A command's arguments: Java name → the Rust value bound for it.
    args: BTreeMap<String, String>,
    /// Statements already written as part of the one before (`return;` after `setCanceled`).
    skip: BTreeSet<usize>,
    /// Writing for Sunrise, whose HUD layers are NeoForge's own (armour, food and air apart).
    sunrise: bool,
    /// The hook can only read the game: no clicks are taken there, and nothing is said.
    read_only: bool,
    /// It has the client's host.
    on_client: bool,
    frame: Frame<'a>,
    /// It is asked for the game's side of code that is written with types.
    typing: bool,
    /// The listener and the methods being written in it, by their code.
    running: Vec<(usize, usize)>,
    leaves: Vec<Leave>,
    /// How many statements are being written, each in the one before.
    level: usize,
    /// Statements seen, and converted.
    pub seen: usize,
    pub done: usize,
    pub(super) written: Written,
}

/// `camelCase` → `snake_case`.
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// A Java variable's name in Rust: as [`snake`] has it, with a `_` after a word that Rust or the hook keeps
/// for itself.
pub fn variable(name: &str) -> String {
    const TAKEN: &[&str] = &[
        "as", "async", "await", "become", "box", "crate", "dyn", "extern", "fn", "gen", "impl", "in", "let", "loop", "macro",
        "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "self", "struct", "trait", "type", "typeof", "unsafe",
        "unsized", "use", "virtual", "where", "yield", "host", "event",
    ];
    let name = snake(name).replace('$', "_");
    // `invocation`: where a command's code finds its arguments.
    if name == "invocation" || TAKEN.contains(&name.as_str()) { name + "_" } else { name }
}

/// `lines` in a block, with its label if something leaves it.
fn in_block(leave: Option<Leave>, lines: Vec<String>, pad: &str) -> Vec<String> {
    let label = leave.filter(|l| l.used).map_or(String::new(), |l| format!("'{}: ", l.label));
    std::iter::once(format!("{pad}{label}{{")).chain(lines).chain(std::iter::once(format!("{pad}}}"))).collect()
}

fn named<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    let mut c = node.walk();
    node.named_children(&mut c).filter(|n| n.kind() != "line_comment" && n.kind() != "block_comment").collect()
}

/// How many levels of Java are nested in `node`, itself included, counted up to `most`. A loop, so
/// that it can't overflow the stack itself.
pub(super) fn height(node: Node, most: usize) -> usize {
    let mut c = node.walk();
    let (mut level, mut found) = (1, 1);
    while found < most {
        if c.goto_first_child() {
            level += 1;
            found = found.max(level);
            continue;
        }
        while !c.goto_next_sibling() {
            if !c.goto_parent() {
                return found;
            }
            level -= 1;
        }
    }
    found
}

/// The variables that code (all its `nodes`) assigns after their declaration.
fn reassigned<'a>(nodes: &[Node], src: &'a str) -> BTreeSet<&'a str> {
    let changed = nodes.iter().filter_map(|n| match n.kind() {
        "assignment_expression" => n.child_by_field_name("left").filter(|l| l.kind() == "identifier"),
        "update_expression" => named(*n).into_iter().find(|c| c.kind() == "identifier"),
        _ => None,
    });
    changed.map(|n| text(n, src)).collect()
}

/// Whether `line` has `name` as a word of its own.
pub(super) fn has_word(line: &str, name: &str) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
    line.match_indices(name).any(|(i, _)| edge(line[..i].chars().next_back()) && edge(line[i + name.len()..].chars().next()))
}

/// A value that only has to be read, and does nothing else: `1`, `count`, `Command.SINGLE_SUCCESS`, `!found`.
fn is_plain(e: Node) -> bool {
    let mut nodes = Vec::new();
    walk(e, &mut nodes);
    nodes.iter().filter(|n| n.is_named()).all(|n| {
        n.kind().ends_with("_literal")
            || matches!(
                n.kind(),
                "true"
                    | "false"
                    | "this"
                    | "identifier"
                    | "field_access"
                    | "string_fragment"
                    | "escape_sequence"
                    | "parenthesized_expression"
                    | "unary_expression"
                    | "binary_expression"
                    | "ternary_expression"
            )
    })
}

/// What changes the text it is called on.
const TEXT_CHANGES: &[&str] = &["append", "withStyle", "formatted"];

/// Written after Java that can end the listener, when code follows it.
const ONLY_THEN: &str = "// TODO: the code below must only run when the Java above doesn't leave first.";

/// Whether a statement can end the code around it: it has a `return`, `break`, `continue` or `throw` that isn't in
/// a lambda or class of its own, or for the last two in a loop or `switch` of its own.
fn can_leave(s: Node) -> bool {
    let mut c = s.walk();
    let mut inside = vec![(s, false)];
    while let Some((n, own)) = inside.pop() {
        let own = match n.kind() {
            "return_statement" | "throw_statement" => return true,
            "break_statement" | "continue_statement" if !own => return true,
            "lambda_expression" | "class_body" => continue,
            kind => {
                own || kind.starts_with("switch")
                    || kind.ends_with("for_statement")
                    || matches!(kind, "while_statement" | "do_statement")
            }
        };
        inside.extend(n.named_children(&mut c).map(|n| (n, own)));
    }
    false
}

/// Whether a line after line `i` runs after it: not in another branch of an `if` around it, nor a comment.
fn code_follows(lines: &[String], i: usize) -> bool {
    let depth = |l: &str| l.len() - l.trim_start().len();
    // The `if` whose other branches are being passed over, by its depth, and how deep the line is by now.
    let (mut other, mut around) = (None, depth(&lines[i]));
    for line in &lines[i + 1..] {
        let (at, code) = (depth(line), line.trim_start());
        if other.is_some_and(|d| at > d || code.starts_with("} else")) || code.starts_with("//") {
            continue;
        }
        other = None;
        if code.starts_with("} else") && at < around {
            other = Some(at);
        } else if code != "}" {
            return true;
        }
        around = around.min(at);
    }
    false
}

/// `x`, what a call gives, beside an operator: `Objects.equals(a, b)` is a comparison in Rust.
fn compared(call: Node, x: String) -> String {
    if call.kind() == "method_invocation" && x.contains(" == ") { format!("({x})") } else { x }
}

/// An argument whose place is only in the call: it changes something, or is code itself.
fn is_code(e: Node) -> bool {
    let mut nodes = Vec::new();
    walk(e, &mut nodes);
    let code = ["assignment_expression", "update_expression", "lambda_expression", "method_reference", "class_body"];
    nodes.iter().any(|n| code.contains(&n.kind()))
}

impl<'a> Translator<'a> {
    pub(super) fn new(of: Mod<'a>, listener: &Listener<'a>, shape: HookShape) -> Self {
        let mut frame = Frame::new(of.own, listener, MAX_HEIGHT);
        let sig = Target::Horizon.hooks().iter().find(|(hook, _)| *hook == shape.hook).map_or("", |(_, sig)| sig);
        // One that is given another value isn't what the hook has any longer.
        let role = |p: &str, r: Role| if frame.reassigned.contains(p) { Role::Other } else { r };
        frame.roles = listener.params.iter().zip(shape.params).map(|(p, r)| (p.to_string(), role(p, *r))).collect();
        Self {
            of,
            shape,
            args: BTreeMap::new(),
            skip: BTreeSet::new(),
            sunrise: false,
            read_only: sig.contains("host: &dyn "),
            on_client: sig.contains("ClientHost"),
            frame,
            running: vec![(listener.place.file, listener.body.start_byte())],
            leaves: Vec::new(),
            typing: false,
            level: 0,
            seen: 0,
            done: 0,
            written: Written { listeners: vec![(listener.place.file, listener.body.start_byte())], ..Written::default() },
        }
    }

    /// The code of a mixin's method: what its parameters are, and the fields of the class it is in.
    pub(super) fn in_mixin(mut self, listener: &Listener<'a>, roles: &[Role], fields: &[(&'static str, Role)]) -> Self {
        let own = self.of.own;
        let class = listener.place.class.map(|c| &own.classes()[c]);
        let shadowed = |name: &str| {
            let src = own.files[listener.place.file].text;
            let field = class.and_then(|c| c.declared.get(name));
            field.is_some_and(|(field, _)| annotations(*field, src).iter().any(|(name, _)| *name == "Shadow"))
        };
        self.frame.shadowed = fields.iter().filter(|(name, _)| shadowed(name)).copied().collect();
        for (name, role) in listener.params.iter().zip(roles) {
            let role = if self.frame.reassigned.contains(name) { Role::Other } else { *role };
            self.frame.roles.insert(name.to_string(), role);
        }
        self
    }

    /// The same, writing HUD layers as Sunrise has them.
    pub fn for_sunrise(mut self) -> Self {
        self.sunrise = true;
        self
    }

    /// A command's arguments, bound before its code runs.
    pub fn with_args(mut self, args: BTreeMap<String, String>) -> Self {
        self.args = args;
        self
    }

    fn t(&self, node: Node) -> &'a str {
        text(node, self.frame.src)
    }

    /// The listener's body: a block, or a lambda's single expression.
    pub fn body(&mut self, body: Node<'a>) -> Vec<String> {
        if self.shape.kept {
            let statements = if body.kind() == "block" { named(body) } else { vec![body] };
            self.seen += statements.len();
            statements.into_iter().flat_map(|s| self.keep_java(s, 0)).collect()
        } else if body.kind() == "block" {
            let lines = self.code(body, 0);
            self.tidy_lets(lines)
        } else {
            self.seen += 1;
            if height(body, MAX_HEIGHT + 1) > MAX_HEIGHT {
                return self.keep_java(body, 0);
            }
            if self.shape.cancel && self.is_cancel(body) {
                self.done += 1;
                return vec!["return Flow::Cancel;".to_string()];
            }
            match if self.shape.allow { self.allowed(body, 0) } else { self.effect(body, 0) } {
                Some(lines) => {
                    self.done += 1;
                    lines
                }
                None => self.keep_java(body, 0),
            }
        }
    }

    /// The statements of a body. Again when some of them stayed Java and change a variable: what was written
    /// before that was known took it for the value it had.
    fn code(&mut self, body: Node<'a>, depth: usize) -> Vec<String> {
        loop {
            let before = (self.frame.clone(), self.leaves.clone(), self.skip.clone(), self.seen, self.done);
            let written = self.written.len();
            let lines = self.code_once(body, depth);
            if self.frame.lost.len() == before.0.lost.len() {
                return lines;
            }
            let lost = std::mem::take(&mut self.frame.lost);
            (self.frame, self.leaves, self.skip, self.seen, self.done) = before;
            self.written.cut(written);
            lost.iter().for_each(|name| self.frame.forget(name));
            self.frame.lost = lost;
        }
    }

    fn code_once(&mut self, body: Node<'a>, depth: usize) -> Vec<String> {
        let most = self.frame.most;
        let mut lines = Vec::new();
        let (list, mut at) = (named(body), 0);
        while let Some(s) = list.get(at).copied() {
            if let Some((together, taken)) = self.drawn_together(&list[at..], depth) {
                lines.extend(together);
                at += taken;
                continue;
            }
            at += 1;
            if height(s, most + 1) > most {
                self.seen += 1;
                lines.extend(self.keep_java(s, depth));
            } else {
                lines.extend(self.statement(s, depth));
            }
        }
        // Where only more Java follows, there is nothing to say.
        let needed: Vec<bool> = (0..lines.len()).map(|i| lines[i].trim() != ONLY_THEN || code_follows(&lines, i)).collect();
        let mut needed = needed.into_iter();
        lines.retain(|_| needed.next().unwrap_or(true));
        one_graphics(lines)
    }

    /// A converted variable that no converted line uses goes back to Java (it would only be an
    /// unused variable), and one no converted line changes loses its `mut`.
    fn tidy_lets(&mut self, mut lines: Vec<String>) -> Vec<String> {
        // Later variables first, and again until nothing changes: a variable used only by one
        // that goes back to Java goes back too.
        let mut lets = std::mem::take(&mut self.frame.lets);
        lets.reverse();
        loop {
            let before = lines.len();
            lines = self.tidy_once(lines, &lets);
            if lines.len() == before {
                break;
            }
        }
        lines
    }

    fn tidy_once(&mut self, mut lines: Vec<String>, lets: &[(String, Option<String>)]) -> Vec<String> {
        let code = |lines: &[String], skip: usize| -> Vec<String> {
            lines
                .iter()
                .enumerate()
                .filter(|(i, l)| *i != skip && !l.trim_start().starts_with("//"))
                .map(|(_, l)| l.clone())
                .collect()
        };
        for (name, java) in lets {
            let Some(at) = lines.iter().position(|l| {
                let t = l.trim_start();
                let t = t.strip_prefix("let mut ").or(t.strip_prefix("let ")).and_then(|t| t.strip_prefix(name.as_str()));
                t.is_some_and(|t| t.starts_with(" = ") || t.starts_with(": "))
            }) else {
                continue;
            };
            let rest = code(&lines, at);
            let pad: String = lines[at].chars().take_while(|c| *c == ' ').collect();
            if !rest.iter().any(|l| has_word(l, name)) {
                let java_lines = java.iter().flat_map(|j| j.lines()).map(str::trim).filter(|l| !l.is_empty());
                let back: Vec<String> = java_lines.map(|l| format!("{pad}// TODO (Java): {l}")).collect();
                // `let width = {`: up to the line that closes it.
                let ends = |l: &String| *l == format!("{pad}}};");
                let closed = lines[at..].iter().position(ends).filter(|_| lines[at].ends_with('{'));
                lines.splice(at..=at + closed.unwrap_or(0), back);
                self.done -= usize::from(java.is_some());
                continue;
            }
            let changed = rest.iter().any(|l| {
                let t = l.trim_start();
                ["=", "+=", "-=", "*=", "/="].iter().any(|op| t.starts_with(&format!("{name} {op} ")))
            });
            if !changed {
                lines[at] = lines[at].replacen("let mut ", "let ", 1);
            }
        }
        lines
    }

    /// Keeps `node`'s Java as TODO comments, one per line.
    fn keep_java(&mut self, node: Node<'a>, depth: usize) -> Vec<String> {
        self.written.kept.push((self.frame.place.file, node.byte_range()));
        let mut nodes = Vec::new();
        walk(node, &mut nodes);
        let changed = reassigned(&nodes, self.frame.src)
            .into_iter()
            .filter(|name| self.frame.locals.contains_key(*name) || self.frame.types.contains_key(*name));
        let changed: Vec<String> = changed.map(str::to_string).collect();
        self.frame.lost.extend(changed);
        let pad = "    ".repeat(depth);
        let java = self.t(node).lines().map(str::trim).filter(|l| !l.is_empty());
        let mut lines: Vec<String> = java.map(|l| format!("{pad}// TODO (Java): {l}")).collect();
        // `if (!config.enabled) return;`: without it, what follows always runs.
        if node.kind() != "return_statement" && can_leave(node) {
            lines.push(format!("{pad}{ONLY_THEN}"));
        }
        lines
    }

    /// The statements of a block. What is declared in it means nothing after it.
    fn block(&mut self, block: Node<'a>, depth: usize) -> Vec<String> {
        let Frame { roles, keys, configs, locals, kinds, moved, types, .. } = self.frame.clone();
        let mut out = Vec::new();
        let list = named(block);
        let mut at = 0;
        while let Some(s) = list.get(at) {
            let (lines, taken) = self.drawn_together(&list[at..], depth).unwrap_or_else(|| (self.statement(*s, depth), 1));
            out.extend(lines);
            at += taken;
        }
        self.frame = Frame { roles, keys, configs, locals, kinds, moved, types, ..self.frame.clone() };
        one_graphics(out)
    }

    /// What a listener that allows gives back, as the hook's answer.
    fn allowed(&mut self, value: Node<'a>, depth: usize) -> Option<Vec<String>> {
        let allows = self.expr(value)?;
        let answer = match allows.as_str() {
            "true" => "Flow::Continue".to_string(),
            "false" => "Flow::Cancel".to_string(),
            _ => format!("if {allows} {{ Flow::Continue }} else {{ Flow::Cancel }}"),
        };
        Some(vec![format!("{}return {answer};", "    ".repeat(depth))])
    }

    /// A statement or a block in a statement's place.
    fn nested(&mut self, node: Node<'a>, depth: usize) -> Vec<String> {
        if node.kind() == "block" { self.block(node, depth) } else { self.statement(node, depth) }
    }

    fn statement(&mut self, s: Node<'a>, depth: usize) -> Vec<String> {
        self.level += 1;
        let lines = self.best_lines(s, depth);
        self.level -= 1;
        lines
    }

    /// A statement by the rules for hooks, or where those leave Java, with the mod's classes if that leaves none.
    fn best_lines(&mut self, s: Node<'a>, depth: usize) -> Vec<String> {
        let before = (self.frame.clone(), self.leaves.clone(), self.skip.clone(), self.seen, self.done);
        let written = self.written.len();
        let lines = self.statement_lines(s, depth);
        if self.written.kept.len() == written.1 {
            if s.kind() == "local_variable_declaration" {
                self.learn_types(s);
            }
            return lines;
        }
        let after = std::mem::replace(&mut self.frame, before.0);
        let kept = (std::mem::replace(&mut self.leaves, before.1), std::mem::replace(&mut self.skip, before.2));
        let (seen, done) = (self.seen, self.done);
        (self.seen, self.done) = (before.3, before.4);
        let rest = self.written.split(written);
        if let Some(lines) = self.typed_statement(s, depth) {
            return lines;
        }
        (self.frame, (self.leaves, self.skip), self.seen, self.done) = (after, kept, seen, done);
        self.written.add(rest);
        lines
    }

    /// Lets `write` write code with the types of all its values known, and the mod's classes to call.
    fn typed<T>(
        &mut self,
        code: &[Node<'a>],
        write: impl FnOnce(&mut classes::Writer<'_, 'a, 'a>) -> Result<T, String>,
    ) -> Option<(T, Vars<'a>)> {
        let (classes, stale) = self.of.classes.filter(|_| !self.typing)?;
        let class = self.frame.place.class?;
        let mut nodes = Vec::new();
        code.iter().for_each(|s| walk(*s, &mut nodes));
        // Only the hook itself knows what these end.
        if nodes.iter().any(|n| matches!(n.kind(), "return_statement" | "throw_statement" | "lambda_expression" | "class_body")) {
            return None;
        }
        let (written, vars) = (self.written.len(), self.frame.types.clone());
        self.typing = true;
        let done = classes.code(class, &nodes, &vars, self, write);
        self.typing = false;
        let done = done.filter(|(_, _, used)| {
            stale.is_empty() || !classes.changing(used.iter().copied()).iter().any(|(field, _)| stale.contains(field))
        });
        let Some((out, vars, used)) = done else {
            self.written.cut(written);
            return None;
        };
        let runs = ["method_invocation", "method_reference", "assignment_expression", "update_expression"];
        let runs = nodes.iter().filter(|n| runs.contains(&n.kind())).map(|n| (self.frame.place.file, n.start_byte()));
        self.written.converted.extend(runs);
        self.written.used.extend(used);
        Some((out, vars))
    }

    /// A whole statement in that way.
    fn typed_statement(&mut self, s: Node<'a>, depth: usize) -> Option<Vec<String>> {
        let local = s.kind() == "local_variable_declaration";
        let names = if local { self.names_in(s) } else { Vec::new() };
        if names.iter().any(|name| self.frame.lost.contains(*name)) || !local && !can_be_typed(s) {
            return None;
        }
        let assigned = self.frame.reassigned.clone();
        let written = self.written.len();
        let (lines, vars) = self.typed(&[s], |w| {
            w.changing(&assigned);
            let mut lines = Vec::new();
            w.statement(s, &mut lines)?;
            Ok(lines)
        })?;
        let Some(lines) = with_graphics(lines, local) else {
            self.written.cut(written);
            return None;
        };
        self.count(s);
        for name in names {
            let Some(var) = vars.get(name).cloned() else { continue };
            self.frame.forget(name);
            // Without the types, only of these it is clear what they are.
            let kind = match var.ty {
                Ty::Bool | Ty::Int | Ty::Long => Some((None, false)),
                Ty::Str => Some((Some(Kind::String), true)),
                Ty::Game(Game::Text) => Some((Some(Kind::Text), true)),
                _ => None,
            };
            if let Some((kind, moved)) = kind {
                self.frame.declare(name, var.rust.clone(), kind, moved);
            }
            self.frame.lets.push((var.rust.clone(), Some(self.t(s).to_string())));
            self.frame.types.insert(name, var);
        }
        let pad = "    ".repeat(depth);
        Some(lines.iter().flat_map(|l| l.lines()).map(|l| format!("{pad}{l}")).collect())
    }

    /// The variables that a declaration is of.
    fn names_in(&self, s: Node<'a>) -> Vec<&'a str> {
        named(s).into_iter().filter_map(|d| Some(self.t(d.child_by_field_name("name")?))).collect()
    }

    /// Counts a statement that became Rust, and the ones in it.
    fn count(&mut self, s: Node<'a>) {
        let mut nodes = Vec::new();
        walk(s, &mut nodes);
        let is = |n: &&Node| n.kind().ends_with("_statement") || n.kind() == "local_variable_declaration";
        let count = nodes.iter().filter(is).count().max(1);
        self.seen += count;
        self.done += count;
    }

    /// The statements from `pushMatrix()` to its `popMatrix()`, or from `enableScissor` to its end: what is
    /// drawn between them depends on them, so they become Rust together or not at all. Says how many there are.
    fn drawn_together(&mut self, list: &[Node<'a>], depth: usize) -> Option<(Vec<String>, usize)> {
        let mut open = 0;
        let end = list.iter().position(|s| {
            let java = self.t(*s);
            let count = |calls: [&str; 2]| calls.iter().map(|call| java.matches(call).count()).sum::<usize>();
            open += count([".pushMatrix()", ".enableScissor("]);
            open = open.saturating_sub(count([".popMatrix()", ".disableScissor("]));
            open == 0
        })?;
        let (group, rest) = (list.get(..=end).filter(|group| group.len() > 1)?, &list[end + 1..]);
        let names: Vec<&str> =
            group.iter().filter(|s| s.kind() == "local_variable_declaration").flat_map(|s| self.names_in(*s)).collect();
        let most = self.frame.most;
        let used = |name: &&str| self.frame.lost.contains(*name) || rest.iter().any(|s| has_word(self.t(*s), name));
        if names.iter().any(used) || group.iter().any(|s| self.skip.contains(&s.id()) || height(*s, most + 1) > most) {
            return None;
        }
        let (assigned, written) = (self.frame.reassigned.clone(), self.written.len());
        let (lines, _) = self.typed(group, |w| {
            w.changing(&assigned);
            let mut lines = Vec::new();
            group.iter().filter(|s| can_be_typed(**s)).try_for_each(|s| w.statement(*s, &mut lines))?;
            Ok(lines)
        })?;
        let Some(lines) = with_graphics(lines, false) else {
            self.written.cut(written);
            return None;
        };
        group.iter().filter(|s| can_be_typed(**s)).for_each(|s| self.count(*s));
        let pad = "    ".repeat(depth);
        Some((lines.iter().flat_map(|l| l.lines()).map(|l| format!("{pad}{l}")).collect(), group.len()))
    }

    /// Notes the types of variables that were declared by the rules for hooks.
    fn learn_types(&mut self, s: Node<'a>) {
        let written = self.written.len();
        let found = self.typed(&[s], |w| w.statement(s, &mut Vec::new()));
        self.written.cut(written);
        let Some((_, vars)) = found else { return };
        for d in named(s) {
            let Some(name) = d.child_by_field_name("name").map(|n| self.t(n)) else { continue };
            let same = |var: &&classes::Var| self.frame.locals.get(name) == Some(&var.rust);
            if let Some(var) = vars.get(name).filter(same).filter(|var| matches!(var.ty, Ty::Bool | Ty::Int)) {
                self.frame.types.insert(name, var.clone());
            }
        }
    }

    /// A value in that way, where the rules for hooks have none.
    fn typed_value(&mut self, e: Node<'a>) -> Option<String> {
        let kinds =
            ["method_invocation", "binary_expression", "ternary_expression", "field_access", "array_access", "unary_expression"];
        if !kinds.contains(&e.kind()) {
            return None;
        }
        let written = self.written.len();
        let (value, _) = self.typed(&[e], |w| w.expr(e))?;
        // Only a whole statement can make one.
        if has_word(&value.code, GRAPHICS) {
            self.written.cut(written);
            return None;
        }
        let given = e.parent().is_some_and(|p| p.kind() == "argument_list");
        match value.ty {
            Ty::Bool | Ty::Int => Some(value.at(20)),
            Ty::Float if self.kind(e) == Some(Kind::Fraction) => Some(format!("f64::from({})", value.code)),
            Ty::Double if self.kind(e) == Some(Kind::Fraction) => Some(value.at(20)),
            Ty::Str if given && self.kind(e) == Some(Kind::String) => Some(value.at(20)),
            _ => None,
        }
    }

    fn statement_lines(&mut self, s: Node<'a>, depth: usize) -> Vec<String> {
        let pad = "    ".repeat(depth);
        if self.skip.contains(&s.id()) {
            return Vec::new();
        }
        match s.kind() {
            "if_statement" => {
                self.seen += 1;
                let Some(cond) = s.child_by_field_name("condition").and_then(|c| self.condition(c)) else {
                    return self.keep_java(s, depth);
                };
                self.done += 1;
                // `if (client == null) return;`: it never does.
                if cond == "false" && s.child_by_field_name("alternative").is_none() {
                    return Vec::new();
                }
                let mut out = vec![format!("{pad}if {cond} {{")];
                if let Some(then) = s.child_by_field_name("consequence") {
                    out.extend(self.nested(then, depth + 1));
                }
                if let Some(other) = s.child_by_field_name("alternative") {
                    if other.kind() == "if_statement" {
                        let mut rest = self.statement(other, depth);
                        // It never holds.
                        if rest.is_empty() {
                            out.push(format!("{pad}}}"));
                            return out;
                        }
                        // Kept as Java, it is only comments: they go in a block of their own.
                        if rest.first().is_some_and(|l| l.trim_start().starts_with("//")) {
                            out.push(format!("{pad}}} else {{"));
                            out.extend(rest.into_iter().map(|l| format!("    {l}")));
                            out.push(format!("{pad}}}"));
                            return out;
                        }
                        if let Some(first) = rest.first_mut() {
                            *first = format!("{pad}}} else {}", first.trim_start());
                        }
                        out.extend(rest);
                        return out;
                    }
                    out.push(format!("{pad}}} else {{"));
                    out.extend(self.nested(other, depth + 1));
                }
                out.push(format!("{pad}}}"));
                out
            }
            "while_statement" => {
                self.seen += 1;
                // One that only its body ends would never end if that part stays Java.
                let cond = s.child_by_field_name("condition").and_then(|c| self.condition(c)).filter(|c| c != "true");
                let Some(cond) = cond else {
                    return self.keep_java(s, depth);
                };
                self.done += 1;
                let mut out = vec![format!("{pad}while {cond} {{")];
                if let Some(body) = s.child_by_field_name("body") {
                    out.extend(self.nested(body, depth + 1));
                }
                out.push(format!("{pad}}}"));
                out
            }
            "block" => {
                let mut out = vec![format!("{pad}{{")];
                out.extend(self.block(s, depth + 1));
                out.push(format!("{pad}}}"));
                out
            }
            "return_statement" => {
                self.seen += 1;
                let value = named(s).into_iter().next();
                if !self.leaves.is_empty() || self.shape.hook == "command" {
                    return self.leave(s, value, depth);
                }
                let plain = if self.shape.flow { "return Flow::Continue;" } else { "return;" };
                let lines = match value {
                    None => Some(vec![format!("{pad}{plain}")]),
                    Some(v) if self.shape.allow => self.allowed(v, depth),
                    Some(_) => None,
                };
                match lines {
                    Some(lines) => {
                        self.done += 1;
                        lines
                    }
                    None => {
                        let mut lines = self.keep_java(s, depth);
                        // Whatever it gives back, the code after it doesn't run.
                        lines.extend((!self.at_end(s)).then(|| format!("{pad}{plain}")));
                        lines
                    }
                }
            }
            "local_variable_declaration" => {
                self.seen += 1;
                if let Some(lines) = self.declaration(s, depth) {
                    self.done += 1;
                    return lines;
                }
                for name in named(s).into_iter().filter_map(|d| d.child_by_field_name("name")) {
                    self.frame.forget(self.t(name));
                }
                self.keep_java(s, depth)
            }
            // On its own, an expression is the code of a lambda without a block.
            "expression_statement" | "method_invocation" | "assignment_expression" | "update_expression" => {
                self.seen += 1;
                let own = if s.kind() == "expression_statement" { named(s).into_iter().next() } else { Some(s) };
                let Some(e) = own else { return Vec::new() };
                // `event.setCanceled(true)`: Java goes on after it, so it becomes `return
                // Flow::Cancel` only where nothing follows (or a plain `return;` does).
                if self.shape.cancel && self.leaves.is_empty() && self.is_cancel(e) {
                    let next = Self::next_code(s);
                    if let Some(ret) = next.filter(|n| n.kind() == "return_statement" && named(*n).is_empty()) {
                        self.skip.insert(ret.id());
                        self.seen += 1;
                        self.done += 2;
                        return vec![format!("{pad}return Flow::Cancel;")];
                    }
                    if self.at_end(s) {
                        self.done += 1;
                        return vec![format!("{pad}return Flow::Cancel;")];
                    }
                    return self.keep_java(s, depth);
                }
                if let Some(body) = self.client_execute(e) {
                    self.done += 1;
                    // Where nothing follows, a `return` in it may end the code around it too.
                    let ends = self.at_end(s);
                    if !ends {
                        self.enter("execute", body);
                    }
                    let code = self.nested(body, depth + 1);
                    let label = if ends { None } else { self.leaves.pop() };
                    return in_block(label, code, &pad);
                }
                match self.effect(e, depth) {
                    Some(lines) => {
                        self.done += 1;
                        lines
                    }
                    None => self.keep_java(s, depth),
                }
            }
            "line_comment" | "block_comment" => Vec::new(),
            // The game runs without these.
            "assert_statement" => {
                self.seen += 1;
                self.done += 1;
                Vec::new()
            }
            _ => {
                self.seen += 1;
                self.keep_java(s, depth)
            }
        }
    }

    /// `int count = 0;`: a `let` for each variable, or none for one that something else stands for.
    fn declaration(&mut self, s: Node<'a>, depth: usize) -> Option<Vec<String>> {
        let pad = "    ".repeat(depth);
        let ty = self.t(s.child_by_field_name("type")?);
        let mut out = Vec::new();
        for d in named(s).into_iter().filter(|d| d.kind() == "variable_declarator") {
            let (java, value) = (self.t(d.child_by_field_name("name")?), d.child_by_field_name("value")?);
            if self.frame.lost.contains(java) {
                return None;
            }
            let changes = self.frame.reassigned.contains(java);
            // `Minecraft client = Minecraft.getInstance();`: the host stands for it. And
            // `GuiGraphics g = event.getGuiGraphics();`: `event.draw` stands for it.
            let role = if self.is_client(value) {
                Some(Role::Client)
            } else {
                self.role(value).filter(|r| !matches!(r, Role::Other | Role::Event))
            };
            if let Some(role) = role.filter(|_| !changes) {
                self.frame.forget(java);
                self.frame.roles.insert(java.to_string(), role);
                continue;
            }
            if let Some(key) = self.key_var(value).filter(|_| !changes) {
                self.frame.forget(java);
                self.frame.keys.insert(java.to_string(), key);
                continue;
            }
            // `Config config = Config.get();`: its options are what is read.
            if let Some(class) = self.config_class(value).filter(|_| !changes) {
                self.frame.forget(java);
                self.frame.configs.insert(java.to_string(), class);
                continue;
            }
            let (value, kind, moved) = self.first_value(ty, value, changes)?;
            let rust = variable(java);
            // `int count = getInteger(context, "count")`: already bound by that name.
            if value != rust || changes {
                out.push(format!("{pad}let {}{rust} = {value};", if changes { "mut " } else { "" }));
                self.frame.lets.push((rust.clone(), Some(self.t(s).to_string())));
            }
            self.frame.forget(java);
            self.frame.declare(java, rust, kind, moved);
        }
        Some(out)
    }

    /// A `return` in a method or lambda written in place, which leaves only that, or in a command, whose
    /// code gives back a result: it ran.
    fn leave(&mut self, s: Node<'a>, value: Option<Node<'a>>, depth: usize) -> Vec<String> {
        let pad = "    ".repeat(depth);
        let leaving = match self.leaves.last() {
            None => Some(format!("{pad}return Flow::Cancel;")),
            // The last thing it does ends it anyway.
            Some(l) if s.parent().map(|p| p.id()) == Some(l.body) && Self::next_code(s).is_none() => None,
            Some(l) => Some(format!("{pad}break '{};", l.label)),
        };
        // `return run(context);`: the call has to stay.
        let lines = match value.filter(|v| !is_plain(*v)) {
            None => Some(Vec::new()),
            Some(v) => self.effect(v, depth),
        };
        self.done += usize::from(lines.is_some());
        let mut lines = lines.unwrap_or_else(|| self.keep_java(s, depth));
        if let Some(l) = self.leaves.last_mut() {
            l.used |= leaving.is_some();
        }
        lines.extend(leaving);
        lines
    }

    /// Starts the code of a method or lambda that is written in place, in a block with a label of its own.
    fn enter(&mut self, name: &str, body: Node<'a>) {
        let taken = |label: &String| self.leaves.iter().any(|l| l.label == *label);
        let mut labels = std::iter::once(name.to_string()).chain((2..).map(|n| format!("{name}{n}")));
        let label = labels.find(|l| !taken(l)).unwrap_or_default();
        self.leaves.push(Leave { label, used: false, body: body.id() });
    }

    /// An expression for what it does: a change, or a call, also of one of the mod's own methods.
    fn effect(&mut self, e: Node<'a>, depth: usize) -> Option<Vec<String>> {
        if self.saves_config(e) {
            return Some(Vec::new());
        }
        // A call of a method that is in the port's classes stays a call.
        let own = self.of.own;
        if e.kind() == "method_invocation" && own.called(self.frame.place, e, &self.frame.variables).is_some() {
            let written = self.written.len();
            let typed = self.typed(&[e], |w| {
                let mut lines = Vec::new();
                w.done(e, &mut lines).map(|()| lines)
            });
            let typed = typed.and_then(|(lines, _)| with_graphics(lines, false));
            if typed.is_none() {
                self.written.cut(written);
            }
            if let Some(lines) = typed {
                let pad = "    ".repeat(depth);
                return Some(lines.iter().flat_map(|l| l.lines()).map(|l| format!("{pad}{l}")).collect());
            }
        }
        match self.statement_expr(e) {
            Some(line) => Some(vec![format!("{}{line}", "    ".repeat(depth))]),
            None => self.own_method(e, depth),
        }
    }

    /// A call of one of the mod's own methods, as that method's code. None when that might do something else
    /// than the call, or nothing of the code has a rule: then the call itself says more.
    fn own_method(&mut self, call: Node<'a>, depth: usize) -> Option<Vec<String>> {
        if call.kind() != "method_invocation" {
            return None;
        }
        let own = self.of.own;
        let method = own.called(self.frame.place, call, &self.frame.variables)?;
        // Each statement around the call is up to two levels, and the method some of its own.
        let most = MAX_HEIGHT.saturating_sub(2 * (self.level + self.running.len()));
        if most == 0 || self.running.contains(&method.key()) || !own.take(method.body) {
            return None;
        }
        let (before, written) = ((self.seen, self.done), self.written.len());
        let (frame, mut lines) = self.given(method, call, most, depth + 1)?;
        self.written.converted.push((self.frame.place.file, call.start_byte()));
        let name = self.t(call.child_by_field_name("name")?);
        let label: String = snake(name).chars().filter(|c| c.is_alphanumeric() || *c == '_').collect();
        self.enter(&format!("in_{label}"), method.body);
        self.running.push(method.key());
        let around = std::mem::replace(&mut self.frame, frame);
        lines.extend(self.code(method.body, depth + 1));
        let lines = self.tidy_lets(lines);
        self.frame = around;
        self.running.pop();
        let label = self.leaves.pop();
        if lines.iter().all(|l| l.trim_start().starts_with("//")) {
            (self.seen, self.done) = before;
            self.written.cut(written);
            return None;
        }
        let pad = "    ".repeat(depth);
        let java = self.t(call).split_whitespace().collect::<Vec<_>>().join(" ");
        let from = match method.place.file {
            file if file == self.frame.place.file => String::new(),
            file => format!(", from {}", own.files[file].path),
        };
        Some(std::iter::once(format!("{pad}// {java}{from}:")).chain(in_block(label, lines, &pad)).collect())
    }

    /// What a method's code starts with when `call` runs it: its parameters, as what the call gives.
    fn given(&mut self, method: Method<'a>, call: Node<'a>, most: usize, depth: usize) -> Option<(Frame<'a>, Vec<String>)> {
        let pad = "    ".repeat(depth);
        let code = Listener::of_method(method, self.of.own)?;
        let mut frame = Frame::new(self.of.own, &code, most);
        if method.place == self.frame.place {
            frame.shadowed = self.frame.shadowed.clone();
        }
        let mut lines = Vec::new();
        for ((&java, ty), arg) in code.params.iter().zip(method.types(self.of.own)).zip(self.arg_nodes(call)) {
            let changes = frame.reassigned.contains(java);
            let role = if self.is_client(arg) { Some(Role::Client) } else { self.role(arg) };
            if let Some(role) = role {
                frame.roles.extend((!changes).then(|| (java.to_string(), role)));
                continue;
            }
            if let Some(key) = self.key_var(arg) {
                frame.keys.extend((!changes).then(|| (java.to_string(), key)));
                continue;
            }
            if let Some(class) = self.config_class(arg) {
                frame.configs.extend((!changes).then(|| (java.to_string(), class)));
                continue;
            }
            let Some((value, kind, moved)) = self.first_value(ty, arg, changes) else {
                // What it is, only the call says, so what uses it stays Java: something has to.
                let mut nodes = Vec::new();
                walk(method.body, &mut nodes);
                let used = nodes.iter().any(|n| n.kind() == "identifier" && text(*n, frame.src) == java);
                if is_plain(arg) || used && !is_code(arg) {
                    continue;
                }
                return None;
            };
            let rust = variable(java);
            let literal = arg.kind().ends_with("_literal") || matches!(arg.kind(), "true" | "false");
            if !changes && (literal || value == rust) {
                frame.declare(java, value, kind, moved);
                continue;
            }
            // A click is taken once, by the call. And a value with a name that means the parameter before it by
            // now would be that one's.
            if value.contains("host.consume_click(") || frame.lets.iter().any(|(name, _)| has_word(&value, name)) {
                return None;
            }
            lines.push(format!("{pad}let {}{rust} = {value};", if changes { "mut " } else { "" }));
            frame.lets.push((rust.clone(), None));
            frame.declare(java, rust, kind, moved);
        }
        Some((frame, lines))
    }

    /// An expression used as a statement: calls whose result Horizon gives as a `Result` are
    /// written `let _ = ...;`.
    fn statement_expr(&mut self, e: Node<'a>) -> Option<String> {
        match e.kind() {
            // Of one of the mod's own variables.
            "assignment_expression" | "update_expression" if self.changed_field(e).is_some() => self.change(e),
            "method_invocation" => {
                // These change a text, which isn't used here.
                if e.child_by_field_name("name").is_some_and(|n| TEXT_CHANGES.contains(&self.t(n))) {
                    return None;
                }
                if let Some(line) = self.sets_screen(e) {
                    return Some(line);
                }
                let (rust, result) = self.call(e)?;
                Some(if result { format!("let _ = {rust};") } else { format!("{rust};") })
            }
            // An option of the config: it is kept too.
            "assignment_expression" if self.option(e.child_by_field_name("left")?).is_some_and(|o| !o.holder) => {
                let right = e
                    .child_by_field_name("right")
                    .filter(|_| e.child_by_field_name("operator").is_some_and(|o| self.t(o) == "="))?;
                self.set_option(e.child_by_field_name("left")?, right)
            }
            "assignment_expression" => {
                let (left, right) = (e.child_by_field_name("left")?, e.child_by_field_name("right")?);
                let name = self.frame.locals.get(self.t(left))?.clone();
                let op = e.child_by_field_name("operator").map(|o| self.t(o))?;
                matches!(op, "=" | "+=" | "-=" | "*=" | "/=").then(|| self.assigned(left, &name, op, right))?
            }
            "update_expression" => {
                let t = self.t(e);
                let var = named(e).into_iter().find(|c| c.kind() == "identifier")?;
                let name = self.frame.locals.get(self.t(var))?.clone();
                let one = if self.kind(var) == Some(Kind::Fraction) { "1.0" } else { "1" };
                if t.contains("++") {
                    Some(format!("{name} += {one};"))
                } else if t.contains("--") {
                    Some(format!("{name} -= {one};"))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// The mod's own variable that `e` changes, where the port has it.
    fn changed_field(&self, e: Node) -> Option<Field<'a>> {
        let to = if e.kind() == "update_expression" { named(e).into_iter().next()? } else { e.child_by_field_name("left")? };
        let field = self.of.own.field(self.frame.place, to, &self.frame.variables)?;
        self.of.state.variable(field).map(|_| field)
    }

    /// `ticks++;`, `enabled = !enabled;` for one of the mod's own variables.
    fn change(&mut self, e: Node<'a>) -> Option<String> {
        let field = self.changed_field(e)?;
        let name = self.of.state.variable(field)?;
        let rust = if e.kind() == "update_expression" {
            format!("{name}.{}(1, Relaxed);", if self.t(e).contains("++") { "fetch_add" } else { "fetch_sub" })
        } else {
            let (op, right) = (self.t(e.child_by_field_name("operator")?), e.child_by_field_name("right")?);
            // Java cuts a fraction down to a whole number.
            if self.kind(right).is_some() {
                return None;
            }
            let value = self.expr(right)?;
            let value = match self.of.state.cast(field) {
                Some(ty) if value.parse::<i64>().is_err() && (ty == "i64" || !self.args.is_empty()) => {
                    format!("({value}) as {ty}")
                }
                _ => value,
            };
            match op {
                "=" => format!("{name}.store({value}, Relaxed);"),
                "+=" => format!("{name}.fetch_add({value}, Relaxed);"),
                "-=" => format!("{name}.fetch_sub({value}, Relaxed);"),
                _ => return None,
            }
        };
        self.written.converted.push((self.frame.place.file, e.start_byte()));
        Some(rust)
    }

    /// `++ticks` or `ticks--` as a value, where it is written once: not in a call or a variable's first value.
    fn changed_value(&mut self, e: Node<'a>) -> Option<String> {
        let name = self.of.state.variable(self.changed_field(e)?)?;
        let mut up = e.parent();
        while let Some(p) = up.filter(|p| !p.kind().ends_with("_statement")) {
            if matches!(p.kind(), "argument_list" | "variable_declarator" | "assignment_expression" | "lambda_expression") {
                return None;
            }
            up = p.parent();
        }
        let t = self.t(e);
        let (call, op) = if t.contains("++") { ("fetch_add", "+") } else { ("fetch_sub", "-") };
        self.written.converted.push((self.frame.place.file, e.start_byte()));
        let before = format!("{name}.{call}(1, Relaxed)");
        Some(if t.starts_with(['+', '-']) { format!("({before} {op} 1)") } else { before })
    }

    /// The class of the mod's config that `e` is, if it is one.
    fn config_class(&self, e: Node) -> Option<usize> {
        if let ("identifier", Some(class)) = (e.kind(), self.frame.configs.get(self.t(e))) {
            return Some(*class);
        }
        if !self.is_players(e) {
            return None;
        }
        // A part of it: `config.hud`.
        if e.kind() == "field_access"
            && let Some(class) = self.frame.configs.get(self.t(e.child_by_field_name("object")?))
        {
            let (own, class) = (self.of.own, *class);
            let ty = own.classes()[class].fields.get(self.t(e.child_by_field_name("field")?))?;
            return own.class(own.classes()[class].place(class), ty).filter(|c| self.of.config.has(*c));
        }
        let class = self.of.own.instance(self.frame.place, e, &self.frame.variables)?;
        self.of.config.has(class).then_some(class)
    }

    /// Whether `e` can be the player's config or a part of it: not one that is made here, and no `DEFAULTS`.
    fn is_players(&self, e: Node) -> bool {
        let java = self.t(e);
        !java.contains("new ") && !java.to_lowercase().contains("default")
    }

    /// The option of the mod's config that `e` is. Only a client's code reads settings.
    fn option(&self, e: Node) -> Option<&'a Entry> {
        if !self.on_client || !self.is_players(e) {
            return None;
        }
        let field = match e.kind() {
            "field_access" => match self.config_class(e.child_by_field_name("object")?) {
                Some(class) => (class, self.t(e.child_by_field_name("field")?)),
                None => self.of.own.field(self.frame.place, e, &self.frame.variables)?,
            },
            _ => self.of.own.field(self.frame.place, e, &self.frame.variables)?,
        };
        self.of.config.option(field)
    }

    /// The option that `e` reads: a field, or `OPTION.get()`.
    fn read_option(&self, e: Node) -> Option<&'a Entry> {
        if e.kind() != "method_invocation" {
            return self.option(e).filter(|o| !o.holder);
        }
        let reads =
            ["get", "getAsBoolean", "getAsInt", "getAsDouble", "isTrue"].contains(&self.t(e.child_by_field_name("name")?));
        self.option(e.child_by_field_name("object")?).filter(|o| o.holder && reads && self.arg_nodes(e).is_empty())
    }

    /// An option's value. One of an enum's values is only compared: see [`Self::binary`].
    fn option_value(&self, option: &Entry) -> Option<String> {
        let key = &option.setting.key;
        match option.setting.kind {
            SettingKind::Toggle(default) => Some(format!("host.setting_bool({key:?}).unwrap_or({default})")),
            SettingKind::Range { default, .. } => {
                let value = format!("host.setting_f64({key:?}).unwrap_or({default:?})");
                Some(if option.fraction { value } else { format!("({value} as i32)") })
            }
            SettingKind::Choice { .. } => None,
        }
    }

    /// `config.mode == Mode.LEFT`.
    fn option_is(&self, option: Node, value: Node) -> Option<String> {
        let option = self.read_option(option)?;
        let (class, constant) = self.t(value).rsplit_once('.')?;
        let own = self.of.own;
        let class = own.class(self.frame.place, class).filter(|class| Some(*class) == option.values)?;
        let at = own.classes()[class].constants.iter().position(|c| *c == constant)?;
        Some(format!("host.setting_choice({:?}) == Some({at})", option.setting.key))
    }

    /// `config.enabled = !config.enabled;`: the game keeps settings itself.
    fn set_option(&mut self, option: Node<'a>, value: Node<'a>) -> Option<String> {
        let option = self.option(option)?;
        if self.read_only || !matches!(option.setting.kind, SettingKind::Toggle(_)) {
            return None;
        }
        let value = match self.expr(value)?.as_str() {
            on @ ("true" | "false") => format!("{on:?}"),
            on => format!("if {on} {{ \"true\" }} else {{ \"false\" }}"),
        };
        Some(format!("host.set_setting(ID, {:?}, {value});", option.setting.key))
    }

    /// `Config.save()`, `AutoConfig.getConfigHolder(Config.class).save()`: a setting is kept when it is set.
    fn saves_config(&self, e: Node) -> bool {
        let name = e.child_by_field_name("name").map_or("", |n| self.t(n));
        if e.kind() != "method_invocation" || !matches!(name, "save" | "saveConfig" | "write") || !self.arg_nodes(e).is_empty() {
            return false;
        }
        let Some(object) = e.child_by_field_name("object") else { return false };
        let own = self.of.own;
        let class = own.class_index(self.frame.place, object, &self.frame.variables);
        let holds = |class: usize| {
            let of = &own.classes()[class];
            let held =
                of.fields.values().filter_map(|ty| own.class(of.place(class), ty.trim_end_matches('>').rsplit('<').next()?));
            self.of.config.has(class) || held.into_iter().any(|c| self.of.config.has(c))
        };
        let named = object.kind() == "method_invocation"
            && object.child_by_field_name("name").is_some_and(|n| self.t(n) == "getConfigHolder");
        named || class.is_some_and(holds) || self.config_class(object).is_some() || self.option(object).is_some_and(|o| o.holder)
    }

    /// One of the mod's own fields: a constant's value, or a variable of the port.
    fn field(&self, e: Node) -> Option<String> {
        if let Some(option) = self.option(e) {
            return self.option_value(option).filter(|_| !option.holder);
        }
        let field = self.of.own.field(self.frame.place, e, &self.frame.variables)?;
        let constant = self.of.state.constant(field).map(|(value, _)| value.clone());
        constant.or_else(|| self.of.state.variable(field).map(|name| format!("{name}.load(Relaxed)")))
    }

    /// Whether a text that a call changes is a variable that is used again: that one changes too.
    fn is_kept_text(&self, e: Node) -> bool {
        match e.kind() {
            "identifier" => self.frame.read_again.contains(self.t(e)),
            "method_invocation" if e.child_by_field_name("name").is_some_and(|n| TEXT_CHANGES.contains(&self.t(n))) => {
                e.child_by_field_name("object").is_some_and(|o| self.is_kept_text(o))
            }
            _ => false,
        }
    }

    /// `client.execute(() -> { ... })`: the hooks already run on the game's thread, so the code
    /// runs in place. Its body, when `e` is such a call.
    fn client_execute<'t>(&self, e: Node<'t>) -> Option<Node<'t>> {
        if e.kind() != "method_invocation" || e.child_by_field_name("name").map(|n| self.t(n)) != Some("execute") {
            return None;
        }
        if !e.child_by_field_name("object").is_some_and(|o| self.is_client(o)) {
            return None;
        }
        let [lambda] = self.arg_nodes(e)[..] else { return None };
        let params = lambda.child_by_field_name("parameters")?;
        (lambda.kind() == "lambda_expression" && named(params).is_empty()).then(|| lambda.child_by_field_name("body"))?
    }

    /// `client.gui.screen()` (26.x), `client.screen` (Mojang) or `client.currentScreen` (Yarn).
    fn is_screen(&self, e: Node) -> bool {
        let (object, name) = match e.kind() {
            "field_access" => (e.child_by_field_name("object"), e.child_by_field_name("field")),
            "method_invocation" if self.arg_nodes(e).is_empty() => {
                (e.child_by_field_name("object"), e.child_by_field_name("name"))
            }
            _ => return false,
        };
        let (Some(object), Some(name)) = (object, name) else { return false };
        match self.t(name) {
            "screen" | "currentScreen" => {
                self.is_client(object)
                    || (object.kind() == "field_access"
                        && object.child_by_field_name("field").map(|f| self.t(f)) == Some("gui")
                        && object.child_by_field_name("object").is_some_and(|c| self.is_client(c)))
            }
            _ => false,
        }
    }

    /// An `if` or `while` condition: Java's parentheses go.
    fn condition(&mut self, c: Node<'a>) -> Option<String> {
        let inner = if c.kind() == "parenthesized_expression" { named(c).into_iter().next()? } else { c };
        self.expr(inner)
    }

    /// `client.player`, `MinecraftClient.getInstance().player`: the local player.
    fn is_player(&self, e: Node) -> bool {
        self.role(e) == Some(Role::Player)
    }

    /// The client: a listener parameter in that role, a field of its type, or `Minecraft.getInstance()`.
    fn is_client(&self, e: Node) -> bool {
        match e.kind() {
            "identifier" if self.frame.roles.contains_key(self.t(e)) => self.role(e) == Some(Role::Client),
            "identifier" | "field_access" => {
                let field = self.of.own.declared(self.frame.place, e, &self.frame.variables);
                field.is_some_and(|(_, ty)| matches!(simple(ty), "Minecraft" | "MinecraftClient"))
            }
            "method_invocation" => {
                let name = e.child_by_field_name("name").map(|n| self.t(n));
                let object = e.child_by_field_name("object").map(|o| self.t(o));
                name == Some("getInstance") && matches!(object, Some("Minecraft" | "MinecraftClient"))
            }
            // `(Minecraft) (Object) this`: there is only one.
            "cast_expression" => {
                e.child_by_field_name("type").is_some_and(|ty| matches!(simple(self.t(ty)), "Minecraft" | "MinecraftClient"))
            }
            "parenthesized_expression" => named(e).first().is_some_and(|inner| self.is_client(*inner)),
            _ => false,
        }
    }

    fn role(&self, e: Node) -> Option<Role> {
        match e.kind() {
            "identifier" => {
                let shadowed = || self.frame.shadowed.get(self.t(e)).filter(|_| !self.frame.variables.contains(self.t(e)));
                self.frame.roles.get(self.t(e)).or_else(shadowed).copied()
            }
            "field_access" if e.child_by_field_name("object")?.kind() == "this" => {
                self.frame.shadowed.get(self.t(e.child_by_field_name("field")?)).copied()
            }
            "field_access" if self.is_client(e.child_by_field_name("object")?) => match self.t(e.child_by_field_name("field")?) {
                "player" => Some(Role::Player),
                "level" | "world" => Some(Role::Level),
                _ => None,
            },
            // `event.getGuiGraphics()`: what that getter of the NeoForge event stands for.
            "method_invocation" if self.arg_nodes(e).is_empty() => {
                if self.role(e.child_by_field_name("object")?) != Some(Role::Event) {
                    return None;
                }
                let name = self.t(e.child_by_field_name("name")?);
                self.shape.getters.iter().find(|(g, _)| *g == name).map(|(_, r)| *r)
            }
            _ => None,
        }
    }

    /// `event.setCanceled(true)` on the listener's NeoForge event, or `ci.cancel()` in a mixin.
    fn is_cancel(&self, e: Node) -> bool {
        let callback = || e.child_by_field_name("object").and_then(|o| self.role(o)) == Some(Role::Callback);
        if e.kind() == "method_invocation" && self.t(e).ends_with("cancel()") && callback() {
            return true;
        }
        e.kind() == "method_invocation"
            && e.child_by_field_name("name").map(|n| self.t(n)) == Some("setCanceled")
            && e.child_by_field_name("object").and_then(|o| self.role(o)) == Some(Role::Event)
            && matches!(self.arg_nodes(e).as_slice(), [a] if self.t(*a) == "true")
    }

    /// The next statement after `s` in its block, comments left out.
    fn next_code(s: Node) -> Option<Node> {
        let mut next = s.next_named_sibling();
        while let Some(n) = next.filter(|n| n.kind().ends_with("comment")) {
            next = n.next_named_sibling();
        }
        next
    }

    /// Nothing runs after `s` in the listener: it ends its block, and each `if` around it ends
    /// its own block, up to the listener's body.
    fn at_end(&self, s: Node) -> bool {
        let mut n = s;
        while let Some(p) = n.parent() {
            match p.kind() {
                "block" => {
                    if Self::next_code(n).is_some() {
                        return false;
                    }
                    if p.id() == self.frame.body {
                        return true;
                    }
                }
                "if_statement" => {}
                _ => return false,
            }
            n = p;
        }
        false
    }

    fn args(&mut self, call: Node<'a>) -> Option<Vec<String>> {
        let args = call.child_by_field_name("arguments")?;
        named(args).into_iter().map(|a| self.expr(a)).collect()
    }

    fn arg_nodes<'t>(&self, call: Node<'t>) -> Vec<Node<'t>> {
        call.child_by_field_name("arguments").map(named).unwrap_or_default()
    }

    /// A key mapping variable: `OPEN_CONFIG`, `Keys.OPEN_CONFIG`, `this.zoomKey`, or NeoForge's
    /// `Lazy<KeyMapping>` read with `OPEN_CONFIG.get()`.
    fn key_var(&self, e: Node) -> Option<String> {
        let place = self.frame.place;
        match e.kind() {
            "identifier" if self.frame.declared.contains(self.t(e)) => self.frame.keys.get(self.t(e)).cloned(),
            "identifier" => self.of.key(self.t(e), place.file),
            "field_access" => {
                let class = self.of.own.class_of(place, e.child_by_field_name("object")?, &self.frame.variables);
                self.of.key(self.t(e.child_by_field_name("field")?), class.map_or(place.file, |c| c.file))
            }
            "method_invocation" if self.t(e.child_by_field_name("name")?) == "get" && self.arg_nodes(e).is_empty() => {
                self.key_var(e.child_by_field_name("object")?)
            }
            _ => None,
        }
    }

    /// A method call: its Rust, and whether that returns a `Result` to be let go.
    fn call(&mut self, e: Node<'a>) -> Option<(String, bool)> {
        let name = self.t(e.child_by_field_name("name")?);
        let object = e.child_by_field_name("object");
        let args = self.arg_nodes(e);

        // Commands: `context.getSource().sendFeedback(text)` / `sendError(text)`.
        if matches!(name, "sendFeedback" | "sendError") {
            let source = object.filter(|o| {
                o.kind() == "method_invocation"
                    && o.child_by_field_name("name").map(|n| self.t(n)) == Some("getSource")
                    && o.child_by_field_name("object").and_then(|c| self.role(c)) == Some(Role::Command)
            });
            if source.is_some() {
                let [text] = args.as_slice() else { return None };
                let text = self.expr(*text)?;
                return Some((format!("host.chat_line({text})"), true));
            }
        }
        // A command's argument: `IntegerArgumentType.getInteger(context, "count")`.
        if name.starts_with("get") && name.len() > 3 && object.is_some_and(|o| self.t(o).ends_with("ArgumentType")) {
            let [ctx, arg] = args.as_slice() else { return None };
            if self.role(*ctx) != Some(Role::Command) || arg.kind() != "string_literal" {
                return None;
            }
            let value = self.args.get(self.t(*arg).trim_matches('"'))?.clone();
            return Some((value, false));
        }

        // An option of the config: `ENABLED.get()`, `ENABLED.set(true)`.
        if let Some(option) = self.read_option(e) {
            return self.option_value(option).map(|value| (value, false));
        }
        if let ("set", [value], Some(o)) = (name, &args[..], object)
            && self.option(o).is_some_and(|o| o.holder)
        {
            return self.set_option(o, *value).map(|line| (line.trim_end_matches(';').to_string(), false));
        }

        // Key mappings: `KEY.consumeClick()` / Yarn's `KEY.wasPressed()`, `isDown()` / `isPressed()`.
        if let Some(id) = object.and_then(|o| self.key_var(o)) {
            return match (name, args.len()) {
                ("consumeClick" | "wasPressed", 0) if !self.read_only => Some((format!("host.consume_click(ID, {id:?})"), false)),
                ("isDown" | "isPressed", 0) => Some((format!("host.is_down(ID, {id:?})"), false)),
                _ => None,
            };
        }

        if name == "isPaused" && args.is_empty() && object.is_some_and(|o| self.is_client(o)) {
            return Some(("host.is_paused()".to_string(), false));
        }

        // Text: `Component.literal("x")` / `Text.literal("x")`, `translatable("key")`.
        if let Some(o) = object.filter(|o| matches!(self.t(*o), "Component" | "Text")) {
            let _ = o;
            let a = self.args(e)?;
            return match (name, a.as_slice()) {
                ("literal", [s]) => Some((format!("Text::literal({s})"), false)),
                ("translatable", [k]) => Some((format!("Text::translate({k}, Vec::new())"), false)),
                ("empty", []) => Some(("Text::literal(\"\")".to_string(), false)),
                _ => None,
            };
        }

        // The local player's chat: `client.player.sendMessage(text, false)` (Yarn) or
        // `displayClientMessage(text, false)` (Mojang): a line in this client's chat.
        if object.is_some_and(|o| self.is_player(o)) && name == "sendSystemMessage" {
            let [text] = args.as_slice() else { return None };
            if self.read_only {
                return None;
            }
            let text = self.expr(*text)?;
            return Some((format!("host.chat_line({text})"), true));
        }
        if object.is_some_and(|o| self.is_player(o)) && matches!(name, "sendMessage" | "displayClientMessage") {
            let [text, overlay] = args.as_slice() else { return None };
            let to = match self.t(*overlay) {
                "false" => "chat_line",
                "true" => "show_action_bar",
                _ => return None,
            };
            if self.read_only {
                return None;
            }
            let text = self.expr(*text)?;
            return Some((format!("host.{to}({text})"), true));
        }
        // The line above the hotbar: `client.player.sendOverlayMessage(text)` (26.x), and the HUD's own
        // `setOverlayMessage(text, false)`; with `true` its colour changes all the time.
        let overlay = match (name, args.as_slice()) {
            ("sendOverlayMessage", [text]) if object.is_some_and(|o| self.is_player(o)) => Some(*text),
            ("setOverlayMessage", [text, colours]) if self.t(*colours) == "false" && object.is_some_and(|o| self.is_hud(o)) => {
                Some(*text)
            }
            _ => None,
        };
        if let Some(text) = overlay.filter(|_| !self.read_only) {
            return Some((format!("host.show_action_bar({})", self.expr(text)?), true));
        }
        // What the local player does.
        if args.is_empty() && object.is_some_and(|o| self.is_player(o)) {
            let asked = match name {
                "isFallFlying" => "local_is_fall_flying",
                "onGround" | "isOnGround" => "local_is_on_ground",
                "isSwimming" => "local_is_swimming",
                _ => return None,
            };
            return Some((format!("host.{asked}()"), false));
        }
        // `LOGGER.info("Loaded {} things", count)`.
        if matches!(name, "info" | "warn" | "error" | "debug" | "trace") && object.is_some_and(|o| self.is_logger(o)) {
            return self.log_line(name, &args).map(|line| (line, false));
        }
        // `text.append(other)`.
        if name == "append" && object.is_some_and(|o| self.kind(o) == Some(Kind::Text)) {
            let (object, [other]) = (object?, args.as_slice()) else { return None };
            if self.is_kept_text(object) {
                return None;
            }
            let other = match self.kind(*other)? {
                Kind::Text => self.expr(*other)?,
                Kind::String => format!("Text::literal({})", self.expr(*other)?),
                Kind::Fraction => return None,
            };
            return Some((format!("{}.append({other})", self.expr(object)?), false));
        }

        // Sending chat and commands: `client.player.networkHandler.sendChatMessage(s)`,
        // `client.getConnection().sendChat(s)`, `...sendCommand(s)` / `sendChatCommand(s)`.
        if matches!(name, "sendChatMessage" | "sendChat" | "sendChatCommand" | "sendCommand")
            && object.is_some_and(|o| self.is_connection(o))
        {
            let [s] = args.as_slice() else { return None };
            if self.read_only {
                return None;
            }
            let s = self.looked_at(*s)?;
            return Some(match name {
                "sendChatMessage" | "sendChat" => (format!("host.send_chat(&{s})"), true),
                _ => (format!("host.send_chat(&format!(\"/{{}}\", {s}))"), true),
            });
        }

        // `text.withStyle(ChatFormatting.RED)` (Mojang) / `text.formatted(Formatting.RED)` (Yarn).
        if matches!(name, "withStyle" | "formatted") {
            let [format] = args.as_slice() else { return None };
            let field = self.t(*format).rsplit('.').next()?;
            let style = classes::style(field)?;
            if object.is_some_and(|o| self.is_kept_text(o)) {
                return None;
            }
            let text = self.expr(object?)?;
            // It keeps the style the text has: `with_style` would take that away.
            return Some((classes::styled(&text, &style), false));
        }
        // `System.currentTimeMillis()`.
        if name == "currentTimeMillis" && object.map(|o| self.t(o)) == Some("System") && args.is_empty() {
            let now = "std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)";
            return Some((now.to_string(), false));
        }
        // NeoForge's HUD layers: `event.getName().equals(VanillaGuiLayers.CHAT)`, either way round.
        if name == "equals" && args.len() == 1 {
            let layer = |n: Node| {
                let t = self.t(n);
                let (class, constant) = t.rsplit_once('.')?;
                (class.rsplit('.').next() == Some("VanillaGuiLayers")).then(|| super::neoforge_layer(constant, self.sunrise))?
            };
            let is_layer = |n: Node| self.role(n) == Some(Role::Layer);
            let found = match object {
                Some(o) if is_layer(o) => layer(args[0]),
                Some(o) if is_layer(args[0]) => layer(o),
                _ => None,
            };
            if let Some(l) = found {
                return Some((format!("event.layer.ends_with(\"{l}\")"), false));
            }
        }
        // `Objects.equals(a, b)`.
        if name == "equals" && object.map(|o| self.t(o)) == Some("Objects") {
            let [a, b] = args.as_slice() else { return None };
            return Some((format!("{} == {}", self.looked_at(*a)?, self.looked_at(*b)?), false));
        }

        // The HUD: `context.fill(x1, y1, x2, y2, color)` and `drawString` / `text` / Yarn's
        // `drawText` / `drawTextWithShadow` with a string literal.
        if object.and_then(|o| self.role(o)) == Some(Role::Draw) {
            return self.draw_call(name, &args);
        }
        if let Some(value) = self.text_call(name, object, &args) {
            return Some((value, false));
        }
        // The size of the screen, in the HUD's own pixels.
        let screen = |o: Node| {
            o.kind() == "method_invocation"
                && o.child_by_field_name("name").is_some_and(|n| self.t(n) == "getWindow")
                && o.child_by_field_name("object").is_some_and(|c| self.is_client(c))
        };
        let side = match (name, &args[..], object) {
            ("getGuiScaledWidth", [], Some(o)) if screen(o) => Some(0),
            ("getGuiScaledHeight", [], Some(o)) if screen(o) => Some(1),
            _ => None,
        };
        if let Some(side) = side.filter(|_| matches!(self.shape.hook, "render_gui_post" | "gui_layer_pre" | "gui_layer_post")) {
            return Some((format!("(event.draw.size()[{side}] as i32)"), false));
        }
        // `Math.max(a, b)`.
        if let ("max" | "min", [a, b], Some(o)) = (name, &args[..], object)
            && self.t(o) == "Math"
        {
            return Some(if [a, b].iter().any(|n| self.kind(**n) == Some(Kind::Fraction)) {
                (format!("f64::{name}({}, {})", self.fraction(*a)?, self.fraction(*b)?), false)
            } else {
                (format!("std::cmp::{name}({}, {})", self.expr(*a)?, self.expr(*b)?), false)
            });
        }
        // `InputConstants.isKeyDown(window, GLFW.GLFW_KEY_LEFT_SHIFT)`.
        if let ("isKeyDown", [_, key], Some(o)) = (name, &args[..], object)
            && self.t(o) == "InputConstants"
        {
            return super::glfw_key_name(self.t(*key)).map(|key| (format!("host.is_key_down({key:?})"), false));
        }
        self.own_value(e).map(|value| (value, false))
    }

    /// A text component's plain text, and what Java asks of a text.
    fn text_call(&mut self, name: &str, object: Option<Node<'a>>, args: &[Node<'a>]) -> Option<String> {
        let object = object?;
        match (self.kind(object)?, name, args) {
            (Kind::Text, "getString", []) => {
                let text = self.expr(object)?;
                let text = text.strip_suffix(".clone()").unwrap_or(&text);
                Some(format!("host.text_string(&{text}).unwrap_or_default()"))
            }
            (Kind::String, "isEmpty", []) => Some(format!("{}.is_empty()", self.looked_at(object)?)),
            (Kind::String, "toLowerCase", []) => Some(format!("{}.to_lowercase()", self.looked_at(object)?)),
            (Kind::String, "toUpperCase", []) => Some(format!("{}.to_uppercase()", self.looked_at(object)?)),
            (Kind::String, "equals" | "contains" | "startsWith" | "endsWith", [other]) => {
                if self.kind(*other) != Some(Kind::String) {
                    return None;
                }
                let (text, moved) = (self.looked_at(object)?, self.is_moved(*other));
                let other = self.looked_at(*other)?;
                let asked = match name {
                    "equals" => return Some(format!("({text} == {other})")),
                    "contains" => "contains",
                    "startsWith" => "starts_with",
                    _ => "ends_with",
                };
                Some(format!("{text}.{asked}({}{other})", if moved { "&*" } else { "" }))
            }
            _ => None,
        }
    }

    /// `client.setScreen(null)`, and `client.setScreen(new ConfigScreen())`: Horizon draws the page of the
    /// mod's settings itself.
    fn sets_screen(&self, call: Node) -> Option<String> {
        let (name, object) = (call.child_by_field_name("name")?, call.child_by_field_name("object")?);
        let of_client = self.is_client(object)
            || object.child_by_field_name("field").is_some_and(|f| self.t(f) == "gui")
                && object.child_by_field_name("object").is_some_and(|c| self.is_client(c));
        let [screen] = self.arg_nodes(call)[..] else { return None };
        if self.t(name) != "setScreen" || !of_client || self.read_only || !self.on_client {
            return None;
        }
        if screen.kind() == "null_literal" {
            return Some("host.close_screen();".to_string());
        }
        // The part that names it: `new ConfigScreen(parent)`, `MidnightConfig.getScreen(parent, "demo")`.
        let java = self.t(screen);
        let start = java.split_once('(').map_or(java, |(start, _)| start);
        let config = ["Config", "Settings"].iter().any(|word| start.contains(word));
        (config && self.of.config.any()).then(|| "host.open_mod_settings(ID);".to_string())
    }

    /// What one of the mod's own methods gives back, when that is all it does: `boolean isOn() { return on; }`.
    fn own_value(&mut self, call: Node<'a>) -> Option<String> {
        let own = self.of.own;
        let method = own.called(self.frame.place, call, &self.frame.variables)?;
        let [only] = named(method.body).into_iter().filter(|s| !s.kind().ends_with("comment")).collect::<Vec<_>>()[..] else {
            return None;
        };
        let value = named(only).into_iter().next().filter(|_| only.kind() == "return_statement")?;
        let most = MAX_HEIGHT.saturating_sub(2 * (self.level + self.running.len()));
        if self.running.contains(&method.key()) || height(value, most + 1) > most || !own.take(method.body) {
            return None;
        }
        let written = self.written.len();
        let (frame, _) = self.given(method, call, most, 0).filter(|(_, lines)| lines.is_empty())?;
        self.written.converted.push((self.frame.place.file, call.start_byte()));
        self.running.push(method.key());
        let around = std::mem::replace(&mut self.frame, frame);
        // Text made here is another type than text that is written down.
        let rust = if self.kind(value) == Some(Kind::String) && self.is_moved(value) {
            None
        } else if Kind::of_type(own.type_of(method)) == Some(Kind::Fraction) {
            self.fraction(value)
        } else {
            self.expr(value)
        };
        self.frame = around;
        self.running.pop();
        let rust = rust.map(|rust| if value.kind() == "binary_expression" { format!("({rust})") } else { rust });
        if rust.is_none() {
            self.written.cut(written);
        }
        rust
    }

    /// `client.gui` / `client.gui.hud` (26.x), Yarn's `client.inGameHud`.
    fn is_hud(&self, o: Node) -> bool {
        let (Some(of), Some(field)) = (o.child_by_field_name("object"), o.child_by_field_name("field")) else { return false };
        match self.t(field) {
            "gui" | "inGameHud" => self.is_client(of),
            "hud" => self.is_hud(of) && of.child_by_field_name("field").is_some_and(|f| self.t(f) == "gui"),
            _ => false,
        }
    }

    /// A field with a logger of SLF4J or Log4j, which write `{}` for each value.
    fn is_logger(&self, o: Node) -> bool {
        let Some((place, ty)) = self.of.own.declared(self.frame.place, o, &self.frame.variables) else { return false };
        let full = super::resolve_type(ty, &self.of.own.imports[place.file]);
        matches!(full.as_str(), "org.slf4j.Logger" | "org.apache.logging.log4j.Logger")
    }

    fn log_line(&mut self, level: &str, args: &[Node<'a>]) -> Option<String> {
        let (first, values) = args.split_first()?;
        let mut parts = Vec::new();
        for value in values {
            // Java writes these its own way.
            if matches!(self.kind(*value), Some(Kind::Fraction | Kind::Text)) {
                return None;
            }
            parts.push(self.looked_at(*value)?);
        }
        if first.kind() != "string_literal" {
            let text = self.expr(*first).filter(|_| self.kind(*first) == Some(Kind::String) && parts.is_empty())?;
            return Some(format!("log::{level}!(\"{{}}\", {text})"));
        }
        let text = self.expr(*first)?;
        let around = text.replace("{}", "");
        if text.matches("{}").count() != parts.len() || around.contains(['{', '}']) || around.contains("\\\\") {
            return None;
        }
        Some(format!("log::{level}!({})", std::iter::once(text).chain(parts).collect::<Vec<_>>().join(", ")))
    }

    /// `client.player.networkHandler`, `client.player.connection`, `client.getConnection()`.
    fn is_connection(&self, o: Node) -> bool {
        match o.kind() {
            "field_access" => {
                let field = o.child_by_field_name("field").map(|f| self.t(f));
                matches!(field, Some("networkHandler" | "connection"))
                    && o.child_by_field_name("object").is_some_and(|p| self.is_player(p))
            }
            "method_invocation" => {
                let name = o.child_by_field_name("name").map(|n| self.t(n));
                matches!(name, Some("getConnection" | "getNetworkHandler"))
                    && o.child_by_field_name("object").is_some_and(|c| self.is_client(c))
            }
            _ => false,
        }
    }

    fn draw_call(&mut self, name: &str, args: &[Node<'a>]) -> Option<(String, bool)> {
        let num = |t: &mut Self, n: Node<'a>| t.expr(n).map(|x| format!("({x}) as f32"));
        match (name, args.len()) {
            ("fill", 5) => {
                let [x1, y1, x2, y2] = [num(self, args[0])?, num(self, args[1])?, num(self, args[2])?, num(self, args[3])?];
                let color = self.color(args[4])?;
                Some((format!("event.draw.fill([{x1}, {y1}, {x2} - {x1}, {y2} - {y1}], {color})"), false))
            }
            ("drawString" | "text" | "drawText" | "drawTextWithShadow", 5 | 6) => {
                // The font comes first; the text must be a plain string here.
                if args[1].kind() != "string_literal" {
                    return None;
                }
                let s = self.expr(args[1])?;
                let (x, y) = (num(self, args[2])?, num(self, args[3])?);
                let color = self.color(args[4])?;
                let shadow = match (name, args.get(5)) {
                    ("drawTextWithShadow", None) => "true".to_string(),
                    (_, Some(a)) => self.expr(*a)?,
                    (_, None) => "true".to_string(),
                };
                Some((format!("event.draw.text({s}, [{x}, {y}], {color}, {shadow})"), false))
            }
            _ => None,
        }
    }

    /// A colour argument: Java's ints are signed, Horizon's ARGB colours `u32`.
    fn color(&mut self, n: Node<'a>) -> Option<String> {
        let t = self.t(n);
        if n.kind() == "hex_integer_literal" {
            return Some(t.trim_end_matches(['L', 'l']).to_string());
        }
        self.expr(n).map(|x| format!("({x}) as u32"))
    }

    fn expr(&mut self, e: Node<'a>) -> Option<String> {
        let written = self.written.len();
        let value = self.hook_value(e);
        if value.is_some() || self.typing {
            return value;
        }
        self.written.cut(written);
        self.typed_value(e)
    }

    /// A value by the rules for hooks.
    fn hook_value(&mut self, e: Node<'a>) -> Option<String> {
        let t = self.t(e);
        match e.kind() {
            "string_literal" => kinds::is_same(t).then(|| t.to_string()),
            "decimal_integer_literal" => {
                let n = t.trim_end_matches(['L', 'l']).replace('_', "");
                Some(if n.parse::<i32>().is_ok() { n } else { format!("{n}i64") })
            }
            // Java's int wraps `0xFFFFFFFF` round to -1; in Rust it is a u32 (as colours are).
            "hex_integer_literal" => {
                let n = t.trim_end_matches(['L', 'l']).replace('_', "");
                let big = u64::from_str_radix(n.trim_start_matches("0x").trim_start_matches("0X"), 16)
                    .is_ok_and(|v| v > i32::MAX as u64);
                Some(if big { format!("{n}u32") } else { n })
            }
            "decimal_floating_point_literal" => {
                let n = t.trim_end_matches(['f', 'F', 'd', 'D']);
                // `.5` and `5.`: Rust wants a digit on both sides.
                let n = format!("{}{n}{}", if n.starts_with('.') { "0" } else { "" }, if n.ends_with('.') { "0" } else { "" });
                Some(if n.contains('.') || n.contains('e') || n.contains('E') { n.to_string() } else { format!("{n}.0") })
            }
            "true" | "false" => Some(t.to_string()),
            "identifier" => match self.frame.roles.get(t) {
                Some(Role::Message) => Some("event.message.clone()".into()),
                Some(Role::Overlay) => Some("event.overlay".into()),
                Some(_) => None,
                None => {
                    let Some(value) = self.frame.locals.get(t) else { return self.field(e) };
                    let again = self.frame.moved.contains(t) && self.frame.read_again.contains(t);
                    Some(if again { format!("{value}.clone()") } else { value.clone() })
                }
            },
            "parenthesized_expression" => Some(format!("({})", self.expr(named(e).into_iter().next()?)?)),
            "unary_expression" => {
                let op = self.t(e.child_by_field_name("operator")?);
                let operand = e.child_by_field_name("operand")?;
                let x = self.expr(operand)?;
                let x = compared(operand, x);
                matches!(op, "!" | "-").then(|| format!("{op}{x}"))
            }
            "binary_expression" => self.binary(e),
            "field_access" => self.field(e),
            "update_expression" => self.changed_value(e),
            "ternary_expression" => self.either(e),
            "method_invocation" => match self.role(e) {
                // `event.getMessage()`, `event.isOverlay()` on a NeoForge chat event.
                Some(Role::Message) => Some("event.message.clone()".into()),
                Some(Role::Overlay) => Some("event.overlay".into()),
                Some(_) => None,
                // `fill` gives nothing back. And its Rust has two arguments twice: one in another
                // would double at each level.
                None if self.t(e.child_by_field_name("name")?) == "fill" => None,
                None => self.call(e).filter(|(_, result)| !result).map(|(r, _)| r),
            },
            _ => None,
        }
    }

    /// `a ? b : c`.
    fn either(&mut self, e: Node<'a>) -> Option<String> {
        let [condition, a, b] = ["condition", "consequence", "alternative"].map(|name| e.child_by_field_name(name));
        let (condition, a, b) = (self.condition(condition?)?, a?, b?);
        let (x, y) = if self.kind(e) == Some(Kind::Fraction) {
            (self.fraction(a)?, self.fraction(b)?)
        } else {
            // Rust wants the same of both.
            if self.kind(a) != self.kind(b) || self.is_moved(a) != self.is_moved(b) {
                return None;
            }
            (self.expr(a)?, self.expr(b)?)
        };
        Some(match condition.as_str() {
            "true" => x,
            "false" => y,
            _ => format!("if {condition} {{ {x} }} else {{ {y} }}"),
        })
    }

    fn binary(&mut self, e: Node<'a>) -> Option<String> {
        let op = self.t(e.child_by_field_name("operator")?);
        let (l, r) = (e.child_by_field_name("left")?, e.child_by_field_name("right")?);
        // `client.player == null` / `!= null`.
        if matches!(op, "==" | "!=") && (self.t(r) == "null" || self.t(l) == "null") {
            let other = if self.t(r) == "null" { l } else { r };
            // The connection is the player's own, and the level comes and goes with the player.
            if matches!(self.role(other), Some(Role::Player | Role::Level)) || self.is_connection(other) {
                return Some(format!("host.local_player().{}()", if op == "==" { "is_none" } else { "is_some" }));
            }
            // No screen open: playing.
            if self.is_screen(other) {
                return Some(if op == "==" { "host.playing()" } else { "!host.playing()" }.to_string());
            }
            // Neither is ever null on Horizon: the game runs, and a key mapping is registered.
            if self.is_client(other) || self.key_var(other).is_some() {
                return Some((op == "!=").to_string());
            }
            return None;
        }
        // An option of the config that is one of an enum's values.
        if matches!(op, "==" | "!=")
            && let Some(is) = self.option_is(l, r).or_else(|| self.option_is(r, l))
        {
            return Some(if op == "==" { is } else { is.replacen("==", "!=", 1) });
        }
        // String joining: `"FPS: " + fps`.
        if self.kind(e) == Some(Kind::String) {
            return self.text_of(e);
        }
        if !matches!(op, "+" | "-" | "*" | "/" | "%" | "<" | ">" | "<=" | ">=" | "==" | "!=" | "&&" | "||") {
            return None;
        }
        // `KEY != null && KEY.consumeClick()`: a half that is always the same goes, or decides.
        if matches!(op, "&&" | "||") {
            let (a, b) = (self.expr(l)?, self.expr(r)?);
            let (goes, decides) = if op == "&&" { ("true", "false") } else { ("false", "true") };
            return Some(match (a.as_str(), b.as_str()) {
                (x, _) if x == goes => b,
                (x, _) if x == decides => a,
                (_, y) if y == goes => a,
                // `client.player == null || client.level == null`: one question.
                (x, y) if x == y && x.starts_with("host.local_player().") => a,
                _ => format!("{a} {op} {b}"),
            });
        }
        if [l, r].iter().any(|side| self.kind(*side) == Some(Kind::Fraction)) {
            return self.fractions(l, op, r);
        }
        let (a, b) = (self.looked_at(l)?, self.looked_at(r)?);
        Some(format!("{} {op} {}", compared(l, a), compared(r, b)))
    }
}

/// The game's side of code that is written with types.
impl<'a> Hook<'a> for Translator<'a> {
    fn graphics(&self) -> Option<&'static str> {
        let draws = self.frame.roles.values().any(|role| *role == Role::Draw);
        let taken =
            self.frame.locals.values().any(|rust| rust == GRAPHICS) || self.frame.types.values().any(|v| v.rust == GRAPHICS);
        (draws && !taken).then_some(GRAPHICS)
    }

    fn value(&mut self, e: Node<'a>) -> Option<Ex> {
        let own = self.of.own.field(self.frame.place, e, &self.frame.variables).filter(|_| e.kind() != "method_invocation");
        let ty = if let Some(option) = self.read_option(e) {
            match option.setting.kind {
                SettingKind::Toggle(_) => Ty::Bool,
                SettingKind::Range { .. } if !option.fraction => Ty::Int,
                _ => return None,
            }
        } else if let Some(field) = own {
            self.of.state.variable(field)?;
            self.of.classes?.0.field_type(field).filter(|ty| matches!(ty, Ty::Bool | Ty::Int | Ty::Long))?
        } else {
            match (self.role(e), self.kind(e)) {
                (Some(Role::Draw), _) => {
                    let graphics = self.graphics()?;
                    return Some(Ex::atom(graphics, Ty::Game(Game::Graphics)).form(classes::Form::Lent));
                }
                _ if self.is_client(e) => return Some(Ex::atom(Game::Client.rust(), Ty::Game(Game::Client))),
                (Some(Role::Overlay), _) => Ty::Bool,
                (_, Some(Kind::Text)) => Ty::Game(Game::Text),
                (_, Some(Kind::String)) if e.kind() == "method_invocation" => Ty::Str,
                // A variable's type isn't known here.
                (Some(_), _) | (_, Some(_)) => return None,
                _ if e.kind() == "identifier" => return None,
                _ => {
                    let code = self.hook_value(e)?;
                    let asks = code.trim_start_matches('!');
                    let is = ["host.is_", "host.playing()", "host.consume_click(", "host.local_player().is_"];
                    let ty = if is.iter().any(|start| asks.starts_with(start)) && !code.contains(" ") {
                        Ty::Bool
                    } else if code.starts_with("(event.draw.size()[") {
                        Ty::Int
                    } else {
                        return None;
                    };
                    return Some(Ex::known(code, ty));
                }
            }
        };
        Some(Ex::known(self.hook_value(e)?, ty))
    }
}

/// What draws, in a hook's code that calls the mod's classes for it.
const GRAPHICS: &str = "graphics";

const MAKE: &str = "let graphics = &mut classes::Graphics::new(event.draw, host);";

/// Statements after one another that draw share what they draw with.
fn one_graphics(lines: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // Where the last block that makes one ends, and how far it is indented.
    let (mut inside, mut ended) = (None::<String>, None);
    let mut lines = lines.into_iter().peekable();
    while let Some(line) = lines.next() {
        let pad = line.strip_suffix('{').filter(|pad| pad.trim().is_empty()).map(str::to_string);
        if let Some(pad) = pad.filter(|_| inside.is_none() && lines.peek().is_some_and(|next| next.trim() == MAKE)) {
            if ended == Some((out.len(), pad.clone())) {
                out.pop();
                lines.next();
            } else {
                out.push(line);
            }
            inside = Some(pad);
            continue;
        }
        let ends = inside.as_ref().is_some_and(|pad| line == format!("{pad}}}"));
        out.push(line);
        if ends {
            ended = inside.take().map(|pad| (out.len(), pad));
        }
    }
    out
}

/// Makes what draws for lines that use it. None if they move or cut what other lines draw, which have one of
/// their own.
fn with_graphics(lines: Vec<String>, local: bool) -> Option<Vec<String>> {
    if !lines.iter().any(|l| has_word(l, GRAPHICS)) {
        return Some(lines);
    }
    let (mut pushed, mut clips) = (0, 0);
    for call in lines.iter().flat_map(|l| l.split("graphics.").skip(1)) {
        match call.split('(').next().unwrap_or("") {
            "push" => pushed += 1,
            "pop" if pushed > 0 => pushed -= 1,
            "enable_scissor" => clips += 1,
            "disable_scissor" if clips > 0 => clips -= 1,
            "pop" | "disable_scissor" => return None,
            "translate" | "scale" | "rotate" if pushed == 0 => return None,
            _ => {}
        }
    }
    if pushed + clips > 0 {
        return None;
    }
    if local {
        let [line] = &lines[..] else { return None };
        let (name, value) = line.split_once(" = ")?;
        return Some(vec![format!("{name} = {{\n    {MAKE}\n    {}\n}};", value.strip_suffix(';')?)]);
    }
    let lines = lines.iter().flat_map(|l| l.lines()).map(|l| format!("    {l}"));
    Some(["{".to_string(), format!("    {MAKE}")].into_iter().chain(lines).chain(["}".to_string()]).collect())
}

/// Whether a statement is one that can be written with types as a whole.
fn can_be_typed(s: Node) -> bool {
    !matches!(s.kind(), "line_comment" | "block_comment" | "break_statement" | "continue_statement")
}
