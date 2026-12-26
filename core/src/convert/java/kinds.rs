//! Where Java and Rust treat a value in different ways: a whole number beside a fraction, text joined
//! with `+`, and text that Rust moves when it is used.

use super::{Role, Translator, named, simple, text};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::convert) enum Kind {
    /// A `float` or `double`.
    Fraction,
    String,
    /// A text component.
    Text,
}

impl Kind {
    pub(super) fn of_type(ty: &str) -> Option<Kind> {
        match simple(ty) {
            "float" | "double" | "Float" | "Double" => Some(Kind::Fraction),
            "String" => Some(Kind::String),
            "Component" | "MutableComponent" | "Text" | "MutableText" => Some(Kind::Text),
            _ => None,
        }
    }
}

/// Whether a Java string literal is the same in Rust: no text block, and only escapes that both have.
pub(in crate::convert) fn is_same(literal: &str) -> bool {
    let mut chars = literal.chars();
    let mut escapes = std::iter::from_fn(|| chars.find(|c| *c == '\\').and_then(|_| chars.next()));
    !literal.starts_with("\"\"\"") && escapes.all(|c| matches!(c, 'n' | 't' | 'r' | '\\' | '"' | '\''))
}

/// The variables that code (all its `nodes`) reads more than once: in two places, or in one in a loop that
/// they are declared outside of.
pub(super) fn read_again<'a>(nodes: &[Node], src: &'a str) -> BTreeSet<&'a str> {
    let mut loops: Vec<usize> = Vec::new();
    let mut written = BTreeSet::new();
    let mut declared = BTreeMap::new();
    let (mut once, mut again) = (BTreeSet::new(), BTreeSet::new());
    for n in nodes {
        while loops.last().is_some_and(|end| n.start_byte() >= *end) {
            loops.pop();
        }
        match n.kind() {
            "while_statement" | "do_statement" | "for_statement" | "enhanced_for_statement" => loops.push(n.end_byte()),
            "variable_declarator" => {
                if let Some(name) = n.child_by_field_name("name") {
                    written.insert(name.id());
                    declared.insert(text(name, src), loops.len());
                }
            }
            "assignment_expression" => written.extend(n.child_by_field_name("left").map(|left| left.id())),
            "identifier" if !written.contains(&n.id()) => {
                let name = text(*n, src);
                let outside = declared.get(name).copied().unwrap_or(0);
                if loops.len() > outside || !once.insert(name) {
                    again.insert(name);
                }
            }
            _ => {}
        }
    }
    again
}

/// Text made of `parts`.
fn format(parts: &[String]) -> String {
    format!("format!(\"{}\", {})", "{}".repeat(parts.len()), parts.join(", "))
}

