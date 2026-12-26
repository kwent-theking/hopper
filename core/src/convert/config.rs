//! The mod's config: which fields of its classes are options that a player sets, to become Horizon settings.
//! An on/off option, one of an enum's values, and a number between two bounds: what Horizon has a setting for.

use super::java::snake;
use super::mixin::annotations;
use super::own::{Own, is, simple};
use super::state::Field;
use super::{Setting, SettingKind, text, walk};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

/// The most settings a port gets: a longer page helps nobody.
const MAX_SETTINGS: usize = 200;

#[derive(Default)]
pub(super) struct Config<'t> {
    options: BTreeMap<Field<'t>, Entry>,
    /// The classes with the options, and what holds or saves them.
    classes: BTreeSet<usize>,
}

pub(super) struct Entry {
    /// Where it is in its file.
    at: usize,
    pub setting: Setting,
    /// The enum whose values it has.
    pub values: Option<usize>,
    /// It is an object, read with `get()`: NeoForge's `BooleanValue`.
    pub holder: bool,
    /// It holds a `float` or `double`.
    pub fraction: bool,
}

fn children<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    node.named_children(&mut node.walk()).filter(|n| !n.kind().ends_with("comment")).collect()
}

/// `hideCrosshair`, `HIDE_CROSSHAIR`, `hide-crosshair` → `Hide crosshair`.
fn words(key: &str) -> String {
    let words = key.replace(['_', '-', '.'], " ");
    let mut chars = words.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

/// A field's or an option's name as a key of a setting.
fn key(name: &str) -> String {
    let plain = if name.chars().any(|c| c.is_lowercase()) { snake(name) } else { name.to_lowercase() };
    let key: String = plain.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    key.trim_matches('_').to_string()
}

fn number(node: Node, src: &str) -> Option<f64> {
    let t = text(node, src).replace([' ', '_'], "");
    t.trim_end_matches(['f', 'F', 'd', 'D', 'L', 'l']).parse().ok().filter(|n: &f64| n.is_finite())
}

/// A number with its bounds. Its steps are Java's own for a whole one, and else small ones.
fn range(min: f64, max: f64, default: f64, whole: bool) -> Option<SettingKind> {
    let step = match max - min {
        _ if whole => 1.0,
        width if width <= 2.0 => 0.01,
        width if width <= 20.0 => 0.1,
        _ => 0.5,
    };
    (step <= max - min && (min..=max).contains(&default)).then_some(SettingKind::Range { min, max, step, default })
}

/// `min = 0, max = 10` of an annotation.
fn bounds(annotation: Node, src: &str) -> Option<(f64, f64)> {
    let pairs = children(annotation.child_by_field_name("arguments")?);
    let find = |name: &str| {
        let pair = pairs.iter().find(|p| p.child_by_field_name("key").is_some_and(|k| text(k, src) == name))?;
        number(pair.child_by_field_name("value")?, src)
    };
    Some((find("min").unwrap_or(0.0), find("max")?))
}

impl<'t> Config<'t> {
    pub fn new(own: &Own<'t>, nodes: &[Vec<Node<'t>>]) -> Self {
        let mut out = Config::default();
        let mut made: BTreeMap<&str, usize> = BTreeMap::new();
        // Classes that a config library, or Gson, reads the options of; and NeoForge's ones that the server decides.
        let (mut read, mut of_server) = (BTreeSet::new(), BTreeSet::new());
        let mut built: BTreeMap<(usize, &str), Vec<Node>> = BTreeMap::new();
        for (file, (source, nodes)) in own.files.iter().zip(nodes).enumerate() {
            let src = source.text;
            for n in nodes {
                match n.kind() {
                    "object_creation_expression" => {
                        let ty = n.child_by_field_name("type").map_or("", |t| text(t, src));
                        *made.entry(simple(ty)).or_default() += 1;
                    }
                    "class_literal" => {
                        let Some(class) = n.named_child(0).map(|c| simple(text(c, src))) else { continue };
                        let call = n.parent().and_then(|args| args.parent());
                        let name = call.and_then(|c| c.child_by_field_name("name")).map_or("", |name| text(name, src));
                        let named = ["Config", "Settings", "Options"].iter().any(|word| class.contains(word));
                        let of = |word: &str| call.is_some_and(|c| text(c, src).contains(word));
                        if name == "fromJson" && named
                            || name == "register" && of("AutoConfig")
                            || name == "getConfigHolder"
                            || name == "createBuilder" && of("ConfigClassHandler")
                        {
                            read.insert(class);
                        }
                    }
                    "method_invocation" if n.child_by_field_name("name").is_some_and(|m| text(m, src) == "registerConfig") => {
                        let args = n.child_by_field_name("arguments").map_or("", |a| text(a, src));
                        if args.contains("Type.SERVER") {
                            let classes = args.split(|c: char| !c.is_alphanumeric() && c != '_');
                            of_server.extend(classes.filter(|c| c.starts_with(char::is_uppercase)));
                        }
                    }
                    "assignment_expression" => {
                        let Some(left) = n.child_by_field_name("left") else { continue };
                        let name = text(left, src).trim_start_matches("this.");
                        built.entry((file, name)).or_default().push(*n);
                    }
                    _ => {}
                }
            }
        }
        // NeoForge's: each option is an object that a builder makes.
        for (index, class) in own.classes().iter().enumerate() {
            let src = own.files[class.place.file].text;
            if of_server.contains(class.written) {
                continue;
            }
            for (name, (_, declared)) in &class.declared {
                let ty = class.fields[name];
                let holds = simple(ty);
                if !ty.contains("ConfigSpec.") && !matches!(holds, "BooleanValue" | "IntValue" | "DoubleValue" | "EnumValue") {
                    continue;
                }
                let set = built.get(&(class.place.file, *name)).map_or(&[][..], Vec::as_slice);
                let value = match (declared.child_by_field_name("value"), set) {
                    (Some(value), []) => value,
                    (None, [set]) => match set.child_by_field_name("right") {
                        Some(value) => value,
                        None => continue,
                    },
                    _ => continue,
                };
                let Some(option) = spec(own, index, holds, value, src) else { continue };
                out.options.insert((index, *name), option);
                out.classes.insert(index);
            }
        }
        // The others: each option is a field.
        let mut classes: Vec<(usize, &str)> = Vec::new();
        for (index, class) in own.classes().iter().enumerate() {
            let marks = annotations(class.node, own.files[class.place.file].text);
            let auto = marks.iter().any(|(name, a)| *name == "Config" && a.kind() == "annotation");
            let parents = class.parents(own);
            if parents.contains("MidnightConfig") {
                classes.push((index, "static"));
            } else if auto || parents.contains("ConfigData") || read.contains(class.written) {
                classes.push((index, ""));
            }
        }
        while let Some((index, of_class)) = classes.pop() {
            if !out.classes.insert(index) {
                continue;
            }
            let class = &own.classes()[index];
            let src = own.files[class.place.file].text;
            for (name, (field, declared)) in &class.declared {
                let marks = annotations(*field, src);
                let mark = |name: &str| marks.iter().find(|(n, _)| *n == name).map(|(_, a)| *a);
                if is(*field, "transient") || mark("Excluded").is_some() || mark("Hidden").is_some() {
                    continue;
                }
                let ty = class.fields[name];
                let first = declared.child_by_field_name("value");
                if is(*field, "static") != (of_class == "static") || of_class == "static" && mark("Entry").is_none() {
                    continue;
                }
                // Options in a class of their own, which only this one makes.
                if let Some(inner) = own.class(class.place(index), ty).filter(|c| own.classes()[*c].constants.is_empty()) {
                    if made.get(simple(ty)) == Some(&1) && first.is_some_and(|f| f.kind() == "object_creation_expression") {
                        classes.push((inner, ""));
                    }
                    continue;
                }
                if is(*field, "final") {
                    continue;
                }
                let bounds = mark("BoundedDiscrete").or(mark("Entry")).and_then(|a| bounds(a, src));
                let of_number = |whole| {
                    let (min, max) = bounds?;
                    range(min, max, first.map_or(Some(0.0), |f| number(f, src))?, whole)
                };
                let mut values = None;
                let kind = match simple(ty) {
                    "boolean" | "Boolean" => match first.map(|f| text(f, src)) {
                        Some("true") => Some(SettingKind::Toggle(true)),
                        Some("false") => Some(SettingKind::Toggle(false)),
                        None if ty == "boolean" => Some(SettingKind::Toggle(false)),
                        _ => None,
                    },
                    "int" => of_number(true),
                    "float" | "double" => of_number(false),
                    _ => first.and_then(|f| {
                        let (class, kind) = choice(own, index, f, src)?;
                        values = Some(class);
                        Some(kind)
                    }),
                };
                let Some(kind) = kind else { continue };
                let key = key(name);
                let setting = Setting {
                    label: words(&key),
                    lang: ["option", "midnightconfig", "config"].map(|part| format!(".{part}.{name}")).to_vec(),
                    key,
                    kind,
                    java: format!("{}.{name}", class.written),
                };
                let fraction = matches!(simple(ty), "float" | "double");
                out.options.insert((index, *name), Entry { at: declared.start_byte(), setting, values, holder: false, fraction });
            }
        }
        out.name();
        out
    }

    /// Gives two of one key their classes' names too, and leaves out what still has none of its own.
    fn name(&mut self) {
        let mut keys: BTreeMap<String, usize> = BTreeMap::new();
        self.options.values().for_each(|o| *keys.entry(o.setting.key.clone()).or_default() += 1);
        for o in self.options.values_mut().filter(|o| keys[&o.setting.key] > 1) {
            let class = o.setting.java.split('.').next().unwrap_or("");
            o.setting.key = format!("{}_{}", key(class), o.setting.key);
        }
        let mut taken = BTreeSet::new();
        self.options.retain(|_, o| {
            let key = &o.setting.key;
            !key.is_empty() && key.len() <= 60 && taken.len() < MAX_SETTINGS && taken.insert(key.clone())
        });
    }

    pub fn option(&self, field: Field<'t>) -> Option<&Entry> {
        self.options.get(&field)
    }

    /// Whether the port has a settings page.
    pub fn any(&self) -> bool {
        !self.options.is_empty()
    }

    /// Whether a class holds options.
    pub fn has(&self, class: usize) -> bool {
        self.classes.contains(&class)
    }

    pub fn settings(&self) -> impl Iterator<Item = Setting> + '_ {
        let mut all: Vec<_> = self.options.iter().map(|((class, _), o)| (*class, o.at, &o.setting)).collect();
        all.sort_by_key(|(class, at, _)| (*class, *at));
        all.into_iter().map(|(_, _, setting)| setting.clone())
    }
}

