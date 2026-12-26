//! The mod's own classes that need no more of the game than simple values: numbers, text, lists, enums,
//! records, positions and ids. Their methods
//! become Rust as a whole or not at all, with every value's type known, so what is written means what the Java
//! does. A method that uses anything else stays Java, and so does each method that calls it.
//!
//! Whole numbers go around at their end in Java. Mods are built with optimizations, where Rust's `+` does so
//! too; code that counts on it, such as a hash, says so with `wrapping_add`.

mod game;
mod kept;
mod writer;

use super::java::{self, height};
use super::own::{Class, Own, Place, is, simple};
use super::text;
use crate::generate::Classes;
pub(super) use game::Game;
pub(super) use game::{style, styled};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;
use writer::indent;
pub(super) use writer::{Ex, Form, Hook, Var, Vars, Writer};

/// The most nodes in one another that a method may have, and the most Rust written for one mod, in bytes.
const MAX_HEIGHT: usize = 150;
const MAX_CODE: usize = 4 << 20;

/// The numbers are in the order in which Java makes one of another.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Ty {
    Byte,
    Short,
    Int,
    Long,
    Float,
    Double,
    Bool,
    Str,
    Enum(usize),
    /// A record, or a class whose fields never change.
    Value(usize),
    List(Box<Ty>),
    Array(Box<Ty>),
    Set(Box<Ty>),
    Map(Box<Ty>, Box<Ty>),
    /// A `StringBuilder`.
    Builder,
    /// One of the game's simple values.
    Game(Game),
    /// One that can be `null`.
    Maybe(Box<Ty>),
}

use Ty::{Array, Bool, Builder, Byte, Double, Enum, Float, Int, List, Long, Map, Maybe, Set, Short, Str, Value};

impl Ty {
    fn is_copy(&self) -> bool {
        self.is_number()
            || matches!(self, Bool | Enum(_))
            || matches!(self, Ty::Game(kind) if kind.is_copy())
            || matches!(self, Maybe(of) if of.is_copy())
    }

    fn is_number(&self) -> bool {
        self.is_whole() || matches!(self, Float | Double)
    }

    fn is_whole(&self) -> bool {
        matches!(self, Byte | Short | Int | Long)
    }

    /// Two that share one of these see each other's changes.
    fn is_shared(&self) -> bool {
        matches!(self, List(_) | Array(_) | Set(_) | Map(..) | Builder) || matches!(self, Maybe(of) if of.is_shared())
    }

    /// What Java compares by its value, and Rust can look up.
    fn is_key(&self) -> bool {
        self.is_whole() || matches!(self, Bool | Str | Enum(_)) || matches!(self, Ty::Game(kind) if kind.is_key())
    }

    /// Whether there are lists in the list.
    fn has_shared(&self) -> bool {
        match self {
            List(of) | Array(of) | Set(of) | Map(_, of) => of.is_shared(),
            _ => false,
        }
    }

    fn rust(&self) -> String {
        match self {
            Byte => "i8".into(),
            Short => "i16".into(),
            Int => "i32".into(),
            Long => "i64".into(),
            Float => "f32".into(),
            Double => "f64".into(),
            Bool => "bool".into(),
            Str | Builder => "String".into(),
            Enum(class) | Value(class) => link(*class),
            Ty::Game(kind) => kind.rust().into(),
            Maybe(of) => format!("Option<{}>", of.rust()),
            List(of) | Array(of) => format!("Vec<{}>", of.rust()),
            Set(of) => format!("std::collections::HashSet<{}>", of.rust()),
            Map(key, of) => format!("std::collections::HashMap<{}, {}>", key.rust(), of.rust()),
        }
    }

    /// As a parameter, which is only read.
    fn borrowed(&self) -> String {
        match self {
            Str => "&str".into(),
            List(of) | Array(of) => format!("&[{}]", of.rust()),
            ty if ty.is_copy() => ty.rust(),
            ty if ty.is_lent() => format!("&mut {}", ty.rust()),
            ty => format!("&{}", ty.rust()),
        }
    }

    /// What draws: only a parameter has one.
    fn is_lent(&self) -> bool {
        matches!(self, Ty::Game(kind) if kind.is_lent())
    }

    /// One that there is only one of, so that no variable needs to keep it.
    fn is_known(&self) -> bool {
        matches!(self, Ty::Game(kind) if kind.is_known())
    }

    /// The same, as one that can be `null`.
    fn maybe(self) -> Ty {
        if self.is_number() || self.is_lent() || self.is_known() || matches!(self, Bool | Maybe(_)) {
            self
        } else {
            Maybe(Box::new(self))
        }
    }

    /// What a field has that nothing gave a value; none where that is `null`.
    fn zero(&self) -> Option<&'static str> {
        match self {
            Byte | Short | Int | Long => Some("0"),
            Float | Double => Some("0.0"),
            Bool => Some("false"),
            Maybe(_) => Some("None"),
            _ => None,
        }
    }
}

/// A class's name, which is written once it is known which file asks.
fn link(class: usize) -> String {
    format!("\u{1}{class}\u{2}")
}

/// The classes whose names are in code.
fn linked(code: &str) -> impl Iterator<Item = usize> + '_ {
    code.split('\u{1}').skip(1).filter_map(|rest| rest.split('\u{2}').next()?.parse().ok())
}

/// A value, or why something stays Java.
type Res<T> = Result<T, String>;

fn no<T>(why: impl Into<String>) -> Res<T> {
    Err(why.into())
}

/// What is written as Rust, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Item {
    /// A method or constructor, by its number.
    Method(usize),
    /// A constant, or an enum's field, by its class and number there.
    Field(usize, usize),
    /// `new()` of a class that has no constructor.
    New(usize),
}

struct Field<'t> {
    java: &'t str,
    rust: String,
    ty: Res<Ty>,
    fixed: bool,
    of_class: bool,
    value: Option<Node<'t>>,
    /// The code gives it `null`, or asks whether it is.
    nullable: bool,
    /// Of a static one that is no constant: the methods that may change it; none if other code may.
    changes: Option<BTreeSet<usize>>,
    /// Where code may change it: the file, and the use of it there.
    sites: Vec<(usize, Node<'t>)>,
    /// A constant in Rust too.
    constant: bool,
}

