//! The converter: reads a mod's Java source and turns the code inside its Fabric and NeoForge
//! event listeners into Rust for the matching Horizon hooks, statement by statement.
//!
//! It is rule-based and small on purpose: a statement is converted only when every part of it
//! has a rule; anything else is kept as a `// TODO (Java):` comment with the original line, so
//! nothing unconverted looks finished. Key mappings declared with `new KeyMapping(...)` also give
//! their default keys to the generator.

mod classes;
mod commands;
mod config;
pub(crate) mod copies;
mod java;
mod mixin;
mod own;
mod state;

use crate::builds::Target;
pub use crate::generate::{Block, Converted, Setting, SettingKind};
use crate::library::Library;
use config::Config;
pub use copies::one_of_each;
use java::{Mod, Translator};
use own::{Method, Own, Place, Source};
use state::{State, Written};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use tree_sitter::{Node, Parser};

/// A Java source file: its path in the repository, and its text.
pub struct JavaFile {
    pub path: String,
    pub text: String,
}

/// What a listener's parameters are, for the hooks the converter has rules for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// `MinecraftClient` / `Minecraft`: reached through the host.
    Client,
    /// The client's own player, and the level it is in.
    Player,
    Level,
    /// The HUD's draw context: `event.draw`.
    Draw,
    /// A chat message (`event.message`) and whether it is for the action bar (`event.overlay`).
    Message,
    Overlay,
    /// A client command's context: its source answers in chat, its arguments are bound values.
    Command,
    /// A NeoForge listener's event: what its getters stand for is in [`HookShape::getters`].
    Event,
    /// A HUD layer's id (NeoForge's `event.getName()`): compared with `VanillaGuiLayers`.
    Layer,
    /// A mixin's `CallbackInfo`: `ci.cancel()`.
    Callback,
    /// Something the hook has no equivalent for (a tick counter): any use stays Java.
    Other,
}

/// How a hook's listener is converted: its parameters, and what its `return`s become.
#[derive(Clone, Copy, Default)]
pub struct HookShape {
    pub hook: &'static str,
    pub params: &'static [Role],
    /// The hook returns `Flow`.
    pub flow: bool,
    /// The Fabric listener returns a boolean that allows (true) or cancels (false).
    pub allow: bool,
    /// For a NeoForge event: its getters (`getGuiGraphics`) and what they stand for (`Draw`).
    pub getters: &'static [(&'static str, Role)],
    /// The NeoForge event can be cancelled (`event.setCanceled(true)`): the hook returns `Flow`.
    pub cancel: bool,
    /// There are no rules for the event: its listener's code is kept as Java.
    pub kept: bool,
}

/// The Fabric events the converter knows, by `Class#FIELD` (the class's simple name).
fn shape(class: &str, field: &str) -> Option<HookShape> {
    use Role::*;
    let s = |hook, params, flow, allow| Some(HookShape { hook, params, flow, allow, ..HookShape::default() });
    match (class, field) {
        ("ClientTickEvents", "END_CLIENT_TICK") => s("client_tick_post", &[Client], false, false),
        ("ClientTickEvents", "START_CLIENT_TICK") => s("client_tick_pre", &[Client], false, false),
        ("HudRenderCallback", "EVENT") => s("render_gui_post", &[Draw, Other], false, false),
        ("ClientReceiveMessageEvents", "GAME") => s("client_chat_received", &[Message, Overlay], true, false),
        ("ClientReceiveMessageEvents", "ALLOW_GAME") => s("client_chat_received", &[Message, Overlay], true, true),
        ("ClientPlayConnectionEvents", "JOIN") => s("client_player_logging_in", &[Other, Other, Client], false, false),
        ("ClientPlayConnectionEvents", "DISCONNECT") => s("client_player_logging_out", &[Other, Client], false, false),
        ("ClientLifecycleEvents", "CLIENT_STARTED") => s("client_setup", &[Client], false, false),
        ("ClientLifecycleEvents", "CLIENT_STOPPING") => s("client_stopping", &[Client], false, false),
        _ => None,
    }
}

/// Fabric's HUD element registry: `addLast(id, element)`, `attachElementBefore(layer, id, element)`.
const HUD_REGISTRY: &str = "net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry";

