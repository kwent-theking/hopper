//! Mixins: finds the methods that a mod puts into Minecraft's own code, and the hook that runs at the same
//! moment. Where that is sure, their code is converted as a listener's is; where the library only has a hook
//! for the method they are in, it is kept there as Java.

use super::own::simple;
use super::{Finder, HookShape, Role, library_name, library_shape, resolve_type, text, walk};
use crate::builds::Target;
use crate::library::Library;
use tree_sitter::Node;

/// The annotations that put a method's code into another, Mixin's own and MixinExtras'.
const KINDS: &[&str] = &[
    "Inject",
    "Redirect",
    "Overwrite",
    "ModifyArg",
    "ModifyArgs",
    "ModifyConstant",
    "ModifyExpressionValue",
    "ModifyReturnValue",
    "ModifyVariable",
    "WrapMethod",
    "WrapOperation",
    "WrapWithCondition",
];

/// A mixin's method with its hook.
pub(super) struct Injected<'t> {
    pub shape: HookShape,
    /// The HUD layer it is for.
    pub layer: Option<&'static str>,
    /// What its parameters are.
    pub roles: Vec<Role>,
    /// The fields of the class it is in that stand for something: `player` in a mixin of `Minecraft`.
    pub fields: &'static [(&'static str, Role)],
    /// Where it was: `@Inject in Minecraft.tick, at HEAD`.
    pub from: String,
    pub method: Node<'t>,
}

fn children<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    node.named_children(&mut node.walk()).collect()
}

/// The annotations of a class or a method, by their simple names.
pub(super) fn annotations<'t>(node: Node<'t>, src: &'t str) -> Vec<(&'t str, Node<'t>)> {
    let modifiers = node.child(0).filter(|m| m.kind() == "modifiers").map(children).unwrap_or_default();
    let named = modifiers.into_iter().filter(|a| matches!(a.kind(), "annotation" | "marker_annotation"));
    named.filter_map(|a| Some((simple(text(a.child_by_field_name("name")?, src)), a))).collect()
}

/// What an annotation gives for `key`; `value` also when that is left out.
fn argument<'t>(annotation: Node<'t>, key: &str, src: &str) -> Option<Node<'t>> {
    children(annotation.child_by_field_name("arguments")?).into_iter().find_map(|a| match a.kind() {
        "element_value_pair" if text(a.child_by_field_name("key")?, src) == key => a.child_by_field_name("value"),
        "element_value_pair" | "line_comment" | "block_comment" => None,
        _ => (key == "value").then_some(a),
    })
}

/// The nodes of a kind in an annotation's value.
fn all<'t>(value: Option<Node<'t>>, kind: &str) -> Vec<Node<'t>> {
    let mut nodes = Vec::new();
    if let Some(value) = value {
        walk(value, &mut nodes);
    }
    nodes.retain(|n| n.kind() == kind);
    nodes
}

/// `"tick()V"`, `"Lnet/minecraft/client/Minecraft;tick()V"` → `tick`.
fn method_name(written: &str) -> &str {
    let name = written.trim_matches('"').split(['(', ':', '*']).next().unwrap_or("");
    name.rsplit(';').next().unwrap_or(name)
}

/// The HUD layer that one of the HUD's own methods draws, where that is the same on Horizon and Sunrise.
fn layer(method: &str) -> Option<&'static str> {
    Some(match method.strip_prefix("extract").or_else(|| method.strip_prefix("render"))? {
        "Crosshair" => "crosshair",
        "ItemHotbar" => "hotbar",
        "Effects" => "effects",
        "BossOverlay" => "boss_overlay",
        "SleepOverlay" => "sleep_overlay",
        "OverlayMessage" => "overlay_message",
        "Title" => "title",
        "Chat" => "chat",
        "ScoreboardSidebar" => "scoreboard_sidebar",
        "SelectedItemName" => "selected_item_name",
        "VehicleHealth" => "vehicle_health",
        _ => return None,
    })
}