struct Method<'t> {
    class: usize,
    java: &'t str,
    rust: String,
    node: Node<'t>,
    body: Node<'t>,
    of_class: bool,
    constructor: bool,
    /// Java's names of its parameters.
    params: Res<Vec<(&'t str, Ty)>>,
    gives: Res<Option<Ty>>,
    /// It changes the object's fields.
    changes: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Enum,
    Value,
    /// It has fields that change: only its own methods use it.
    Object,
    /// Only its static members can be written.
    Statics,
}

struct Info<'t> {
    shape: Shape,
    record: bool,
    /// All that makes an object is in its fields and constructors.
    whole: bool,
    /// It has no constructor of its own.
    plain: bool,
    fields: Vec<Field<'t>>,
    methods: Vec<usize>,
    /// An enum's values: Java's name, Rust's, and what its constructor gets.
    values: Vec<(&'t str, String, Vec<Node<'t>>)>,
}

struct All<'a, 't> {
    own: &'a Own<'t>,
    classes: Vec<Info<'t>>,
    methods: Vec<Method<'t>>,
}

fn children<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    node.named_children(&mut node.walk()).filter(|n| !n.is_extra()).collect()
}

fn part<'t>(node: Node<'t>, name: &str) -> Res<Node<'t>> {
    node.child_by_field_name(name).ok_or_else(|| node.kind().replace('_', " "))
}

/// Without the parentheses around it.
fn inner(mut e: Node) -> Node {
    while e.kind() == "parenthesized_expression" {
        let Some(next) = children(e).into_iter().next() else { break };
        e = next;
    }
    e
}

fn all_nodes<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    let mut out = Vec::new();
    super::walk(node, &mut out);
    out
}

/// `IN_THE_MIDDLE` as `InTheMiddle`.
fn pascal(name: &str) -> String {
    let shouted = !name.contains(|c: char| c.is_ascii_lowercase());
    let word = |word: &str| {
        let (first, rest) = word.split_at(word.chars().next().map_or(0, char::len_utf8));
        first.to_ascii_uppercase() + &if shouted { rest.to_ascii_lowercase() } else { rest.to_string() }
    };
    name.split('_').map(word).collect()
}

/// A name as Rust writes it: `drawHUDLine` and `HUD_LINE` as `draw_hud_line` and `hud_line`.
fn snake(name: &str) -> String {
    let letters: Vec<char> = name.replace('$', "_").chars().collect();
    let mut out = String::new();
    for (i, c) in letters.iter().enumerate() {
        let before = i.checked_sub(1).map(|i| letters[i]);
        let next = letters.get(i + 1).is_some_and(char::is_ascii_lowercase);
        let starts = c.is_ascii_uppercase() && before.is_some_and(|b| !b.is_ascii_uppercase() || next);
        if (starts || *c == '_') && !out.ends_with('_') {
            out.push('_');
        }
        if *c != '_' {
            out.push(c.to_ascii_lowercase());
        }
    }
    out
}

fn variable(name: &str) -> String {
    java::variable(&snake(name))
}

fn shout(name: &str) -> String {
    if name.contains(|c: char| c.is_ascii_lowercase()) { snake(name).to_ascii_uppercase() } else { name.replace("__", "_") }
}

