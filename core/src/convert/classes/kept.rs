//! The static fields of the mod's classes that are no constants: what the mod keeps while the game runs. In
//! Rust each is a function that gives a `Kept`. One is only written when all code that can change it is.

use super::writer::{Writer, nulls};
use super::{All, Array, Done, Field, Item, Res, Shape, Str, Ty, Written, all_nodes, children, field_method, no};
use crate::convert::Finder;
use crate::convert::own::{Own, simple};
use crate::convert::state;
use crate::convert::text;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

/// Where the mod's fields are used: the class and name, the file, and the name's node there. Without a class
/// where it isn't known whose field that is.
pub(super) struct Use<'t> {
    of: Option<state::Field<'t>>,
    name: &'t str,
    file: usize,
    node: Node<'t>,
    /// It is too many levels down to look at what is around it.
    deep: bool,
}

/// The most levels down.
const MAX_LEVELS: usize = 2 * super::MAX_HEIGHT;

pub(super) fn uses<'t>(own: &'t Own<'t>, nodes: &[Vec<Node<'t>>]) -> Vec<Use<'t>> {
    let names: BTreeSet<&str> = own.classes().iter().flat_map(|c| c.declared.keys().copied()).collect();
    let mut out = Vec::new();
    for (file, nodes) in nodes.iter().enumerate() {
        let (finder, src) = (Finder::new(own, file, nodes), own.files[file].text);
        // Where what is around a node ends.
        let mut ends: Vec<usize> = Vec::new();
        for &node in nodes {
            while ends.last().is_some_and(|end| node.start_byte() >= *end) {
                ends.pop();
            }
            ends.push(node.end_byte());
            let deep = ends.len() > MAX_LEVELS;
            let name = match node.kind() {
                "identifier" => Some(node),
                "field_access" => node.child_by_field_name("field"),
                _ => None,
            };
            let Some(name) = name.map(|n| text(n, src)).filter(|name| names.contains(name)) else { continue };
            if deep {
                out.push(Use { of: None, name, file, node, deep });
                continue;
            }
            // The `field` of `object.field`, a declaration's own name, and a method's.
            let part = |field: &str| node.parent().is_some_and(|p| p.child_by_field_name(field) == Some(node));
            if node.kind() == "identifier" && (part("field") || part("name")) {
                continue;
            }
            let variables = finder.variables(node);
            let of = own.field(finder.place(node), node, &variables);
            // A variable of the method.
            if of.is_none() && node.kind() == "identifier" && variables.contains(name) {
                continue;
            }
            out.push(Use { of, name, file, node, deep });
        }
    }
    out
}

/// Marks the fields that the code gives `null`, or asks whether they are.
pub(super) fn nullable(all: &mut All, uses: &[Use]) {
    let mut found: BTreeSet<state::Field> = BTreeSet::new();
    for of in uses {
        if let Some(field) = of.of
            && nulls(of.node, all.own.files[of.file].text)
        {
            found.insert(field);
        }
    }
    for class in 0..all.classes.len() {
        let src = all.src(class);
        // A field that no constructor sets starts as `null`.
        let body = all.own.classes()[class].node.child_by_field_name("body").map(children).unwrap_or_default();
        let later = body.iter().filter(|n| n.kind() == "enum_body_declarations").flat_map(|n| children(*n));
        let makers = body.iter().copied().chain(later).filter(|n| n.kind() == "constructor_declaration");
        let makers: Vec<Vec<Node>> = makers.map(all_nodes).collect();
        let sets = |nodes: &Vec<Node>, name: &str| {
            nodes.iter().any(|n| {
                let to = n.child_by_field_name("left").filter(|_| n.kind() == "assignment_expression");
                to.is_some_and(|to| text(to, src).trim_start_matches("this.") == name)
                    // `this(...)` sets it.
                    || n.child_by_field_name("constructor").is_some_and(|c| c.kind() == "this")
            })
        };
        let info = &mut all.classes[class];
        for field in info.fields.iter_mut().filter(|f| all.own.classes()[class].declared.contains_key(f.java)) {
            let set =
                field.value.is_some() || !field.of_class && !makers.is_empty() && makers.iter().all(|m| sets(m, field.java));
            field.nullable =
                !set || field.value.is_some_and(|v| v.kind() == "null_literal") || found.contains(&(class, field.java));
        }
    }
}