/// A `VanillaHudElements` constant's HUD layer (`event.layer` in `gui_layer_pre`/`_post`): Horizon
/// draws health, armour, food and air as one layer, Sunrise each as its own.
fn hud_layer(fabric: &str, sunrise: bool) -> Option<&'static str> {
    Some(match fabric {
        "CROSSHAIR" => "crosshair",
        "HOTBAR" => "hotbar",
        "ARMOR_BAR" if sunrise => "armor_level",
        "FOOD_BAR" if sunrise => "food_level",
        "AIR_BAR" if sunrise => "air_level",
        "HEALTH_BAR" | "ARMOR_BAR" | "FOOD_BAR" | "AIR_BAR" => "player_health",
        "MOUNT_HEALTH" => "vehicle_health",
        "INFO_BAR" | "EXPERIENCE_LEVEL" | "INFO_BAR_FOREGROUND" => "contextual_info_bar",
        "HELD_ITEM_TOOLTIP" => "selected_item_name",
        "MOB_EFFECTS" => "effects",
        "BOSS_BAR" => "boss_overlay",
        "SLEEP" => "sleep_overlay",
        "SCOREBOARD" => "scoreboard_sidebar",
        "OVERLAY_MESSAGE" => "overlay_message",
        "TITLE_AND_SUBTITLE" => "title",
        "CHAT" => "chat",
        "PLAYER_LIST" => "tab_list",
        "SUBTITLES" => "subtitle_overlay",
        _ => return None,
    })
}

/// A `HudElementRegistry` call: the hook its element draws in, the layer it is tied to on Horizon
/// and on Sunrise, and the element (its last argument).
#[allow(clippy::type_complexity)]
fn hud_element<'t>(call: Node<'t>, name: &str, src: &str) -> Option<(HookShape, Option<(&'static str, &'static str)>, Node<'t>)> {
    use Role::*;
    let args = call.child_by_field_name("arguments")?;
    let mut c = args.walk();
    let args: Vec<Node> = args.named_children(&mut c).collect();
    let element = *args.last()?;
    let layer_of = |n: Option<&Node>| {
        let constant = text(*n?, src).rsplit('.').next()?;
        Some((hud_layer(constant, false)?, hud_layer(constant, true)?))
    };
    let shape = |hook, flow| HookShape { hook, params: &[Draw, Other], flow, ..HookShape::default() };
    Some(match name {
        "addLast" => (shape("render_gui_post", false), None, element),
        "addFirst" => (shape("gui_layer_pre", true), Some(("crosshair", "crosshair")), element),
        "attachElementBefore" => (shape("gui_layer_pre", true), Some(layer_of(args.first())?), element),
        "attachElementAfter" => (shape("gui_layer_post", false), Some(layer_of(args.first())?), element),
        _ => return None,
    })
}

/// The Fabric event classes the converter knows, as their packages name them.
const EVENT_PACKAGES: &[&str] = &[
    "net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents",
    "net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback",
    "net.fabricmc.fabric.api.client.message.v1.ClientReceiveMessageEvents",
    "net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents",
    "net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientLifecycleEvents",
];

/// Fabric's client command registration (`v2`, and Yarn-era `v1`).
const COMMANDS: &[&str] = &[
    "net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback",
    "net.fabricmc.fabric.api.client.command.v1.ClientCommandRegistrationCallback",
];

/// NeoForge's client events the converter knows, by full name (nested classes with `.`): how
/// their listener converts, and the condition the code runs under when the hook is wider than
/// the event (Horizon's one chat hook for NeoForge's `System` and `Player` messages).
fn neoforge_shape(full: &str) -> Option<(HookShape, Option<&'static str>)> {
    use Role::*;
    const DRAW: &[(&str, Role)] = &[("getGuiGraphics", Draw), ("getPartialTick", Other)];
    const LAYER: &[(&str, Role)] = &[("getGuiGraphics", Draw), ("getPartialTick", Other), ("getName", Layer)];
    const CHAT: &[(&str, Role)] = &[("getMessage", Message), ("isOverlay", Overlay)];
    // `cancel`: the event can be cancelled, and the hook returns `Flow`.
    let s = |hook, getters, cancel, guard| {
        Some((HookShape { hook, params: &[Event], flow: cancel, getters, cancel, ..HookShape::default() }, guard))
    };
    let name = full.strip_prefix("net.neoforged.neoforge.client.event.")?;
    match name {
        "ClientTickEvent.Pre" => s("client_tick_pre", &[], false, None),
        "ClientTickEvent.Post" => s("client_tick_post", &[], false, None),
        // Horizon's render_gui_pre has no draw context: drawing there stays Java.
        "RenderGuiEvent.Pre" => s("render_gui_pre", &[], true, None),
        "RenderGuiEvent.Post" => s("render_gui_post", DRAW, false, None),
        "RenderGuiLayerEvent.Pre" => s("gui_layer_pre", LAYER, true, None),
        "RenderGuiLayerEvent.Post" => s("gui_layer_post", LAYER, false, None),
        "ClientChatReceivedEvent" => s("client_chat_received", CHAT, true, None),
        "ClientChatReceivedEvent.System" => s("client_chat_received", CHAT, true, Some("event.system")),
        "ClientChatReceivedEvent.Player" => s("client_chat_received", CHAT, true, Some("!event.system")),
        "ClientChatEvent" => s("client_chat", &[], true, None),
        "ClientPlayerNetworkEvent.LoggingIn" => s("client_player_logging_in", &[], false, None),
        "ClientPlayerNetworkEvent.LoggingOut" => s("client_player_logging_out", &[], false, None),
        _ => None,
    }
}

