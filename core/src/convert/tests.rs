use super::*;

fn key_id(lang: &str) -> String {
    crate::generate::key_id(lang)
}

fn run(java: &str) -> Converted {
    let files = [JavaFile { path: "Test.java".into(), text: java.into() }];
    convert(&Library::default(), &files, &key_id)
}

#[test]
fn key_loop_in_a_tick() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.minecraft.client.KeyMapping;
import org.lwjgl.glfw.GLFW;

public class Keys {
    public static final KeyMapping OPEN_CONFIG = new KeyMapping("key.showfps.open_config", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_N, KeyMapping.Category.MISC);

    public static void register() {
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (OPEN_CONFIG.consumeClick()) {
                client.gui.setScreen(new ConfigScreen(null));
            }
        });
    }
}"#);
    assert_eq!(c.key_defaults["key.showfps.open_config"], "key.keyboard.n");
    assert!(c.keys.contains("key.showfps.open_config"));
    let lines = &c.hooks["client_tick_post"][0].lines;
    assert_eq!(lines[0], "while host.consume_click(ID, \"open_config\") {");
    assert_eq!(lines[1], "    // TODO (Java): client.gui.setScreen(new ConfigScreen(null));");
    assert_eq!(lines[2], "}");
    assert_eq!((c.statements, c.converted), (2, 1));
}

#[test]
fn chat_and_null_checks() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
class A {
    void init() {
        ClientTickEvents.END_CLIENT_TICK.register(this::tick);
    }
    private void tick(MinecraftClient client) {
        if (client.player == null) return;
        int count = 0;
        count++;
        client.player.sendMessage(Text.literal("Count: " + count), false);
        client.player.networkHandler.sendChatCommand("spawn");
    }
}"#);
    let lines = &c.hooks["client_tick_post"][0].lines;
    assert_eq!(
        lines,
        &[
            "if host.local_player().is_none() {",
            "    return;",
            "}",
            "let mut count = 0;",
            "count += 1;",
            "let _ = host.chat_line(Text::literal(format!(\"{}{}\", \"Count: \", count)));",
            "let _ = host.send_chat(&format!(\"/{}\", \"spawn\"));",
        ]
    );
    assert_eq!(c.statements, c.converted);
}

#[test]
fn hud_drawing_and_messages() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.fabricmc.fabric.api.client.message.v1.ClientReceiveMessageEvents;
class B {
    void init() {
        HudRenderCallback.EVENT.register((context, tickCounter) -> {
            context.fill(2, 2, 50, 12, 0x80000000);
            context.drawString(font, "Hello", 4, 4, 0xFFFFFFFF, true);
        });
        ClientReceiveMessageEvents.ALLOW_GAME.register((message, overlay) -> {
            if (overlay) return false;
            return true;
        });
    }
}"#);
    let hud = &c.hooks["render_gui_post"][0].lines;
    assert_eq!(
        hud[0],
        "event.draw.fill([(2) as f32, (2) as f32, (50) as f32 - (2) as f32, (12) as f32 - (2) as f32], 0x80000000);"
    );
    assert_eq!(hud[1], "event.draw.text(\"Hello\", [(4) as f32, (4) as f32], 0xFFFFFFFF, true);");
    let chat = &c.hooks["client_chat_received"][0].lines;
    let only_game = [
        "if event.system {",
        "    if event.overlay {",
        "        return Flow::Cancel;",
        "    }",
        "    return Flow::Continue;",
        "}",
    ];
    assert_eq!(chat, &only_game);
}

#[test]
fn glfw_names() {
    assert_eq!(glfw_key_name("GLFW.GLFW_KEY_LEFT_SHIFT").as_deref(), Some("key.keyboard.left.shift"));
    assert_eq!(glfw_key_name("GLFW_KEY_KP_1").as_deref(), Some("key.keyboard.keypad.1"));
    assert_eq!(glfw_key_name("GLFW_KEY_F3").as_deref(), Some("key.keyboard.f3"));
    assert_eq!(glfw_key_name("x"), None);
    // Minecraft's own names, all that 26.3 and later have.
    let named = |name: &str| glfw_key_name(&format!("InputConstants.KEY_{name}"));
    assert_eq!(named("GRAVE").as_deref(), Some("key.keyboard.grave.accent"));
    assert_eq!(named("R").as_deref(), Some("key.keyboard.r"));
    assert_eq!(named("F12").as_deref(), Some("key.keyboard.f12"));
    assert_eq!(named("NUMPAD4").as_deref(), Some("key.keyboard.keypad.4"));
    assert_eq!((named("SOMETHING"), named("FN"), glfw_key_name("Mine.KEY_R")), (None, None, None));
}

#[test]
fn hud_elements_by_layer() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
class C {
    void init() {
        HudElementRegistry.attachElementBefore(VanillaHudElements.CHAT, Identifier.fromNamespaceAndPath("x", "y"), this::draw);
        HudElementRegistry.addLast(Identifier.fromNamespaceAndPath("x", "z"), (graphics, delta) -> graphics.fill(0, 0, 4, 4, 0xFF000000));
    }
    private void draw(GuiGraphicsExtractor graphics, DeltaTracker deltaTracker) {
        if (!enabled) return;
        graphics.fill(1, 1, 2, 2, 0xFFFFFFFF);
    }
}"#);
    let pre = &c.hooks["gui_layer_pre"][0].lines;
    assert_eq!(pre[0], "if event.layer.ends_with(\"chat\") {");
    assert_eq!(pre[1], "    // TODO (Java): if (!enabled) return;");
    assert_eq!(pre[2], "    // TODO: the code below must only run when the Java above doesn't leave first.");
    assert!(pre[3].starts_with("    event.draw.fill("));
    assert_eq!(pre[4], "}");
    assert!(c.hooks["render_gui_post"][0].lines[0].starts_with("event.draw.fill("));
}

#[test]
fn unused_variables_stay_java() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
class D {
    void init() {
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            int color = 0xFFFFFFFF;
            if (client.options.foo) color = 0xFF00FF00;
            int small = 0x10;
            client.player.sendMessage(Text.literal("x" + small), false);
        });
    }
}"#);
    let lines = &c.hooks["client_tick_post"][0].lines;
    assert_eq!(lines[0], "// TODO (Java): int color = 0xFFFFFFFF;");
    assert_eq!(lines[1], "// TODO (Java): if (client.options.foo) color = 0xFF00FF00;");
    assert_eq!(lines[2], "let small = 0x10;");
    assert_eq!(c.converted, 2);
}

#[test]
fn client_commands() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
import net.fabricmc.fabric.api.client.command.v2.ClientCommands;
class E {
    void init() {
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, registryAccess) -> {
            dispatcher.register(ClientCommands.literal("hello")
                .executes(context -> {
                    context.getSource().sendFeedback(Component.literal("Hi!"));
                    return 1;
                })
                .then(ClientCommands.literal("times")
                    .then(ClientCommands.argument("count", IntegerArgumentType.integer())
                        .executes(context -> {
                            int count = IntegerArgumentType.getInteger(context, "count");
                            context.getSource().sendFeedback(Component.literal("x" + count));
                            return 1;
                        }))));
            dispatcher.register(ClientCommands.literal("say").then(ClientCommands.argument("message", StringArgumentType.greedyString())
                .executes(ctx -> { ctx.getSource().sendFeedback(Component.literal(StringArgumentType.getString(ctx, "message"))); return 1; })));
        });
    }
}"#);
    assert_eq!(
        c.hooks["register_client_commands"][0].lines,
        &[
            "event.commands.push(Command::new(\"hello\"));",
            "event.commands.push(Command::new(\"hello times <count:integer>\"));",
            "event.commands.push(Command::new(\"say <message:text>\"));",
        ]
    );
    let run = c.hooks["command"][0].lines.join("\n");
    assert!(run.contains("if let [\"hello\"] = event.command.split_whitespace().collect::<Vec<_>>()[..] {\n    let _ = host.chat_line(Text::literal(\"Hi!\"));\n    return Flow::Cancel;\n}"), "{run}");
    assert!(run.contains("if let [\"hello\", \"times\", count] = "), "{run}");
    assert!(run.contains("    if let Ok(count) = count.parse::<i64>() {\n        let _ = host.chat_line("), "{run}");
    assert!(
        run.contains(
            "if let Some(message) = event.command.strip_prefix(\"say \") {\n    let _ = host.chat_line(Text::literal(message));"
        ),
        "{run}"
    );
    assert_eq!(c.statements, c.converted);

    // Sunrise: no `command` hook; each command carries its code, its arguments read from the invocation.
    assert!(c.sunrise["command"].is_empty());
    let sunrise = c.sunrise["register_client_commands"][0].lines.join("\n");
    assert!(
        sunrise.starts_with(
            "event.commands.push(Command::new(\"hello\").executes_client(|host, _invocation| {\n    let _ = host.chat_line(Text::literal(\"Hi!\"));\n    Some(1)\n}));"
        ),
        "{sunrise}"
    );
    assert!(
        sunrise.contains(
            "event.commands.push(Command::new(\"hello times <count:integer>\").executes_client(|host, invocation| {\n    let Some(CommandArgumentValue::Integer(count)) = invocation.argument(\"count\") else { return None };\n    let count = i64::from(*count);\n"
        ),
        "{sunrise}"
    );
    assert!(
        sunrise.contains("let Some(CommandArgumentValue::String(message)) = invocation.argument(\"message\") else { return None };\n    let message = message.as_str();\n    let _ = host.chat_line(Text::literal(message));"),
        "{sunrise}"
    );
    assert!(!sunrise.contains("Flow::") && !sunrise.contains("event.command."), "{sunrise}");
}

