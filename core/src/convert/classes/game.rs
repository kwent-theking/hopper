//! The game's simple values that a mod's classes use: positions, directions, ids and text. Horizon's mod API
//! has the same ones, or an array of numbers stands for them.

use super::writer::{Ex, Form, Writer};
use super::{Array, Bool, Double, Int, Long, Res, Str, Ty, no};
use std::vec::Vec as Many;
use tree_sitter::Node;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::convert) enum Game {
    /// `BlockPos`.
    Pos,
    /// `ChunkPos`.
    Chunk,
    /// `Vec3`: `[f64; 3]`.
    Vec,
    Direction,
    /// `Identifier`, before 26.x `ResourceLocation`.
    Id,
    /// `Component`.
    Text,
}

use Game::{Chunk, Direction, Id, Pos, Text, Vec};

/// Minecraft's directions, in its order.
const DIRECTIONS: &[&str] = &["Down", "Up", "North", "South", "West", "East"];

/// The colours and other styles of `ChatFormatting`, as the lines that give a text one.
pub(in crate::convert) fn style(name: &str) -> Option<String> {
    Some(match name {
        "BOLD" => "t.style.bold = Some(true)".to_string(),
        "ITALIC" => "t.style.italic = Some(true)".to_string(),
        "UNDERLINE" => "t.style.underlined = Some(true)".to_string(),
        "STRIKETHROUGH" => "t.style.strikethrough = Some(true)".to_string(),
        "OBFUSCATED" => "t.style.obfuscated = Some(true)".to_string(),
        "BLACK" | "DARK_BLUE" | "DARK_GREEN" | "DARK_AQUA" | "DARK_RED" | "DARK_PURPLE" | "GOLD" | "GRAY" | "DARK_GRAY"
        | "BLUE" | "GREEN" | "AQUA" | "RED" | "LIGHT_PURPLE" | "YELLOW" | "WHITE" => {
            format!("t.style.color = Some({:?}.into())", name.to_ascii_lowercase())
        }
        _ => return None,
    })
}

/// `t` with a style more.
pub(in crate::convert) fn styled(text: &str, style: &str) -> String {
    let more = text.strip_suffix("; t }").filter(|t| t.starts_with("{ let mut t = "));
    let start = more.map_or(format!("{{ let mut t = {text}"), str::to_string);
    format!("{start}; {style}; t }}")
}

impl Game {
    /// The one that a class of Minecraft is, by its full name.
    pub fn of_class(class: &str) -> Option<Game> {
        Some(match class {
            "net.minecraft.core.BlockPos" => Pos,
            "net.minecraft.world.level.ChunkPos" => Chunk,
            "net.minecraft.world.phys.Vec3" => Vec,
            "net.minecraft.core.Direction" => Direction,
            "net.minecraft.resources.Identifier" | "net.minecraft.resources.ResourceLocation" => Id,
            "net.minecraft.network.chat.Component" | "net.minecraft.network.chat.MutableComponent" => Text,
            _ => return None,
        })
    }

    pub fn is_copy(self) -> bool {
        !matches!(self, Id | Text)
    }

    pub fn is_key(self) -> bool {
        !matches!(self, Vec | Text)
    }

    pub fn rust(self) -> &'static str {
        match self {
            Pos => "mod_api::BlockPos",
            Chunk => "mod_api::ChunkPos",
            Vec => "[f64; 3]",
            Direction => "mod_api::Direction",
            Id => "mod_api::Identifier",
            Text => "mod_api::Text",
        }
    }
}

/// Code that names its values first, as each is used more than once.
fn with(values: &[(&str, String)], code: &str) -> String {
    let lets: String = match values {
        [(name, value)] => format!("let {name} = {value};"),
        _ => {
            let (names, values): (Many<&str>, Many<&str>) = values.iter().map(|(n, v)| (*n, v.as_str())).unzip();
            format!("let ({}) = ({});", names.join(", "), values.join(", "))
        }
    };
    format!("{{ {lets} {code} }}")
}

/// Each of the three numbers, by `i`.
fn each(code: &str) -> String {
    format!("std::array::from_fn::<f64, 3, _>(|i| {code})")
}

const SQUARES: &str = "(0..3).map(|i| (v[i] - w[i]) * (v[i] - w[i])).sum::<f64>()";
const LENGTH: &str = "(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])";