/// The hook that runs exactly where an `@Inject` does, and its HUD layer. `draws`: the method it is in gets
/// the HUD's draw context. `cancels`: it can leave out what that method does.
fn rules(class: &str, method: &str, at: &str, draws: bool, cancels: bool) -> Option<(HookShape, Option<&'static str>)> {
    let start = match at {
        "HEAD" => true,
        "RETURN" | "TAIL" => false,
        _ => return None,
    };
    let listens = |hook| Some((HookShape { hook, ..HookShape::default() }, None));
    let can_cancel = |hook| HookShape { hook, flow: true, cancel: true, ..HookShape::default() };
    match (class, method) {
        // Fabric's own events for these moments are such mixins.
        ("net.minecraft.client.Minecraft", "tick") if !(start && cancels) => {
            listens(if start { "client_tick_pre" } else { "client_tick_post" })
        }
        ("net.minecraft.client.multiplayer.ClientPacketListener", "handleLogin") if !start => listens("client_player_logging_in"),
        // The whole HUD. Before 26.2 this was in `Gui`, whose method of that name has no draw context now.
        ("net.minecraft.client.gui.Hud" | "net.minecraft.client.gui.Gui", "extractRenderState" | "render") if draws => {
            match (start, cancels) {
                (false, _) => listens("render_gui_post"),
                (true, true) => Some((can_cancel("render_gui_pre"), None)),
                // The first layer: Horizon's hook before the HUD has nothing to draw with.
                (true, false) => Some((can_cancel("gui_layer_pre"), Some("crosshair"))),
            }
        }
        ("net.minecraft.client.gui.Hud" | "net.minecraft.client.gui.Gui", _) if draws => {
            let layer = Some(layer(method)?);
            Some(if start {
                (can_cancel("gui_layer_pre"), layer)
            } else {
                (HookShape { hook: "gui_layer_post", ..HookShape::default() }, layer)
            })
        }
        _ => None,
    }
}

/// The library's hook for the method a mixin is in, for the start or the end of it as the mixin is.
fn kept(library: &Library, class: &str, method: &str, at: &str) -> Option<HookShape> {
    let shape = library_shape(library, class, Some(method))?;
    let other = match at {
        "HEAD" => shape.hook.strip_suffix("_post").map(|name| format!("{name}_pre")),
        "RETURN" | "TAIL" => shape.hook.strip_suffix("_pre").map(|name| format!("{name}_post")),
        _ => None,
    };
    let other = other.and_then(|name| Target::Horizon.hooks().iter().find(|(hook, _)| **hook == *name));
    Some(HookShape { hook: other.map_or(shape.hook, |(hook, _)| hook), ..shape })
}