#[test]
fn join_and_leave() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents;
class F {
    void init() {
        ClientPlayConnectionEvents.JOIN.register((handler, sender, client) -> client.player.sendMessage(Text.literal("Welcome"), false));
        ClientPlayConnectionEvents.DISCONNECT.register((handler, client) -> { return; });
    }
}"#);
    assert_eq!(c.hooks["client_player_logging_in"][0].lines, &["let _ = host.chat_line(Text::literal(\"Welcome\"));"]);
    assert_eq!(c.hooks["client_player_logging_out"][0].lines, &["return;"]);
}

#[test]
fn more_client_rules() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.minecraft.client.KeyMapping;
class G {
    static KeyMapping MENU = new KeyMapping("key.g.menu", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_M, KeyMapping.Category.MISC);
    void init() {
        ClientTickEvents.END_CLIENT_TICK.register(c -> {
            Minecraft mc = Minecraft.getInstance();
            while (MENU != null && MENU.consumeClick()) {
                if (mc.gui.screen() == null) {
                    mc.player.sendSystemMessage(Component.literal("Menu").withStyle(ChatFormatting.GOLD));
                }
            }
            mc.execute(() -> {
                long now = System.currentTimeMillis();
                if (Objects.equals(now, 0)) return;
            });
        });
    }
}"#);
    let lines = c.hooks["client_tick_post"][0].lines.join("\n");
    assert!(lines.starts_with("while host.consume_click(ID, \"menu\") {\n    if host.playing() {"), "{lines}");
    assert!(
        lines.contains("host.chat_line({ let mut t = Text::literal(\"Menu\"); t.style.color = Some(\"gold\".into()); t })"),
        "{lines}"
    );
    assert!(lines.contains("{\n    let now = std::time::SystemTime::now()"), "{lines}");
    assert!(lines.contains("    if now == 0 {\n        return;"), "{lines}");
    assert_eq!(c.statements, c.converted, "{lines}");
}

#[test]
fn what_the_client_has_or_not() {
    let c = run(&in_block(
        "if (client == null || client.level == null) return;
         if (client != null && client.getConnection() != null && !client.isPaused()) client.player.sendSystemMessage(Component.literal(\"a\"));
         if (null == client.world || client.player == null || client.isPaused()) return;
         if (client == null) return;",
    ));
    assert_eq!(
        lines(&c),
        &[
            "if host.local_player().is_none() {",
            "    return;",
            "}",
            "if host.local_player().is_some() && !host.is_paused() {",
            "    let _ = host.chat_line(Text::literal(\"a\"));",
            "}",
            // They come and go together.
            "if host.local_player().is_none() || host.is_paused() {",
            "    return;",
            "}",
        ]
    );
    assert_eq!(c.statements, c.converted);
}

#[test]
fn the_player_and_the_level_in_variables() {
    let c = run(&in_block(
        "LocalPlayer player = client.player;
         ClientLevel level = client.level, last = level;
         LocalPlayer other = client.player;
         if (player == null || level == null) return;
         player.sendSystemMessage(Component.literal(\"a\"));
         player.connection.sendCommand(\"spawn\");
         level.disconnect();
         other = null;",
    ));
    assert_eq!(
        lines(&c),
        &[
            "// TODO (Java): LocalPlayer other = client.player;",
            "if host.local_player().is_none() {",
            "    return;",
            "}",
            "let _ = host.chat_line(Text::literal(\"a\"));",
            "let _ = host.send_chat(&format!(\"/{}\", \"spawn\"));",
            "// TODO (Java): level.disconnect();",
            "// TODO (Java): other = null;",
        ]
    );
}

#[test]
fn the_client_in_a_field() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
class F {
    private static final Minecraft mc = Minecraft.getInstance();
    private Connection other;
    void init() {
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            if (mc.player == null || this.mc.level == null) return;
            if (other.player == null) return;
            greet(F.mc.player, new Connection());
        });
    }
    void greet(LocalPlayer player, Connection mc) {
        player.sendSystemMessage(Component.literal("a"));
        if (mc.player == null) return;
    }
}"#);
    assert_eq!(
        lines(&c),
        &[
            "if host.local_player().is_none() {",
            "    return;",
            "}",
            "// TODO (Java): if (other.player == null) return;",
            "// TODO: the code below must only run when the Java above doesn't leave first.",
            "// greet(F.mc.player, new Connection()):",
            "{",
            "    let _ = host.chat_line(Text::literal(\"a\"));",
            "    // TODO (Java): if (mc.player == null) return;",
            "}",
        ]
    );
}

/// Entries for made-up events: each one's class, member and hook.
fn library(events: &[(&str, &str, &str)]) -> Library {
    let entry = |(class, member, hook): &(&str, &str, &str)| {
        let member = if member.is_empty() { String::new() } else { format!("member = \"{member}\"\n") };
        let from = format!("[from]\nloader = \"fabric\"\nclass = \"{class}\"\n{member}");
        let info = "[info]\nstatus = \"direct\"\nnotes = \"x\"\nsince_api = \"0.2\"\n";
        toml::from_str(&format!("{from}\n[to]\nhook = \"{hook}\"\n\n{info}")).unwrap()
    };
    Library::new(events.iter().map(entry).collect())
}

#[test]
fn a_listener_only_the_library_knows_is_kept_in_its_hook() {
    let library = library(&[
        ("net.fabricmc.demo.WorldEvents", "STARTED", "server_started"),
        ("net.fabricmc.demo.WorldEvents", "SAVED", "server_started_twice"),
        ("net.fabricmc.demo.WorldEvents", "MADE", "register"),
        ("net.fabricmc.demo.OtherEvents", "", "server_stopped"),
        ("net.neoforged.neoforge.event.demo.HitEvent$Post", "", "attack_entity"),
    ]);
    let java = r#"
import net.fabricmc.demo.OtherEvents;
import net.fabricmc.demo.WorldEvents;
import net.neoforged.neoforge.event.demo.HitEvent;
class W {
    void init() {
        WorldEvents.STARTED.register(PHASE, server -> {
            // Everything of it.
            int players = 0;
            if (server.isDedicated()) {
                load(server);
            }
        });
        WorldEvents.STARTED.register(this::started);
        WorldEvents.STARTED.register(server -> W.load(server));
        WorldEvents.SAVED.register(server -> load(server));
        WorldEvents.MADE.register(server -> load(server));
        OtherEvents.SAVED.register(server -> load(server));
    }
    private void started(MinecraftServer server) {
        int started = 1;
    }
    @SubscribeEvent
    void hit(HitEvent.Post event) {
        event.setCanceled(true);
    }
}"#;
    let files = [JavaFile { path: "W.java".into(), text: java.into() }];
    let c = convert(&library, &files, &key_id);
    let kept: Vec<(&str, Vec<&[String]>)> =
        c.hooks.iter().map(|(hook, blocks)| (hook.as_str(), blocks.iter().map(|b| b.lines.as_slice()).collect())).collect();
    let todo = |lines: &[&str]| lines.iter().map(|l| format!("// TODO (Java): {l}")).collect::<Vec<_>>();
    assert_eq!(
        kept,
        [
            ("attack_entity", vec![todo(&["event.setCanceled(true);"]).as_slice()]),
            (
                "server_started",
                vec![
                    todo(&["int players = 0;", "if (server.isDedicated()) {", "load(server);", "}"]).as_slice(),
                    todo(&["int started = 1;"]).as_slice(),
                    todo(&["W.load(server)"]).as_slice(),
                ]
            ),
        ]
    );
    assert_eq!((c.statements, c.converted, c.kept), (0, 0, 5));
}

#[test]
fn drawing_only_reads_the_game() {
    // `render_gui_post` has a host that changes nothing: no clicks taken, no chat lines.
    let c = run(r#"
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
class H {
    static KeyMapping KEY = new KeyMapping("key.h.key", GLFW.GLFW_KEY_M, "h");
    void init() {
        HudRenderCallback.EVENT.register((graphics, tick) -> {
            Minecraft mc = Minecraft.getInstance();
            if (mc.player == null) return;
            if (KEY.isDown()) graphics.fill(0, 0, 1, 1, 0);
            if (KEY.consumeClick()) return;
            mc.player.sendSystemMessage(Component.literal("Hi"));
            mc.getConnection().sendCommand("spawn");
        });
    }
}"#);
    let lines = &c.hooks["render_gui_post"][0].lines;
    assert_eq!(lines[3], "if host.is_down(ID, \"key\") {");
    assert_eq!(
        lines[6..],
        [
            "// TODO (Java): if (KEY.consumeClick()) return;",
            "// TODO (Java): mc.player.sendSystemMessage(Component.literal(\"Hi\"));",
            "// TODO (Java): mc.getConnection().sendCommand(\"spawn\");",
        ]
    );
}

#[test]
fn a_return_in_execute_leaves_only_it() {
    let c = run(&in_block("client.execute(() -> { if (true) return; client.stop(); }); client.close();"));
    assert_eq!(
        lines(&c),
        &[
            "'execute: {",
            "    if true {",
            "        break 'execute;",
            "    }",
            "    // TODO (Java): client.stop();",
            "}",
            "// TODO (Java): client.close();",
        ]
    );
}

#[test]
fn a_command_that_returns_a_call_makes_it() {
    let command = |code: &str| {
        run(&format!(
            r#"
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
class Calls {{
    void init() {{
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, access) -> {{
            dispatcher.register(ClientCommands.literal("a").executes({code}));
        }});
    }}
    int hello(CommandContext context) {{
        context.getSource().sendFeedback(Text.literal("Hi"));
        return 1;
    }}
}}"#
        ))
        .hooks["command"][0]
            .lines
            .iter()
            .map(|l| l.trim_start().to_string())
            .collect::<Vec<_>>()
    };
    let hello = ["// hello(context):", "{", "let _ = host.chat_line(Text::literal(\"Hi\"));", "}", "return Flow::Cancel;"];
    assert_eq!(command("context -> hello(context)")[2..7], hello);
    assert_eq!(command("context -> { return hello(context); }")[2..7], hello);
    assert_eq!(
        command("context -> { return open(context); }")[2..4],
        ["// TODO (Java): return open(context);", "return Flow::Cancel;"]
    );
    assert_eq!(command("context -> { return Command.SINGLE_SUCCESS; }")[2..3], ["return Flow::Cancel;"]);
}

#[test]
fn a_commands_condition_stays_java() {
    let commands = |tree: &str| {
        run(&format!(
            r#"
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
class Asks {{
    void init() {{
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, access) -> {{ dispatcher.register({tree}); }});
    }}
}}"#
        ))
    };
    let run = "executes(context -> { return 1; })";
    for (tree, conditions) in [
        (format!("literal(\"a\").requires(source -> allowed).{run}"), &["source -> allowed"][..]),
        (format!("literal(\"a\").{run}.requires(this::may)"), &["this::may"]),
        (
            format!("literal(\"a\").requires(s -> one).then(literal(\"b\").requires(s -> two).{run}).requires(s -> three)"),
            &["s -> two", "s -> one", "s -> three"],
        ),
    ] {
        let c = commands(&tree);
        let asked: Vec<String> = conditions.iter().map(|c| format!("// TODO (Java): only if .requires({c})")).collect();
        let run: Vec<&str> = c.hooks["command"][0].lines.iter().map(|l| l.trim_start()).collect();
        assert_eq!(run[2..run.len() - 2], asked, "{tree}: {run:?}");
        let sunrise = &c.sunrise["register_client_commands"][0].lines;
        assert!(asked.iter().all(|a| sunrise.iter().any(|l| l.trim_start() == a)), "{sunrise:?}");
        assert_eq!((c.statements, c.converted), (2 + conditions.len(), 2));
    }
}