/// An enum's value: its class, and all its values with that one as the default.
fn choice(own: &Own, class: usize, value: Node, src: &str) -> Option<(usize, SettingKind)> {
    let (of, constant) = text(value, src).rsplit_once('.')?;
    let class = own.class(own.classes()[class].place(class), of)?;
    let options = &own.classes()[class].constants;
    let default = options.iter().position(|c| *c == constant)?;
    Some((class, SettingKind::Choice { options: options.iter().map(|c| words(&key(c))).collect(), default }))
}

/// `builder.comment("...").define("hideCrosshair", true)`: an option of NeoForge's.
fn spec(own: &Own, class: usize, holds: &str, value: Node, src: &str) -> Option<Entry> {
    if value.kind() != "method_invocation" {
        return None;
    }
    let args = children(value.child_by_field_name("arguments")?);
    let name = args.first().filter(|a| a.kind() == "string_literal").map(|a| text(*a, src).trim_matches('"'))?;
    let mut values = None;
    let kind = match (text(value.child_by_field_name("name")?, src), args.get(1).map(|a| text(*a, src))?) {
        ("define", "true") => SettingKind::Toggle(true),
        ("define", "false") => SettingKind::Toggle(false),
        ("defineInRange", _) if args.len() == 4 => {
            let [default, min, max] = [number(args[1], src)?, number(args[2], src)?, number(args[3], src)?];
            range(min, max, default, holds == "IntValue")?
        }
        ("defineEnum", _) if args.len() == 2 => {
            let (class, kind) = choice(own, class, args[1], src)?;
            values = Some(class);
            kind
        }
        _ => return None,
    };
    // `.translation("demo.config.hide")` before it.
    let mut nodes = Vec::new();
    walk(value, &mut nodes);
    let translated = nodes.iter().filter(|n| n.kind() == "method_invocation").find_map(|n| {
        let is = n.child_by_field_name("name").is_some_and(|m| text(m, src) == "translation");
        let arg = n.child_by_field_name("arguments").filter(|_| is)?.named_child(0)?;
        (arg.kind() == "string_literal").then(|| text(arg, src).trim_matches('"').to_string())
    });
    let key = key(name.rsplit('.').next()?);
    let setting = Setting {
        label: words(&key),
        lang: translated.into_iter().chain([format!(".configuration.{name}")]).collect(),
        key,
        kind,
        java: format!("{}.{name}", own.classes()[class].written),
    };
    Some(Entry { at: value.start_byte(), setting, values, holder: true, fraction: holds == "DoubleValue" })
}