/// An event the converter has no rules for, by its class and field, when the library has a hook for it.
fn library_shape(library: &Library, class: &str, field: Option<&str>) -> Option<HookShape> {
    let entries = library.find(class, field);
    let entry = entries.iter().find(|e| e.keys().any(|key| key == (class, field)))?;
    let named = entry.on(Target::Horizon).hook.filter(|h| *h != "register")?;
    let (hook, _) = Target::Horizon.hooks().iter().find(|(hook, _)| *hook == named)?;
    Some(HookShape { hook, kept: true, ..HookShape::default() })
}

/// A full name as the library has it: `demo.Outer$Inner` for `demo.Outer.Inner`.
fn library_name(full: &str) -> String {
    let package = full.split('.').take_while(|part| !part.starts_with(char::is_uppercase));
    let (package, classes) = full.split_at(package.map(|part| part.len() + 1).sum::<usize>().min(full.len()));
    package.to_string() + &classes.replace('.', "$")
}

/// A NeoForge `VanillaGuiLayers` constant's HUD layer, when it is one layer on both sides.
/// Horizon draws health, armour, food and air as one layer: code about one of them stays Java
/// there, since it would act on all of them; Sunrise has them apart, as NeoForge does. Both draw
/// the experience bar's parts as one layer.
pub(super) fn neoforge_layer(name: &str, sunrise: bool) -> Option<&'static str> {
    Some(match name {
        "PLAYER_HEALTH" if sunrise => "player_health",
        "ARMOR_LEVEL" if sunrise => "armor_level",
        "FOOD_LEVEL" if sunrise => "food_level",
        "AIR_LEVEL" if sunrise => "air_level",
        "CROSSHAIR" => "crosshair",
        "HOTBAR" => "hotbar",
        "VEHICLE_HEALTH" => "vehicle_health",
        "SELECTED_ITEM_NAME" => "selected_item_name",
        "EFFECTS" => "effects",
        "BOSS_OVERLAY" => "boss_overlay",
        "SLEEP_OVERLAY" => "sleep_overlay",
        "SCOREBOARD_SIDEBAR" => "scoreboard_sidebar",
        "OVERLAY_MESSAGE" => "overlay_message",
        "TITLE" => "title",
        "CHAT" => "chat",
        "TAB_LIST" => "tab_list",
        "SUBTITLE_OVERLAY" => "subtitle_overlay",
        _ => return None,
    })
}

/// A type as the file writes it (`ClientTickEvent.Post`, `Post`, or a full name), in full.
fn resolve_type(ty: &str, imported: &BTreeMap<String, String>) -> String {
    let ty: String = ty.split('<').next().unwrap_or(ty).chars().filter(|c| !c.is_whitespace()).collect();
    let (first, rest) = ty.split_once('.').map_or((ty.as_str(), ""), |(f, r)| (f, r));
    match imported.get(first) {
        Some(full) if rest.is_empty() => full.clone(),
        Some(full) => format!("{full}.{rest}"),
        None => ty.clone(),
    }
}

/// The type of a method's first parameter: a NeoForge listener's event.
fn first_param_type<'a>(method: Node, src: &'a str) -> Option<&'a str> {
    let params = method.child_by_field_name("parameters")?;
    let mut c = params.walk();
    let first = params.named_children(&mut c).find(|p| p.kind() == "formal_parameter")?;
    Some(text(first.child_by_field_name("type")?, src))
}

/// The names of the variables and parameters declared in `node`: there, a field of the same name isn't meant.
fn variables<'s>(node: Node, src: &'s str) -> BTreeSet<&'s str> {
    let mut nodes = Vec::new();
    walk(node, &mut nodes);
    let mut out = BTreeSet::new();
    for n in nodes {
        match n.kind() {
            "variable_declarator"
            | "formal_parameter"
            | "catch_formal_parameter"
            | "enhanced_for_statement"
            | "resource"
            | "instanceof_expression" => out.extend(n.child_by_field_name("name").map(|name| text(name, src))),
            "lambda_expression" => {
                out.extend(n.child_by_field_name("parameters").filter(|p| p.kind() == "identifier").map(|p| text(p, src)));
            }
            "inferred_parameters" | "type_pattern" | "record_pattern_component" => {
                let names = n
                    .named_children(&mut n.walk())
                    .filter(|c| c.kind() == "identifier")
                    .map(|c| text(c, src))
                    .collect::<Vec<_>>();
                out.extend(names);
            }
            _ => {}
        }
    }
    out
}

/// A listener's code: where it is, its parameters' names and its body.
struct Listener<'t> {
    place: Place,
    params: Vec<&'t str>,
    body: Node<'t>,
    /// The names of the variables it can use, and of them the ones declared in it.
    variables: Rc<BTreeSet<&'t str>>,
    declared: Rc<BTreeSet<&'t str>>,
}