#[test]
fn a_command_argument_named_like_rusts_own_words() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
class Words {
    void init() {
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, access) -> {
            dispatcher.register(ClientCommands.literal("a").then(ClientCommands.argument("type", StringArgumentType.word())
                .then(ClientCommands.argument("in", IntegerArgumentType.integer()).executes(context -> {
                    String type = StringArgumentType.getString(context, "type");
                    int in = IntegerArgumentType.getInteger(context, "in");
                    context.getSource().sendFeedback(Text.literal(type + ": " + in));
                    return 1;
                }))));
        });
    }
}"#);
    let run = &c.hooks["command"][0].lines;
    assert_eq!(run[1], "if let [\"a\", type_, in_] = event.command.split_whitespace().collect::<Vec<_>>()[..] {", "{run:?}");
    assert_eq!(run[2], "    if let Ok(in_) = in_.parse::<i64>() {");
    let sunrise = &c.sunrise["register_client_commands"][0].lines;
    assert_eq!(
        sunrise[0],
        "event.commands.push(Command::new(\"a <type:word> <in:integer>\").executes_client(|host, invocation| {"
    );
    assert_eq!(
        sunrise[1],
        "    let Some(CommandArgumentValue::String(type_)) = invocation.argument(\"type\") else { return None };"
    );
}

#[test]
fn variables_named_like_rusts_own_words() {
    let c = run(&in_block(
        "int type = 1; int host = 2; type += host; client.player.sendSystemMessage(Component.literal(\"\" + type));",
    ));
    assert_eq!(lines(&c)[..3], ["let mut type_ = 1;", "let host_ = 2;", "type_ += host_;"]);
}

// NeoForge listeners: `@SubscribeEvent` methods and `addListener(...)`.

