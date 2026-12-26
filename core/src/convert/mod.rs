//! The converter: reads a mod's Java source and turns the code inside its Fabric and NeoForge
//! event listeners into Rust for the matching Horizon hooks, statement by statement.
//!
//! It is rule-based and small on purpose: a statement is converted only when every part of it
//! has a rule; anything else is kept as a `// TODO (Java):` comment with the original line, so
//! nothing unconverted looks finished. Key mappings declared with `new KeyMapping(...)` also give
//! their default keys to the generator.

mod commands;
mod copies;
mod java;

pub use crate::generate::{Block, Converted};
use crate::library::Library;
pub use copies::one_of_each;
use java::Translator;
use std::collections::BTreeMap;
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
    /// Something the hook has no equivalent for (a tick counter): any use stays Java.
    Other,
}

/// How a hook's listener is converted: its parameters, and what its `return`s become.
#[derive(Clone, Copy)]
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
}

/// The Fabric events the converter knows, by `Class#FIELD` (the class's simple name).
fn shape(class: &str, field: &str) -> Option<HookShape> {
    use Role::*;
    let s = |hook, params, flow, allow| Some(HookShape { hook, params, flow, allow, getters: &[], cancel: false });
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
    let shape = |hook, flow| HookShape { hook, params: &[Draw, Other], flow, allow: false, getters: &[], cancel: false };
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
        Some((HookShape { hook, params: &[Event], flow: cancel, allow: false, getters, cancel }, guard))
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

/// The method of that name in this file.
fn method_named<'t>(root: Node<'t>, name: &str, src: &str) -> Option<Node<'t>> {
    let mut nodes = Vec::new();
    walk(root, &mut nodes);
    nodes
        .into_iter()
        .find(|n| n.kind() == "method_declaration" && n.child_by_field_name("name").map(|x| text(x, src)) == Some(name))
}

/// NeoForge listeners in a file: `@SubscribeEvent` methods, and the listeners given to
/// `addListener(...)` (a method reference, a lambda with a typed parameter, or after
/// `Event.class`). Each with the event's full name.
fn neoforge_listeners<'t>(root: Node<'t>, src: &str, imported: &BTreeMap<String, String>) -> Vec<(String, Node<'t>)> {
    let mut nodes = Vec::new();
    walk(root, &mut nodes);
    let mut out = Vec::new();
    for n in nodes {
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
                let ty = class_arg.or_else(|| match listener.kind() {
                    "lambda_expression" => {
                        let params = listener.child_by_field_name("parameters")?;
                        let mut c = params.walk();
                        let first = params.named_children(&mut c).find(|p| p.kind() == "formal_parameter")?;
                        Some(text(first.child_by_field_name("type")?, src))
                    }
                    "method_reference" => {
                        first_param_type(method_named(root, text(listener, src).rsplit("::").next()?.trim(), src)?, src)
                    }
                    _ => None,
                });
                if let Some(ty) = ty {
                    out.push((resolve_type(ty, imported), listener));
                }
            }
            _ => {}
        }
    }
    out
}

/// The key of Minecraft's own `InputConstants.KEY_LSHIFT`, given as `LSHIFT` → `key.keyboard.left.shift`.
/// `None` for a name it doesn't know, so that no wrong default key is written.
fn input_key_name(name: &str) -> Option<String> {
    let key = match name {
        "RETURN" => "enter",
        "NUMPADENTER" => "keypad.enter",
        "NUMPADEQUALS" => "keypad.equal",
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
        _ => match name.as_bytes() {
            [b'A'..=b'Z' | b'0'..=b'9'] | [b'F', b'1'..=b'9'] | [b'F', b'1', b'0'..=b'9'] | [b'F', b'2', b'0'..=b'4'] => name,
            [b'N', b'U', b'M', b'P', b'A', b'D', digit @ b'0'..=b'9'] => {
                return Some(format!("key.keyboard.keypad.{}", *digit as char));
            }
            _ => return None,
        },
    };
    Some(format!("key.keyboard.{}", key.to_ascii_lowercase()))
}

/// `GLFW.GLFW_KEY_LEFT_SHIFT`, or `InputConstants.KEY_LSHIFT` → `key.keyboard.left.shift`, as Controls names keys.
pub fn glfw_key_name(constant: &str) -> Option<String> {
    if let Some((class, name)) = constant.rsplit_once(".KEY_")
        && class.rsplit('.').next() == Some("InputConstants")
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
    node.utf8_text(src.as_bytes()).unwrap_or("")
}

