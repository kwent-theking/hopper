//! Reads the names a compiled class uses: the classes, fields and methods it refers to, and its
//! mixin annotations. Only the constant pool and annotations are read; method bodies are skipped,
//! so nothing here decompiles or keeps the mod's code.

use crate::limits::Limits;

/// A class, field or method the class refers to. Class names use dots (`net.minecraft.client.Minecraft`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ref {
    pub class: String,
    pub member: Option<String>,
}

/// What a mixin class targets: its classes, and the methods its injectors name.
#[derive(Clone, Debug, Default)]
pub struct MixinInfo {
    pub targets: Vec<String>,
    pub methods: Vec<String>,
}

#[derive(Debug, Default)]
pub struct ClassInfo {
    pub name: String,
    pub refs: Vec<Ref>,
    /// The texts in its code that can be a class's name or an entry point's key, which can start a class.
    pub texts: Vec<String>,
    /// The classes its annotations name (`@JsonAdapter(Reader.class)`).
    pub annotated: Vec<String>,
    /// Set when the class carries `@Mixin`.
    pub mixin: Option<MixinInfo>,
    /// Set when the class carries NeoForge's `@Mod`: the sides its `dist` names (`CLIENT`,
    /// `DEDICATED_SERVER`), empty for both.
    pub neoforge_mod: Option<Vec<String>>,
    /// Whether NeoForge or Forge itself starts the class, because of an annotation (see [`STARTED`]).
    pub started: bool,
    /// Whether another mod starts the class, when it is there, because of an annotation (see [`PLUGINS`]).
    pub plugin: bool,
}

/// The [`ParseError`] of a class that is past a limit rather than broken.
pub(crate) const TOO_DEEP: &str = "annotation nested too deep";

#[derive(Debug)]
pub struct ParseError(pub &'static str);

enum Const {
    Utf8(String),
    Class(u16),
    Text(u16),
    MemberRef(u16, u16),
    /// A name and its descriptor; only the name is read.
    NameAndType(u16),
    Other,
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], ParseError> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.data.len()).ok_or(ParseError("class file ends early"))?;
        let out = &self.data[self.at..end];
        self.at = end;
        Ok(out)
    }
    fn u1(&mut self) -> Result<u8, ParseError> {
        Ok(self.bytes(1)?[0])
    }
    fn u2(&mut self) -> Result<u16, ParseError> {
        let b = self.bytes(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }
    fn u4(&mut self) -> Result<u32, ParseError> {
        let b = self.bytes(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
}

/// Annotation element values, as far as mixins need them.
enum Value {
    Str(String),
    Class(String),
    /// An enum constant's name (`CLIENT`).
    Enum(String),
    Array(Vec<Value>),
    /// What an annotation in an annotation names.
    Nested(Vec<Value>),
    Other,
}

struct Annotation {
    ty: String,
    values: Vec<(String, Value)>,
}

impl Annotation {
    fn strings(&self, key: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (k, v) in &self.values {
            if k == key {
                flatten(v, &mut out);
            }
        }
        out
    }
}

fn flatten(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Str(s) | Value::Class(s) | Value::Enum(s) => out.push(s.clone()),
        Value::Array(items) => items.iter().for_each(|i| flatten(i, out)),
        Value::Nested(_) | Value::Other => {}
    }
}

/// The classes a value names, arrays of them too.
fn classes(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Class(s) => {
            let class = s.trim_start_matches('[').strip_prefix('L').and_then(|s| s.strip_suffix(';'));
            out.extend(class.map(|s| s.replace('/', ".")));
        }
        Value::Array(items) | Value::Nested(items) => items.iter().for_each(|i| classes(i, out)),
        Value::Str(_) | Value::Enum(_) | Value::Other => {}
    }
}

/// How deep annotations and their lists may nest: far more than any real one, and little enough for
/// the stack.
const MAX_NESTING: u8 = 32;

