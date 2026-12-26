//! Java statements and expressions to Rust, by rules. Every rule either produces Rust it is sure
//! of or gives up (None): the statement around it is then kept as Java in a TODO comment.

use super::{HookShape, Role, text};
use crate::builds::Target;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

/// The most levels a statement in a listener may have; a deeper one stays Java, since each level takes
/// stack. A debug build has room for 130 in 1 MB, a Windows program's stack.
pub(super) const MAX_HEIGHT: usize = 64;

/// The code of `client.execute(...)`, written in place: a `return` in it leaves only that.
struct Leave {
    label: String,
    used: bool,
    body: usize,
}

pub struct Translator<'a> {
    src: &'a str,
    roles: BTreeMap<String, Role>,
    /// Variables holding a key mapping → its lang key.
    keys: &'a BTreeMap<String, String>,
    key_id: &'a dyn Fn(&str) -> String,
    shape: HookShape,
    /// Locals declared so far (Java name → Rust name).
    locals: BTreeMap<String, String>,
    /// Locals assigned after their declaration, which need `let mut`.
    reassigned: BTreeSet<String>,
    /// Each converted `let`: its Rust name and the Java it came from, checked once the body is done.
    lets: Vec<(String, String)>,
    /// Locals that code which stays Java changes: what they hold, only that code knows, so they stay Java too.
    lost: BTreeSet<String>,
    /// A command's arguments: Java name → the Rust value bound for it.
    args: BTreeMap<String, String>,
    /// The listener's body block, for knowing when a statement is the last thing it does.
    body: Option<usize>,
    /// Statements already written as part of the one before (`return;` after `setCanceled`).
    skip: BTreeSet<usize>,
    /// The labelled blocks being written, which a `return` in them leaves.
    leaves: Vec<Leave>,
    /// Writing for Sunrise, whose HUD layers are NeoForge's own (armour, food and air apart).
    sunrise: bool,
    /// The hook can only read the game: no clicks are taken there, and nothing is said.
    read_only: bool,
    /// Statements seen, and converted.
    pub seen: usize,
    pub done: usize,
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
    let name = snake(name);
    // `invocation`: where a command's code finds its arguments.
    if name == "invocation" || TAKEN.contains(&name.as_str()) { name + "_" } else { name }
}

/// A value that only has to be read, and does nothing else: `1`, `count`, `Command.SINGLE_SUCCESS`, `!found`.
fn is_plain(e: Node) -> bool {
    let mut nodes = Vec::new();
    super::walk(e, &mut nodes);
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

fn named<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    let mut c = node.walk();
    node.named_children(&mut c).filter(|n| n.kind() != "line_comment" && n.kind() != "block_comment").collect()
}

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

/// How many levels of Java are nested in `node`, itself included, counted up to `most`. A loop, so
/// that it can't overflow the stack itself.
pub(super) fn height(node: Node, most: usize) -> usize {
    let mut found = 0;
    let mut stack = vec![(node, 1)];
    while let Some((n, level)) = stack.pop() {
        found = found.max(level);
        if found >= most {
            break;
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c).map(|child| (child, level + 1)));
    }
    found
}

/// Whether a Java string literal is the same in Rust: no text block, and only escapes that both have.
fn is_same(literal: &str) -> bool {
    let mut chars = literal.chars();
    let mut escapes = std::iter::from_fn(|| chars.find(|c| *c == '\\').and_then(|_| chars.next()));
    !literal.starts_with("\"\"\"") && escapes.all(|c| matches!(c, 'n' | 't' | 'r' | '\\' | '"' | '\''))
}

/// `x`, what a call gives, beside an operator: `Objects.equals(a, b)` is a comparison in Rust.
fn compared(call: Node, x: String) -> String {
    if call.kind() == "method_invocation" && x.contains(" == ") { format!("({x})") } else { x }
}