impl<'t> All<'_, 't> {
    fn src(&self, class: usize) -> &'t str {
        self.own.files[self.own.classes()[class].place.file].text
    }

    fn place(&self, class: usize) -> Place {
        self.own.classes()[class].place(class)
    }

    /// The type of what a field or a list has, or a method gives.
    fn kept_ty(&self, class: usize, node: Node) -> Res<Ty> {
        self.ty(class, node).and_then(|ty| if ty.is_lent() { no(text(node, self.src(class))) } else { Ok(ty) })
    }

    /// The Rust type of a Java one, as far as the classes' shapes are known.
    fn ty(&self, class: usize, node: Node) -> Res<Ty> {
        let written = text(node, self.src(class));
        let own = |name: &str| self.own.class(self.place(class), name);
        Ok(match node.kind() {
            "integral_type" | "floating_point_type" | "boolean_type" => match written {
                "int" => Int,
                "long" => Long,
                "byte" => Byte,
                "short" => Short,
                "float" => Float,
                "double" => Double,
                "boolean" => Bool,
                _ => return no(written),
            },
            "array_type" => {
                let mut ty = self.kept_ty(class, part(node, "element")?)?;
                for _ in text(part(node, "dimensions")?, self.src(class)).matches('[') {
                    ty = Array(Box::new(ty));
                }
                ty
            }
            "type_identifier" | "scoped_type_identifier" => match own(written) {
                Some(of) => match self.classes[of].shape {
                    Shape::Enum => Enum(of),
                    Shape::Value => Value(of),
                    _ => return no(written),
                },
                None if written == "String" => Str,
                None => Ty::Game(self.game(class, written).ok_or(simple(written))?),
            },
            "generic_type" => {
                let name = simple(written);
                let args = children(node).into_iter().find(|c| c.kind() == "type_arguments").map(children).unwrap_or_default();
                let args = args.into_iter().map(|arg| self.boxed(class, arg)).collect::<Res<Vec<Ty>>>()?;
                match (name, &args[..]) {
                    _ if own(name).is_some() => return no(name),
                    ("List" | "ArrayList", [of]) => List(Box::new(of.clone())),
                    ("Set" | "HashSet", [of]) if of.is_key() => Set(Box::new(of.clone())),
                    ("Map" | "HashMap", [key, of]) if key.is_key() => Map(Box::new(key.clone()), Box::new(of.clone())),
                    _ => return no(name),
                }
            }
            _ => return no(written),
        })
    }

    /// The game's value that a class's name means in a class's file, which imports it by that name.
    fn game(&self, class: usize, written: &str) -> Option<Game> {
        let known = self.own.imports[self.own.classes()[class].place.file].get(written);
        Game::of_class(known.map_or(written, String::as_str))
    }

    /// A type in `<...>`: `Integer` is a number there.
    fn boxed(&self, class: usize, node: Node) -> Res<Ty> {
        Ok(match text(node, self.src(class)) {
            "Integer" => Int,
            "Long" => Long,
            "Float" => Float,
            "Double" => Double,
            "Boolean" => Bool,
            _ => self.kept_ty(class, node)?,
        })
    }

    /// The type of a field, by where it is declared.
    fn field_type(&self, class: usize, name: &str) -> Res<Ty> {
        if let Some((declaration, own)) = self.own.classes()[class].declared.get(name) {
            // `int a[]`.
            let odd = own.child_by_field_name("dimensions").is_some();
            let ty = if odd { no("[]") } else { self.kept_ty(class, part(*declaration, "type")?) }?;
            let nullable = self.classes[class].fields.iter().any(|f| f.java == name && f.nullable);
            return Ok(if nullable { ty.maybe() } else { ty });
        }
        let part = components(self.own, class).into_iter().find(|(of, _)| *of == name);
        self.kept_ty(class, part.ok_or(name)?.1)
    }

    /// Gives the fields their types. A class that has one of no known type can't be written, and then
    /// neither can one that has that class in it.
    fn fields(&mut self) {
        loop {
            let of = |i: usize| self.classes[i].fields.iter().map(|f| self.field_type(i, f.java)).collect();
            let types: Vec<Vec<Res<Ty>>> = (0..self.classes.len()).map(of).collect();
            let mut worse = false;
            for (i, (info, types)) in self.classes.iter_mut().zip(types).enumerate() {
                for (field, ty) in info.fields.iter_mut().zip(types) {
                    field.ty = ty;
                }
                let bad = |f: &Field| !f.of_class && !matches!(&f.ty, Ok(ty) if *ty != Value(i));
                // Its methods can still use the other fields.
                if info.shape == Shape::Value && info.fields.iter().any(bad) {
                    info.shape = Shape::Object;
                    worse = true;
                }
            }
            if !worse {
                break;
            }
        }
    }

    /// Finds the methods and constructors, with what their declarations say.
    fn methods(&mut self, skip: &dyn Fn(usize) -> bool) {
        let mut found = Vec::new();
        for (i, class) in self.own.classes().iter().enumerate() {
            let src = self.src(i);
            let body = class.node.child_by_field_name("body").map(children).unwrap_or_default();
            let later = body.iter().filter(|n| n.kind() == "enum_body_declarations").flat_map(|n| children(*n));
            let made = body.iter().copied().chain(later).filter(|n| n.kind() == "constructor_declaration");
            let mut nodes: Vec<Node> = class.all_methods().chain(made).collect();
            nodes.sort_by_key(|n| n.start_byte());
            let mut taken = BTreeSet::new();
            if self.classes[i].shape == Shape::Enum {
                taken.insert("name".to_string());
            }
            for node in nodes {
                let constructor = node.kind() == "constructor_declaration";
                let Some(body) = node.child_by_field_name("body") else { continue };
                let java = node.child_by_field_name("name").map_or("", |n| text(n, src));
                let wanted = if constructor { "new".into() } else { variable(java) };
                let (mut rust, mut n) = (wanted.clone(), 1);
                while !taken.insert(rust.clone()) {
                    n += 1;
                    rust = format!("{}_{n}", wanted.trim_end_matches('_'));
                }
                let generic = children(node).iter().any(|c| c.kind() == "type_parameters");
                let deep = height(body, MAX_HEIGHT) >= MAX_HEIGHT;
                let odd =
                    generic || deep || is(node, "synchronized") || skip(i) || node.child_by_field_name("dimensions").is_some();
                let list = node.child_by_field_name("parameters").map(children).unwrap_or_default();
                let nodes = if deep { Vec::new() } else { all_nodes(body) };
                let missing = writer::nullable(&nodes, src);
                let param = |p: Node<'t>| {
                    if p.kind() != "formal_parameter" || p.child_by_field_name("dimensions").is_some() {
                        return no("...");
                    }
                    let (name, ty) = (text(part(p, "name")?, src), self.ty(i, part(p, "type")?)?);
                    Ok((name, if missing.contains(name) { ty.maybe() } else { ty }))
                };
                let params = if odd { no("synchronized, <T> or config") } else { list.into_iter().map(param).collect() };
                let gives = match node.child_by_field_name("type").filter(|ty| ty.kind() != "void_type") {
                    Some(ty) => {
                        let own = |name: &str| {
                            missing.contains(name) || self.classes[i].fields.iter().any(|f| f.java == name && f.nullable)
                        };
                        let null = writer::gives_null(&nodes, src, &own);
                        self.kept_ty(i, ty).map(|ty| Some(if null { ty.maybe() } else { ty }))
                    }
                    None => Ok(None),
                };
                let of_class = is(node, "static");
                found.push(Method { class: i, java, rust, node, body, of_class, constructor, params, gives, changes: false });
            }
        }
        // `return find(name);`, where that gives `null`.
        loop {
            let none: BTreeSet<(usize, &str)> =
                found.iter().filter(|m| matches!(m.gives, Ok(Some(Maybe(_))))).map(|m| (m.class, m.java)).collect();
            let gives = |m: &Method| {
                if m.params.is_err() {
                    return false;
                }
                let src = self.src(m.class);
                let own = |name: &str| none.contains(&(m.class, name));
                all_nodes(m.body).iter().any(|n| {
                    let call = children(*n)
                        .into_iter()
                        .next()
                        .filter(|c| n.kind() == "return_statement" && c.kind() == "method_invocation");
                    call.filter(|c| c.child_by_field_name("object").is_none_or(|o| o.kind() == "this"))
                        .and_then(|c| c.child_by_field_name("name"))
                        .is_some_and(|name| own(text(name, src)))
                })
            };
            let more = |m: &&mut Method| matches!(&m.gives, Ok(Some(ty)) if ty.clone().maybe() != *ty) && gives(m);
            let mut any = false;
            for m in found.iter_mut().filter(more) {
                m.gives = m.gives.clone().map(|ty| ty.map(Ty::maybe));
                any = true;
            }
            if !any {
                break;
            }
        }
        self.classes.iter_mut().for_each(|info| info.methods.clear());
        for (i, method) in found.iter().enumerate() {
            self.classes[method.class].methods.push(i);
        }
        self.methods = found;
        // What changes the object, and what calls that.
        loop {
            let more: Vec<usize> = (0..self.methods.len())
                .filter(|i| !self.methods[*i].changes && !self.methods[*i].of_class && writer::changes(self, &self.methods[*i]))
                .collect();
            if more.is_empty() {
                break;
            }
            more.into_iter().for_each(|i| self.methods[i].changes = true);
        }
    }
}