#[cfg(test)]
mod tests {
    use super::super::*;

    fn run(files: &[&str]) -> Converted {
        let files: Vec<JavaFile> = files
            .iter()
            .enumerate()
            .map(|(i, t)| JavaFile { path: format!("F{i}.java"), text: format!("package demo;\n{t}") })
            .collect();
        convert(&Library::default(), &files, &crate::generate::key_id)
    }

    /// What the client tick becomes, with other classes beside it.
    fn tick(code: &str, others: &[&str]) -> (Vec<String>, Vec<Setting>) {
        let main = format!(
            "import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
class Main {{
    static ModConfig config;
    static final Logger LOG = null;
    void init() {{ ClientTickEvents.END_CLIENT_TICK.register(client -> {{ {code} }}); }}
}}"
        );
        let c = run(&[&[main.as_str()], others].concat());
        (c.hooks.get("client_tick_post").map_or(vec![], |b| b[0].lines.clone()), c.settings)
    }

    const SAY: &str = "client.player.sendSystemMessage(Component.literal(\"Hi\"));";

    const CLOTH: &str = r#"
@Config(name = "demo")
public class ModConfig implements ConfigData {
    public boolean hideCrosshair = true;
    @ConfigEntry.BoundedDiscrete(min = 1, max = 20) public int size = 5;
    public int unbounded = 3;
    public Mode mode = Mode.RIGHT;
    @ConfigEntry.Gui.Excluded public boolean secret;
    public transient boolean now;
    public static boolean shared;
    @ConfigEntry.Gui.CollapsibleObject public Hud hud = new Hud();
    public enum Mode { LEFT, RIGHT, IN_THE_MIDDLE; }
    public static class Hud { public boolean shown; private boolean big = false; public boolean isBig() { return big; } }
    public static ModConfig get() { return AutoConfig.getConfigHolder(ModConfig.class).getConfig(); }
    public static void save() { AutoConfig.getConfigHolder(ModConfig.class).save(); }
}"#;