#[test]
fn neoforge_subscribed_tick() {
    let c = run(r#"
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.neoforge.client.event.ClientTickEvent;
import net.minecraft.client.KeyMapping;
public class Events {
    public static final KeyMapping OPEN = new KeyMapping("key.nf.open", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_O, KeyMapping.Category.MISC);
    @SubscribeEvent
    public static void onTick(ClientTickEvent.Post event) {
        Minecraft mc = Minecraft.getInstance();
        if (mc.player == null) return;
        while (OPEN.consumeClick()) {
            mc.player.sendSystemMessage(Component.literal("Open"));
        }
    }
    public static void notAListener(ClientTickEvent.Post event) {
        int x = 1;
    }
}"#);
    let lines = &c.hooks["client_tick_post"];
    assert_eq!(lines.len(), 1, "only the @SubscribeEvent method");
    assert_eq!(
        lines[0].lines,
        &[
            "if host.local_player().is_none() {",
            "    return;",
            "}",
            "while host.consume_click(ID, \"open\") {",
            "    let _ = host.chat_line(Text::literal(\"Open\"));",
            "}",
        ]
    );
    assert_eq!(c.statements, c.converted);
}

#[test]
fn neoforge_add_listener_draws() {
    let c = run(r#"
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.client.event.RenderGuiEvent;
import net.neoforged.neoforge.client.event.ClientTickEvent;
class Hud {
    Hud() {
        NeoForge.EVENT_BUS.addListener((RenderGuiEvent.Post e) -> {
            e.getGuiGraphics().fill(0, 0, 10, 10, 0xFF000000);
            GuiGraphicsExtractor g = e.getGuiGraphics();
            g.text(font, "Hi", 2, 2, 0xFFFFFFFF, false);
        });
        NeoForge.EVENT_BUS.addListener(this::tick);
        NeoForge.EVENT_BUS.addListener(ClientTickEvent.Post.class, e -> count++);
    }
    @SubscribeEvent
    void tick(ClientTickEvent.Pre event) {
        return;
    }
}"#);
    let hud = &c.hooks["render_gui_post"][0].lines;
    assert_eq!(
        hud[0],
        "event.draw.fill([(0) as f32, (0) as f32, (10) as f32 - (0) as f32, (10) as f32 - (0) as f32], 0xFF000000);"
    );
    assert_eq!(hud[1], "event.draw.text(\"Hi\", [(2) as f32, (2) as f32], 0xFFFFFFFF, false);");
    // Subscribed and given to addListener: converted once.
    assert_eq!(c.hooks["client_tick_pre"].len(), 1);
    assert!(c.hooks.contains_key("client_tick_post"));
}

#[test]
fn neoforge_chat_cancel_and_guard() {
    let c = run(r#"
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.neoforge.client.event.ClientChatReceivedEvent;
class Chat {
    @SubscribeEvent
    void onSystem(ClientChatReceivedEvent.System event) {
        if (event.isOverlay()) {
            event.setCanceled(true);
        }
    }
    @SubscribeEvent
    void onAny(ClientChatReceivedEvent event) {
        boolean hide = true;
        if (hide) {
            event.setCanceled(true);
            return;
        }
        event.setCanceled(true);
        System.out.println("still runs in Java");
    }
}"#);
    let blocks = &c.hooks["client_chat_received"];
    assert_eq!(blocks[0].lines, &["if event.system {", "    if event.overlay {", "        return Flow::Cancel;", "    }", "}"]);
    let any = blocks[1].lines.join("\n");
    // `setCanceled(true); return;` is one cancel; one with code after it stays Java.
    assert!(any.contains("    return Flow::Cancel;\n}"), "{any}");
    assert!(any.contains("// TODO (Java): event.setCanceled(true);"), "{any}");
}

#[test]
fn neoforge_hud_layers() {
    let c = run(r#"
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.neoforge.client.event.RenderGuiLayerEvent;
import net.neoforged.neoforge.client.gui.VanillaGuiLayers;
class Layers {
    @SubscribeEvent
    void hide(RenderGuiLayerEvent.Pre event) {
        if (event.getName().equals(VanillaGuiLayers.CHAT)) event.setCanceled(true);
    }
    @SubscribeEvent
    void armor(RenderGuiLayerEvent.Pre event) {
        if (VanillaGuiLayers.ARMOR_LEVEL.equals(event.getName())) event.setCanceled(true);
    }
}"#);
    let blocks = &c.hooks["gui_layer_pre"];
    assert_eq!(blocks[0].lines, &["if event.layer.ends_with(\"chat\") {", "    return Flow::Cancel;", "}"]);
    // Armour is part of Horizon's one player_health layer: hiding it would hide the hearts too.
    assert!(blocks[1].lines[0].starts_with("// TODO (Java): if (VanillaGuiLayers.ARMOR_LEVEL"), "{:?}", blocks[1].lines);
    // Sunrise draws armour apart, as NeoForge does: there it converts, with the chat block kept as is.
    let sunrise = &c.sunrise["gui_layer_pre"];
    assert_eq!(sunrise[0].lines, blocks[0].lines);
    assert_eq!(sunrise[1].lines, &["if event.layer.ends_with(\"armor_level\") {", "    return Flow::Cancel;", "}"]);
}

#[test]
fn hud_layers_only_sunrise_has_apart() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
class Armor {
    void init() {
        HudElementRegistry.attachElementAfter(VanillaHudElements.ARMOR_BAR, Identifier.fromNamespaceAndPath("x", "a"), (g, d) -> g.fill(0, 0, 4, 4, 0xFF000000));
        HudElementRegistry.attachElementBefore(VanillaHudElements.CHAT, Identifier.fromNamespaceAndPath("x", "c"), (g, d) -> g.fill(0, 0, 4, 4, 0xFF000000));
    }
}"#);
    // Horizon: armour is part of player_health; Sunrise: its own armor_level.
    assert_eq!(c.hooks["gui_layer_post"][0].lines[0], "if event.layer.ends_with(\"player_health\") {");
    assert_eq!(c.sunrise["gui_layer_post"][0].lines[0], "if event.layer.ends_with(\"armor_level\") {");
    // A layer both draw the same needs nothing for Sunrise.
    assert!(!c.sunrise.contains_key("gui_layer_pre"), "{:?}", c.sunrise.keys().collect::<Vec<_>>());
}

#[test]
fn neoforge_unknown_events_and_widgets_are_left_alone() {
    let c = run(r#"
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.neoforge.client.event.ScreenEvent;
class Screens {
    @SubscribeEvent
    void init(ScreenEvent.Init.Post event) {
        event.addListener(button);
    }
}"#);
    assert!(c.hooks.is_empty(), "{:?}", c.hooks.keys().collect::<Vec<_>>());
}
#[test]
fn neoforge_lazy_key_mapping() {
    let c = run(r#"
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.neoforge.client.event.ClientTickEvent;
public class Keys {
    public static final Lazy<KeyMapping> OPEN = Lazy.of(() -> new KeyMapping("key.lazy.open", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_K, KeyMapping.Category.MISC));
    @SubscribeEvent
    public static void onTick(ClientTickEvent.Post event) {
        while (OPEN.get().consumeClick()) {
            return;
        }
    }
}"#);
    assert_eq!(c.key_defaults["key.lazy.open"], "key.keyboard.k");
    assert_eq!(c.hooks["client_tick_post"][0].lines[0], "while host.consume_click(ID, \"open\") {");
}

/// One way to nest Java `n` deep, as a statement the converter has rules for at every level.
type Shape = (&'static str, fn(usize) -> String);

const SHAPES: &[Shape] = &[
    ("blocks", |n| format!("{}return;{}", "{".repeat(n), "}".repeat(n))),
    ("ifs", |n| format!("{}return;", "if (true) ".repeat(n))),
    ("ifs with blocks", |n| format!("{}return;{}", "if (true) {".repeat(n), "}".repeat(n))),
    ("elses", |n| format!("{}return;", "if (true) return; else { ".repeat(n)) + &"}".repeat(n)),
    ("else ifs", |n| format!("if (true) return;{}", " else if (true) return;".repeat(n))),
    ("whiles", |n| format!("{}return;{}", "while (client.player == null) {".repeat(n), "}".repeat(n))),
    ("parentheses", |n| format!("if ({}true{}) return;", "(".repeat(n), ")".repeat(n))),
    ("unary", |n| format!("if ({}true) return;", "!".repeat(n))),
    ("plus", |n| format!("if (1{} > 0) return;", "+1".repeat(n))),
    ("text plus", |n| chat(&format!("Text.literal(\"a\"{})", "+\"a\"".repeat(n)))),
    ("method chain", |n| chat(&styled(n))),
    ("calls in calls", |n| chat(&format!("{}\"a\"{}", "Text.literal(".repeat(n), ")".repeat(n)))),
    ("equals", |n| format!("if ({}1{}) return;", "Objects.equals(".repeat(n), ", 1)".repeat(n))),
    ("key getters", |n| format!("while (KEY{}.consumeClick()) return;", ".get()".repeat(n))),
    ("lambdas", |n| format!("{}return;{}", "client.execute(() -> {".repeat(n), "});".repeat(n))),
    ("drawing", |n| format!("{}1{};", "context.drawString(font, \"a\", 0, 0, ".repeat(n), ")".repeat(n))),
];

fn chat(text: &str) -> String {
    format!("client.player.sendMessage({text}, false);")
}

fn styled(n: usize) -> String {
    format!("Text.literal(\"a\"){}", ".formatted(Formatting.RED)".repeat(n))
}

/// A file with `listener` on the tick, or on the HUD when it draws.
fn listening(listener: &str) -> String {
    let event = if listener.contains("context") { "HudRenderCallback.EVENT" } else { "ClientTickEvents.END_CLIENT_TICK" };
    format!(
        r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
class Deep {{
    static final KeyMapping KEY = new KeyMapping("key.deep.key", GLFW.GLFW_KEY_K, "deep");
    void init() {{ {event}.register({listener}); }}
}}"#
    )
}

fn in_block(statement: &str) -> String {
    listening(&format!("{} -> {{ {statement} }}", if statement.contains("context") { "(context, counter)" } else { "client" }))
}

/// `run` on a thread with the smallest stack Hopper gets (a Windows program's own: 1 MB).
fn run_small(java: String) -> Converted {
    std::thread::Builder::new().stack_size(1 << 20).spawn(move || run(&java)).unwrap().join().unwrap()
}

/// How high the first statement of the file's listener is, as the converter counts it.
fn statement_height(java: &str) -> usize {
    let tree = parser().parse(java, None).unwrap();
    assert!(!tree.root_node().has_error(), "{java}");
    let mut nodes = Vec::new();
    walk(tree.root_node(), &mut nodes);
    let body = nodes.iter().find(|n| n.kind() == "lambda_expression").unwrap().child_by_field_name("body").unwrap();
    java::height(if body.kind() == "block" { body.named_child(0).unwrap() } else { body }, usize::MAX)
}

/// Every shape at the limit exactly: some go up two or five levels at a time, so `if`s around it make up the rest.
fn at_limit(nest: fn(usize) -> String) -> String {
    let height = |n| statement_height(&in_block(&nest(n)));
    let n = (1..).take_while(|n| height(*n) <= java::MAX_HEIGHT).last().unwrap();
    "if (true) ".repeat(java::MAX_HEIGHT - height(n)) + &nest(n)
}

fn lines(c: &Converted) -> &[String] {
    assert_eq!(c.hooks.len(), 1);
    &c.hooks.values().next().unwrap()[0].lines
}

#[test]
fn deep_java_converts_up_to_the_limit() {
    for (name, nest) in SHAPES {
        let deepest = at_limit(*nest);
        assert_eq!(statement_height(&in_block(&deepest)), java::MAX_HEIGHT, "{name}");
        let c = run_small(in_block(&deepest));
        assert_eq!(c.statements, c.converted, "{name}");
        assert!(!lines(&c).iter().any(|l| l.contains("TODO")), "{name}: {:?}", lines(&c));

        // One level more, and it stays Java; the statement before it still converts.
        let c = run_small(in_block(&format!("client.player.sendMessage(Text.literal(\"a\"), false); if (true) {deepest}")));
        assert!(lines(&c).last().unwrap().starts_with("// TODO (Java): if (true) "), "{name}");
        assert_eq!((c.statements, lines(&c).len()), (2, 2), "{name}");
    }
}

#[test]
fn far_too_deep_java_stays_java() {
    for (name, nest) in SHAPES {
        let c = run_small(in_block(&nest(5_000)));
        assert_eq!((c.statements, c.converted), (1, 0), "{name}");
        assert!(matches!(lines(&c), [l] if l.starts_with("// TODO (Java): ")), "{name}");
    }
}

#[test]
fn deep_java_in_a_lambda_without_a_block() {
    let listener = |n: usize| listening(&format!("client -> {}", chat(&styled(n)).trim_end_matches(';')));
    let n = (1..).take_while(|n| statement_height(&listener(*n)) <= java::MAX_HEIGHT).last().unwrap();
    let c = run_small(listener(n));
    assert_eq!((c.statements, c.converted), (1, 1));
    for n in [n + 1, 5_000] {
        let c = run_small(listener(n));
        assert_eq!((c.statements, c.converted), (1, 0));
        assert!(matches!(lines(&c), [l] if l.starts_with("// TODO (Java): client.player.sendMessage(")));
    }
}

#[test]
fn walk_goes_through_the_file_in_order() {
    fn recursive<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
        out.push(node);
        let mut c = node.walk();
        for child in node.children(&mut c) {
            recursive(child, out);
        }
    }
    let java = SHAPES.iter().map(|(_, nest)| in_block(&nest(3))).collect::<String>();
    let tree = parser().parse(&java, None).unwrap();
    let (mut expected, mut found) = (Vec::new(), Vec::new());
    recursive(tree.root_node(), &mut expected);
    walk(tree.root_node(), &mut found);
    assert!(found.len() > 1000);
    assert_eq!(found, expected);
}

#[test]
fn else_if_without_a_rule_keeps_its_block() {
    let c = run(&in_block(
        "if (true) { if (true) return; else if (foo) { bar(); } else { return; } } else if (false) return; else if (foo) bar();",
    ));
    assert_eq!(
        lines(&c),
        &[
            "if true {",
            "    if true {",
            "        return;",
            "    } else {",
            "        // TODO (Java): if (foo) { bar(); } else { return; }",
            "    }",
            "} else if false {",
            "    return;",
            "} else {",
            "    // TODO (Java): if (foo) bar();",
            "}",
        ]
    );
}

#[test]
fn an_else_if_that_never_holds_closes_the_if() {
    let c = run(&in_block(
        "if (client.player == null) { return; } else if (client == null) { stop(); } client.player.sendSystemMessage(Component.literal(\"a\"));",
    ));
    assert_eq!(
        lines(&c),
        &["if host.local_player().is_none() {", "    return;", "}", "let _ = host.chat_line(Text::literal(\"a\"));",]
    );
    assert_eq!(c.statements, c.converted);
}

#[test]
fn whole_numbers_as_fractions() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
class A {
    void init() { ClientTickEvents.END_CLIENT_TICK.register(client -> tick(7, 3)); }
    private void tick(float width, int count) {
        double x = 5;
        float half = -count / 2;
        x += 1;
        x++;
        x += 0.5;
        long big = 5000000000L;
        while (width / 2 > x - 1 && count / 2 < half && big > 10L) return;
    }
}"#);
    assert_eq!(
        lines(&c),
        &[
            "// tick(7, 3):",
            "'in_tick: {",
            "    let mut x = 5.0;",
            // Java divides these as whole numbers first.
            "    let half = (-3 / 2) as f64;",
            "    x += 1.0;",
            "    x += 1.0;",
            "    x += 0.5;",
            "    let big = 5000000000i64;",
            "    while 7.0 / 2.0 > x - 1.0 && ((3 / 2) as f64) < half && big > 10 {",
            "        break 'in_tick;",
            "    }",
            "}",
        ]
    );
}

#[test]
fn text_joined_from_the_left() {
    let c = run(&in_block(
        r#"int x = 1; String s = "At "; String all = s + x + ", " + client.isPaused(); client.player.sendMessage(Text.literal(all + (x + 1) + x), false); client.player.sendMessage(Text.literal("Half: " + 0.5), false);"#,
    ));
    assert_eq!(
        lines(&c),
        &[
            "let x = 1;",
            "let s = \"At \";",
            "let all = format!(\"{}{}{}{}\", s, x, \", \", host.is_paused());",
            "let _ = host.chat_line(Text::literal(format!(\"{}{}{}\", all, x + 1, x)));",
            // Java writes a fraction its own way.
            "// TODO (Java): client.player.sendMessage(Text.literal(\"Half: \" + 0.5), false);",
        ]
    );
}

#[test]
fn text_that_changes_or_is_used_again() {
    let c = run(&in_block(
        r#"Text hi = Text.literal("Hi"); String name = "a" + 1; String line = "b"; line = "c"; line += 1;
        while (KEY.consumeClick()) client.player.sendMessage(hi, false);
        client.player.sendMessage(Text.literal(name), false);
        client.player.sendMessage(Text.literal(name), false);
        client.player.sendMessage(Text.literal(line), false);"#,
    ));
    assert_eq!(
        lines(&c),
        &[
            "let hi = Text::literal(\"Hi\");",
            "let name = format!(\"{}{}\", \"a\", 1);",
            "let mut line = \"b\".to_string();",
            "line = \"c\".to_string();",
            "line = format!(\"{}{}\", line, 1);",
            "while host.consume_click(ID, \"key\") {",
            "    let _ = host.chat_line(hi.clone());",
            "}",
            "let _ = host.chat_line(Text::literal(name.clone()));",
            "let _ = host.chat_line(Text::literal(name.clone()));",
            "let _ = host.chat_line(Text::literal(line));",
        ]
    );
}

#[test]
fn a_name_declared_again_means_the_new_one() {
    let c = run(&in_block(
        r#"{ int n = 1; client.player.sendMessage(Text.literal("" + n), false); }
        { int n = count(); client.player.sendMessage(Text.literal("" + n), false); }
        { LocalPlayer p = client.player; p.sendSystemMessage(Text.literal("a")); }
        { Player p = nearest(); p.sendSystemMessage(Text.literal("b")); }"#,
    ));
    assert_eq!(
        lines(&c),
        &[
            "{",
            "    let n = 1;",
            "    let _ = host.chat_line(Text::literal(format!(\"{}{}\", \"\", n)));",
            "}",
            "{",
            "    // TODO (Java): int n = count();",
            "    // TODO (Java): client.player.sendMessage(Text.literal(\"\" + n), false);",
            "}",
            "{",
            "    let _ = host.chat_line(Text::literal(\"a\"));",
            "}",
            "{",
            "    // TODO (Java): Player p = nearest();",
            "    // TODO (Java): p.sendSystemMessage(Text.literal(\"b\"));",
            "}",
        ]
    );
}

#[test]
fn a_received_message_said_again() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.message.v1.ClientReceiveMessageEvents;
class A {
    void init() {
        ClientReceiveMessageEvents.GAME.register((message, overlay) -> Minecraft.getInstance().player.sendSystemMessage(message));
    }
}"#);
    // The hook hears players' messages too.
    assert_eq!(lines(&c), &["if event.system {", "    let _ = host.chat_line(event.message.clone());", "}"]);
}

#[test]
fn text_that_rust_reads_otherwise_stays_java() {
    let said = |text: &str| lines(&run(&in_block(&chat(&format!("Text.literal({text})")))))[0].clone();
    for same in [r#""a\tb\n""#, r#""\"a\" \\ \'b\'""#, r#""§a✔ {}""#] {
        assert_eq!(said(same), format!("let _ = host.chat_line(Text::literal({same}));"));
    }
    for other in [r#""a\bb""#, r#""\033[0m""#, r#""\0""#, r#""\s""#, r#""\u00a7a""#, "\"\"\"\n    a\"\"\""] {
        assert!(said(other).starts_with("// TODO (Java): "), "{other}");
    }
}

#[test]
fn drawing_in_drawing_does_not_double() {
    // Its first two arguments are written twice each: 20 deep, that is a million times.
    let nested = |first: &str, n: usize| format!("{}1{};", first.repeat(n), ", 0, 0, 0, 0)".repeat(n));
    for first in ["context.fill(", "context.fill(0 + "] {
        let c = run(&in_block(&nested(first, 20)));
        assert_eq!((c.statements, c.converted), (1, 0));
        assert!(matches!(lines(&c), [l] if l.starts_with("// TODO (Java): context.fill(")));
    }
}

fn size(blocks: &BTreeMap<String, Vec<Block>>) -> usize {
    blocks.values().flatten().flat_map(|b| &b.lines).map(String::len).sum()
}

#[test]
fn listeners_in_listeners_end_at_the_limit() {
    let n = 700;
    let statement = format!("{}return;{}", "ClientTickEvents.END_CLIENT_TICK.register(client -> { ".repeat(n), " });".repeat(n));
    let c = run(&in_block(&statement));
    assert!(size(&c.hooks) < MAX_CODE + n * 200, "{}", size(&c.hooks));
    // Every listener is there, with its code or a line that says it was left out.
    let blocks = &c.hooks["client_tick_post"];
    assert_eq!(blocks.len(), n + 1);
    let left_out = blocks.iter().filter(|b| b.lines == [LEFT_OUT]).count();
    assert!(left_out > 0 && left_out < n, "{left_out}");
    assert_eq!((c.statements, c.converted), (n + 1, 0));
}

#[test]
fn commands_running_one_method_end_at_the_limit() {
    let n = 80;
    let java = format!(
        r#"
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
class Many {{
    void init() {{
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, access) -> {{ {} }});
    }}
    int run(CommandContext context) {{ {} return 1; }}
}}"#,
        r#"dispatcher.register(ClientCommands.literal("a").executes(this::run));"#.repeat(n),
        "foo();\n".repeat(3000)
    );
    let c = run(&java);
    assert!(size(&c.hooks) + size(&c.sunrise) < 2 * MAX_CODE + n * 400, "{}", size(&c.hooks) + size(&c.sunrise));
    for lines in [&c.hooks["command"][0].lines, &c.sunrise["register_client_commands"][0].lines] {
        assert_eq!(lines.last().unwrap(), LEFT_OUT);
    }
}

#[test]
fn a_command_of_too_many_words_is_left_out() {
    let command = |words: usize| {
        let tree = "ClientCommands.literal(\"a\").then(".repeat(words - 1);
        let java = format!(
            r#"
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
class Long {{
    void init() {{
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, access) -> {{
            dispatcher.register({tree}ClientCommands.literal("a").executes(context -> {{ return 1; }}){});
        }});
    }}
}}"#,
            ")".repeat(words - 1)
        );
        run(&java).hooks["command"][0].lines.clone()
    };
    assert!(!command(64).iter().any(|l| l == LEFT_OUT));
    assert_eq!(command(65), &[LEFT_OUT]);
}