impl<'t> Listener<'t> {
    fn of_method(method: Method<'t>, own: &Own<'t>) -> Option<Self> {
        let variables = Rc::new(variables(method.node, own.files[method.place.file].text));
        let declared = variables.clone();
        Some(Listener { place: method.place, params: method.params(own)?, body: method.body, variables, declared })
    }
}

/// Finds the listeners of one file.
struct Finder<'t> {
    own: &'t Own<'t>,
    file: usize,
    /// The bodies of the file's classes, and its methods, each before what is in it.
    bodies: Vec<(std::ops::Range<usize>, Option<usize>)>,
    methods: Vec<Node<'t>>,
    /// The variables of the methods looked at so far, by where they start.
    known: std::cell::RefCell<BTreeMap<usize, Rc<BTreeSet<&'t str>>>>,
}

impl<'t> Finder<'t> {
    /// `nodes` are all the file's.
    fn new(own: &'t Own<'t>, file: usize, nodes: &[Node<'t>]) -> Self {
        let method = |n: &&Node| matches!(n.kind(), "method_declaration" | "constructor_declaration" | "static_initializer");
        let methods = nodes.iter().filter(method).copied().collect();
        Finder { own, file, bodies: own.bodies(file, nodes), methods, known: Default::default() }
    }

    fn src(&self) -> &'t str {
        self.own.files[self.file].text
    }

    fn place(&self, node: Node) -> Place {
        let class = self.bodies.iter().rev().find(|(range, _)| range.contains(&node.start_byte())).and_then(|(_, c)| *c);
        Place { file: self.file, class }
    }

    /// The same for another file.
    fn of(&self, file: usize) -> Finder<'t> {
        let mut nodes = Vec::new();
        walk(self.own.files[file].tree.root_node(), &mut nodes);
        Finder::new(self.own, file, &nodes)
    }

    /// The variables a listener given in `node` can use: those of the method around it.
    fn variables(&self, node: Node<'t>) -> Rc<BTreeSet<&'t str>> {
        let around = self.methods.iter().rev().find(|m| m.byte_range().contains(&node.start_byte())).copied().unwrap_or(node);
        self.known.borrow_mut().entry(around.start_byte()).or_insert_with(|| Rc::new(variables(around, self.src()))).clone()
    }

    /// The method that a method reference names.
    fn referenced(&self, reference: Node<'t>, takes: Option<usize>) -> Option<Method<'t>> {
        if java::height(reference, java::MAX_HEIGHT + 1) > java::MAX_HEIGHT {
            return None;
        }
        self.own.referenced(self.place(reference), reference, takes, &self.variables(reference))
    }

    /// The code of a listener that takes `takes` arguments, if that is known: a lambda, a method reference,
    /// or a method itself.
    fn listener(&self, listener: Node<'t>, takes: Option<usize>) -> Option<Listener<'t>> {
        let src = self.src();
        match listener.kind() {
            "lambda_expression" => {
                let params = listener.child_by_field_name("parameters")?;
                // `client -> ...`, `(context, counter) -> ...`, or typed `(MinecraftClient client) -> ...`.
                let names = match params.kind() {
                    "identifier" => vec![text(params, src)],
                    _ => {
                        let mut c = params.walk();
                        params
                            .named_children(&mut c)
                            .filter_map(|p| match p.kind() {
                                "identifier" => Some(text(p, src)),
                                "formal_parameter" => p.child_by_field_name("name").map(|n| text(n, src)),
                                _ => None,
                            })
                            .collect()
                    }
                };
                Some(Listener {
                    place: self.place(listener),
                    params: names,
                    body: listener.child_by_field_name("body")?,
                    variables: self.variables(listener),
                    declared: Rc::new(variables(listener, src)),
                })
            }
            "method_reference" => Listener::of_method(self.referenced(listener, takes)?, self.own),
            "method_declaration" => {
                let body = listener.child_by_field_name("body")?;
                Listener::of_method(Method { place: self.place(listener), node: listener, body }, self.own)
            }
            _ => None,
        }
    }
}

/// NeoForge listeners in a file: `@SubscribeEvent` methods, and the listeners given to
/// `addListener(...)` (a method reference, a lambda with a typed parameter, or after
/// `Event.class`). Each with the event's full name.
fn neoforge_listeners<'t>(nodes: &[Node<'t>], finder: &Finder<'t>) -> Vec<(String, Node<'t>)> {
    let own = finder.own;
    let (src, imported) = (finder.src(), &own.imports[finder.file]);
    let mut out = Vec::new();
    for &n in nodes {
        match n.kind() {
            "method_declaration" => {
                let subscribed = n.children(&mut n.walk()).find(|c| c.kind() == "modifiers").is_some_and(|m| {
                    let mut c = m.walk();
                    m.named_children(&mut c).any(|a| {
                        matches!(a.kind(), "marker_annotation" | "annotation")
                            && a.child_by_field_name("name")
                                .is_some_and(|x| text(x, src).rsplit('.').next() == Some("SubscribeEvent"))
                    })
                });
                if let Some(ty) = first_param_type(n, src).filter(|_| subscribed) {
                    out.push((resolve_type(ty, imported), n));
                }
            }
            "method_invocation" if n.child_by_field_name("name").map(|x| text(x, src)) == Some("addListener") => {
                let Some(args) = n.child_by_field_name("arguments") else { continue };
                let mut c = args.walk();
                let args: Vec<Node> = args.named_children(&mut c).collect();
                let Some(&listener) = args.last() else { continue };
                let class_arg =
                    args.iter().find(|a| a.kind() == "class_literal").and_then(|a| a.named_child(0)).map(|t| text(t, src));
                let ty = class_arg.map(|ty| resolve_type(ty, imported)).or_else(|| match listener.kind() {
                    "lambda_expression" => {
                        let params = listener.child_by_field_name("parameters")?;
                        let mut c = params.walk();
                        let first = params.named_children(&mut c).find(|p| p.kind() == "formal_parameter")?;
                        Some(resolve_type(text(first.child_by_field_name("type")?, src), imported))
                    }
                    "method_reference" => {
                        let Method { place, node, .. } = finder.referenced(listener, Some(1))?;
                        Some(resolve_type(first_param_type(node, own.files[place.file].text)?, &own.imports[place.file]))
                    }
                    _ => None,
                });
                if let Some(ty) = ty {
                    out.push((ty, listener));
                }
            }
            _ => {}
        }
    }
    out
}