    #[test]
    fn the_options_of_a_config_class() {
        let toggle = |key: &str, label: &str, java: &str, on| {
            (key.to_string(), label.to_string(), java.to_string(), SettingKind::Toggle(on))
        };
        let (_, settings) = tick("", &[CLOTH]);
        let settings: Vec<_> = settings.into_iter().map(|s| (s.key, s.label, s.java, s.kind)).collect();
        let options = ["Left", "Right", "In the middle"].map(str::to_string).to_vec();
        assert_eq!(
            settings,
            [
                toggle("hide_crosshair", "Hide crosshair", "ModConfig.hideCrosshair", true),
                (
                    "size".into(),
                    "Size".into(),
                    "ModConfig.size".into(),
                    SettingKind::Range { min: 1.0, max: 20.0, step: 1.0, default: 5.0 }
                ),
                ("mode".into(), "Mode".into(), "ModConfig.mode".into(), SettingKind::Choice { options, default: 1 }),
                toggle("shown", "Shown", "Hud.shown", false),
                toggle("big", "Big", "Hud.big", false),
            ]
        );
    }

    #[test]
    fn code_reads_and_changes_them() {
        let condition = |java: &str| {
            let (lines, _) = tick(&format!("if ({java}) {{ {SAY} }}"), &[CLOTH]);
            lines[0].strip_prefix("if ").and_then(|l| l.strip_suffix(" {")).map(str::to_string).ok_or(lines[0].clone())
        };
        let hide = "host.setting_bool(\"hide_crosshair\").unwrap_or(true)";
        for java in [
            "config.hideCrosshair",
            "Main.config.hideCrosshair",
            "ModConfig.get().hideCrosshair",
            "AutoConfig.getConfigHolder(ModConfig.class).getConfig().hideCrosshair",
        ] {
            assert_eq!(condition(java).as_deref(), Ok(hide), "{java}");
        }
        assert_eq!(condition("!config.hud.shown").unwrap(), "!host.setting_bool(\"shown\").unwrap_or(false)");
        assert_eq!(condition("config.hud.isBig()").unwrap(), "host.setting_bool(\"big\").unwrap_or(false)");
        assert_eq!(condition("config.size > 3").unwrap(), "(host.setting_f64(\"size\").unwrap_or(5.0) as i32) > 3");
        assert_eq!(condition("config.mode == ModConfig.Mode.LEFT").unwrap(), "host.setting_choice(\"mode\") == Some(0)");
        assert_eq!(condition("ModConfig.Mode.RIGHT != config.mode").unwrap(), "host.setting_choice(\"mode\") != Some(1)");
        // Not an option, or not the player's config.
        for java in [
            "config.unbounded > 3",
            "config.secret",
            "new ModConfig().hideCrosshair",
            "DEFAULT_CONFIG.hideCrosshair",
            "config.mode",
        ] {
            assert!(condition(java).is_err(), "{java}");
        }
        assert_eq!(
            tick("ModConfig c = ModConfig.get(); if (c.hideCrosshair) { c.hideCrosshair = false; } c.hud.shown = !c.hud.shown; ModConfig.save();", &[CLOTH]).0,
            [
                &format!("if {hide} {{"),
                "    host.set_setting(ID, \"hide_crosshair\", \"false\");",
                "}",
                "host.set_setting(ID, \"shown\", if !host.setting_bool(\"shown\").unwrap_or(false) { \"true\" } else { \"false\" });",
            ]
        );
    }