/// The mod's classes in Rust, before it is known which of them the port needs.
pub(super) struct Ready<'t> {
    all: All<'t, 't>,
    done: Done,
}

/// Something of the mod's classes that code of a hook uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Used(Item);

/// Writes the mod's classes in Rust. `skip` says which ones have become something else, and `hooks` which
/// static fields the code of the hooks has already.
pub(super) fn ready<'t>(
    own: &'t Own<'t>,
    nodes: &[Vec<Node<'t>>],
    skip: &dyn Fn(usize) -> bool,
    hooks: &dyn Fn(super::state::Field<'t>) -> bool,
) -> Ready<'t> {
    let first = own.classes().iter().enumerate().map(|(i, class)| first_look(own, i, class, skip(i))).collect();
    let mut all = All { own, classes: first, methods: Vec::new() };
    let uses = kept::uses(own, nodes);
    kept::nullable(&mut all, &uses);
    loop {
        all.fields();
        all.methods(skip);
        // A class whose own methods change it isn't a value.
        let mut again = false;
        for i in 0..all.methods.len() {
            let (class, changes) = (all.methods[i].class, all.methods[i].changes && !all.methods[i].constructor);
            let shape = &mut all.classes[class].shape;
            let to = match shape {
                Shape::Value if changes => Shape::Object,
                Shape::Enum if changes => Shape::Statics,
                _ => continue,
            };
            *shape = to;
            again = true;
        }
        if !again {
            kept::changes(&mut all, &uses, hooks);
            let done = write(&all);
            return Ready { all, done };
        }
    }
}

/// A record's parts, with their types.
fn components<'t>(own: &Own<'t>, class: usize) -> Vec<(&'t str, Node<'t>)> {
    let of = &own.classes()[class];
    let src = own.files[of.place.file].text;
    let list = of.node.child_by_field_name("parameters").filter(|_| of.node.kind() == "record_declaration");
    let list = list.map(children).unwrap_or_default().into_iter();
    list.filter_map(|p| Some((text(p.child_by_field_name("name")?, src), p.child_by_field_name("type")?))).collect()
}

/// What a class is by its declaration, its fields without their types.
fn first_look<'t>(own: &Own<'t>, i: usize, class: &Class<'t>, skip: bool) -> Info<'t> {
    let node = class.node;
    let src = own.files[class.place.file].text;
    let record = node.kind() == "record_declaration";
    let generic = children(node).iter().any(|c| c.kind() == "type_parameters");
    // One that belongs to an object of the class around it.
    let around = class.place.class.map(|outer| own.classes()[outer].interface);
    let inside = node.kind() == "class_declaration" && around == Some(false) && !is(node, "static");
    let body = node.child_by_field_name("body").map(children).unwrap_or_default();
    let later = body.iter().filter(|n| n.kind() == "enum_body_declarations").flat_map(|n| children(*n));
    let members: Vec<Node> = body.iter().copied().chain(later).collect();
    // `{ ... }` in a class runs when an object is made.
    let blocks = members.iter().any(|c| c.kind() == "block");
    let mut shape = match node.kind() {
        _ if skip || generic => Shape::Statics,
        "class_declaration" if inside || class.open || blocks => Shape::Object,
        "enum_declaration" => Shape::Enum,
        "record_declaration" => Shape::Value,
        "class_declaration" if node.child_by_field_name("superclass").is_none() => Shape::Value,
        "class_declaration" => Shape::Object,
        _ => Shape::Statics,
    };
    let mut fields: Vec<Field> = Vec::new();
    for (name, (declaration, own)) in &class.declared {
        let of_class = class.interface || is(*declaration, "static");
        let fixed = class.interface || is(*declaration, "final");
        if !of_class && !fixed {
            shape = if node.kind() == "class_declaration" && shape != Shape::Statics { Shape::Object } else { Shape::Statics };
        }
        let rust = if of_class { shout(name) } else { variable(name) };
        let value = own.child_by_field_name("value");
        fields.push(Field {
            java: name,
            rust,
            ty: no(*name),
            fixed,
            of_class,
            value,
            nullable: false,
            changes: None,
            constant: false,
            sites: Vec::new(),
        });
    }
    fields.sort_by_key(|f| class.declared[f.java].1.start_byte());
    let parts = components(own, i).into_iter();
    fields.extend(parts.map(|(java, _)| Field {
        java,
        rust: variable(java),
        ty: no(java),
        fixed: true,
        of_class: false,
        value: None,
        nullable: false,
        changes: None,
        constant: false,
        sites: Vec::new(),
    }));
    let names: BTreeSet<(bool, &str)> = fields.iter().map(|f| (f.of_class, f.rust.as_str())).collect();
    if names.len() < fields.len() {
        shape = Shape::Statics;
        fields.iter_mut().for_each(|f| f.fixed = false);
    }
    let mut values = Vec::new();
    for value in body.iter().filter(|c| c.kind() == "enum_constant") {
        let name = value.child_by_field_name("name").map_or("", |n| text(n, src));
        let rust = pascal(name);
        let good = rust.starts_with(|c: char| c.is_ascii_uppercase()) && rust != "Self" && rust.is_ascii();
        // `A { ... }` is a class of its own.
        if !good || value.child_by_field_name("body").is_some() || values.iter().any(|(_, other, _)| *other == rust) {
            shape = Shape::Statics;
        }
        values.push((name, rust, value.child_by_field_name("arguments").map(children).unwrap_or_default()));
    }
    if values.is_empty() && shape == Shape::Enum {
        shape = Shape::Statics;
    }
    let plain = !members.iter().any(|c| matches!(c.kind(), "constructor_declaration" | "compact_constructor_declaration"));
    let whole = !inside && !blocks && node.child_by_field_name("superclass").is_none();
    Info { shape, record, whole, plain, fields, methods: Vec::new(), values }
}