const MIXIN: &str = "Lorg/spongepowered/asm/mixin/Mixin;";
const NEOFORGE_MOD: &str = "Lnet/neoforged/fml/common/Mod;";
/// The annotations of the classes NeoForge and Forge look for and start in a mod's jar.
const STARTED: &[&str] = &[
    NEOFORGE_MOD,
    "Lnet/neoforged/fml/common/EventBusSubscriber;",
    "Lnet/neoforged/fml/common/Mod$EventBusSubscriber;",
    "Lnet/minecraftforge/fml/common/Mod;",
    "Lnet/minecraftforge/fml/common/Mod$EventBusSubscriber;",
];

/// The annotations of the classes that other mods look for and start: JEI, REI, EMI, Jade, Simple Voice Chat and
/// JourneyMap.
const PLUGINS: &[&str] = &[
    "Lmezz/jei/api/JeiPlugin;",
    "Lme/shedaniel/rei/forge/REIPluginClient;",
    "Lme/shedaniel/rei/forge/REIPluginCommon;",
    "Ldev/emi/emi/api/EmiEntrypoint;",
    "Lsnownee/jade/api/WailaPlugin;",
    "Lde/maxhenkel/voicechat/api/ForgeVoicechatPlugin;",
    "Ljourneymap/api/v2/common/JourneyMapPlugin;",
];

/// The NeoForge classes among a method descriptor's parameters (`(Lnet/neoforged/...;)V`). A
/// NeoForge listener names its event only there: `void onTick(ClientTickEvent.Post event)`.
fn neoforge_params(desc: &str) -> impl Iterator<Item = String> + '_ {
    let params = desc.strip_prefix('(').and_then(|d| d.split_once(')')).map_or("", |(p, _)| p);
    params.split(';').filter_map(|p| {
        let class = p.trim_start_matches(|c: char| c == '[' || "BCDFIJSZ".contains(c)).strip_prefix('L')?;
        class.starts_with("net/neoforged/").then(|| class.replace('/', "."))
    })
}

/// The injector and accessor annotations whose `method` (or `value`) names target methods.
fn names_target_method(ty: &str) -> Option<&'static str> {
    let simple = ty.rsplit('/').next()?.trim_end_matches(';');
    match simple {
        "Inject"
        | "Redirect"
        | "ModifyArg"
        | "ModifyArgs"
        | "ModifyVariable"
        | "ModifyConstant"
        | "WrapOperation"
        | "WrapWithCondition"
        | "ModifyExpressionValue"
        | "ModifyReturnValue"
        | "ModifyReceiver"
        | "WrapMethod" => Some("method"),
        _ => None,
    }
}