/// The methods of a file's mixins that have a hook.
pub(super) fn injected<'t>(library: &Library, nodes: &[Node<'t>], finder: &Finder<'t>) -> Vec<Injected<'t>> {
    let (src, imported) = (finder.src(), &finder.own.imports[finder.file]);
    let mut out = Vec::new();
    for class in nodes.iter().filter(|n| matches!(n.kind(), "class_declaration" | "interface_declaration")) {
        let Some((_, mixin)) = annotations(*class, src).into_iter().find(|(name, _)| *name == "Mixin") else { continue };
        let of_class = all(argument(mixin, "value", src), "class_literal");
        let of_class = of_class.into_iter().filter_map(|c| c.named_child(0));
        let targets: Vec<String> = of_class
            .map(|ty| resolve_type(text(ty, src), imported))
            .chain(all(argument(mixin, "targets", src), "string_literal").into_iter().map(|s| {
                let name = text(s, src).trim_matches('"');
                name.replace('/', ".").replace('$', ".")
            }))
            .collect();
        let methods = class.child_by_field_name("body").map(children).unwrap_or_default();
        for method in methods.into_iter().filter(|m| m.kind() == "method_declaration") {
            let Some((kind, annotation)) = annotations(method, src).into_iter().find(|(name, _)| KINDS.contains(name)) else {
                continue;
            };
            let names: Vec<&str> = if kind == "Overwrite" {
                method.child_by_field_name("name").map(|n| text(n, src)).into_iter().collect()
            } else {
                let given = all(argument(annotation, "method", src), "string_literal");
                given.into_iter().map(|s| method_name(text(s, src))).collect()
            };
            // One `@At`: more of them, and it runs more than once.
            let at = match all(argument(annotation, "at", src), "annotation")[..] {
                [at] => all(argument(at, "value", src), "string_literal").first().map(|s| text(*s, src).trim_matches('"')),
                _ => None,
            };
            let at = at.unwrap_or("");
            let params = method.child_by_field_name("parameters").map(children).unwrap_or_default();
            let types = params.iter().filter(|p| p.kind() == "formal_parameter").filter_map(|p| p.child_by_field_name("type"));
            let roles: Vec<Role> = types
                .map(|ty| match simple(text(ty, src)) {
                    "GuiGraphicsExtractor" | "GuiGraphics" => Role::Draw,
                    "CallbackInfo" => Role::Callback,
                    _ => Role::Other,
                })
                .collect();
            let body = method.child_by_field_name("body").map_or("", |b| text(b, src));
            let (draws, cancels) = (roles.contains(&Role::Draw), body.contains(".cancel()"));
            for (target, name) in targets.iter().flat_map(|t| names.iter().map(move |n| (t, *n))) {
                // Of several targets, one alone may be what the hook has.
                let sure = kind == "Inject" && targets.len() == 1 && argument(annotation, "slice", src).is_none();
                let known = rules(target, name, at, draws, cancels).filter(|_| sure);
                let Some((shape, layer)) = known.or_else(|| Some((kept(library, &library_name(target), name, at)?, None))) else {
                    continue;
                };
                let place = if at.is_empty() { String::new() } else { format!(", at {at}") };
                let class = library_name(target);
                let from = format!("@{kind} in {}.{name}{place}", class.rsplit('.').next().unwrap_or(&class));
                let fields: &[_] = match target.as_str() {
                    "net.minecraft.client.Minecraft" => &[("player", Role::Player), ("level", Role::Level)],
                    _ => &[],
                };
                out.push(Injected { shape, layer, roles: roles.clone(), fields, from, method });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::*;

    /// The hooks that a mixin's code goes in, with its lines. `head` has the annotations of its class.
    fn run(head: &str, members: &str) -> Converted {
        let text = format!(
            r#"
package demo;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.Hud;
import net.minecraft.client.multiplayer.ClientPacketListener;
{head}
abstract class DemoMixin {{
    {members}
}}"#
        );
        let files = [JavaFile { path: "DemoMixin.java".into(), text }];
        convert(crate::library::whole(), &files, &crate::generate::key_id)
    }

    fn lines<'c>(c: &'c Converted, hook: &str) -> &'c [String] {
        c.hooks.get(hook).map_or(&[], |blocks| &blocks[0].lines)
    }

    const SAY: &str = "this.player.sendSystemMessage(Component.literal(\"Hi\"));";
    const SAYS: &str = "let _ = host.chat_line(Text::literal(\"Hi\"));";

    #[test]
    fn the_client_tick() {
        let members = |at: &str| {
            format!(
                r#"
    @Shadow @Nullable public LocalPlayer player;
    @Shadow private int rightClickDelay;
    @Unique private int ticks;
    @Inject(method = "tick()V", at = @At({at}))
    private void demo$tick(CallbackInfo ci) {{
        if (player == null) return;
        ticks++;
        if (ticks == 20) {SAY}
        rightClickDelay = 0;
        demo$greet((Minecraft) (Object) this);
    }}
    @Unique private void demo$greet(Minecraft client) {{ if (client.player != null) {SAY} }}"#
            )
        };
        let after = run("@Mixin(Minecraft.class)", &members("\"RETURN\""));
        assert_eq!(
            lines(&after, "client_tick_post"),
            [
                "// @Inject in Minecraft.tick, at RETURN:",
                "if host.local_player().is_none() {",
                "    return;",
                "}",
                "TICKS.fetch_add(1, Relaxed);",
                "if TICKS.load(Relaxed) == 20 {",
                &format!("    {SAYS}"),
                "}",
                "// TODO (Java): rightClickDelay = 0;",
                "// demo$greet((Minecraft) (Object) this):",
                "{",
                "    if host.local_player().is_some() {",
                &format!("        {SAYS}"),
                "    }",
                "}",
            ]
        );
        assert_eq!((after.statements, after.converted, after.kept), (9, 8, 0));
        let before = run("@Mixin(value = Minecraft.class, priority = 900)", &members("value = \"HEAD\""));
        assert_eq!(before.hooks.keys().collect::<Vec<_>>(), ["client_tick_pre"]);
        // In the middle of it: only the library's hook.
        let within = run("@Mixin(Minecraft.class)", &members("value = \"INVOKE\", target = \"Lnet/minecraft/A;b()V\""));
        let kept = lines(&within, "client_tick_post");
        assert_eq!(kept[..2], ["// @Inject in Minecraft.tick, at INVOKE:", "// TODO (Java): if (player == null) return;"]);
        assert_eq!((within.statements, within.kept), (0, 5));
    }

    #[test]
    fn leaving_out_the_tick_stays_java() {
        let c = run(
            "@Mixin(Minecraft.class)",
            r#"@Inject(method = "tick", at = @At("HEAD"), cancellable = true) private void stop(CallbackInfo ci) { ci.cancel(); }"#,
        );
        assert_eq!(lines(&c, "client_tick_pre")[1..], ["// TODO (Java): ci.cancel();"]);
        assert_eq!((c.statements, c.kept), (0, 1));
    }

    #[test]
    fn the_hud_and_its_layers() {
        let inject = |method: &str, at: &str, params: &str, code: &str| {
            let head = format!("@Inject(method = \"{method}\", at = @At(\"{at}\"), cancellable = true)");
            run("@Mixin(Hud.class)", &format!("{head} private void demo({params}, CallbackInfo ci) {{ {code} }}"))
        };
        let params = "GuiGraphicsExtractor graphics, DeltaTracker counter";
        let hide = "if (!Minecraft.getInstance().isPaused()) { ci.cancel(); }";
        let c = inject("extractCrosshair", "HEAD", params, hide);
        assert_eq!(
            lines(&c, "gui_layer_pre"),
            [
                "// @Inject in Hud.extractCrosshair, at HEAD:",
                "if event.layer.ends_with(\"crosshair\") {",
                "    if !host.is_paused() {",
                "        return Flow::Cancel;",
                "    }",
                "}",
            ]
        );
        let c = inject("extractRenderState", "HEAD", params, hide);
        assert_eq!(lines(&c, "render_gui_pre")[1..], ["if !host.is_paused() {", "    return Flow::Cancel;", "}"]);
        let draw = "graphics.fill(0, 0, 10, 10, 0xFF00FF00);";
        let c = inject("extractRenderState", "TAIL", params, draw);
        assert!(lines(&c, "render_gui_post")[1].starts_with("event.draw.fill("));
        let c = inject("extractRenderState", "HEAD", params, draw);
        assert_eq!(lines(&c, "gui_layer_pre")[1], "if event.layer.ends_with(\"crosshair\") {");
        let c = inject("extractChat", "RETURN", params, draw);
        assert_eq!(lines(&c, "gui_layer_post")[1], "if event.layer.ends_with(\"chat\") {");
        // It draws only the food, which Horizon has no layer for.
        let c = inject("extractFood", "HEAD", "GuiGraphicsExtractor graphics, Player player, int y, int x", hide);
        assert_eq!(lines(&c, "gui_layer_pre")[1], format!("// TODO (Java): {hide}"));
    }

    #[test]
    fn a_method_of_the_same_name_that_draws_no_hud() {
        // `Gui.extractRenderState` since 26.2: everything, screens too.
        let c = run(
            "@Mixin(Gui.class)",
            r#"@Inject(method = "extractRenderState", at = @At("TAIL")) void demo(DeltaTracker counter, boolean a, CallbackInfo ci) { go(); }"#,
        );
        assert_eq!((c.statements, c.kept), (0, 1));
    }

    #[test]
    fn other_mixins_are_kept_where_the_library_has_a_hook() {
        let of = |annotation: &str| {
            run("@Mixin(targets = \"net.minecraft.client.Minecraft\")", &format!("{annotation} private void demo() {{ go(); }}"))
        };
        let c = of("@WrapMethod(method = \"tick\")");
        assert_eq!(lines(&c, "client_tick_post"), ["// @WrapMethod in Minecraft.tick:", "// TODO (Java): go();"]);
        let c = run(
            "@Mixin(targets = \"net/minecraft/client/gui/components/ChatComponent$1\")",
            r#"@Inject(method = "accept", at = @At("HEAD")) private void demo(CallbackInfo ci) { go(); }"#,
        );
        assert_eq!(c.hooks.values().next().unwrap()[0].lines[0], "// @Inject in ChatComponent$1.accept, at HEAD:");
        for nothing in ["@Inject(method = \"noSuchMethod\", at = @At(\"HEAD\"))", "@Shadow", "@Unique", ""] {
            assert!(of(nothing).hooks.is_empty(), "{nothing}");
        }
    }

    #[test]
    fn methods_that_stand_in_for_minecrafts_have_no_code() {
        let c = run(
            "@Mixin(Minecraft.class)",
            r#"
    @Shadow public void stop() { throw new AssertionError(); }
    @Shadow private boolean running() { return false; }
    @Shadow @Final private static int LIMIT = 0;
    @Inject(method = "tick", at = @At("HEAD")) private void demo(CallbackInfo ci) { stop(); if (LIMIT > 3) { stop(); } }"#,
        );
        assert_eq!(lines(&c, "client_tick_pre")[1..], ["// TODO (Java): stop();", "// TODO (Java): if (LIMIT > 3) { stop(); }"]);
    }
}