impl<'a> Translator<'a> {
    /// What a value is, where that makes a difference.
    pub(super) fn kind(&self, e: Node) -> Option<Kind> {
        if matches!(e.kind(), "identifier" | "field_access" | "method_invocation")
            && let Some(option) = self.read_option(e)
        {
            return option.fraction.then_some(Kind::Fraction);
        }
        match e.kind() {
            "string_literal" => Some(Kind::String),
            "decimal_floating_point_literal" => Some(Kind::Fraction),
            "identifier" if self.role(e) == Some(Role::Message) => Some(Kind::Text),
            "identifier" | "field_access" => self.frame.kinds.get(self.t(e)).copied().or_else(|| {
                let field = self.of.own.field(self.frame.place, e, &self.frame.variables)?;
                self.of.state.constant(field)?.1
            }),
            "ternary_expression" => {
                let sides = [self.kind(e.child_by_field_name("consequence")?), self.kind(e.child_by_field_name("alternative")?)];
                if sides.contains(&Some(Kind::Fraction)) {
                    Some(Kind::Fraction)
                } else {
                    sides[0].filter(|_| sides[0] == sides[1])
                }
            }
            "parenthesized_expression" => self.kind(*named(e).first()?),
            "unary_expression" => self.kind(e.child_by_field_name("operand")?),
            "binary_expression" => {
                let op = self.t(e.child_by_field_name("operator")?);
                let sides = [self.kind(e.child_by_field_name("left")?), self.kind(e.child_by_field_name("right")?)];
                match op {
                    "+" if sides.contains(&Some(Kind::String)) => Some(Kind::String),
                    "+" | "-" | "*" | "/" | "%" if sides.contains(&Some(Kind::Fraction)) => Some(Kind::Fraction),
                    _ => None,
                }
            }
            "method_invocation" if self.role(e) == Some(Role::Message) => Some(Kind::Text),
            "method_invocation" => {
                let own = self.of.own;
                if let Some(method) = own.called(self.frame.place, e, &self.frame.variables) {
                    return Kind::of_type(own.type_of(method));
                }
                let of = e.child_by_field_name("object")?;
                let object = self.t(of);
                match self.t(e.child_by_field_name("name")?) {
                    "getString" if object.ends_with("ArgumentType") => Some(Kind::String),
                    "getFloat" | "getDouble" if object.ends_with("ArgumentType") => Some(Kind::Fraction),
                    "literal" | "translatable" | "empty" if matches!(object, "Component" | "Text") => Some(Kind::Text),
                    "withStyle" | "formatted" => Some(Kind::Text),
                    "append" => self.kind(of).filter(|kind| *kind == Kind::Text),
                    "getString" => self.kind(of).filter(|kind| *kind == Kind::Text).map(|_| Kind::String),
                    "toLowerCase" | "toUpperCase" => self.kind(of).filter(|kind| *kind == Kind::String),
                    "max" | "min" if object == "Math" => {
                        let args = named(e.child_by_field_name("arguments")?);
                        args.iter().find_map(|a| self.kind(*a)).filter(|kind| *kind == Kind::Fraction)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Whether a value is gone once it is used: a text component, or text that isn't a `&str`.
    pub(super) fn is_moved(&self, e: Node) -> bool {
        match (self.kind(e), e.kind()) {
            (Some(Kind::Text), _) => true,
            (Some(Kind::String), "parenthesized_expression") => named(e).first().is_some_and(|inner| self.is_moved(*inner)),
            (Some(Kind::String), "identifier") => self.frame.moved.contains(self.t(e)),
            (Some(Kind::String), "ternary_expression") => e.child_by_field_name("consequence").is_some_and(|a| self.is_moved(a)),
            (Some(Kind::String), "method_invocation") => {
                let name = e.child_by_field_name("name").map_or("", |n| self.t(n));
                matches!(name, "getString" | "toLowerCase" | "toUpperCase")
                    && !e.child_by_field_name("object").is_some_and(|o| self.t(o).ends_with("ArgumentType"))
            }
            (Some(Kind::String), kind) => kind == "binary_expression",
            _ => false,
        }
    }

    /// What a variable of the type `ty` starts as: its Rust, what it is, and whether it is gone once used.
    pub(super) fn first_value(&mut self, ty: &str, value: Node<'a>, changes: bool) -> Option<(String, Option<Kind>, bool)> {
        let kind = Kind::of_type(ty).or_else(|| self.kind(value));
        let rust = if kind == Some(Kind::Fraction) { self.fraction(value)? } else { self.expr(value)? };
        let moved = self.is_moved(value);
        // It may hold joined text later.
        if kind == Some(Kind::String) && changes && !moved {
            return Some((format!("{rust}.to_string()"), kind, true));
        }
        Some((rust, kind, moved))
    }

    /// A number as a fraction, which Java makes of a whole one beside a fraction or in a variable for one.
    pub(super) fn fraction(&mut self, e: Node<'a>) -> Option<String> {
        let number = self.expr(e)?;
        if self.kind(e) == Some(Kind::Fraction) {
            return Some(number);
        }
        let is_word = number.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        Some(match number.parse::<i64>() {
            Ok(_) => format!("{number}.0"),
            Err(_) if is_word => format!("{number} as f64"),
            Err(_) => format!("({number}) as f64"),
        })
    }

    /// `left op right`, where either is a fraction.
    pub(super) fn fractions(&mut self, left: Node<'a>, op: &str, right: Node<'a>) -> Option<String> {
        let mut side = |e| self.fraction(e).map(|n| if n.ends_with(" as f64") { format!("({n})") } else { n });
        Some(format!("{} {op} {}", side(left)?, side(right)?))
    }

    /// Text joined with `+`.
    pub(super) fn text_of(&mut self, e: Node<'a>) -> Option<String> {
        let mut parts = Vec::new();
        self.join(e, &mut parts)?;
        Some(format(&parts))
    }

    /// The parts of joined text, from the left: `1 + 2 + "a" + 3` adds the first two.
    fn join(&mut self, e: Node<'a>, parts: &mut Vec<String>) -> Option<()> {
        match (self.kind(e), e.kind()) {
            // Java writes these its own way.
            (Some(Kind::Fraction | Kind::Text), _) => None,
            (_, "parenthesized_expression") => self.join(*named(e).first()?, parts),
            (Some(Kind::String), "binary_expression") => {
                self.join(e.child_by_field_name("left")?, parts)?;
                self.join(e.child_by_field_name("right")?, parts)
            }
            _ => {
                parts.push(self.looked_at(e)?);
                Some(())
            }
        }
    }

    /// A value that is only looked at: text in a variable stays there.
    pub(super) fn looked_at(&mut self, e: Node<'a>) -> Option<String> {
        let value = self.expr(e)?;
        let kept = value.strip_suffix(".clone()").filter(|_| e.kind() == "identifier");
        Some(kept.map(str::to_string).unwrap_or(value))
    }

    /// `left = right`, `left += right`, ... for the variable `name`.
    pub(super) fn assigned(&mut self, left: Node<'a>, name: &str, op: &str, right: Node<'a>) -> Option<String> {
        let value = match (self.kind(left), op) {
            (Some(Kind::Fraction), _) => self.fraction(right)?,
            // Java cuts what comes out down to a whole number, or writes it its own way.
            _ if self.kind(right) == Some(Kind::Fraction) => return None,
            (Some(Kind::String), "+=") => {
                let mut parts = vec![name.to_string()];
                self.join(right, &mut parts)?;
                return Some(format!("{name} = {};", format(&parts)));
            }
            (Some(Kind::String), "=") if !self.is_moved(right) => format!("{}.to_string()", self.expr(right)?),
            _ => self.expr(right)?,
        };
        Some(format!("{name} {op} {value};"))
    }
}