/// What the function is called that gives an enum's field, or a static one that is no constant.
fn field_method(all: &All, class: usize, field: &Field) -> String {
    let taken = |name: &str| name == "name" || all.classes[class].methods.iter().any(|m| all.methods[*m].rust == name);
    let name = variable(field.java);
    if taken(&name) { format!("{}_field", name.trim_end_matches('_')) } else { name }
}

/// What was written for an item: its lines, what they need, and how many Java statements they are.
struct Written {
    code: String,
    needs: BTreeSet<Item>,
    statements: usize,
    /// It does more than give a field or a constant.
    works: bool,
}

fn method(all: &All, i: usize) -> Res<Written> {
    let of = &all.methods[i];
    let info = &all.classes[of.class];
    if height(of.body, MAX_HEIGHT) >= MAX_HEIGHT {
        return no("code too deep");
    }
    if !of.of_class && info.shape == Shape::Statics || of.constructor && info.shape == Shape::Enum {
        return no(all.own.classes()[of.class].written);
    }
    let params = of.params.as_ref().map_err(String::clone)?;
    let gives = of.gives.clone()?;
    let nodes = all_nodes(of.body);
    let mut w = Writer::new(all, of.class, &nodes);
    w.gives = gives.clone();
    w.constructor = of.constructor;
    let (mut signature, mut lines) = (Vec::new(), Vec::new());
    if !of.of_class && !of.constructor {
        w.this = Some("self");
        signature.push(match info.shape {
            Shape::Enum => "self".to_string(),
            _ if of.changes => "&mut self".to_string(),
            _ => "&self".to_string(),
        });
    }
    for (java, ty) in params {
        signature.push(w.param(java, ty, &mut lines)?);
    }
    let mut code = children(of.body);
    let mut end = None;
    if of.constructor {
        if let Some(first) = code.first().copied().filter(|c| c.kind() == "explicit_constructor_invocation") {
            // `this(1, 2);`
            let args = w.arguments(first);
            let others: Vec<usize> = info.methods.iter().copied().filter(|m| all.methods[*m].constructor && *m != i).collect();
            if first.child_by_field_name("constructor").is_none_or(|c| c.kind() != "this") || code.len() > 1 {
                return no("super()");
            }
            let to = w.pick(&others, &args)?.ok_or("this()")?;
            let args = w.given(to, &args)?;
            lines.push(format!("Self::{}({args})", all.methods[to].rust));
            code.clear();
        } else {
            code = w.begin(code, &mut lines)?;
            if code.is_empty() {
                // The object is all there is.
                let made = lines.pop().unwrap_or_default();
                lines.push(made.trim_start_matches("let mut this = ").trim_end_matches(';').to_string());
            } else {
                end = Some("this".to_string());
            }
        }
    }
    for s in &code {
        w.statement(*s, &mut lines)?;
    }
    lines.extend(end);
    // The last `return x;` is `x`.
    if let Some(last) = lines.last_mut()
        && let Some(value) = last.strip_prefix("return ").and_then(|l| l.strip_suffix(';'))
    {
        *last = value.to_string();
    }
    let gives = match gives {
        _ if of.constructor => " -> Self".to_string(),
        Some(ty) => format!(" -> {}", ty.rust()),
        None => String::new(),
    };
    let counts = |n: &&Node| n.kind().ends_with("_statement") || matches!(n.kind(), "local_variable_declaration");
    let statements = nodes.iter().filter(counts).count();
    let busy = |n: &Node| {
        ["binary_expression", "ternary_expression", "switch_expression", "update_expression", "method_invocation"]
            .contains(&n.kind())
    };
    let works = !of.constructor && (statements > 1 || nodes.iter().any(busy));
    let lines: Vec<String> = lines.into_iter().map(indent).collect();
    let code = format!("pub fn {}({}){gives} {{\n{}\n}}", of.rust, signature.join(", "), lines.join("\n"));
    Ok(Written { code, needs: w.needs, statements, works })
}

/// `new()` of a class without a constructor.
fn new(all: &All, class: usize) -> Res<Written> {
    let mut w = Writer::new(all, class, &[]);
    let mut lines = Vec::new();
    w.begin(Vec::new(), &mut lines)?;
    let made = lines.concat().trim_start_matches("let mut this = ").trim_end_matches(';').to_string();
    let code = format!("pub fn new() -> Self {{\n{}\n}}", indent(made));
    Ok(Written { code, needs: w.needs, statements: 0, works: false })
}

fn field(all: &All, class: usize, i: usize) -> Res<Written> {
    let info = &all.classes[class];
    let field = &info.fields[i];
    let ty = field.ty.clone()?;
    if !field.of_class {
        return of_enum(all, class, field, &ty);
    }
    let Some(value) = field.value.filter(|_| field.constant) else {
        return kept::write(all, class, field, &ty);
    };
    let nodes = all_nodes(value);
    let mut w = Writer::new(all, class, &nodes);
    // Rust stops at a constant that doesn't fit.
    w.wraps = nodes.iter().any(|n| n.kind() == "binary_expression");
    let code = if let (Some(list), Array(of)) = (kept::items(value), &ty) {
        let items = children(list).into_iter().map(|item| Ok(w.value_for(item, of)?.code)).collect::<Res<Vec<_>>>()?;
        format!("pub const {}: &'static [{}] = &[{}];", field.rust, of.rust(), items.join(", "))
    } else if ty == Str {
        format!("pub const {}: &'static str = {};", field.rust, w.expr(value)?.code)
    } else {
        format!("pub const {}: {} = {};", field.rust, ty.rust(), w.value_for(value, &ty)?.code)
    };
    Ok(Written { code, needs: w.needs, statements: 0, works: false })
}