/// Minecraft's own `InputConstants.KEY_LSHIFT`, all that 26.3 and later have → `key.keyboard.left.shift`.
fn input_key_name(name: &str) -> Option<String> {
    let numbered = |rest: &str| (!rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())).then_some(());
    let key = match name {
        "RETURN" => "enter",
        "NUMPADENTER" => "keypad.enter",
        "NUMPADCOMMA" => "keypad.comma",
        "NUMPADEQUALS" => "keypad.equal",
        "ADD" => "keypad.add",
        "MULTIPLY" => "keypad.multiply",
        "LSHIFT" => "left.shift",
        "RSHIFT" => "right.shift",
        "LCONTROL" => "left.control",
        "RCONTROL" => "right.control",
        "LALT" => "left.alt",
        "RALT" => "right.alt",
        "LGUI" => "left.win",
        "RGUI" => "right.win",
        "LBRACKET" => "left.bracket",
        "RBRACKET" => "right.bracket",
        "GRAVE" => "grave.accent",
        "EQUALS" => "equal",
        "PAGEUP" => "page.up",
        "PAGEDOWN" => "page.down",
        "CAPSLOCK" => "caps.lock",
        "SCROLLLOCK" => "scroll.lock",
        "NUMLOCK" => "num.lock",
        "PRINTSCREEN" => "print.screen",
        "ESCAPE" | "SPACE" | "TAB" | "BACKSPACE" | "DELETE" | "INSERT" | "HOME" | "END" | "PAUSE" | "UP" | "DOWN" | "LEFT"
        | "RIGHT" | "MINUS" | "COMMA" | "PERIOD" | "SLASH" | "BACKSLASH" | "SEMICOLON" | "APOSTROPHE" => name,
        _ if name.len() == 1 => name,
        _ if name.strip_prefix('F').and_then(numbered).is_some() => name,
        _ => {
            let digit = name.strip_prefix("NUMPAD").filter(|rest| rest.len() == 1 && numbered(rest).is_some())?;
            return Some(format!("key.keyboard.keypad.{digit}"));
        }
    };
    Some(format!("key.keyboard.{}", key.to_ascii_lowercase()))
}

/// `GLFW.GLFW_KEY_LEFT_SHIFT` → `key.keyboard.left.shift`, as Controls names keys.
pub fn glfw_key_name(constant: &str) -> Option<String> {
    if let Some((class, name)) = constant.rsplit_once('.')
        && class.rsplit('.').next() == Some("InputConstants")
        && let Some(name) = name.strip_prefix("KEY_")
    {
        return input_key_name(name);
    }
    let name = constant.rsplit('.').next()?.strip_prefix("GLFW_KEY_")?;
    if name == "UNKNOWN" {
        return Some("key.keyboard.unknown".into());
    }
    let name = name.to_ascii_lowercase();
    let name = match name.strip_prefix("kp_") {
        Some(rest) => format!("keypad.{rest}"),
        None => name,
    };
    Some(format!("key.keyboard.{}", name.replace('_', ".")))
}

fn parser() -> Parser {
    let mut p = Parser::new();
    p.set_language(&tree_sitter_java::LANGUAGE.into()).expect("the Java grammar loads");
    p
}

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