/// `node` and everything in it, each before what is in it, in the order of the file. A loop, since
/// Java nested deep enough would overflow the stack.
fn walk<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        out.push(n);
        let first = stack.len();
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
        stack[first..].reverse();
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

/// Key mappings made with `new KeyMapping("key...", ..., GLFW.GLFW_KEY_X, ...)` (or Yarn's
/// `KeyBinding`): the variable or field it is kept in → its lang key, and lang key → default key.
fn key_mappings(files: &[(String, &str, tree_sitter::Tree)]) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let mut vars = BTreeMap::new();
    let mut defaults = BTreeMap::new();
    for (_, src, tree) in files {
        let mut nodes = Vec::new();
        walk(tree.root_node(), &mut nodes);
        for node in nodes {
            if node.kind() != "object_creation_expression" {
                continue;
            }
            let ty = node.child_by_field_name("type").map(|t| text(t, src)).unwrap_or("");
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
                            vars.insert(text(n, src).to_string(), lang.clone());
                        }
                        break;
                    }
                    "assignment_expression" => {
                        if let Some(l) = p.child_by_field_name("left") {
                            let name = text(l, src).rsplit('.').next().unwrap_or("").to_string();
                            vars.insert(name, lang.clone());
                        }
                        break;
                    }
                    "block" | "class_body" => break,
                    _ => up = p.parent(),
                }
            }
        }
    }
    (vars, defaults)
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
pub fn convert(_library: &Library, files: &[JavaFile], key_id: &dyn Fn(&str) -> String) -> Converted {
    let mut parser = parser();
    let parsed: Vec<(String, &str, tree_sitter::Tree)> =
        files.iter().filter_map(|f| Some((f.path.clone(), f.text.as_str(), parser.parse(&f.text, None)?))).collect();
    let (key_vars, key_defaults) = key_mappings(&parsed);
    let keys = key_vars.values().cloned().collect();
    let mut out = Converted { key_defaults, keys, ..Converted::default() };
    // Each listener's code as Sunrise has it, and the hooks where that differs from Horizon's.
    let mut sunrise_hooks: BTreeMap<String, Vec<Block>> = BTreeMap::new();
    let mut sunrise_differs = std::collections::BTreeSet::new();
    let mut room = MAX_CODE;

    for (path, src, tree) in &parsed {
        let root = tree.root_node();
        let imported = imports(root, src);
        let mut nodes = Vec::new();
        walk(root, &mut nodes);
        // Every listener found, with its shape and the condition its code runs under (on Horizon,
        // and on Sunrise, whose HUD layers differ).
        let mut found: Vec<(HookShape, Option<String>, Option<String>, Node)> = Vec::new();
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
                    let Some((_, body)) = listener_body(listener, root, src) else { continue };
                    let found = commands::commands(body, root, src, &key_vars, key_id, &mut room);
                    out.statements += found.seen;
                    out.converted += found.done;
                    if !found.register.is_empty() {
                        let block = Block { file: path.clone(), lines: found.register };
                        out.hooks.entry("register_client_commands".into()).or_default().push(block);
                    }
                    if !found.run.is_empty() {
                        out.hooks.entry("command".into()).or_default().push(Block { file: path.clone(), lines: found.run });
                        // Sunrise has no `command` hook: each command carries its code.
                        out.sunrise.entry("command".into()).or_default();
                    }
                    if !found.sunrise.is_empty() {
                        let block = Block { file: path.clone(), lines: found.sunrise };
                        out.sunrise.entry("register_client_commands".into()).or_default().push(block);
                    }
                    continue;
                }
                if !EVENT_PACKAGES.contains(&full) {
                    continue;
                }
                let field = text(field, src);
                let Some(shape) = shape(class, field) else { continue };
                let Some(args) = call.child_by_field_name("arguments") else { continue };
                let mut c = args.walk();
                let Some(listener) = args.named_children(&mut c).next() else { continue };
                // The hook hears players' messages too, which these events don't.
                if class.ends_with("ClientReceiveMessageEvents") && matches!(field, "GAME" | "ALLOW_GAME") {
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
            // Only around that layer: the hook fires for each.
            let guard = |l: &str| format!("event.layer.ends_with(\"{l}\")");
            found.push((shape, layer.map(|(h, _)| guard(h)), layer.map(|(_, s)| guard(s)), listener));
        }
        for (event, listener) in neoforge_listeners(root, src, &imported) {
            if let Some((shape, guard)) = neoforge_shape(&event) {
                found.push((shape, guard.map(str::to_string), guard.map(str::to_string), listener));
            }
        }
        // A method both subscribed and given to addListener is converted once.
        let mut done_bodies = std::collections::BTreeSet::new();
        for (shape, guard, sunrise_guard, listener) in found {
            let Some((params, body)) = listener_body(listener, root, src) else { continue };
            if !done_bodies.insert(body.start_byte()) {
                continue;
            }
            if room == 0 {
                let block = Block { file: path.clone(), lines: vec![LEFT_OUT.to_string()] };
                sunrise_hooks.entry(shape.hook.into()).or_default().push(block.clone());
                out.hooks.entry(shape.hook.into()).or_default().push(block);
                out.statements += 1;
                continue;
            }
            let roles: BTreeMap<String, Role> = params.iter().zip(shape.params.iter()).map(|(p, r)| (p.clone(), *r)).collect();
            let guarded = |guard: Option<String>, lines: Vec<String>| match guard {
                Some(guard) => std::iter::once(format!("if {guard} {{"))
                    .chain(lines.into_iter().map(|l| format!("    {l}")))
                    .chain(std::iter::once("}".to_string()))
                    .collect(),
                None => lines,
            };
            let mut t = Translator::new(src, roles.clone(), &key_vars, key_id, shape);
            let lines = guarded(guard, t.body(body));
            out.statements += t.seen;
            out.converted += t.done;
            // Code about HUD layers again, as Sunrise has them.
            let sunrise = if matches!(shape.hook, "gui_layer_pre" | "gui_layer_post") {
                guarded(sunrise_guard, Translator::new(src, roles, &key_vars, key_id, shape).for_sunrise().body(body))
            } else {
                lines.clone()
            };
            room = room.saturating_sub(code_size(&lines));
            let hook = shape.hook.to_string();
            if sunrise != lines {
                sunrise_differs.insert(hook.clone());
            }
            sunrise_hooks.entry(hook.clone()).or_default().push(Block { file: path.clone(), lines: sunrise });
            out.hooks.entry(hook).or_default().push(Block { file: path.clone(), lines });
        }
    }
    // A hook whose code reads otherwise on Sunrise gets all of its blocks, as Sunrise has them.
    for hook in sunrise_differs {
        if let Some(blocks) = sunrise_hooks.remove(&hook) {
            out.sunrise.insert(hook, blocks);
        }
    }
    out
}