/// An enum's field: what each value's constructor sets it to.
fn of_enum(all: &All, class: usize, field: &Field, ty: &Ty) -> Res<Written> {
    let info = &all.classes[class];
    let src = all.src(class);
    if !(ty.is_copy() || *ty == Str) {
        return no(field.java);
    }
    let makers: Vec<&Method> = info.methods.iter().map(|m| &all.methods[*m]).filter(|m| m.constructor).collect();
    let mut needs = BTreeSet::new();
    let mut arms: Vec<(Vec<String>, String)> = Vec::new();
    for (_, rust, args) in &info.values {
        let fits = |m: &&&Method| m.params.as_ref().is_ok_and(|p| p.len() == args.len());
        let [maker] = makers.iter().filter(fits).collect::<Vec<_>>()[..] else { return no(field.java) };
        let params = maker.params.as_ref().map_err(String::clone)?;
        // Each statement is `this.field = param;`.
        let mut from = field.value;
        for s in children(maker.body) {
            let e = children(s).into_iter().next().filter(|e| e.kind() == "assignment_expression").ok_or(field.java)?;
            let to = part(e, "left")?;
            if text(to.child_by_field_name("field").unwrap_or(to), src) == field.java {
                from = Some(part(e, "right")?);
            }
        }
        let from = from.ok_or(field.java)?;
        let given = params.iter().position(|p| from.kind() == "identifier" && p.0 == text(from, src));
        let value = given.map_or(from, |i| args[i]);
        let mut w = Writer::new(all, class, &all_nodes(value));
        let code = if *ty == Str {
            let e = w.expr(value)?;
            if e.ty != Str || e.form != Form::Lent {
                return no(field.java);
            }
            e.code
        } else {
            // `int` for a parameter that is a `float`, and then a field that is a `double`.
            let e = w.value_for(value, given.map_or(ty, |i| &params[i].1))?;
            w.give(&e, ty)?
        };
        needs.extend(w.needs);
        let name = format!("Self::{rust}");
        match arms.iter_mut().find(|(_, other)| *other == code) {
            Some((names, _)) => names.push(name),
            None => arms.push((vec![name], code)),
        }
    }
    let rust = if *ty == Str { "&'static str".into() } else { ty.rust() };
    let arms: String = arms.into_iter().map(|(names, code)| format!("        {} => {code},\n", names.join(" | "))).collect();
    let code = format!("pub fn {}(self) -> {rust} {{\n    match self {{\n{arms}    }}\n}}", field_method(all, class, field));
    Ok(Written { code, needs, statements: 0, works: false })
}

/// What could be written, and why the rest could not.
struct Done {
    written: BTreeMap<Item, Written>,
    why: BTreeMap<Item, String>,
}

/// What needs something that stays Java stays Java.
fn settle(all: &All, done: &mut Done) {
    loop {
        let missing = |w: &Written| w.needs.iter().find(|n| !done.written.contains_key(n)).copied();
        let bad: Vec<(Item, Item)> = done.written.iter().filter_map(|(item, w)| Some((*item, missing(w)?))).collect();
        if bad.is_empty() {
            break;
        }
        for (item, needs) in bad {
            done.written.remove(&item);
            done.why.insert(
                item,
                match needs {
                    Item::Method(m) => format!("{}()", all.methods[m].java),
                    Item::Field(c, i) => all.classes[c].fields[i].java.to_string(),
                    Item::New(c) => format!("new {}", all.own.classes()[c].written),
                },
            );
        }
    }
}

fn write(all: &All) -> Done {
    let mut done = Done { written: BTreeMap::new(), why: BTreeMap::new() };
    let mut items: Vec<Item> = (0..all.methods.len()).map(Item::Method).collect();
    for (c, info) in all.classes.iter().enumerate() {
        let fields = (0..info.fields.len()).filter(|i| info.fields[*i].of_class || info.shape == Shape::Enum);
        items.extend(fields.map(|i| Item::Field(c, i)));
        if matches!(info.shape, Shape::Value | Shape::Object) && info.plain && !info.record {
            items.push(Item::New(c));
        }
    }
    for item in items {
        let written = match item {
            Item::Method(i) => method(all, i),
            Item::Field(class, i) => field(all, class, i),
            Item::New(class) => new(all, class),
        };
        match written {
            Ok(written) => drop(done.written.insert(item, written)),
            Err(reason) => drop(done.why.insert(item, reason)),
        }
    }
    settle(all, &mut done);
    if kept::drop_circles(all, &mut done) {
        settle(all, &mut done);
    }
    done
}