/// `node` and everything in it, each before what is in it, in the order of the file. A loop, since
/// Java nested deep enough would overflow the stack.
fn walk<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    let mut c = node.walk();
    loop {
        out.push(c.node());
        if c.goto_first_child() {
            continue;
        }
        while !c.goto_next_sibling() {
            if !c.goto_parent() {
                return;
            }
        }
    }
}

/// The simple names a file imports, to their full names.
fn imports(root: Node, src: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut c = root.walk();
    for node in root.children(&mut c) {
        if node.kind() == "import_declaration" {
            let full = text(node, src).trim_start_matches("import").trim().trim_end_matches(';').trim();
            if let Some(simple) = full.rsplit('.').next().filter(|s| *s != "*" && !full.starts_with("static")) {
                out.insert(simple.to_string(), full.to_string());
            }
        }
    }
    out
}

/// What the converter must know of all files before it reads their listeners.
#[derive(Default)]
struct Overview<'s> {
    /// Key mappings made with `new KeyMapping("key...", ..., GLFW.GLFW_KEY_X, ...)` (or Yarn's `KeyBinding`):
    /// the variable or field it is kept in → its lang key, by file; and lang key → default key.
    keys: BTreeMap<String, BTreeMap<usize, String>>,
    key_defaults: BTreeMap<String, String>,
    /// The names of the classes that others extend, also ones without a name: `new Screen(title) { ... }`.
    extended: BTreeSet<&'s str>,
}

fn overview<'s>(files: &'s [Source]) -> Overview<'s> {
    let mut out = Overview::default();
    let Overview { keys: vars, key_defaults: defaults, extended } = &mut out;
    for (file, Source { text: src, tree, .. }) in files.iter().enumerate() {
        let mut nodes = Vec::new();
        walk(tree.root_node(), &mut nodes);
        for node in nodes {
            if node.kind() == "superclass" {
                extended.extend(node.named_child(0).map(|t| own::simple(text(t, src))));
            }
            if node.kind() != "object_creation_expression" {
                continue;
            }
            let ty = node.child_by_field_name("type").map(|t| text(t, src)).unwrap_or("");
            if node.named_children(&mut node.walk()).any(|c| c.kind() == "class_body") {
                extended.insert(own::simple(ty));
            }
            if !matches!(ty.rsplit('.').next(), Some("KeyMapping" | "KeyBinding")) {
                continue;
            }
            let Some(args) = node.child_by_field_name("arguments") else { continue };
            let mut c = args.walk();
            let args: Vec<Node> = args.named_children(&mut c).collect();
            let Some(lang) =
                args.first().filter(|a| a.kind() == "string_literal").map(|a| text(*a, src).trim_matches('"').to_string())
            else {
                continue;
            };
            if let Some(key) = args.iter().find_map(|a| glfw_key_name(text(*a, src))) {
                defaults.insert(lang.clone(), key);
            }
            // The variable it is kept in: `NAME = new KeyMapping(...)`, maybe inside a registration call.
            let mut up = node.parent();
            while let Some(p) = up {
                match p.kind() {
                    "variable_declarator" => {
                        if let Some(n) = p.child_by_field_name("name") {
                            vars.entry(text(n, src).to_string()).or_default().insert(file, lang.clone());
                        }
                        break;
                    }
                    "assignment_expression" => {
                        if let Some(l) = p.child_by_field_name("left") {
                            let name = text(l, src).rsplit('.').next().unwrap_or("").to_string();
                            vars.entry(name).or_default().insert(file, lang.clone());
                        }
                        break;
                    }
                    "block" | "class_body" => break,
                    _ => up = p.parent(),
                }
            }
        }
    }
    out
}

/// The most code one mod's listeners may become, in bytes; what comes after it is left out. The same Java
/// can be written many times: a listener inside others is part of each one's code.
const MAX_CODE: usize = 4 << 20;
/// Written in place of a listener's or a command's code once that is reached.
const LEFT_OUT: &str = "// TODO: code left out here, since this mod's converted code is too long. Port it by hand.";

fn code_size(lines: &[String]) -> usize {
    lines.iter().map(|l| l.len() + 1).sum()
}