impl<'a> Translator<'a> {
    pub fn new(
        src: &'a str,
        roles: BTreeMap<String, Role>,
        keys: &'a BTreeMap<String, String>,
        key_id: &'a dyn Fn(&str) -> String,
        shape: HookShape,
    ) -> Self {
        Self {
            src,
            roles,
            keys,
            key_id,
            shape,
            locals: BTreeMap::new(),
            reassigned: BTreeSet::new(),
            lets: Vec::new(),
            lost: BTreeSet::new(),
            args: BTreeMap::new(),
            body: None,
            skip: BTreeSet::new(),
            leaves: Vec::new(),
            sunrise: false,
            read_only: Target::Horizon.hooks().iter().any(|(hook, sig)| hook == shape.hook && sig.contains("host: &dyn ")),
            seen: 0,
            done: 0,
        }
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
        text(node, self.src)
    }

    /// The listener's body: a block, or a lambda's single expression.
    pub fn body(&mut self, body: Node) -> Vec<String> {
        self.reassigned = self.changed_in(body);
        // A parameter that is given another value isn't what the hook has any longer.
        for name in &self.reassigned {
            self.roles.entry(name.clone()).and_modify(|role| *role = Role::Other);
        }
        self.body = Some(body.id());
        if body.kind() == "block" {
            let lines = self.code(body);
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
            match if self.shape.allow { self.allowed(body, 0) } else { self.statement_expr(body).map(|s| vec![s]) } {
                Some(lines) => {
                    self.done += 1;
                    lines
                }
                None => self.keep_java(body, 0),
            }
        }
    }

    /// The statements of the body. Again when some of them stayed Java and change a variable: what was
    /// written before that was known took it for the value it had.
    fn code(&mut self, body: Node) -> Vec<String> {
        let roles = self.roles.clone();
        loop {
            let lost = self.lost.len();
            let mut lines = Vec::new();
            for s in named(body) {
                if height(s, MAX_HEIGHT + 1) > MAX_HEIGHT {
                    self.seen += 1;
                    lines.extend(self.keep_java(s, 0));
                } else {
                    lines.extend(self.statement(s, 0));
                }
            }
            if self.lost.len() == lost {
                // Where only more Java follows, there is nothing to say.
                let needed: Vec<bool> =
                    (0..lines.len()).map(|i| lines[i].trim() != ONLY_THEN || code_follows(&lines, i)).collect();
                let mut needed = needed.into_iter();
                lines.retain(|_| needed.next().unwrap_or(true));
                return lines;
            }
            self.roles = roles.clone();
            self.locals.clear();
            self.lets.clear();
            self.skip.clear();
            (self.seen, self.done) = (0, 0);
        }
    }

    /// The variables that `node` assigns after their declaration.
    fn changed_in(&self, node: Node) -> BTreeSet<String> {
        let mut changed = BTreeSet::new();
        let mut stack = vec![node];
        while let Some(n) = stack.pop() {
            match n.kind() {
                "assignment_expression" => {
                    if let Some(l) = n.child_by_field_name("left").filter(|l| l.kind() == "identifier") {
                        changed.insert(self.t(l).to_string());
                    }
                }
                "update_expression" => {
                    if let Some(l) = named(n).into_iter().find(|c| c.kind() == "identifier") {
                        changed.insert(self.t(l).to_string());
                    }
                }
                _ => {}
            }
            let mut c = n.walk();
            stack.extend(n.children(&mut c));
        }
        changed
    }