#[test]
fn a_variable_that_java_changes_stays_java() {
    let c = run(&in_block(
        r#"int n = 0; int m = 1; if (n > 3) { client.player.sendMessage(Text.literal("a"), false); } n = count(); m += 2;
        for (String s : names) { m++; } String sure = "b"; client.player.sendMessage(Text.literal(sure + 1), false);"#,
    ));
    assert_eq!(
        lines(&c),
        &[
            "// TODO (Java): int n = 0;",
            "// TODO (Java): int m = 1;",
            "// TODO (Java): if (n > 3) { client.player.sendMessage(Text.literal(\"a\"), false); }",
            "// TODO (Java): n = count();",
            "// TODO (Java): m += 2;",
            "// TODO (Java): for (String s : names) { m++; }",
            "let sure = \"b\";",
            "let _ = host.chat_line(Text::literal(format!(\"{}{}\", sure, 1)));",
        ]
    );
    assert_eq!((c.statements, c.converted), (8, 2));
}

#[test]
fn a_parameter_that_java_changes_stays_java() {
    let java = listening("client -> { say(2); }").replacen(
        "void init()",
        "void say(int n) { if (n > 1) { Minecraft.getInstance().player.sendSystemMessage(Component.literal(\"a\")); } n = count();
            Minecraft.getInstance().player.sendSystemMessage(Component.literal(\"b\")); }
         void init()",
        1,
    );
    let c = run(&java);
    let said: Vec<&String> = lines(&c).iter().filter(|l| l.contains("chat_line")).collect();
    assert_eq!(said, ["    let _ = host.chat_line(Text::literal(\"b\"));"], "{:?}", lines(&c));
    // A listener's own.
    let c = run(r#"
import net.fabricmc.fabric.api.client.message.v1.ClientReceiveMessageEvents;
class A {
    void init() {
        ClientReceiveMessageEvents.ALLOW_GAME.register((message, overlay) -> { overlay = shown(); return !overlay; });
    }
}"#);
    assert!(lines(&c).iter().all(|l| !l.contains("event.overlay")), "{:?}", lines(&c));
}

#[test]
fn a_variable_means_nothing_after_its_block() {
    let c = run(&in_block("{ int n = 1; n++; } n++; if (true) { int k = 2; k++; } k = 3;"));
    let after: Vec<&String> = lines(&c).iter().filter(|l| l.starts_with("//")).collect();
    assert_eq!(after, ["// TODO (Java): n++;", "// TODO (Java): k = 3;"], "{:?}", lines(&c));
}

#[test]
fn a_loop_that_only_its_body_ends_stays_java() {
    let c = run(&in_block("while (true) { if (KEY.consumeClick()) { break; } }"));
    assert!(lines(&c).iter().all(|l| l.starts_with("// TODO")), "{:?}", lines(&c));
}

#[test]
fn java_that_can_leave_says_so_when_code_follows() {
    let note = "// TODO: the code below must only run when the Java above doesn't leave first.";
    let say = r#"client.player.sendMessage(Text.literal("a"), false);"#;
    let noted = |java: &str| lines(&run(&in_block(java))).iter().filter(|l| l.trim() == note).count();
    assert_eq!(noted(&format!("if (!on) return; {say}")), 1);
    assert_eq!(noted(&format!("if (true) {{ if (!on) return; }} {say}")), 1);
    // Nothing runs after it, or it doesn't leave.
    assert_eq!(noted(&format!("{say} if (!on) return;")), 0);
    assert_eq!(noted("if (true) { if (!on) return; } else { client.player.sendMessage(Text.literal(\"a\"), false); }"), 0);
    assert_eq!(noted(&format!("later(() -> {{ return; }}); {say}")), 0);
    assert_eq!(noted(&format!("for (int i : all) {{ if (i > 1) break; }} {say}")), 0);
    assert_eq!(noted(&format!("for (int i : all) {{ if (i > 1) return; }} {say}")), 1);
}

#[test]
fn an_answer_of_a_listener_that_allows() {
    let answers = |listener: &str| {
        let java = "import net.fabricmc.fabric.api.client.message.v1.ClientReceiveMessageEvents;
class A { void init() { ClientReceiveMessageEvents.ALLOW_GAME.register(LISTENER); } }";
        let c = run(&java.replace("LISTENER", listener));
        lines(&c).iter().map(|l| l.trim().to_string()).filter(|l| l != "if event.system {" && l != "}").collect::<Vec<_>>()
    };
    let not_overlay = "return if !event.overlay { Flow::Continue } else { Flow::Cancel };";
    assert_eq!(answers("(message, overlay) -> !overlay"), [not_overlay]);
    assert_eq!(answers("(message, overlay) -> { return !overlay; }"), [not_overlay]);
    // What it gives is unknown, but it ends there.
    assert_eq!(
        answers("(message, overlay) -> { if (overlay) { return shown(message); } return false; }"),
        ["if event.overlay {", "// TODO (Java): return shown(message);", "return Flow::Continue;", "return Flow::Cancel;"]
    );
}

#[test]
fn comparisons_in_other_expressions() {
    let c = run(&in_block("int n = 1; boolean same = !Objects.equals(n, 2); if (same == Objects.equals(n, 3)) { return; }"));
    assert_eq!(lines(&c)[1..3], ["let same = !(n == 2);", "if same == (n == 3) {"]);
}

#[test]
fn styles_add_up() {
    let c = run(&in_block(&chat("Text.literal(\"a\").formatted(Formatting.RED).formatted(Formatting.BOLD)")));
    assert_eq!(
        lines(&c),
        &[
            "let _ = host.chat_line({ let mut t = Text::literal(\"a\"); t.style.color = Some(\"red\".into()); t.style.bold = Some(true); t });"
        ]
    );
}

#[test]
fn fractions_without_a_digit_before_or_after_the_point() {
    let c = run(&in_block("float a = .5f; double b = 2.; if (a < b) { return; }"));
    assert_eq!(lines(&c)[..2], ["let a = 0.5;", "let b = 2.0;"]);
}

#[test]
fn the_command_that_brigadier_would_run_comes_first() {
    let c = run(r#"
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
class A {
    void init() {
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, access) -> dispatcher.register(literal("home")
            .then(argument("name", StringArgumentType.word()).executes(context -> { return 1; }))
            .then(argument("n", IntegerArgumentType.integer(1, 9)).executes(context -> { return 1; }))
            .then(literal("list").executes(context -> { return 1; }))));
    }
}"#);
    let run = &c.hooks["command"][0].lines;
    let usages: Vec<&str> = run.iter().filter_map(|l| l.strip_prefix("// /")).collect();
    assert_eq!(usages, ["home list", "home <name:word>", "home <n:integer>"]);
    assert!(run.iter().any(|l| l.trim() == "// TODO (Java): only for a n that is IntegerArgumentType.integer(1, 9)"), "{run:?}");
}

/// What the code of a mod's class becomes, with its variables' names. `inside` is its members, `tick` what its
/// tick listener does.
fn with_members(inside: &str, tick: &str) -> (Vec<String>, Vec<String>) {
    let c = run(&format!(
        r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import org.slf4j.Logger;
class Main implements ClientModInitializer {{
    static final KeyMapping KEY = new KeyMapping("key.a.go", GLFW.GLFW_KEY_N, "a");
    {inside}
    public void onInitializeClient() {{
        ClientTickEvents.END_CLIENT_TICK.register(client -> {{
            {tick}
        }});
    }}
}}"#
    ));
    let lines = c.hooks["client_tick_post"][0].lines.clone();
    let used = c.variables.into_iter().map(|(name, _)| name).filter(|n| lines.iter().any(|l| java::has_word(l, n)));
    (used.collect(), lines)
}

#[test]
fn own_variables() {
    let toggle = "while (KEY.consumeClick()) { enabled = !enabled; } if (enabled) { ticks++; } if (ticks % 20 == 0) { this.last = ticks; }";
    let (names, lines) =
        with_members("private static boolean enabled = true; static int ticks; private long last = -1L;", toggle);
    assert_eq!(names, ["ENABLED", "LAST", "TICKS"]);
    assert_eq!(
        lines,
        [
            "while host.consume_click(ID, \"go\") {",
            "    ENABLED.store(!ENABLED.load(Relaxed), Relaxed);",
            "}",
            "if ENABLED.load(Relaxed) {",
            "    TICKS.fetch_add(1, Relaxed);",
            "}",
            "if TICKS.load(Relaxed) % 20 == 0 {",
            "    LAST.store((TICKS.load(Relaxed)) as i64, Relaxed);",
            "}",
        ]
    );
    let counts = "if (++ticks < 5) return; if (wait-- > 0) return; ticks = 0; wait += 3; wait = wait == 1 ? 2 : 4;";
    let (_, lines) = with_members("static int ticks = 0, wait = 2;", counts);
    assert_eq!(lines[0], "if (TICKS.fetch_add(1, Relaxed) + 1) < 5 {");
    assert_eq!(lines[3], "if WAIT.fetch_sub(1, Relaxed) > 0 {");
    assert_eq!(
        lines[6..],
        [
            "TICKS.store(0, Relaxed);",
            "WAIT.fetch_add(3, Relaxed);",
            "WAIT.store(if WAIT.load(Relaxed) == 1 { 2 } else { 4 }, Relaxed);"
        ]
    );
}

#[test]
fn own_variables_that_other_code_changes_stay_java() {
    let stays = |inside: &str, tick: &str| {
        let (names, lines) = with_members(inside, tick);
        assert_eq!((names.len(), lines.iter().filter(|l| !l.trim_start().starts_with("//")).count()), (0, 0), "{lines:?}");
    };
    // Also changed by a method that nothing converted calls, or that something else calls too.
    stays("static int n; static void reset() { n = 0; }", "n++;");
    stays("static int n; void more() { step(); } static void step() { n++; }", "step();");
    stays("static int n; @Override public void tick() { n++; }", "tick();");
    // In code that stays Java.
    stays("static int n;", "n++; other.run(() -> { n = 5; });");
    stays("static int n;", "if (unknown()) { n = 2; } n++;");
    // Never changed by code that shows, set from what no rule knows, or read by its name.
    stays("static boolean on = true;", "if (on) { client.player.sendSystemMessage(Component.literal(\"a\")); }");
    stays("static int n = load();", "n++;");
    stays("static int n; Object o = Main.class;", "n++;");
    stays("@Entry public static int n;", "n++;");
    // Written once, but the port would do it twice or never.
    stays("static int n;", "int a = n++; foo(a);");
    // One of these goes with the other.
    stays("static int n, m; void more() { m = 1; }", "n = m;");
    // A class with more than one object.
    let c = run(r#"
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
class Timer {
    int n;
    void start() { ClientTickEvents.END_CLIENT_TICK.register(client -> { n++; }); }
    static void all() { new Timer().start(); new Timer().start(); }
}"#);
    assert_eq!(c.hooks["client_tick_post"][0].lines, ["// TODO (Java): n++;"]);
    // A variable of the method has the same name.
    let (names, lines) = with_members("static int n;", "int n = 2; n++;");
    assert_eq!((names.len(), lines[1].as_str()), (0, "n += 1;"));
    // Its logger doesn't look into it.
    let (names, _) = with_members("static int n; static final Logger LOG = LoggerFactory.getLogger(Main.class);", "n++;");
    assert_eq!(names, ["N"]);
}

#[test]
fn own_variables_in_own_methods() {
    let (names, lines) = with_members("static int n; private void step() { n++; }", "step();");
    assert_eq!((names, lines[2].as_str()), (vec!["N".to_string()], "    N.fetch_add(1, Relaxed);"));
}

#[test]
fn constants() {
    let members = "static final int LIMIT = 20 * 60; static final float SIZE = 2; static final String NAME = \"a\"; static final int[] X = {}; final int own = 3; static final String Y = load();";
    let (_, lines) = with_members(
        members,
        "client.player.sendSystemMessage(Component.literal(NAME + LIMIT)); float half = 1 / SIZE; if (half > Main.LIMIT) return; foo(own + Y);",
    );
    assert_eq!(
        lines,
        [
            "let _ = host.chat_line(Text::literal(format!(\"{}{}\", \"a\", (20 * 60))));",
            "let half = 1.0 / 2.0;",
            "if half > (((20 * 60)) as f64) {",
            "    return;",
            "}",
            "// TODO (Java): foo(own + Y);",
        ]
    );
}

#[test]
fn action_bar_choices_and_player_state() {
    let (_, lines) = with_members(
        "",
        r#"client.player.displayClientMessage(Component.literal(client.isPaused() ? "a" : "b"), true);
        client.player.sendOverlayMessage(Component.literal("a").append(Component.literal("b")).append("c"));
        client.gui.hud.setOverlayMessage(Component.empty(), false);
        client.gui.hud.setOverlayMessage(Component.empty(), true);
        if (client.player.isFallFlying() && !client.player.onGround()) return;
        assert client.player != null;"#,
    );
    assert_eq!(
        lines,
        [
            "let _ = host.show_action_bar(Text::literal(if host.is_paused() { \"a\" } else { \"b\" }));",
            "let _ = host.show_action_bar(Text::literal(\"a\").append(Text::literal(\"b\")).append(Text::literal(\"c\")));",
            "let _ = host.show_action_bar(Text::literal(\"\"));",
            "// TODO (Java): client.gui.hud.setOverlayMessage(Component.empty(), true);",
            "if host.local_is_fall_flying() && !host.local_is_on_ground() {",
            "    return;",
            "}",
        ]
    );
}

#[test]
fn a_text_that_changes_stays_java_where_it_is_used_again() {
    let (_, lines) = with_members(
        "",
        r#"MutableComponent a = Component.literal("a"); a.append("b"); client.player.sendSystemMessage(a);
        MutableComponent b = Component.literal("b"); client.player.sendSystemMessage(b.withStyle(ChatFormatting.RED)); client.player.sendSystemMessage(b);"#,
    );
    assert!(lines.contains(&"// TODO (Java): a.append(\"b\");".to_string()), "{lines:?}");
    assert!(lines.contains(&"// TODO (Java): client.player.sendSystemMessage(b.withStyle(ChatFormatting.RED));".to_string()));
}

#[test]
fn log_lines() {
    let logger = "static final Logger LOG = LoggerFactory.getLogger(\"a\"); static final Other OTHER = null;";
    let (_, lines) = with_members(
        logger,
        r#"LOG.info("Count {}", 3); LOG.warn("a" + 1); LOG.error("{} {}", 1); LOG.info("{a}"); LOG.info("half {}", 0.5); OTHER.info("a");"#,
    );
    assert_eq!(lines[..2], ["log::info!(\"Count {}\", 3);", "log::warn!(\"{}\", format!(\"{}{}\", \"a\", 1));"]);
    assert!(lines[2..].iter().all(|l| l.starts_with("// TODO (Java)")) && lines.len() == 6, "{lines:?}");
}

#[test]
fn arguments_are_tried_as_registered() {
    let usages = |registered: &[&str]| {
        let c = run(&format!(
            r#"
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
class A {{
    void init() {{
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, access) -> {{ {} }});
    }}
}}"#,
            registered.iter().map(|tree| format!("dispatcher.register({tree});")).collect::<String>()
        ));
        let run = &c.hooks["command"][0].lines;
        run.iter().filter_map(|l| l.strip_prefix("// /").map(str::to_string)).collect::<Vec<_>>()
    };
    let n = "argument(\"n\", IntegerArgumentType.integer())";
    let name = "argument(\"name\", StringArgumentType.word())";
    let rest = "argument(\"rest\", StringArgumentType.greedyString())";
    let run = "executes(context -> { return 1; })";

    // A text before a number, and a word before both.
    let tree = format!("literal(\"a\").then({rest}.{run}).then({n}.{run}).then(literal(\"b\").{run})");
    assert_eq!(usages(&[&tree]), ["a b", "a <rest:text>", "a <n:integer>"]);

    // `/a 5 b` runs `<n> <name>`: `<n>` is tried first, and the word `b` is only after `<name>`.
    let tree = format!("literal(\"a\").then({n}.then({name}.{run})).then({name}.then(literal(\"b\").{run}))");
    assert_eq!(usages(&[&tree]), ["a <n:integer> <name:word>", "a <name:word> b"]);

    // The same start registered again: what is new goes to the first `<n>`, which is still before `<name>`.
    let trees = [
        format!("literal(\"a\").then({n}.then(literal(\"b\").{run}))"),
        format!("literal(\"a\").then({name}.then({n}.{run}))"),
        format!("literal(\"a\").then({n}.then({name}.{run}))"),
    ];
    let trees: Vec<&str> = trees.iter().map(String::as_str).collect();
    let got = usages(&trees);
    assert_eq!(got, ["a <n:integer> b", "a <n:integer> <name:word>", "a <name:word> <n:integer>"]);
}

#[test]
fn small_questions_about_texts_numbers_and_the_screen() {
    let converted = |code: &str| lines(&run(&in_block(code))).to_vec();
    let hud = "String name = Component.translatable(\"key.jump\").getString(); int x = Math.min(client.getWindow().getGuiScaledWidth() / 2, 90); if (name.toLowerCase().contains(\"a\") || name.isEmpty() || !name.equals(\"b\")) { context.fill(x, 0, x + 1, 2, 0xFFFFFFFF); }";
    let got = converted(&format!("Minecraft client = Minecraft.getInstance(); {hud}"));
    for line in &got {
        println!("{line}");
    }
    assert!(got.iter().all(|l| !l.contains("TODO")), "{got:#?}");
    assert_eq!(converted("client.setScreen(null);"), ["host.close_screen();"]);
    let shift = "if (InputConstants.isKeyDown(client.getWindow(), GLFW.GLFW_KEY_LEFT_SHIFT)) { client.setScreen(null); }";
    assert_eq!(converted(shift)[0], "if host.is_key_down(\"key.keyboard.left.shift\") {");
    // What isn't known to be a text, and a listener's own screen.
    for code in [
        "if (list.isEmpty()) { client.setScreen(null); }",
        "client.setScreen(new OtherScreen());",
        "client.setScreen(new ConfigScreen(null));",
    ] {
        assert!(converted(code)[0].contains("TODO (Java)"), "{code}");
    }
}

#[test]
fn calls_of_the_mods_own_classes() {
    let names = "static class Names {
        static List<String> all = new ArrayList<>();
        static void add(String name) { all.add(name); }
        static String last() { return all.get(all.size() - 1); }
    }";
    let hook = |tick: &str| with_members(names, tick).1;
    assert_eq!(
        hook("Names.add(\"a\"); String last = Names.last(); client.player.sendSystemMessage(Component.literal(last));"),
        [
            "classes::test::Names::add(\"a\");",
            "let last = classes::test::Names::last();",
            "let _ = host.chat_line(Text::literal(last.clone()));",
        ]
    );
    assert_eq!(
        hook("Names.add(\"a\"); if (Names.last().isEmpty() && client.isPaused()) return;")[1..],
        ["if classes::test::Names::last().is_empty() && host.is_paused() {", "    return;", "}"]
    );
    // What is in the list depends on code that stays Java, or that nothing calls: so does what `last` gives.
    let stays = |lines: Vec<String>| assert!(lines.iter().all(|l| l.starts_with("// TODO (Java)")), "{lines:?}");
    stays(hook("String last = Names.last(); other.run(() -> Names.add(last));"));
    let more = format!("{names} void more() {{ Names.add(\"b\"); }}");
    stays(with_members(&more, "Names.add(Names.last());").1);

    let point = "static class Point { final int x; Point(int x) { this.x = x; } int twice() { return x * 2; } }";
    let tick = "Point p = new Point(4); int n = p.twice(); if (n > p.x && client.isPaused()) { p = new Point(n); }";
    assert_eq!(
        with_members(point, tick).1,
        [
            "let mut p = classes::test::Point::new(4);",
            "let n = p.twice();",
            "if n > p.x && host.is_paused() {",
            "    p = classes::test::Point::new(n);",
            "}",
        ]
    );
}