/// Converts what it can of `files`. `key_id` turns a key mapping's lang key into the id the
/// generator registers it under.
pub fn convert(library: &Library, files: &[JavaFile], key_id: &dyn Fn(&str) -> String) -> Converted {
    let mut parser = parser();
    let files: Vec<Source> =
        files.iter().filter_map(|f| Some(Source { path: &f.path, text: &f.text, tree: parser.parse(&f.text, None)? })).collect();
    let Overview { keys, key_defaults, extended } = overview(&files);
    let own = Own::new(&files, files.iter().map(|f| imports(f.tree.root_node(), f.text)).collect(), &extended);
    let nodes = state::nodes(&own);
    let mut state = State::new(&own, &nodes);
    let config = Config::new(&own, &nodes);
    // Which of the mod's variables only converted code changes shows once that code is written; without the
    // others, less of it may be.
    let mut rounds = 0;
    let mut stale = std::collections::BTreeSet::new();
    loop {
        own.start_again();
        let classes = classes::ready(&own, &nodes, &|class| config.has(class) || own.classes()[class].mixin, &|field| {
            state.variable(field).is_some() || config.option(field).is_some()
        });
        // At last without the classes: then nothing depends on what else is converted.
        let known = (rounds < MAX_ROUNDS).then_some((&classes, &stale));
        let of = Mod { own: &own, keys: &keys, key_id, state: &state, config: &config, classes: known };
        let (mut out, written) = listeners(library, of, &nodes);
        let more: Vec<_> = State::stale(&own, &nodes, &written, &classes).into_iter().filter(|f| !stale.contains(f)).collect();
        if !state.check(&own, &nodes, &written) && more.is_empty() {
            out.keys = keys.values().flat_map(|kept| kept.values().cloned()).collect();
            out.key_defaults = key_defaults;
            out.variables = state.declarations().collect();
            out.settings = config.settings().collect();
            let (mut files, names) = classes.files(written.used.iter().copied());
            for block in out.hooks.values_mut().chain(out.sunrise.values_mut()).flatten() {
                block.lines.iter_mut().for_each(|line| *line = names.written(line));
                files.draws |= block.lines.iter().any(|line| line.contains("classes::Graphics::new("));
            }
            out.classes = files;
            return out;
        }
        stale.extend(more);
        rounds += 1;
        if rounds == MAX_ROUNDS {
            state.give_up();
        }
    }
}

/// How many times a mod's listeners are converted to find out which of its variables the port can have.
const MAX_ROUNDS: usize = 8;