/// Whether a use of a list, or of anything if it isn't `shared`, can change it. A list that goes elsewhere
/// may be changed there.
fn may_change(of: &Use, shared: bool, src: &str) -> bool {
    let mut node = of.node;
    while let Some(up) = node.parent().filter(|p| p.kind() == "parenthesized_expression") {
        node = up;
    }
    let Some(up) = node.parent() else { return true };
    let is = |name: &str| up.child_by_field_name(name) == Some(node);
    match up.kind() {
        "assignment_expression" => is("left") || shared,
        "update_expression" => true,
        _ if !shared => false,
        "method_invocation" if is("object") => up.child_by_field_name("name").is_none_or(|n| !LOOK.contains(&text(n, src))),
        "field_access" => false,
        "array_access" if is("array") => up.parent().is_none_or(|p| match p.kind() {
            "assignment_expression" => p.child_by_field_name("left") == Some(up),
            "update_expression" | "array_access" => true,
            _ => false,
        }),
        "enhanced_for_statement" => false,
        "binary_expression" => false,
        _ => true,
    }
}

/// The methods of Java's lists that only look at them, and give nothing that changes them.
const LOOK: &[&str] =
    &["size", "isEmpty", "contains", "containsKey", "containsValue", "get", "getOrDefault", "indexOf", "length", "toString"];

/// Finds the methods that may change each static field that is no constant.
pub(super) fn changes<'t>(all: &mut All<'_, 't>, uses: &[Use<'t>], hooks: &dyn Fn(state::Field<'t>) -> bool) {
    let methods: BTreeMap<(usize, usize), usize> =
        all.methods.iter().enumerate().map(|(i, m)| ((all.own.classes()[m.class].place.file, m.node.id()), i)).collect();
    let around = |file: usize, node: Node| {
        let mut up = node.parent();
        while let Some(n) = up {
            if let Some(m) = methods.get(&(file, n.id())) {
                return Some(*m);
            }
            up = n.parent();
        }
        None
    };
    let mut by_name: BTreeMap<&str, Vec<&Use>> = BTreeMap::new();
    for of in uses {
        by_name.entry(of.name).or_default().push(of);
    }
    for class in 0..all.classes.len() {
        let of_class = &all.own.classes()[class];
        for i in 0..all.classes[class].fields.len() {
            let field = &all.classes[class].fields[i];
            let Ok(ty) = &field.ty else { continue };
            if !field.of_class {
                continue;
            }
            let shared = ty.is_shared() || *ty == Ty::Game(super::Game::Text);
            let (mut found, mut sites) = (Some(BTreeSet::new()), Vec::new());
            for of in by_name.get(field.java).into_iter().flatten() {
                let src = all.own.files[of.file].text;
                if of.deep {
                    found = None;
                    break;
                }
                let known = match of.of {
                    Some(other) if other != (class, field.java) => continue,
                    Some(_) => true,
                    None if of.node.kind() == "identifier" => {
                        // `import static demo.Main.count;`.
                        let (one, every) = (format!("{}.{};", of_class.written, field.java), format!("{}.*;", of_class.written));
                        if of.file != of_class.place.file && !src.contains(&one) && !src.contains(&every) {
                            continue;
                        }
                        false
                    }
                    None => {
                        let object = of.node.child_by_field_name("object").map_or("", |o| text(o, src));
                        if simple(object) != of_class.written && object != "this" {
                            continue;
                        }
                        false
                    }
                };
                // What is in a list of lists may be changed too.
                if !ty.has_shared() && !may_change(of, shared, src) {
                    continue;
                }
                sites.push((of.file, of.node));
                match around(of.file, of.node).filter(|_| known) {
                    Some(method) => drop(found.as_mut().map(|f| f.insert(method))),
                    None => found = None,
                }
                if found.is_none() {
                    break;
                }
            }
            let same = |f: &Field| f.of_class && f.java != field.java && super::variable(f.java) == super::variable(field.java);
            if hooks((class, field.java)) || all.classes[class].fields.iter().any(same) {
                found = None;
            }
            all.classes[class].fields[i].changes = found;
            all.classes[class].fields[i].sites = sites;
            all.classes[class].fields[i].constant = is_constant(&all.classes[class].fields[i]);
        }
    }
    loop {
        // By their names alone: one that has a constant's name too is written as `Kept` for nothing.
        let fields = all.classes.iter().flat_map(|c| &c.fields).filter(|f| f.of_class && !f.constant);
        let others: BTreeSet<&str> = fields.map(|f| f.java).collect();
        let mut again = Vec::new();
        for (class, info) in all.classes.iter().enumerate() {
            let uses = |f: &Field| {
                let names = f.value.map(all_nodes).unwrap_or_default();
                names.iter().any(|n| n.kind() == "identifier" && others.contains(text(*n, all.src(class))))
            };
            again.extend(info.fields.iter().enumerate().filter(|(_, f)| f.constant && uses(f)).map(|(i, _)| (class, i)));
        }
        if again.is_empty() {
            break;
        }
        for (class, i) in again {
            all.classes[class].fields[i].constant = false;
        }
    }
}