/// A listener's parameter names and body: a lambda's, or the method a method reference names.
pub(super) fn listener_body<'t>(listener: Node<'t>, root: Node<'t>, src: &str) -> Option<(Vec<String>, Node<'t>)> {
    match listener.kind() {
        "lambda_expression" => {
            let params = listener.child_by_field_name("parameters")?;
            // `client -> ...`, `(context, counter) -> ...`, or typed `(MinecraftClient client) -> ...`.
            let names = match params.kind() {
                "identifier" => vec![text(params, src).to_string()],
                _ => {
                    let mut c = params.walk();
                    params
                        .named_children(&mut c)
                        .filter_map(|p| match p.kind() {
                            "identifier" => Some(text(p, src).to_string()),
                            "formal_parameter" => p.child_by_field_name("name").map(|n| text(n, src).to_string()),
                            _ => None,
                        })
                        .collect()
                }
            };
            Some((names, listener.child_by_field_name("body")?))
        }
        "method_reference" | "method_declaration" => {
            // `this::onTick`, `MyMod::onTick`: the method of that name in this file; or a
            // NeoForge `@SubscribeEvent` method itself.
            let method = if listener.kind() == "method_declaration" {
                listener
            } else {
                method_named(root, text(listener, src).rsplit("::").next()?.trim(), src)?
            };
            let mut names = Vec::new();
            if let Some(ps) = method.child_by_field_name("parameters") {
                let mut c = ps.walk();
                for p in ps.named_children(&mut c) {
                    if let Some(n) = p.child_by_field_name("name") {
                        names.push(text(n, src).to_string());
                    }
                }
            }
            Some((names, method.child_by_field_name("body")?))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