/// Converts all listeners once, and what became of their code.
fn listeners<'t>(library: &Library, of: Mod<'t>, nodes: &[Vec<Node<'t>>]) -> (Converted, Written) {
    let own = of.own;
    let files = own.files;
    let mut out = Converted::default();
    let mut written = Written::default();
    // Each listener's code as Sunrise has it, and the hooks where that differs from Horizon's.
    let mut sunrise_hooks: BTreeMap<String, Vec<Block>> = BTreeMap::new();
    let mut sunrise_differs = std::collections::BTreeSet::new();
    let mut room = MAX_CODE;
    // A method both subscribed and given to addListener is converted once.
    let mut done_bodies = BTreeSet::new();

    for (i, (Source { text: src, .. }, nodes)) in files.iter().zip(nodes).enumerate() {
        let (finder, imported) = (Finder::new(own, i, nodes), &own.imports[i]);
        // Every listener found, with its shape and the condition its code runs under (on Horizon,
        // and on Sunrise, whose HUD layers differ).
        let mut found: Vec<(HookShape, Option<String>, Option<String>, Node)> = Vec::new();
        // Only around that layer: the hook fires for each.
        let guard = |l: &str| format!("event.layer.ends_with(\"{l}\")");
        for call in nodes.iter().filter(|n| n.kind() == "method_invocation") {
            let Some(name) = call.child_by_field_name("name").map(|n| text(n, src)) else { continue };
            let Some(object) = call.child_by_field_name("object") else { continue };
            let (shape, layer, listener) = if name == "register" && object.kind() == "field_access" {
                // `ClientTickEvents.END_CLIENT_TICK.register(listener)`
                let (Some(class), Some(field)) = (object.child_by_field_name("object"), object.child_by_field_name("field"))
                else {
                    continue;
                };
                let class = text(class, src);
                let full = imported.get(class).map(String::as_str).unwrap_or(class);
                if COMMANDS.contains(&full) && text(field, src) == "EVENT" {
                    // `ClientCommandRegistrationCallback.EVENT.register((dispatcher, context) -> ...)`
                    let Some(args) = call.child_by_field_name("arguments") else { continue };
                    let mut c = args.walk();
                    let Some(listener) = args.named_children(&mut c).next() else { continue };
                    let given = (i, listener.start_byte());
                    let Some(listener) = finder.listener(listener, Some(2)) else { continue };
                    written.given.push(given);
                    let path = files[listener.place.file].path;
                    let found = commands::commands(of, listener.body, &finder.of(listener.place.file), &mut room);
                    out.statements += found.seen;
                    out.converted += found.done;
                    written.add(found.written);
                    if !found.register.is_empty() {
                        let block = Block { file: path.into(), lines: found.register };
                        out.hooks.entry("register_client_commands".into()).or_default().push(block);
                    }
                    if !found.run.is_empty() {
                        out.hooks.entry("command".into()).or_default().push(Block { file: path.into(), lines: found.run });
                        // Sunrise has no `command` hook: each command carries its code.
                        out.sunrise.entry("command".into()).or_default();
                    }
                    if !found.sunrise.is_empty() {
                        let block = Block { file: path.into(), lines: found.sunrise };
                        out.sunrise.entry("register_client_commands".into()).or_default().push(block);
                    }
                    continue;
                }
                let field = text(field, src);
                let known = shape(class, field).filter(|_| EVENT_PACKAGES.contains(&full));
                let Some(shape) = known.or_else(|| library_shape(library, full, Some(field))) else { continue };
                let Some(args) = call.child_by_field_name("arguments") else { continue };
                let mut c = args.walk();
                // The last one: the phase of the event it is for can come first.
                let Some(listener) = args.named_children(&mut c).last() else { continue };
                // The hook hears players' messages too, which these events don't.
                let game = class.ends_with("ClientReceiveMessageEvents") && matches!(field, "GAME" | "ALLOW_GAME");
                if game && !shape.kept {
                    let guard = Some("event.system".to_string());
                    found.push((shape, guard.clone(), guard, listener));
                    continue;
                }
                (shape, None, listener)
            } else {
                // `HudElementRegistry.attachElementBefore(VanillaHudElements.CHAT, id, element)`
                let class = text(object, src);
                if imported.get(class).map(String::as_str) != Some(HUD_REGISTRY) {
                    continue;
                }
                let Some(found) = hud_element(*call, name, src) else { continue };
                found
            };
            found.push((shape, layer.map(|(h, _)| guard(h)), layer.map(|(_, s)| guard(s)), listener));
        }
        for (event, listener) in neoforge_listeners(nodes, &finder) {
            let known = neoforge_shape(&event);
            if let Some((shape, guard)) = known.or_else(|| Some((library_shape(library, &library_name(&event), None)?, None))) {
                found.push((shape, guard.map(str::to_string), guard.map(str::to_string), listener));
            }
        }
        // The code of mixins, after that of events, with what is only known of that.
        let mixins = mixin::injected(library, nodes, &finder);
        let events = found.len();
        for m in &mixins {
            let layer = m.layer.map(guard);
            found.push((m.shape, layer.clone(), layer, m.method));
        }
        for (at, (shape, guard, sunrise_guard, listener)) in found.into_iter().enumerate() {
            let mixin = at.checked_sub(events).map(|at| &mixins[at]);
            let takes = (!shape.kept && mixin.is_none()).then_some(shape.params.len());
            let given = (i, listener.start_byte());
            let Some(listener) = finder.listener(listener, takes) else { continue };
            written.given.push(given);
            let (path, body) = (files[listener.place.file].path, listener.body);
            if !done_bodies.insert((shape.hook, guard.clone(), listener.place.file, body.start_byte())) {
                continue;
            }
            let seen = if shape.kept { &mut out.kept } else { &mut out.statements };
            if room == 0 {
                let block = Block { file: path.into(), lines: vec![LEFT_OUT.to_string()] };
                sunrise_hooks.entry(shape.hook.into()).or_default().push(block.clone());
                out.hooks.entry(shape.hook.into()).or_default().push(block);
                *seen += 1;
                continue;
            }
            let guarded = |guard: Option<String>, lines: Vec<String>| match guard {
                Some(guard) => std::iter::once(format!("if {guard} {{"))
                    .chain(lines.into_iter().map(|l| format!("    {l}")))
                    .chain(std::iter::once("}".to_string()))
                    .collect(),
                None => lines,
            };
            let translator = || {
                let t = Translator::new(of, &listener, shape);
                if let Some(m) = mixin { t.in_mixin(&listener, &m.roles, m.fields) } else { t }
            };
            let from = |mut lines: Vec<String>| {
                lines.splice(0..0, mixin.map(|m| format!("// {}:", m.from)));
                lines
            };
            let mut t = translator();
            let lines = from(guarded(guard, t.body(body)));
            *seen += t.seen;
            out.converted += t.done;
            written.add(t.written);
            // Code about HUD layers again, as Sunrise has them.
            let sunrise = if matches!(shape.hook, "gui_layer_pre" | "gui_layer_post") {
                let mut t = translator().for_sunrise();
                let lines = from(guarded(sunrise_guard, t.body(body)));
                written.add(t.written);
                lines
            } else {
                lines.clone()
            };
            room = room.saturating_sub(code_size(&lines));
            let hook = shape.hook.to_string();
            if sunrise != lines {
                sunrise_differs.insert(hook.clone());
            }
            sunrise_hooks.entry(hook.clone()).or_default().push(Block { file: path.into(), lines: sunrise });
            out.hooks.entry(hook).or_default().push(Block { file: path.into(), lines });
        }
    }
    // A hook whose code reads otherwise on Sunrise gets all of its blocks, as Sunrise has them.
    for hook in sunrise_differs {
        if let Some(blocks) = sunrise_hooks.remove(&hook) {
            out.sunrise.insert(hook, blocks);
        }
    }
    (out, written)
}

#[cfg(test)]
mod tests;