impl<'t> Ready<'t> {
    /// Lets `write` write code of a hook that is in `class`, with these variables. Gives what it needs of the
    /// mod's classes too; none if one of those stays Java, or needs a field in `stale`.
    pub fn code<T>(
        &self,
        class: usize,
        nodes: &[Node<'t>],
        vars: &Vars<'t>,
        hook: &mut dyn Hook<'t>,
        write: impl FnOnce(&mut Writer<'_, 't, 't>) -> Res<T>,
    ) -> Option<(T, Vars<'t>, Vec<Used>)> {
        let mut w = Writer::new(&self.all, class, nodes);
        w.outside = true;
        w.vars = vars.clone();
        w.hook = Some(hook);
        let out = write(&mut w).ok()?;
        let good = w.needs.iter().all(|item| self.done.written.contains_key(item));
        good.then(|| (out, w.vars, w.needs.into_iter().map(Used).collect()))
    }

    /// The type of a static field, if it has one here.
    pub fn field_type(&self, (class, name): super::state::Field) -> Option<Ty> {
        self.all.field_type(class, name).ok()
    }

    /// All that these need, with themselves.
    fn all_needed(&self, used: impl Iterator<Item = Used>) -> BTreeSet<Item> {
        let (mut next, mut seen): (Vec<Item>, _) = (used.map(|u| u.0).collect(), BTreeSet::new());
        while let Some(item) = next.pop() {
            if seen.insert(item) {
                next.extend(self.done.written.get(&item).into_iter().flat_map(|w| &w.needs));
            }
        }
        seen
    }

    /// The fields that change among what these need, with where they do.
    pub fn changing(&self, used: impl Iterator<Item = Used>) -> Vec<(super::state::Field<'t>, &[(usize, Node<'t>)])> {
        let kept = self.all_needed(used).into_iter().filter_map(|item| match item {
            Item::Field(class, i) => Some((class, &self.all.classes[class].fields[i])),
            _ => None,
        });
        kept.filter(|(_, f)| !f.sites.is_empty()).map(|(class, f)| ((class, f.java), &f.sites[..])).collect()
    }

    /// Where the methods are that are Rust now.
    pub fn methods(&self) -> impl Iterator<Item = (usize, std::ops::Range<usize>)> + '_ {
        self.done.written.keys().filter_map(|item| match item {
            Item::Method(m) => {
                let of = &self.all.methods[*m];
                Some((self.all.own.classes()[of.class].place.file, of.node.byte_range()))
            }
            _ => None,
        })
    }

    /// The files, and the names of the classes in them for [`Names::written`].
    pub fn files(&self, used: impl Iterator<Item = Used>) -> (Classes, Names) {
        let (wanted, items) = wanted(&self.all, &self.done, self.all_needed(used));
        files(&self.all, &wanted, &items, &self.done)
    }
}

/// The paths of the mod's classes in the port.
pub(super) struct Names(BTreeMap<usize, String>);

impl Names {
    /// Code of a hook, with the paths of the classes in it.
    pub fn written(&self, code: &str) -> String {
        let mut parts = code.split('\u{1}');
        let mut out = parts.next().unwrap_or("").to_string();
        for part in parts {
            let (class, rest) = part.split_once('\u{2}').unwrap_or(("", part));
            out += class.parse().ok().and_then(|class: usize| self.0.get(&class)).map_or("", String::as_str);
            out += rest;
        }
        DRAWS.iter().fold(out, |out, name| out.replace(name, &name.replace("super", "classes")))
    }
}

/// The classes with a method that does something, and all that those need.
fn wanted(all: &All, done: &Done, used: BTreeSet<Item>) -> (BTreeSet<usize>, BTreeSet<Item>) {
    let (mut classes, mut items) = (BTreeSet::new(), BTreeSet::new());
    let works = |(item, w): (&Item, &Written)| match item {
        Item::Method(m) if w.works => Some(all.methods[*m].class),
        _ => None,
    };
    let mut next: Vec<usize> = done.written.iter().filter_map(works).collect();
    for item in used {
        next.push(match item {
            Item::Method(m) => all.methods[m].class,
            Item::Field(class, _) | Item::New(class) => class,
        });
        next.extend(done.written.get(&item).into_iter().flat_map(|w| linked(&w.code)));
        items.insert(item);
    }
    while let Some(class) = next.pop() {
        if !classes.insert(class) {
            continue;
        }
        let info = &all.classes[class];
        let mut more: Vec<Item> = info.methods.iter().map(|m| Item::Method(*m)).chain([Item::New(class)]).collect();
        let own = (0..info.fields.len()).filter(|i| !info.fields[*i].of_class);
        if info.shape == Shape::Enum {
            more.extend(own.map(|i| Item::Field(class, i)));
        } else if info.shape != Shape::Statics {
            next.extend(
                own.filter_map(|i| info.fields[i].ty.as_ref().ok()).flat_map(|ty| linked(&ty.rust()).collect::<Vec<_>>()),
            );
        }
        while let Some(item) = more.pop() {
            let Some(written) = done.written.get(&item) else { continue };
            if items.insert(item) {
                next.extend(linked(&written.code));
                more.extend(&written.needs);
                next.extend(
                    written.needs.iter().filter_map(|n| if let Item::Method(m) = n { Some(all.methods[*m].class) } else { None }),
                );
            }
        }
    }
    (classes, items)
}

/// Names that mean something else in Rust without being asked for.
const RUST: &[&str] = &[
    "Self",
    "Vec",
    "String",
    "Option",
    "Some",
    "None",
    "Ok",
    "Err",
    "Result",
    "Box",
    "Clone",
    "Copy",
    "Debug",
    "PartialEq",
    "Eq",
    "Hash",
];

/// What `classes/graphics.txt` has.
const DRAWS: &[&str] = &["super::Graphics", "super::Font", "super::Client"];

