//! Client commands: Fabric's Brigadier trees (`ClientCommands.literal("a").then(...).executes(...)`)
//! become Horizon usages (`Command::new("a b <n:integer>")`, pushed in `register_client_commands`)
//! and the code of each `executes`, run in the `command` hook when the typed command matches.
//!
//! Only trees built in the registration listener itself are followed; a usage whose argument
//! type has no rule is left out, and its code stays Java.

use super::java::{Translator, snake, variable};
use super::{HookShape, LEFT_OUT, Role, code_size, listener_body, text};
use std::collections::BTreeMap;
use tree_sitter::Node;

/// The most words and arguments of a command written: each line of its code is indented by their number.
const MAX_PARTS: usize = 64;

/// One word of a usage: a literal, or an argument with its Horizon kind.
#[derive(Clone, Debug)]
enum Part {
    Word(String),
    /// `only` is the argument type, when it takes only some values: `IntegerArgumentType.integer(1, 10)`.
    Arg {
        name: String,
        kind: &'static str,
        only: Option<String>,
    },
}

/// The order Brigadier tries commands in. At each place a word that matches wins; otherwise the arguments
/// are tried as they were registered, whatever their types: `CommandNode.getRelevantNodes` returns the
/// values of a `LinkedHashMap`. The first command that fits all of the line runs.
#[derive(Default)]
struct Tried {
    /// Each word or argument, by the one before it (0 at the start) and its name, numbered as registered.
    /// Registering a name again at the same place adds to the first one, as `CommandNode.addChild` does.
    nodes: BTreeMap<(usize, String), usize>,
}

impl Tried {
    /// Where a command comes: commands sorted by this are in the order they are tried in.
    fn order(&mut self, parts: &[Part]) -> Vec<usize> {
        let mut at = 0;
        let mut order = Vec::with_capacity(parts.len());
        for part in parts {
            let (Part::Word(name) | Part::Arg { name, .. }) = part;
            let next = self.nodes.len() + 1;
            at = *self.nodes.entry((at, name.clone())).or_insert(next);
            order.push(if matches!(part, Part::Word(_)) { 0 } else { at });
        }
        order
    }
}

/// A Brigadier argument type (`IntegerArgumentType.integer()`) as a Horizon argument kind.
fn kind(arg_type: &str) -> Option<&'static str> {
    let call = arg_type.rsplit('.').next()?.split('(').next()?;
    Some(match call {
        "integer" | "longArg" => "integer",
        "word" | "string" => "word",
        "greedyString" => "text",
        "bool" => "boolean",
        "doubleArg" | "floatArg" => "number",
        _ => return None,
    })
}

/// The Rust a typed word becomes, by kind: `None` for kinds kept as `&str`.
fn parse(kind: &str) -> Option<&'static str> {
    match kind {
        "integer" => Some("i64"),
        "boolean" => Some("bool"),
        "number" => Some("f64"),
        _ => None,
    }
}

fn named<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    let mut c = node.walk();
    node.named_children(&mut c).collect()
}

/// The `literal(...)` or `argument(...)` a builder chain starts from. The conditions in the chain
/// (`.requires(...)`) go to `asked`.
fn base<'t>(mut node: Node<'t>, src: &'t str, asked: &mut Vec<&'t str>) -> Option<Node<'t>> {
    loop {
        if node.kind() != "method_invocation" {
            return None;
        }
        let name = text(node.child_by_field_name("name")?, src);
        if matches!(name, "literal" | "argument") {
            return Some(node);
        }
        asked.extend(condition(node, src));
        node = node.child_by_field_name("object")?;
    }
}

/// `.requires(source -> ...)`, which a command only runs with.
fn condition<'t>(call: Node, src: &'t str) -> Option<&'t str> {
    let requires = text(call.child_by_field_name("name")?, src) == "requires";
    call.child_by_field_name("arguments").filter(|_| requires).map(|a| text(a, src))
}

fn part(base: Node, src: &str) -> Option<Part> {
    let name = text(base.child_by_field_name("name")?, src);
    let args = named(base.child_by_field_name("arguments")?);
    let word = args.first().filter(|a| a.kind() == "string_literal").map(|a| text(*a, src).trim_matches('"').to_string())?;
    if name == "literal" {
        let ok = !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        return ok.then_some(Part::Word(word));
    }
    let ty = *args.get(1)?;
    let limited = ty.child_by_field_name("arguments").is_some_and(|a| !named(a).is_empty());
    let only = limited.then(|| text(ty, src).split_whitespace().collect::<Vec<_>>().join(" "));
    Some(Part::Arg { name: word, kind: kind(text(ty, src))?, only })
}