impl<'t> Writer<'_, '_, 't> {
    fn fractions(&self, values: &[Ex]) -> Res<String> {
        let values = values.iter().map(|v| self.give(v, &Double)).collect::<Res<Many<_>>>()?;
        Ok(format!("[{}]", values.join(", ")))
    }

    fn numbers(&self, values: &[Ex]) -> Res<String> {
        Ok(values.iter().map(|v| self.give(v, &Int)).collect::<Res<Many<_>>>()?.join(", "))
    }

    /// A text that a component is made of, or is added to one.
    pub fn text(&mut self, e: &Ex) -> Res<String> {
        match e.ty {
            Ty::Game(Text) => self.give(e, &e.ty),
            Str if e.form == Form::Lent => Ok(format!("mod_api::Text::literal({})", e.code)),
            _ => Ok(format!("mod_api::Text::literal({})", self.join(std::slice::from_ref(e))?.code)),
        }
    }

    /// `new BlockPos(1, 2, 3)`.
    pub fn new_game(&mut self, kind: Game, args: &[Node<'t>]) -> Res<Ex> {
        let given = args.iter().map(|arg| self.expr(*arg)).collect::<Res<Many<Ex>>>()?;
        let code = match (kind, &given[..]) {
            (Pos, [_, _, _]) => format!("mod_api::BlockPos::new({})", self.numbers(&given)?),
            (Chunk, [a]) if a.ty == Ty::Game(Pos) => format!("{}.chunk()", a.object()),
            (Chunk, [_, _]) => format!("mod_api::ChunkPos::new({})", self.numbers(&given)?),
            (Vec, [_, _, _]) => self.fractions(&given)?,
            (Id, [a, b]) if a.ty == Str && b.ty == Str => return self.id(a, b),
            (Id, [a]) if a.ty == Str => format!("mod_api::Identifier::parse({}).unwrap()", a.lent()),
            _ => return no(format!("new {kind:?}()")),
        };
        Ok(Ex::atom(code, Ty::Game(kind)))
    }

    /// One that can't be an id stops the code here, as in Java.
    fn id(&self, namespace: &Ex, path: &Ex) -> Res<Ex> {
        let code = format!("mod_api::Identifier::from_parts({}, {}).unwrap()", namespace.lent(), path.lent());
        Ok(Ex::atom(code, Ty::Game(Id)))
    }

    /// `BlockPos.ZERO`, `Direction.NORTH`.
    pub fn game_constant(&self, kind: Game, name: &str) -> Res<Ex> {
        let code = match (kind, name) {
            (Pos, "ZERO") => "mod_api::BlockPos::new(0, 0, 0)".to_string(),
            (Chunk, "ZERO") => "mod_api::ChunkPos::new(0, 0)".to_string(),
            (Vec, "ZERO") => "[0.0; 3]".to_string(),
            (Direction, _) => {
                let rust = super::pascal(name);
                let known = DIRECTIONS.contains(&rust.as_str()) && name == rust.to_ascii_uppercase();
                format!("mod_api::Direction::{}", known.then_some(rust).ok_or(name)?)
            }
            _ => return no(format!("{kind:?}.{name}")),
        };
        Ok(Ex::atom(code, Ty::Game(kind)))
    }

    /// `BlockPos.of(packed)`, `Component.literal("Hi")`.
    pub fn game_static(&mut self, kind: Game, name: &str, args: &[Node<'t>]) -> Res<Ex> {
        let given = args.iter().map(|arg| self.expr(*arg)).collect::<Res<Many<Ex>>>()?;
        let texts = given.iter().all(|e| e.ty == Str);
        let is = |e: &Ex, kind: Game| e.ty == Ty::Game(kind);
        let (code, ty) = match (kind, name, &given[..]) {
            (Pos, "of", [a]) => (format!("mod_api::BlockPos::unpack({})", self.give(a, &Long)?), Ty::Game(Pos)),
            (Pos, "containing", [_, _, _]) => {
                let floors = given.iter().map(|v| Ok(format!("f64::floor({}) as i32", self.give(v, &Double)?)));
                (format!("mod_api::BlockPos::new({})", floors.collect::<Res<Many<_>>>()?.join(", ")), Ty::Game(Pos))
            }
            (Pos, "containing", [v]) if is(v, Vec) => {
                let new = "mod_api::BlockPos::new(v[0].floor() as i32, v[1].floor() as i32, v[2].floor() as i32)";
                return Ok(Ex::new(with(&[("v", v.code.clone())], new), Ty::Game(Pos), 0));
            }
            (Pos, "asLong", [_, _, _]) => (format!("mod_api::BlockPos::new({}).pack()", self.numbers(&given)?), Long),
            (Chunk, "containing", [p]) if is(p, Pos) => (format!("{}.chunk()", p.object()), Ty::Game(Chunk)),
            (Chunk, "unpack", [a]) => (format!("mod_api::ChunkPos::unpack({})", self.give(a, &Long)?), Ty::Game(Chunk)),
            (Chunk, "pack" | "asLong", [_, _]) => (format!("mod_api::ChunkPos::new({}).pack()", self.numbers(&given)?), Long),
            (Vec, "atLowerCornerOf" | "atCenterOf" | "atBottomCenterOf", [p]) if is(p, Pos) => {
                let (side, up) = match name {
                    "atCenterOf" => (" + 0.5", " + 0.5"),
                    "atBottomCenterOf" => (" + 0.5", ""),
                    _ => ("", ""),
                };
                let new = format!("[p.x as f64{side}, p.y as f64{up}, p.z as f64{side}]");
                return Ok(Ex::new(with(&[("p", p.code.clone())], &new), Ty::Game(Vec), 0));
            }
            (Direction, "values", []) => {
                return Ok(Ex::atom("mod_api::Direction::ALL", Array(Box::new(Ty::Game(Direction)))).form(Form::Kept));
            }
            (Id, "fromNamespaceAndPath", [a, b]) if texts => return self.id(a, b),
            (Id, "withDefaultNamespace", [a]) if texts => {
                return self.id(&Ex::atom("\"minecraft\"", Str).form(Form::Lent), a);
            }
            (Id, "parse", [a]) if texts => (format!("mod_api::Identifier::parse({}).unwrap()", a.lent()), Ty::Game(Id)),
            (Text, "literal", [a]) if texts => (self.text(a)?, Ty::Game(Text)),
            (Text, "empty", []) => ("mod_api::Text::literal(\"\")".to_string(), Ty::Game(Text)),
            (Text, "translatable", [key, rest @ ..]) if key.ty == Str && rest.iter().all(|e| !matches!(e.ty, Array(_))) => {
                let rest = rest.iter().map(|e| self.text(e)).collect::<Res<Many<_>>>()?;
                let rest = if rest.is_empty() { "Vec::new()".to_string() } else { format!("vec![{}]", rest.join(", ")) };
                (format!("mod_api::Text::translate({}, {rest})", key.lent()), Ty::Game(Text))
            }
            _ => return no(format!("{kind:?}.{name}()")),
        };
        Ok(Ex::atom(code, ty))
    }

    /// `text.withStyle(ChatFormatting.RED, ChatFormatting.BOLD)`, whose arguments are no values here.
    pub fn styled(&mut self, of: &Ex, args: &[Node<'t>]) -> Res<Ex> {
        if of.form != Form::New || args.is_empty() {
            return no("a shared text");
        }
        let mut code = of.code.clone();
        for arg in args {
            let known = self.t(*arg).strip_prefix("ChatFormatting.").and_then(style);
            code = styled(&code, &known.ok_or(".withStyle()")?);
        }
        Ok(Ex::new(code, of.ty.clone(), 0))
    }

    /// A method of one of these values.
    pub fn of_game(&mut self, kind: Game, of: &Ex, name: &str, given: &[Ex]) -> Res<Ex> {
        let o = of.object();
        let get = |code: &str, ty: Ty| Ok(Ex::atom(format!("{o}{code}"), ty));
        // One that needs its values more than once.
        let block = |values: &[(&str, &Ex)], code: &str, ty: Ty| {
            let values: Many<(&str, String)> = values.iter().map(|(n, e)| (*n, e.code.clone())).collect();
            Ok(Ex::new(with(&values, code), ty, 0))
        };
        let moved = |x: String, y: String, z: String| Ok(Ex::atom(format!("{o}.offset({x}, {y}, {z})"), Ty::Game(Pos)));
        let is = |e: &Ex, kind: Game| e.ty == Ty::Game(kind);
        match (kind, name, given) {
            (Pos, "getX", []) => get(".x", Int),
            (Pos, "getY", []) => get(".y", Int),
            (Pos, "getZ", []) => get(".z", Int),
            (Pos, "immutable", []) => Ok(of.clone()),
            (Pos | Chunk, "asLong" | "pack" | "toLong", []) => get(".pack()", Long),
            (Pos, "above" | "below" | "north" | "south" | "west" | "east", [] | [_]) => {
                let by = match given {
                    [n] => self.as_type(n, &Int)?,
                    _ => Ex::number("1", Int),
                };
                let back = matches!(name, "below" | "north" | "west");
                let by = match by.literal {
                    _ if !back => by.code,
                    true if !by.code.starts_with('-') => format!("-{}", by.code),
                    _ => by.method("wrapping_neg", ""),
                };
                let zero = || "0".to_string();
                match name {
                    "above" | "below" => moved(zero(), by, zero()),
                    "north" | "south" => moved(zero(), zero(), by),
                    _ => moved(by, zero(), zero()),
                }
            }
            (Pos, "offset", [x, y, z]) => moved(self.give(x, &Int)?, self.give(y, &Int)?, self.give(z, &Int)?),
            (Pos, "offset", [q]) if is(q, Pos) => block(&[("p", of), ("q", q)], "p.offset(q.x, q.y, q.z)", Ty::Game(Pos)),
            (Pos, "subtract", [q]) if is(q, Pos) => block(
                &[("p", of), ("q", q)],
                "p.offset(q.x.wrapping_neg(), q.y.wrapping_neg(), q.z.wrapping_neg())",
                Ty::Game(Pos),
            ),
            (Pos, "atY", [y]) => {
                let y = self.as_type(y, &Int)?;
                block(&[("p", of), ("y", &y)], "mod_api::BlockPos::new(p.x, y, p.z)", Ty::Game(Pos))
            }
            (Pos, "relative", [d]) if is(d, Direction) => {
                block(&[("p", of), ("[x, y, z]", &d.clone().then(".normal()"))], "p.offset(x, y, z)", Ty::Game(Pos))
            }
            (Pos, "relative", [d, n]) if is(d, Direction) => {
                let n = self.as_type(n, &Int)?.typed();
                let values = [("p", of), ("[x, y, z]", &d.clone().then(".normal()")), ("n", &n)];
                block(&values, "p.offset(x * n, y * n, z * n)", Ty::Game(Pos))
            }
            (Pos, "distManhattan", [q]) if is(q, Pos) => {
                block(&[("p", of), ("q", q)], "(p.x - q.x).abs() + (p.y - q.y).abs() + (p.z - q.z).abs()", Int)
            }
            (Pos, "distSqr" | "closerThan", [q, rest @ ..]) if is(q, Pos) => {
                let far = "f64::powi(p.x as f64 - q.x as f64, 2) + f64::powi(p.y as f64 - q.y as f64, 2) + f64::powi(p.z as f64 - q.z as f64, 2)";
                match (name, rest) {
                    ("distSqr", []) => block(&[("p", of), ("q", q)], far, Double),
                    ("closerThan", [d]) => {
                        let d = self.as_type(d, &Double)?.typed();
                        block(&[("p", of), ("q", q), ("far", &d)], &format!("{far} < far * far"), Bool)
                    }
                    _ => no(format!("{kind:?}.{name}()")),
                }
            }
            (Pos, "toShortString", []) => block(&[("p", of)], "format!(\"{}, {}, {}\", p.x, p.y, p.z)", Str),
            (Chunk, "x", []) => get(".x", Int),
            (Chunk, "z", []) => get(".z", Int),
            (Chunk, "getMinBlockX", []) => Ok(Ex::new(format!("{o}.x * 16"), Int, 13)),
            (Chunk, "getMinBlockZ", []) => Ok(Ex::new(format!("{o}.z * 16"), Int, 13)),
            (Chunk, "getMaxBlockX", []) => Ok(Ex::new(format!("{o}.x * 16 + 15"), Int, 12)),
            (Chunk, "getMaxBlockZ", []) => Ok(Ex::new(format!("{o}.z * 16 + 15"), Int, 12)),
            (Vec, "x", []) => get("[0]", Double),
            (Vec, "y", []) => get("[1]", Double),
            (Vec, "z", []) => get("[2]", Double),
            (Vec, "add" | "subtract" | "multiply" | "distanceTo" | "distanceToSqr", [_] | [_, _, _]) => {
                let other = match given {
                    [v] if is(v, Vec) => v.clone(),
                    [_] => return no(format!("{kind:?}.{name}()")),
                    _ => Ex::atom(self.fractions(given)?, Ty::Game(Vec)),
                };
                let values = [("v", of), ("w", &other)];
                match name {
                    "add" => block(&values, &each("v[i] + w[i]"), Ty::Game(Vec)),
                    "subtract" => block(&values, &each("v[i] - w[i]"), Ty::Game(Vec)),
                    "multiply" => block(&values, &each("v[i] * w[i]"), Ty::Game(Vec)),
                    "distanceTo" => block(&values, &format!("{SQUARES}.sqrt()"), Double),
                    _ => block(&values, SQUARES, Double),
                }
            }
            (Vec, "scale", [n]) => {
                let n = self.as_type(n, &Double)?.typed();
                block(&[("v", of), ("n", &n)], &each("v[i] * n"), Ty::Game(Vec))
            }
            (Vec, "dot", [w]) if is(w, Vec) => block(&[("v", of), ("w", w)], "v[0] * w[0] + v[1] * w[1] + v[2] * w[2]", Double),
            (Vec, "length", []) => block(&[("v", of)], &format!("{LENGTH}.sqrt()"), Double),
            (Vec, "lengthSqr", []) => block(&[("v", of)], LENGTH, Double),
            (Vec, "horizontalDistance", []) => block(&[("v", of)], "(v[0] * v[0] + v[2] * v[2]).sqrt()", Double),
            (Direction, "getOpposite", []) => get(".opposite()", Ty::Game(Direction)),
            (Direction, "getStepX", []) => get(".normal()[0]", Int),
            (Direction, "getStepY", []) => get(".normal()[1]", Int),
            (Direction, "getStepZ", []) => get(".normal()[2]", Int),
            (Direction, "ordinal" | "get3DDataValue", []) => Ok(Ex::new(format!("{} as i32", of.at(14)), Int, 14)),
            (Id, "getNamespace", []) => Ok(Ex::atom(format!("{o}.namespace()"), Str).form(Form::Lent)),
            (Id, "getPath", []) => Ok(Ex::atom(format!("{o}.path()"), Str).form(Form::Lent)),
            (Id, "toString", []) => get(".to_string()", Str),
            (Id, "withPath", [path]) if path.ty == Str => {
                self.id(&Ex::atom(format!("{o}.namespace()"), Str).form(Form::Lent), path)
            }
            (Id, "toLanguageKey", [] | [_]) if given.iter().all(|e| e.ty == Str) => {
                let (start, first) = given.first().map_or(("", String::new()), |e| ("{}.", format!(", {}", e.code)));
                Ok(Ex::atom(format!("format!(\"{start}{{}}.{{}}\"{first}, {o}.namespace(), {o}.path())"), Str))
            }
            (Text, "copy", []) => Ok(Ex::atom(format!("{o}.clone()"), Ty::Game(Text))),
            (Text, "append", [more]) if of.form == Form::New => {
                let more = self.text(more)?;
                Ok(Ex::atom(format!("{o}.append({more})"), Ty::Game(Text)))
            }
            (_, "equals", [b]) => self.same(of, b),
            _ => no(format!("{kind:?}.{name}()")),
        }
    }

    /// `position.x`, a field of Minecraft's class.
    pub fn game_field(&self, kind: Game, of: &Ex, name: &str) -> Res<Ex> {
        let at = match name {
            "x" => 0,
            "y" => 1,
            "z" => 2,
            _ => return no(name),
        };
        match kind {
            Vec => Ok(Ex::atom(format!("{}[{at}]", of.object()), Double)),
            Chunk if at != 1 => Ok(Ex::atom(format!("{}.{name}", of.object()), Int)),
            _ => no(name),
        }
    }

    /// `v.x == w.x`...: Java's `equals` says that two fractions are the same when their bits are.
    pub fn same_game(&self, kind: Game, a: &Ex, b: &Ex) -> Option<Ex> {
        let code = match kind {
            Text => return None,
            Vec => format!("{}.map(f64::to_bits) == {}.map(f64::to_bits)", a.object(), b.object()),
            _ if kind.is_copy() => format!("{} == {}", a.at(8), b.at(8)),
            _ => format!("{} == {}", a.lent(), b.lent()),
        };
        Some(Ex::new(code, Bool, 7))
    }
}