fn files(all: &All, wanted: &BTreeSet<usize>, items: &BTreeSet<Item>, done: &Done) -> (Classes, Names) {
    let own = all.own;
    let mut by_file: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for class in wanted {
        by_file.entry(own.classes()[*class].place.file).or_default().push(*class);
    }
    // The modules' names, and each class's own in it.
    let free = |wanted: String, taken: &mut BTreeSet<String>, gap: &str| {
        let (mut name, mut n) = (wanted.clone(), 1);
        while !taken.insert(name.clone()) {
            n += 1;
            name = format!("{wanted}{gap}{n}");
        }
        name
    };
    let (mut modules, mut taken) = (BTreeMap::new(), BTreeSet::from(["mod_".to_string()]));
    let mut names: BTreeMap<usize, (usize, String)> = BTreeMap::new();
    for (file, classes) in &by_file {
        let path = own.files[*file].path;
        let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".java");
        let mut here: BTreeSet<String> = RUST.iter().map(|name| name.to_string()).collect();
        for class in classes {
            let written = own.classes()[*class].written;
            let upper = written.starts_with(|c: char| c.is_ascii_uppercase());
            names.insert(
                *class,
                (*file, free(if upper && !written.contains('_') { written.into() } else { pascal(written) }, &mut here, "")),
            );
        }
        modules.insert(*file, free(variable(stem), &mut taken, "_"));
    }
    let keeps = items.iter().any(|item| kept::is_kept(all, *item));
    let mut out = Classes { keeps, ..Classes::default() };
    let mut size = 0;
    for (file, classes) in &by_file {
        let code: String = classes.iter().map(|class| one(all, *class, &names[class].1, items, done, &mut out)).collect();
        // `use super::other::Other;` for the ones of other files, and the full path where two have one name.
        let mut uses: BTreeMap<&str, usize> = classes.iter().map(|c| (names[c].1.as_str(), *c)).collect();
        let (mut imports, mut written) = (BTreeSet::new(), String::new());
        for (i, bit) in code.split('\u{1}').enumerate() {
            let named = bit.split_once('\u{2}').filter(|_| i > 0);
            let Some((class, rest)) = named.and_then(|(class, rest)| Some((class.parse::<usize>().ok()?, rest))) else {
                written += bit;
                continue;
            };
            let (of, name) = &names[&class];
            let path = format!("super::{}::{name}", modules[of]);
            let known = !RUST.contains(&name.as_str()) && *uses.entry(name).or_insert(class) == class;
            if known && of != file {
                imports.insert(format!("use {path};\n"));
            }
            written += if known { name } else { &path };
            written += rest;
        }
        size += written.len();
        if size > MAX_CODE {
            return (Classes::default(), Names(BTreeMap::new()));
        }
        let gap = if imports.is_empty() { "" } else { "\n" };
        let imports: String = imports.into_iter().collect();
        let path = own.files[*file].path;
        let head = format!("//! Converted from {path} by Hopper's rules: check it.\n\n");
        out.files.push((modules[file].clone(), format!("{head}{imports}{gap}{}\n", written.trim_end())));
    }
    let path = |(class, (file, name)): (usize, (usize, String))| (class, format!("classes::{}::{name}", modules[&file]));
    out.draws = out.files.iter().any(|(_, code)| DRAWS.iter().any(|name| code.contains(name)));
    (out, Names(names.into_iter().map(path).collect()))
}

/// A reason in one short line.
fn plain_text(why: &str) -> String {
    let why: String = why.chars().map(|c| if c.is_control() || c == '`' { ' ' } else { c }).take(60).collect();
    why.trim().to_string()
}

fn one(all: &All, class: usize, name: &str, items: &BTreeSet<Item>, done: &Done, count: &mut Classes) -> String {
    let info = &all.classes[class];
    let mut out = String::new();
    let fields: Vec<&Field> = info.fields.iter().filter(|f| !f.of_class).collect();
    let object = matches!(info.shape, Shape::Value | Shape::Object);
    if info.shape == Shape::Enum {
        let values: String = info.values.iter().map(|v| format!("    {},\n", v.1)).collect();
        out += &format!("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum {name} {{\n{values}}}\n\n");
    } else if object && !fields.is_empty() {
        let types = fields.iter().map(|f| match &f.ty {
            Ok(ty) => format!("    pub {}: {},\n", f.rust, ty.rust()),
            Err(why) => format!("    // TODO (Java): `{}` (no rule for `{}`)\n", f.java, plain_text(why)),
        });
        out += &format!("#[derive(Debug, Clone)]\npub struct {name} {{\n{}}}\n\n", types.collect::<String>());
    } else {
        out += &format!("#[derive(Debug, Clone)]\npub struct {name} {{}}\n\n");
    }
    let get = |item: Item| items.contains(&item).then(|| indent(done.written[&item].code.clone()));
    let member = |of_class: bool| (0..info.fields.len()).filter(move |i| info.fields[*i].of_class == of_class);
    let mut parts: Vec<String> = Vec::new();
    let (constants, kept): (Vec<usize>, Vec<usize>) = member(true).partition(|i| info.fields[*i].constant);
    let constants: Vec<String> = constants.into_iter().filter_map(|i| get(Item::Field(class, i))).collect();
    if !constants.is_empty() {
        parts.push(constants.join("\n"));
    }
    parts.extend(kept.into_iter().filter_map(|i| get(Item::Field(class, i))));
    if info.shape == Shape::Enum {
        let values: Vec<String> = info.values.iter().map(|v| format!("Self::{}", v.1)).collect();
        parts.push(format!("    pub const ALL: &'static [Self] = &[{}];", values.join(", ")));
        let arms: String = info.values.iter().map(|v| format!("            Self::{} => \"{}\",\n", v.1, v.0)).collect();
        parts.push(format!("    pub fn name(self) -> &'static str {{\n        match self {{\n{arms}        }}\n    }}"));
        parts.extend(member(false).filter_map(|i| get(Item::Field(class, i))));
    }
    // A class with only static methods is never made.
    if !fields.is_empty() || info.methods.iter().any(|m| !all.methods[*m].of_class) {
        parts.extend(get(Item::New(class)));
    }
    let mut left = String::new();
    for m in &info.methods {
        let of = &all.methods[*m];
        if let Some(written) = done.written.get(&Item::Method(*m)) {
            count.statements += written.statements;
            count.methods += 1;
            parts.push(indent(written.code.clone()));
            continue;
        }
        // An enum's constructor is in the functions that give its fields.
        if of.constructor && info.shape == Shape::Enum {
            continue;
        }
        count.left += 1;
        let why = done.why.get(&Item::Method(*m)).map_or("", String::as_str);
        left += &format!("    // TODO (Java): `{}` (no rule for `{}`)\n", of.java, plain_text(why));
    }
    if !left.is_empty() {
        parts.push(format!("    // Still to port from the Java class:\n{}", left.trim_end()));
    }
    out += &format!("impl {name} {{\n{}\n}}\n\n", parts.join("\n\n"));
    // Its own name in its own code.
    out.replace(&link(class), name)
}

#[cfg(test)]
mod tests;