/// Reads a class file. Every use of a name is counted in `limits`: a small class can use a long one often.
pub(crate) fn parse(data: &[u8], limits: &Limits) -> Result<ClassInfo, ParseError> {
    limits.class();
    let mut r = Reader { data, at: 0 };
    if r.u4()? != 0xCAFE_BABE {
        return Err(ParseError("not a class file"));
    }
    r.u2()?;
    r.u2()?;
    let count = r.u2()? as usize;
    let mut pool: Vec<Const> = Vec::new();
    pool.push(Const::Other);
    while pool.len() < count {
        let tag = r.u1()?;
        let c = match tag {
            1 => {
                let len = r.u2()? as usize;
                // Names go into comments and lists, one per line.
                Const::Utf8(crate::meta::one_line(&String::from_utf8_lossy(r.bytes(len)?)))
            }
            3 | 4 => {
                r.u4()?;
                Const::Other
            }
            5 | 6 => {
                r.bytes(8)?;
                // Longs and doubles take two slots.
                pool.push(Const::Other);
                Const::Other
            }
            7 => Const::Class(r.u2()?),
            8 => Const::Text(r.u2()?),
            9..=11 => Const::MemberRef(r.u2()?, r.u2()?),
            12 => {
                let name = r.u2()?;
                r.u2()?;
                Const::NameAndType(name)
            }
            15 => {
                r.u1()?;
                r.u2()?;
                Const::Other
            }
            16 | 19 | 20 => {
                r.u2()?;
                Const::Other
            }
            17 | 18 => {
                r.u2()?;
                r.u2()?;
                Const::Other
            }
            _ => return Err(ParseError("unknown constant pool tag")),
        };
        pool.push(c);
    }
    let utf8 = |i: u16| match pool.get(i as usize) {
        Some(Const::Utf8(s)) => limits.name(s).then_some(s.as_str()),
        _ => None,
    };
    let class_name = |i: u16| match pool.get(i as usize) {
        Some(Const::Class(n)) => utf8(*n).map(|s| s.replace('/', ".")),
        _ => None,
    };

    let mut info = ClassInfo::default();
    for c in &pool {
        match c {
            Const::Class(n) => {
                // Array classes (`[Lnet/...;`) name their element type.
                if let Some(s) = utf8(*n) {
                    let s = s.trim_start_matches('[');
                    let s = s.strip_prefix('L').and_then(|s| s.strip_suffix(';')).unwrap_or(s);
                    if !s.is_empty() && s.len() > 1 {
                        info.refs.push(Ref { class: s.replace('/', "."), member: None });
                    }
                }
            }
            Const::MemberRef(class, nat) => {
                let (Some(class), Some(Const::NameAndType(name))) = (class_name(*class), pool.get(*nat as usize)) else {
                    continue;
                };
                if let Some(name) = utf8(*name) {
                    info.refs.push(Ref { class, member: Some(name.to_string()) });
                }
            }
            Const::Text(n) => {
                if let Some(Const::Utf8(s)) = pool.get(*n as usize)
                    && name_like(s)
                    && limits.name(s)
                {
                    info.texts.push(s.clone());
                }
            }
            Const::Utf8(_) | Const::NameAndType(_) | Const::Other => {}
        }
    }

    r.u2()?;
    let this = r.u2()?;
    info.name = class_name(this).unwrap_or_default();
    r.u2()?;
    let interfaces = r.u2()?;
    r.bytes(interfaces as usize * 2)?;

    let mut injected = Vec::new();
    for pass in 0..2 {
        // Fields, then methods: their annotations, and the NeoForge types methods take.
        let n = r.u2()?;
        for _ in 0..n {
            r.u2()?;
            r.u2()?;
            let desc = r.u2()?;
            if pass == 1 {
                for class in neoforge_params(utf8(desc).unwrap_or_default()) {
                    if !limits.name(&class) {
                        break;
                    }
                    info.refs.push(Ref { class, member: None });
                }
            }
            for a in attributes(&mut r, &utf8)? {
                a.values.iter().for_each(|(_, v)| classes(v, &mut info.annotated));
                if let Some(key) = names_target_method(&a.ty) {
                    injected.extend(a.strings(key));
                }
            }
        }
    }
    for a in attributes(&mut r, &utf8)? {
        a.values.iter().for_each(|(_, v)| classes(v, &mut info.annotated));
        info.started |= STARTED.contains(&a.ty.as_str());
        info.plugin |= PLUGINS.contains(&a.ty.as_str());
        if a.ty == MIXIN {
            let mut targets: Vec<String> = a.strings("value");
            targets.extend(a.strings("targets"));
            let mut targets: Vec<String> = targets
                .into_iter()
                .map(|t| t.strip_prefix('L').and_then(|t| t.strip_suffix(';')).unwrap_or(&t).replace('/', "."))
                .collect();
            targets.sort();
            targets.dedup();
            info.mixin = Some(MixinInfo { targets, methods: Vec::new() });
        } else if a.ty == NEOFORGE_MOD {
            info.neoforge_mod = Some(a.strings("dist"));
        }
    }
    if let Some(m) = &mut info.mixin {
        // `render(Lnet/...;)V`, or `Lnet/minecraft/Owner;render(...)V`: keep the method's name.
        m.methods = injected
            .iter()
            .map(|s| {
                let s = s.rsplit_once(';').filter(|(owner, _)| owner.starts_with('L')).map_or(s.as_str(), |(_, rest)| rest);
                s.split(['(', ':']).next().unwrap_or(s).to_string()
            })
            .filter(|s| !s.is_empty())
            .collect();
        m.methods.sort();
        m.methods.dedup();
    }
    Ok(info)
}

/// Whether a text can be the name of a class, or the key of an entry point (`demo:client-plugins`).
fn name_like(text: &str) -> bool {
    let name = |c: char| c.is_alphanumeric() || matches!(c, '.' | '/' | '_' | '$' | ':' | '-');
    (2..=200).contains(&text.len()) && text.chars().all(name)
}