/// `{1, 2}` and `new int[] {1, 2}`.
pub(super) fn items(value: Node) -> Option<Node> {
    match value.kind() {
        "array_creation_expression" => value.child_by_field_name("value"),
        "array_initializer" => Some(value),
        _ => None,
    }
}

/// Whether Rust can work a value out before the program runs.
fn is_known(value: Node) -> bool {
    const RUNS: &[&str] = &[
        "method_invocation",
        "object_creation_expression",
        "array_creation_expression",
        "array_initializer",
        "array_access",
        "lambda_expression",
        "switch_expression",
    ];
    !all_nodes(value).iter().any(|n| RUNS.contains(&n.kind()))
}

/// Whether a static field is a constant in Rust too, if all that its value uses is.
fn is_constant(field: &Field) -> bool {
    let (Some(value), Ok(ty)) = (field.value.filter(|_| field.fixed), &field.ty) else { return false };
    let unchanged = field.changes.as_ref().is_some_and(BTreeSet::is_empty);
    match (items(value), ty) {
        (Some(list), Array(of)) => unchanged && of.is_copy() && children(list).into_iter().all(is_known),
        _ if *ty == Str => value.kind() == "string_literal",
        _ => ty.is_copy() && is_known(value) && !field.nullable,
    }
}

pub(super) fn is_kept(all: &All, item: Item) -> bool {
    let Item::Field(class, i) = item else { return false };
    let field = &all.classes[class].fields[i];
    field.of_class && !field.constant
}

/// `pub fn count() -> &'static Kept<i32>`.
pub(super) fn write(all: &All, class: usize, field: &Field, ty: &Ty) -> Res<Written> {
    let changes = field.changes.as_ref().ok_or(field.java)?;
    if *ty == Ty::Builder || all.classes[class].shape == Shape::Statics && all.own.classes()[class].mixin {
        return no(field.java);
    }
    let nodes = field.value.map(all_nodes).unwrap_or_default();
    let mut w = Writer::new(all, class, &nodes);
    w.outside = true;
    let first = match field.value {
        Some(value) => w.value_for(value, ty)?.code,
        None => ty.zero().ok_or("null")?.to_string(),
    };
    let ty = ty.rust();
    let code = format!(
        "pub fn {}() -> &'static super::Kept<{ty}> {{\n    static KEPT: super::Kept<{ty}> = super::Kept::new(|| {first});\n    &KEPT\n}}",
        field_method(all, class, field)
    );
    let mut needs = w.needs;
    needs.extend(changes.iter().map(|m| Item::Method(*m)));
    Ok(Written { code, needs, statements: 0, works: false })
}

/// Java works out a field's first value when it loads the class, and Rust when the field is first used. That
/// is the same unless the value needs a field that changes, or this one. Drops such fields.
pub(super) fn drop_circles(all: &All, done: &mut Done) -> bool {
    let mut bad = Vec::new();
    for item in done.written.keys().copied().filter(|item| is_kept(all, *item)) {
        let Item::Field(class, i) = item else { continue };
        let field = &all.classes[class].fields[i];
        let changes = field.changes.clone().unwrap_or_default();
        // What only its first value needs.
        let of_value = |n: &&Item| !matches!(n, Item::Method(m) if changes.contains(m));
        let mut next: Vec<Item> = done.written[&item].needs.iter().filter(of_value).copied().collect();
        // A method that changes the field and gives it its first value.
        let calls = field.value.map(all_nodes).unwrap_or_default().iter().any(|n| n.kind() == "method_invocation");
        let mut circle = calls && done.written[&item].needs.iter().any(|n| !of_value(&n));
        let mut seen = BTreeSet::new();
        while let Some(n) = next.pop().filter(|_| !circle) {
            if !seen.insert(n) {
                continue;
            }
            if let Item::Field(c, i) = n
                && is_kept(all, n)
            {
                circle |= n == item || !all.classes[c].fields[i].changes.as_ref().is_some_and(BTreeSet::is_empty);
            }
            next.extend(done.written.get(&n).into_iter().flat_map(|w| w.needs.iter().copied()));
        }
        if circle {
            bad.push((item, field.java.to_string()));
        }
    }
    let any = !bad.is_empty();
    for (item, why) in bad {
        done.written.remove(&item);
        done.why.insert(item, why);
    }
    any
}