/// The usage an `executes(...)` call runs for: its words and arguments from the root down, and the
/// conditions on them. None when the tree isn't built straight into `dispatcher.register(...)`, or a part
/// has no rule.
fn usage<'t>(executes: Node<'t>, src: &'t str) -> Option<(Vec<Part>, Vec<&'t str>)> {
    let mut asked = Vec::new();
    let mut parts = vec![part(base(executes.child_by_field_name("object")?, src, &mut asked)?, src)?];
    let mut node = executes;
    loop {
        let parent = node.parent()?;
        match parent.kind() {
            // `.executes(...).then(...)`: still the same builder.
            "method_invocation" if parent.child_by_field_name("object").is_some_and(|o| o.id() == node.id()) => {
                asked.extend(condition(parent, src));
                node = parent;
            }
            "argument_list" => {
                let call = parent.parent()?;
                match text(call.child_by_field_name("name")?, src) {
                    "then" => {
                        parts.push(part(base(call.child_by_field_name("object")?, src, &mut asked)?, src)?);
                        node = call;
                    }
                    "register" => break,
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
    parts.reverse();
    // A text argument takes the rest of the line: only last, and only alone.
    let texts = parts.iter().filter(|p| matches!(p, Part::Arg { kind: "text", .. })).count();
    if texts > 1 || (texts == 1 && !matches!(parts.last(), Some(Part::Arg { kind: "text", .. }))) {
        return None;
    }
    Some((parts, asked))
}

fn usage_text(parts: &[Part]) -> String {
    parts
        .iter()
        .map(|p| match p {
            Part::Word(w) => w.clone(),
            Part::Arg { name, kind, .. } => format!("<{}:{kind}>", snake(name)),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A command the Sunrise way: the usage and its code together,
/// `Command::new("a <n:integer>").executes_client(|host, invocation| { ... })`, with each argument
/// read from the invocation and given the type the code has on Horizon.
fn sunrise(line: &str, parts: &[Part], code: &[String], bound: &dyn Fn(&str) -> String) -> Vec<String> {
    let mut body = Vec::new();
    for p in parts {
        let Part::Arg { name, kind, .. } = p else { continue };
        let v = bound(name);
        if v.starts_with('_') {
            continue;
        }
        let (variant, then) = match *kind {
            "integer" => ("Integer", format!("let {v} = i64::from(*{v});")),
            "number" => ("Number", format!("let {v} = *{v};")),
            "boolean" => ("Boolean", format!("let {v} = *{v};")),
            _ => ("String", format!("let {v} = {v}.as_str();")),
        };
        body.push(format!(
            "let Some(CommandArgumentValue::{variant}({v})) = invocation.argument({:?}) else {{ return None }};",
            snake(name)
        ));
        body.push(then);
    }
    let n = code.len();
    for (i, l) in code.iter().enumerate() {
        let l = l.replace("return Flow::Cancel;", "return Some(1);").replace("return Flow::Continue;", "return Some(1);");
        body.push(if i + 1 == n && l == "return Some(1);" { "Some(1)".to_string() } else { l });
    }
    if !body.last().is_some_and(|l| l == "Some(1)" || l.starts_with("return")) {
        body.push("Some(1)".into());
    }
    let real = |word: &str| body.iter().filter(|l| !l.trim_start().starts_with("//")).any(|l| l.contains(word));
    let host = if real("host.") || real("(host") { "host" } else { "_host" };
    let invocation = if real("invocation.") { "invocation" } else { "_invocation" };
    let mut out = vec![format!("event.commands.push(Command::new({line:?}).executes_client(|{host}, {invocation}| {{")];
    out.extend(body.into_iter().map(|l| format!("    {l}")));
    out.push("}));".into());
    out
}

pub struct Commands {
    /// `register_client_commands` lines.
    pub register: Vec<String>,
    /// `command` hook lines.
    pub run: Vec<String>,
    /// `register_client_commands` lines for Sunrise, where each command carries its code.
    pub sunrise: Vec<String>,
    pub seen: usize,
    pub done: usize,
}

/// The commands a `ClientCommandRegistrationCallback` listener registers. `room` is how much more code
/// may be written, in bytes.
pub fn commands<'t>(
    body: Node<'t>,
    root: Node<'t>,
    src: &'t str,
    keys: &BTreeMap<String, String>,
    key_id: &dyn Fn(&str) -> String,
    room: &mut usize,
) -> Commands {
    let mut out = Commands { register: Vec::new(), run: Vec::new(), sunrise: Vec::new(), seen: 0, done: 0 };
    let mut tried = Tried::default();
    let mut ordered: Vec<(Vec<usize>, Vec<String>)> = Vec::new();
    let mut stack = vec![body];
    let mut found = Vec::new();
    while let Some(n) = stack.pop() {
        if n.kind() == "method_invocation" && n.child_by_field_name("name").map(|x| text(x, src)) == Some("executes") {
            found.push(n);
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
    found.sort_by_key(|n| n.start_byte());
    for executes in found {
        out.seen += 1;
        let Some((parts, asked)) = usage(executes, src) else { continue };
        if *room == 0 || parts.len() > MAX_PARTS {
            out.run.push(LEFT_OUT.into());
            out.sunrise.push(LEFT_OUT.into());
            continue;
        }
        let order = tried.order(&parts);
        let Some(listener) = executes.child_by_field_name("arguments").and_then(|a| named(a).into_iter().next()) else {
            continue;
        };
        let Some((params, code)) = listener_body(listener, root, src) else { continue };
        out.done += 1;
        let line = usage_text(&parts);
        out.register.push(format!("event.commands.push(Command::new({line:?}));"));
        *room = room.saturating_sub(line.len());

        // The code, with its arguments as Rust values bound below.
        let args: BTreeMap<String, String> = parts
            .iter()
            .filter_map(|p| match p {
                Part::Arg { name, .. } => Some((name.clone(), variable(name))),
                Part::Word(_) => None,
            })
            .collect();
        let shape =
            HookShape { hook: "command", params: &[Role::Command], flow: true, allow: false, getters: &[], cancel: false };
        let roles = params.iter().map(|p| (p.clone(), Role::Command)).collect();
        let mut t = Translator::new(src, roles, keys, key_id, shape).with_args(args);
        let only_if = asked.iter().map(|c| c.split_whitespace().collect::<Vec<_>>().join(" "));
        let mut code_lines: Vec<String> = only_if.map(|c| format!("// TODO (Java): only if .requires{c}")).collect();
        let limits =
            parts.iter().filter_map(|p| if let Part::Arg { name, only: Some(only), .. } = p { Some((name, only)) } else { None });
        let limits: Vec<String> =
            limits.map(|(name, only)| format!("// TODO (Java): only for a {name} that is {only}")).collect();
        let conditions = asked.len() + limits.len();
        code_lines.extend(limits);
        code_lines.extend(t.body(code));
        *room = room.saturating_sub(code_size(&code_lines) + code_lines.len() * parts.len() * 4);
        out.seen += t.seen + conditions;
        out.done += t.done;
        if !code_lines.last().is_some_and(|l| l.starts_with("return")) {
            code_lines.push("return Flow::Cancel;".into());
        }
        // An argument the converted code doesn't read (its code stayed Java) is bound as `_name`.
        let used = |v: &str| {
            code_lines.iter().filter(|l| !l.trim_start().starts_with("//")).any(|l| {
                l.match_indices(v).any(|(i, _)| {
                    let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
                    edge(l[..i].chars().next_back()) && edge(l[i + v.len()..].chars().next())
                })
            })
        };
        let bound = |name: &str| {
            let v = variable(name);
            if used(&v) { v } else { format!("_{v}") }
        };

        let sunrise_lines = sunrise(&line, &parts, &code_lines, &bound);

        let from = out.run.len();
        // `if let ["a", "b", n] = <words>[..] { if let Ok(n) = n.parse::<i64>() { ... } }`
        out.run.push(format!("// /{line}"));
        let mut depth = 0;
        let mut open = |line: String, run: &mut Vec<String>| {
            run.push(format!("{}{line}", "    ".repeat(depth)));
            depth += 1;
        };
        let text_arg = match parts.last() {
            Some(Part::Arg { name, kind: "text", .. }) => Some(bound(name)),
            _ => None,
        };
        let words: Vec<String> = parts
            .iter()
            .filter(|p| !matches!(p, Part::Arg { kind: "text", .. }))
            .map(|p| match p {
                Part::Word(w) => format!("{w:?}"),
                Part::Arg { name, kind, .. } => {
                    // A value parsed below keeps its plain name until then.
                    if parse(kind).is_some() { variable(name) } else { bound(name) }
                }
            })
            .collect();
        match &text_arg {
            // Words, then the rest of the line.
            Some(rest) => {
                let prefix =
                    parts.iter().filter_map(|p| if let Part::Word(w) = p { Some(w.as_str()) } else { None }).collect::<Vec<_>>();
                if prefix.len() + 1 != parts.len() {
                    // Arguments before the text: not matched by a prefix. Keep it Java.
                    out.done -= 1 + t.done;
                    out.run.push(format!("// TODO (Java): the command /{line}"));
                    out.register.pop();
                    continue;
                }
                open(format!("if let Some({rest}) = event.command.strip_prefix(\"{} \") {{", prefix.join(" ")), &mut out.run);
            }
            None => open(
                format!("if let [{}] = event.command.split_whitespace().collect::<Vec<_>>()[..] {{", words.join(", ")),
                &mut out.run,
            ),
        }
        out.sunrise.extend(sunrise_lines);
        for p in &parts {
            if let Part::Arg { name, kind, .. } = p
                && let Some(ty) = parse(kind)
            {
                let v = variable(name);
                let b = bound(name);
                open(format!("if let Ok({b}) = {v}.parse::<{ty}>() {{"), &mut out.run);
            }
        }
        for l in code_lines {
            out.run.push(format!("{}{l}", "    ".repeat(depth)));
        }
        while depth > 0 {
            depth -= 1;
            out.run.push(format!("{}}}", "    ".repeat(depth)));
        }
        ordered.push((order, out.run.split_off(from)));
    }
    // The first that fits what was typed runs. The sort is stable: commands Brigadier has no order for stay as registered.
    ordered.sort_by(|a, b| a.0.cmp(&b.0));
    let rest = std::mem::take(&mut out.run);
    out.run = ordered.into_iter().flat_map(|(_, lines)| lines).chain(rest).collect();
    out
}