#[test]
fn drawing_with_the_mods_own_classes() {
    let hook = |tick: &str| {
        let c = run(&format!(
            r#"
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.network.chat.Component;
class Main implements ClientModInitializer {{
    static final Minecraft MC = Minecraft.getInstance();
    static class Panel {{
        static void draw(GuiGraphicsExtractor g, Font font, int x) {{ g.fill(x, 0, x + 5, 9, -1); g.text(font, "a", x, 0, -1); }}
        static int size(Font font, String text) {{ return text.length() * 6; }}
    }}
    public void onInitializeClient() {{
        HudElementRegistry.addLast(Identifier.parse("a:b"), (graphics, delta) -> {{
            {tick}
        }});
    }}
}}"#
        ));
        c.hooks.values().next().map(|b| b[0].lines.clone()).unwrap_or_default()
    };
    let made = "    let graphics = &mut classes::Graphics::new(event.draw, host);";
    // One after another, they share it.
    assert_eq!(
        hook("Panel.draw(graphics, MC.font, 3); graphics.text(MC.font, Component.literal(\"x\"), 1, 2, -1);"),
        [
            "{",
            made,
            "    classes::test::Panel::draw(graphics, classes::Font, 3);",
            "    graphics.text(mod_api::Text::literal(\"x\"), 1, 2, -1, true);",
            "}"
        ]
    );
    // A variable that only Java uses goes back to Java, with all its lines.
    assert_eq!(
        hook("int width = graphics.guiWidth(); int left = width / 2 - this.unknown(); Panel.draw(graphics, MC.font, 3);"),
        [
            "// TODO (Java): int width = graphics.guiWidth();",
            "// TODO (Java): int left = width / 2 - this.unknown();",
            "{",
            made,
            "    classes::test::Panel::draw(graphics, classes::Font, 3);",
            "}"
        ]
    );
    let scaled = |then: &str| {
        hook(&format!("graphics.pose().pushMatrix(); graphics.pose().scale(2, 2); {then} graphics.pose().popMatrix();"))
    };
    assert_eq!(
        scaled("int x = 5; graphics.centeredText(MC.font, \"a\", x, 2, -1);"),
        [
            "{",
            made,
            "    graphics.push();",
            "    graphics.scale(2.0, 2.0);",
            "    let x = 5;",
            "    graphics.centered_text(mod_api::Text::literal(\"a\"), x, 2, -1);",
            "    graphics.pop();",
            "}",
        ]
    );
    // Not one without the other.
    let lines = scaled("other.run();");
    assert!(lines.len() == 4 && lines.iter().all(|l| l.starts_with("// TODO (Java)")), "{lines:?}");
    assert_eq!(
        hook("int w = MC.font.width(\"abc\"); if (w > 5) { Panel.draw(graphics, MC.font, w); }")[..5],
        ["let w = {", made, "    graphics.width(&mod_api::Text::literal(\"abc\"))", "};", "if w > 5 {"]
    );
}