/// Reads an attribute table; returns the annotations among its invisible and visible annotation attributes.
fn attributes<'a>(r: &mut Reader<'a>, utf8: &dyn Fn(u16) -> Option<&'a str>) -> Result<Vec<Annotation>, ParseError> {
    let mut out = Vec::new();
    let n = r.u2()?;
    for _ in 0..n {
        let name = r.u2()?;
        let len = r.u4()? as usize;
        let body = r.bytes(len)?;
        if matches!(utf8(name), Some("RuntimeInvisibleAnnotations" | "RuntimeVisibleAnnotations")) {
            let mut a = Reader { data: body, at: 0 };
            let count = a.u2()?;
            for _ in 0..count {
                out.push(annotation(&mut a, utf8, MAX_NESTING)?);
            }
        }
    }
    Ok(out)
}

/// Reads an annotation whose values may nest `depth` deep.
fn annotation<'a>(r: &mut Reader<'a>, utf8: &dyn Fn(u16) -> Option<&'a str>, depth: u8) -> Result<Annotation, ParseError> {
    let ty = utf8(r.u2()?).unwrap_or_default().to_string();
    let pairs = r.u2()?;
    let mut values = Vec::new();
    for _ in 0..pairs {
        let key = utf8(r.u2()?).unwrap_or_default().to_string();
        values.push((key, value(r, utf8, depth)?));
    }
    Ok(Annotation { ty, values })
}

fn value<'a>(r: &mut Reader<'a>, utf8: &dyn Fn(u16) -> Option<&'a str>, depth: u8) -> Result<Value, ParseError> {
    let deeper = depth.checked_sub(1).ok_or(ParseError(TOO_DEEP))?;
    Ok(match r.u1()? {
        b's' => Value::Str(utf8(r.u2()?).unwrap_or_default().to_string()),
        b'c' => Value::Class(utf8(r.u2()?).unwrap_or_default().to_string()),
        b'B' | b'C' | b'D' | b'F' | b'I' | b'J' | b'S' | b'Z' => {
            r.u2()?;
            Value::Other
        }
        b'e' => {
            r.u2()?;
            Value::Enum(utf8(r.u2()?).unwrap_or_default().to_string())
        }
        b'@' => Value::Nested(annotation(r, utf8, deeper)?.values.into_iter().map(|(_, v)| v).collect()),
        b'[' => {
            let n = r.u2()?;
            let mut items = Vec::new();
            for _ in 0..n {
                // A list can hold 65,000 numbers, and nothing reads them.
                match value(r, utf8, deeper)? {
                    Value::Other => {}
                    item => items.push(item),
                }
            }
            Value::Array(items)
        }
        _ => return Err(ParseError("unknown annotation value")),
    })
}

#[cfg(test)]
mod tests {
    use super::{MAX_NESTING, Reader, neoforge_params, value};

    #[test]
    fn stops_at_annotations_nested_without_end() {
        let nested = |depth: usize| {
            let data = [b"[\0\x01".repeat(depth), b"[\0\0".to_vec()].concat();
            value(&mut Reader { data: &data, at: 0 }, &|_| None, MAX_NESTING).is_ok()
        };
        assert!(nested(5) && !nested(100_000));
    }

    #[test]
    fn reads_neoforge_listener_params() {
        let p: Vec<String> = neoforge_params("(Lnet/neoforged/neoforge/client/event/ClientTickEvent$Post;)V").collect();
        assert_eq!(p, ["net.neoforged.neoforge.client.event.ClientTickEvent$Post"]);
        let p: Vec<String> =
            neoforge_params("(IZ[Lnet/neoforged/bus/api/IEventBus;Ljava/lang/String;Lnet/neoforged/fml/ModContainer;)V")
                .collect();
        assert_eq!(p, ["net.neoforged.bus.api.IEventBus", "net.neoforged.fml.ModContainer"]);
        assert_eq!(neoforge_params("(Lnet/minecraft/client/Minecraft;)Lnet/neoforged/X;").count(), 0);
        assert_eq!(neoforge_params("bad").count(), 0);
    }
}