    /// A converted variable that no converted line uses goes back to Java (it would only be an
    /// unused variable), and one no converted line changes loses its `mut`.
    fn tidy_lets(&mut self, mut lines: Vec<String>) -> Vec<String> {
        // Later variables first, and again until nothing changes: a variable used only by one
        // that goes back to Java goes back too.
        let mut lets = std::mem::take(&mut self.lets);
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

    fn tidy_once(&mut self, mut lines: Vec<String>, lets: &[(String, String)]) -> Vec<String> {
        let code = |lines: &[String], skip: usize| -> Vec<String> {
            lines
                .iter()
                .enumerate()
                .filter(|(i, l)| *i != skip && !l.trim_start().starts_with("//"))
                .map(|(_, l)| l.clone())
                .collect()
        };
        let word = |line: &str, name: &str| {
            line.match_indices(name).any(|(i, _)| {
                let before = line[..i].chars().next_back();
                let after = line[i + name.len()..].chars().next();
                let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
                edge(before) && edge(after)
            })
        };
        for (name, java) in lets {
            let (name, java) = (name.clone(), java.clone());
            let Some(at) = lines.iter().position(|l| {
                let t = l.trim_start();
                t.starts_with(&format!("let {name} = ")) || t.starts_with(&format!("let mut {name} = "))
            }) else {
                continue;
            };
            let rest = code(&lines, at);
            let pad: String = lines[at].chars().take_while(|c| *c == ' ').collect();
            if !rest.iter().any(|l| word(l, &name)) {
                let back: Vec<String> =
                    java.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| format!("{pad}// TODO (Java): {l}")).collect();
                lines.splice(at..=at, back);
                self.done -= 1;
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
    fn keep_java(&mut self, node: Node, depth: usize) -> Vec<String> {
        let changed = self.changed_in(node);
        self.lost.extend(changed.into_iter().filter(|name| self.locals.contains_key(name)));
        let pad = "    ".repeat(depth);
        let java = self.t(node).lines().map(str::trim).filter(|l| !l.is_empty());
        let mut lines: Vec<String> = java.map(|l| format!("{pad}// TODO (Java): {l}")).collect();
        // `if (!config.enabled) return;`: without it, what follows always runs.
        if node.kind() != "return_statement" && can_leave(node) {
            lines.push(format!("{pad}{ONLY_THEN}"));
        }
        lines
    }

    /// What a listener that allows gives back, as the hook's answer.
    fn allowed(&mut self, value: Node, depth: usize) -> Option<Vec<String>> {
        let allows = self.expr(value)?;
        let lines = match allows.as_str() {
            "true" => vec!["return Flow::Continue;".to_string()],
            "false" => vec!["return Flow::Cancel;".to_string()],
            _ => vec![
                format!("if {allows} {{"),
                "    return Flow::Continue;".to_string(),
                "}".to_string(),
                "return Flow::Cancel;".to_string(),
            ],
        };
        Some(lines.into_iter().map(|l| format!("{}{l}", "    ".repeat(depth))).collect())
    }

    /// The statements of a block. What is declared in it means nothing after it.
    fn block(&mut self, block: Node, depth: usize) -> Vec<String> {
        let (roles, locals) = (self.roles.clone(), self.locals.clone());
        let mut out = Vec::new();
        for s in named(block) {
            out.extend(self.statement(s, depth));
        }
        (self.roles, self.locals) = (roles, locals);
        out
    }

    /// A statement or a block in a statement's place.
    fn nested(&mut self, node: Node, depth: usize) -> Vec<String> {
        if node.kind() == "block" { self.block(node, depth) } else { self.statement(node, depth) }
    }

    fn statement(&mut self, s: Node, depth: usize) -> Vec<String> {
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
                let mut out = vec![format!("{pad}if {cond} {{")];
                if let Some(then) = s.child_by_field_name("consequence") {
                    out.extend(self.nested(then, depth + 1));
                }
                if let Some(other) = s.child_by_field_name("alternative") {
                    if other.kind() == "if_statement" {
                        let mut rest = self.statement(other, depth);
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
                // The name means this one from here on.
                for name in named(s).into_iter().filter_map(|d| d.child_by_field_name("name")) {
                    self.forget(self.t(name));
                }
                self.keep_java(s, depth)
            }
            "expression_statement" => {
                self.seen += 1;
                let Some(e) = named(s).into_iter().next() else { return Vec::new() };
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
                    let leave = if ends { None } else { self.leaves.pop() };
                    let label = leave.filter(|l| l.used).map_or(String::new(), |l| format!("'{}: ", l.label));
                    let mut out = vec![format!("{pad}{label}{{")];
                    out.extend(code);
                    out.push(format!("{pad}}}"));
                    return out;
                }
                match self.statement_expr(e) {
                    Some(line) => {
                        self.done += 1;
                        vec![format!("{pad}{line}")]
                    }
                    None => self.keep_java(s, depth),
                }
            }
            "line_comment" | "block_comment" => Vec::new(),
            _ => {
                self.seen += 1;
                self.keep_java(s, depth)
            }
        }
    }

    /// A `return` in `client.execute(...)`, which leaves only that, or in a command, whose code gives back a
    /// result: it ran.
    fn leave(&mut self, s: Node, value: Option<Node>, depth: usize) -> Vec<String> {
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
            Some(v) => self.statement_expr(v).map(|line| vec![format!("{pad}{line}")]),
        };
        self.done += usize::from(lines.is_some());
        let mut lines = lines.unwrap_or_else(|| self.keep_java(s, depth));
        if let Some(l) = self.leaves.last_mut() {
            l.used |= leaving.is_some();
        }
        lines.extend(leaving);
        lines
    }

    /// Starts code that is written in place, in a block with a label of its own.
    fn enter(&mut self, name: &str, body: Node) {
        let taken = |label: &String| self.leaves.iter().any(|l| l.label == *label);
        let mut labels = std::iter::once(name.to_string()).chain((2..).map(|n| format!("{name}{n}")));
        let label = labels.find(|l| !taken(l)).unwrap_or_default();
        self.leaves.push(Leave { label, used: false, body: body.id() });
    }

    fn forget(&mut self, name: &str) {
        self.roles.remove(name);
        self.locals.remove(name);
    }

    /// `int count = 0;`: a `let` for each variable, or none for one that something else stands for.
    fn declaration(&mut self, s: Node, depth: usize) -> Option<Vec<String>> {
        let pad = "    ".repeat(depth);
        let mut out = Vec::new();
        for d in named(s).into_iter().filter(|d| d.kind() == "variable_declarator") {
            let (java, value) = (self.t(d.child_by_field_name("name")?), d.child_by_field_name("value")?);
            if self.lost.contains(java) {
                return None;
            }
            let changes = self.reassigned.contains(java);
            // `Minecraft client = Minecraft.getInstance();`: the host stands for it. And
            // `GuiGraphics g = event.getGuiGraphics();`: `event.draw` stands for it.
            let role = if self.is_client(value) {
                Some(Role::Client)
            } else {
                self.role(value).filter(|r| !matches!(r, Role::Other | Role::Event))
            };
            if let Some(role) = role.filter(|_| !changes) {
                self.forget(java);
                self.roles.insert(java.to_string(), role);
                continue;
            }
            let value = self.expr(value)?;
            let rust = variable(java);
            // `int count = getInteger(context, "count")`: already bound by that name.
            if value != rust || changes {
                out.push(format!("{pad}let {}{rust} = {value};", if changes { "mut " } else { "" }));
                self.lets.push((rust.clone(), self.t(s).to_string()));
            }
            self.forget(java);
            self.locals.insert(java.to_string(), rust);
        }
        Some(out)
    }

    /// An expression used as a statement: calls whose result Horizon gives as a `Result` are
    /// written `let _ = ...;`.
    fn statement_expr(&mut self, e: Node) -> Option<String> {
        match e.kind() {
            "method_invocation" => {
                let (rust, result) = self.call(e)?;
                Some(if result { format!("let _ = {rust};") } else { format!("{rust};") })
            }
            "assignment_expression" => {
                let left = e.child_by_field_name("left")?;
                let name = self.locals.get(self.t(left))?.clone();
                let op = e.child_by_field_name("operator").map(|o| self.t(o))?;
                if !matches!(op, "=" | "+=" | "-=" | "*=" | "/=") {
                    return None;
                }
                let right = self.expr(e.child_by_field_name("right")?)?;
                Some(format!("{name} {op} {right};"))
            }
            "update_expression" => {
                let t = self.t(e);
                let var = named(e).into_iter().find(|c| c.kind() == "identifier")?;
                let name = self.locals.get(self.t(var))?.clone();
                if t.contains("++") {
                    Some(format!("{name} += 1;"))
                } else if t.contains("--") {
                    Some(format!("{name} -= 1;"))
                } else {
                    None
                }
            }
            _ => None,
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
    fn condition(&mut self, c: Node) -> Option<String> {
        let inner = if c.kind() == "parenthesized_expression" { named(c).into_iter().next()? } else { c };
        self.expr(inner)
    }

    /// `client.player`, `MinecraftClient.getInstance().player`: the local player.
    fn is_player(&self, e: Node) -> bool {
        if e.kind() != "field_access" {
            return false;
        }
        let field = e.child_by_field_name("field").map(|f| self.t(f));
        field == Some("player") && e.child_by_field_name("object").is_some_and(|o| self.is_client(o))
    }

    /// The client: a listener parameter in that role, or `Minecraft.getInstance()`.
    fn is_client(&self, e: Node) -> bool {
        match e.kind() {
            "identifier" => self.roles.get(self.t(e)) == Some(&Role::Client),
            "method_invocation" => {
                let name = e.child_by_field_name("name").map(|n| self.t(n));
                let object = e.child_by_field_name("object").map(|o| self.t(o));
                name == Some("getInstance") && matches!(object, Some("Minecraft" | "MinecraftClient"))
            }
            _ => false,
        }
    }

    fn role(&self, e: Node) -> Option<Role> {
        match e.kind() {
            "identifier" => self.roles.get(self.t(e)).copied(),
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

    /// `event.setCanceled(true)` on the listener's NeoForge event.
    fn is_cancel(&self, e: Node) -> bool {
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
                    if Some(p.id()) == self.body {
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

    fn args(&mut self, call: Node) -> Option<Vec<String>> {
        let args = call.child_by_field_name("arguments")?;
        named(args).into_iter().map(|a| self.expr(a)).collect()
    }

    fn arg_nodes<'t>(&self, call: Node<'t>) -> Vec<Node<'t>> {
        call.child_by_field_name("arguments").map(named).unwrap_or_default()
    }

    /// A key mapping variable: `OPEN_CONFIG`, `Keys.OPEN_CONFIG`, `this.zoomKey`, or NeoForge's
    /// `Lazy<KeyMapping>` read with `OPEN_CONFIG.get()`.
    fn key_var(&self, e: Node) -> Option<String> {
        let name = match e.kind() {
            "identifier" => self.t(e),
            "field_access" => self.t(e.child_by_field_name("field")?),
            "method_invocation" if self.t(e.child_by_field_name("name")?) == "get" && self.arg_nodes(e).is_empty() => {
                return self.key_var(e.child_by_field_name("object")?);
            }
            _ => return None,
        };
        self.keys.get(name).map(|lang| (self.key_id)(lang))
    }

    /// A method call: its Rust, and whether that returns a `Result` to be let go.
    fn call(&mut self, e: Node) -> Option<(String, bool)> {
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

        // Key mappings: `KEY.consumeClick()` / Yarn's `KEY.wasPressed()`, `isDown()` / `isPressed()`.
        if let Some(id) = object.and_then(|o| self.key_var(o)) {
            return match (name, args.len()) {
                ("consumeClick" | "wasPressed", 0) if !self.read_only => Some((format!("host.consume_click(ID, {id:?})"), false)),
                ("isDown" | "isPressed", 0) => Some((format!("host.is_down(ID, {id:?})"), false)),
                _ => None,
            };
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
            if self.t(*overlay) != "false" || self.read_only {
                return None;
            }
            let text = self.expr(*text)?;
            return Some((format!("host.chat_line({text})"), true));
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
            let s = self.expr(*s)?;
            return Some(match name {
                "sendChatMessage" | "sendChat" => (format!("host.send_chat(&{s})"), true),
                _ => (format!("host.send_chat(&format!(\"/{{}}\", {s}))"), true),
            });
        }

        // `text.withStyle(ChatFormatting.RED)` (Mojang) / `text.formatted(Formatting.RED)` (Yarn).
        if matches!(name, "withStyle" | "formatted") {
            let [format] = args.as_slice() else { return None };
            let field = self.t(*format).rsplit('.').next()?;
            let setting = match field {
                "BOLD" => "t.style.bold = Some(true)".to_string(),
                "ITALIC" => "t.style.italic = Some(true)".to_string(),
                "UNDERLINE" => "t.style.underlined = Some(true)".to_string(),
                "STRIKETHROUGH" => "t.style.strikethrough = Some(true)".to_string(),
                "OBFUSCATED" => "t.style.obfuscated = Some(true)".to_string(),
                "BLACK" | "DARK_BLUE" | "DARK_GREEN" | "DARK_AQUA" | "DARK_RED" | "DARK_PURPLE" | "GOLD" | "GRAY"
                | "DARK_GRAY" | "BLUE" | "GREEN" | "AQUA" | "RED" | "LIGHT_PURPLE" | "YELLOW" | "WHITE" => {
                    format!("t.style.color = Some({:?}.into())", field.to_ascii_lowercase())
                }
                _ => return None,
            };
            let text = self.expr(object?)?;
            // It keeps the style the text has: `with_style` would take that away.
            let styled = text.strip_suffix("; t }").filter(|t| t.starts_with("{ let mut t = "));
            let start = styled.map_or(format!("{{ let mut t = {text}"), str::to_string);
            return Some((format!("{start}; {setting}; t }}"), false));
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
            return Some((format!("{} == {}", self.expr(*a)?, self.expr(*b)?), false));
        }

        // The HUD: `context.fill(x1, y1, x2, y2, color)` and `drawString` / `text` / Yarn's
        // `drawText` / `drawTextWithShadow` with a string literal.
        if object.and_then(|o| self.role(o)) == Some(Role::Draw) {
            return self.draw_call(name, &args);
        }
        None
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

    fn draw_call(&mut self, name: &str, args: &[Node]) -> Option<(String, bool)> {
        let num = |t: &mut Self, n: Node| t.expr(n).map(|x| format!("({x}) as f32"));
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
    fn color(&mut self, n: Node) -> Option<String> {
        let t = self.t(n);
        if n.kind() == "hex_integer_literal" {
            return Some(t.trim_end_matches(['L', 'l']).to_string());
        }
        self.expr(n).map(|x| format!("({x}) as u32"))
    }

    fn expr(&mut self, e: Node) -> Option<String> {
        let t = self.t(e);
        match e.kind() {
            "string_literal" => is_same(t).then(|| t.to_string()),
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
            "identifier" => match self.roles.get(t) {
                Some(Role::Message) => Some("event.message".into()),
                Some(Role::Overlay) => Some("event.overlay".into()),
                Some(_) => None,
                None => self.locals.get(t).cloned(),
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
            "method_invocation" => match self.role(e) {
                // `event.getMessage()`, `event.isOverlay()` on a NeoForge chat event.
                Some(Role::Message) => Some("event.message".into()),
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

    fn binary(&mut self, e: Node) -> Option<String> {
        let op = self.t(e.child_by_field_name("operator")?);
        let (l, r) = (e.child_by_field_name("left")?, e.child_by_field_name("right")?);
        // `client.player == null` / `!= null`.
        if matches!(op, "==" | "!=") && (self.t(r) == "null" || self.t(l) == "null") {
            let other = if self.t(r) == "null" { l } else { r };
            if self.is_player(other) {
                let test = if op == "==" { "is_none" } else { "is_some" };
                return Some(format!("host.local_player().{test}()"));
            }
            // No screen open: playing.
            if self.is_screen(other) {
                return Some(if op == "==" { "host.playing()" } else { "!host.playing()" }.to_string());
            }
            // A key mapping is never null on Horizon: it is registered.
            if self.key_var(other).is_some() {
                return Some((op == "!=").to_string());
            }
            return None;
        }
        // String joining: `"FPS: " + fps`.
        if op == "+" && (l.kind() == "string_literal" || r.kind() == "string_literal") {
            let parts = [self.expr(l)?, self.expr(r)?];
            return Some(format!("format!(\"{{}}{{}}\", {}, {})", parts[0], parts[1]));
        }
        if !matches!(op, "+" | "-" | "*" | "/" | "%" | "<" | ">" | "<=" | ">=" | "==" | "!=" | "&&" | "||") {
            return None;
        }
        // `KEY != null && KEY.consumeClick()`: the always-true half goes.
        if op == "&&" {
            let (a, b) = (self.expr(l)?, self.expr(r)?);
            return Some(match (a.as_str(), b.as_str()) {
                ("true", _) => b,
                (_, "true") => a,
                _ => format!("{a} && {b}"),
            });
        }
        let (a, b) = (self.expr(l)?, self.expr(r)?);
        Some(format!("{} {op} {}", compared(l, a), compared(r, b)))
    }
}