    #[test]
    fn neoforges_options() {
        let config = r#"
public class ClientConfig {
    private static final ModConfigSpec.Builder BUILDER = new ModConfigSpec.Builder();
    public static final ModConfigSpec.BooleanValue ENABLED = BUILDER.comment("On.").translation("demo.enabled").define("isEnabled", true);
    public static final ModConfigSpec.IntValue SIZE = BUILDER.defineInRange("size", 10, 0, 100);
    public static final ModConfigSpec.DoubleValue SCALE;
    public static final ModConfigSpec.EnumValue<Side> SIDE = BUILDER.defineEnum("side", Side.LEFT);
    public static final ModConfigSpec.ConfigValue<String> NAME = BUILDER.define("name", "x");
    static { SCALE = BUILDER.defineInRange("scale", 1.0, 0.5, 2.0); }
    enum Side { LEFT, RIGHT }
}"#;
        let code = format!(
            "if (ClientConfig.ENABLED.get() && ClientConfig.SIZE.get() > 3 && ClientConfig.SCALE.get() > 1 && ClientConfig.SIDE.get() == ClientConfig.Side.RIGHT) {{ {SAY} }} ClientConfig.ENABLED.set(true); ClientConfig.ENABLED.save(); ClientConfig.NAME.get();"
        );
        let (lines, settings) = tick(&code, &[config]);
        assert_eq!(
            lines,
            [
                "if host.setting_bool(\"is_enabled\").unwrap_or(true) && (host.setting_f64(\"size\").unwrap_or(10.0) as i32) > 3 && host.setting_f64(\"scale\").unwrap_or(1.0) > 1.0 && host.setting_choice(\"side\") == Some(1) {",
                "    let _ = host.chat_line(Text::literal(\"Hi\"));",
                "}",
                "host.set_setting(ID, \"is_enabled\", \"true\");",
                "// TODO (Java): ClientConfig.NAME.get();",
            ]
        );
        let keys: Vec<&str> = settings.iter().map(|s| s.key.as_str()).collect();
        assert_eq!(keys, ["is_enabled", "size", "side", "scale"]);
        assert_eq!(settings[0].lang, ["demo.enabled", ".configuration.isEnabled"]);
        // The server decides these.
        let server = "class Mod { void init() { container.registerConfig(ModConfig.Type.SERVER, ClientConfig.SPEC); } }";
        assert!(tick("", &[config, server]).1.is_empty());
    }

    #[test]
    fn the_config_screen_is_horizons_page() {
        for screen in ["new ModConfigScreen(null)", "AutoConfig.getConfigScreen(ModConfig.class, client.screen).get()"] {
            let code = format!("client.setScreen({screen});");
            assert_eq!(tick(&code, &[CLOTH]).0, ["host.open_mod_settings(ID);"]);
            // Without options Hopper reads, there is no page.
            assert!(tick(&code, &[]).0[0].starts_with("// TODO (Java)"));
        }
    }

    #[test]
    fn a_class_of_which_there_are_more_is_no_config() {
        let two = CLOTH.replace("public Hud hud = new Hud();", "public Hud hud = new Hud(); public Hud other = new Hud();");
        let (lines, settings) = tick(&format!("if (config.hud.shown) {{ {SAY} }}"), &[&two]);
        assert!(lines[0].starts_with("// TODO (Java)") && settings.iter().all(|s| s.key != "shown"), "{lines:?}");
        // Read from a file, but not by a name that says it is the config.
        let (_, settings) = tick("Answer a = new Gson().fromJson(text, Answer.class);", &["class Answer { boolean ok; }"]);
        assert!(settings.is_empty());
        let (_, settings) = tick("config = new Gson().fromJson(text, ModConfig.class);", &["class ModConfig { boolean ok; }"]);
        assert_eq!(settings[0].key, "ok");
    }

    #[test]
    fn midnight_lib() {
        let config = r#"
public class ModConfig extends MidnightConfig {
    @Comment public static Comment title;
    @Entry(category = "main") public static boolean enabled = true;
    @Entry(min = 0, max = 1, isSlider = true) public static float speed = 0.5f;
    public static boolean loaded;
}"#;
        let (lines, settings) = tick(&format!("if (ModConfig.enabled && ModConfig.speed < 1) {{ {SAY} }}"), &[config]);
        assert_eq!(
            lines[0],
            "if host.setting_bool(\"enabled\").unwrap_or(true) && host.setting_f64(\"speed\").unwrap_or(0.5) < 1.0 {"
        );
        assert_eq!(settings.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(), ["enabled", "speed"]);
    }

    #[test]
    fn two_options_of_one_name() {
        let other =
            "class ArmorSettings { boolean hideCrosshair; } class X { Object o = gson.fromJson(t, ArmorSettings.class); }";
        let (_, settings) = tick("", &[CLOTH, other]);
        let keys: BTreeSet<&str> = settings.iter().map(|s| s.key.as_str()).filter(|k| k.contains("hide")).collect();
        assert_eq!(keys, ["armor_settings_hide_crosshair", "mod_config_hide_crosshair"].into());
    }
}
