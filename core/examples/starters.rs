//! Writes starter projects from small made-up mods, for `.github/workflows/starters.yml` to compile
//! against the real SDKs: `cargo run -p hopper-core --features convert --example starters -- <new folder>`.
//!
//! The folder gets one project per mod and build, `<game>-<build>/<mod>`: for each Minecraft version,
//! the newest Horizon build and the newest Sunrise SDK for it.

use hopper_core::builds::{self, Build, Target};
use hopper_core::convert::{self, JavaFile};
use hopper_core::generate::{self, Source};
use hopper_core::library::Library;
use std::io::Write;
use std::path::Path;

/// A class, field or method a mod uses: `net.minecraft.client.Minecraft`, `getInstance`.
type Name = (String, Option<String>);

struct Mod {
    id: &'static str,
    /// The files of its jar.
    jar: Vec<(String, Vec<u8>)>,
    /// Its made-up Java source, for the converter.
    java: Option<&'static str>,
    /// Hooks its project must have: with none written, the project would compile and prove nothing.
    hooks: &'static [&'static str],
}

/// A compiled class: only the names it uses and its `@Mixin`, which is all Hopper reads of one.
#[derive(Default)]
struct Class {
    count: u16,
    pool: Vec<u8>,
}

impl Class {
    fn add(&mut self, tag: u8, parts: &[&[u8]]) -> [u8; 2] {
        self.pool.push(tag);
        parts.iter().for_each(|p| self.pool.extend(*p));
        self.count += 1;
        self.count.to_be_bytes()
    }

    fn text(&mut self, s: &str) -> [u8; 2] {
        self.add(1, &[&(s.len() as u16).to_be_bytes(), s.as_bytes()])
    }

    fn class(&mut self, name: &str) -> [u8; 2] {
        let name = self.text(&name.replace('.', "/"));
        self.add(7, &[&name])
    }

    /// The attribute with one annotation, whose `key` is the one text `value`.
    fn annotation(&mut self, ty: &str, key: &str, value: &str) -> Vec<u8> {
        let (attribute, ty) = (self.text("RuntimeInvisibleAnnotations"), self.text(ty));
        let (key, value) = (self.text(key), self.text(value));
        let body = [&[0, 1][..], &ty, &[0, 1], &key, b"[", &[0, 1], b"s", &value].concat();
        [&[0, 1][..], &attribute, &(body.len() as u32).to_be_bytes(), &body].concat()
    }

    /// The class file of `name`, which uses `names`; `mixin` is the class and method it is a mixin of.
    fn file(name: &str, names: &[Name], mixin: Option<(&str, &str)>) -> Vec<u8> {
        let mut c = Class::default();
        let this = c.class(name);
        for (class, member) in names {
            let class = c.class(class);
            if let Some(member) = member {
                let (member, ty) = (c.text(member), c.text("()V"));
                let member = c.add(12, &[&member, &ty]);
                c.add(10, &[&class, &member]);
            }
        }
        // No fields; with a mixin, one method with its injector.
        let mut members = vec![0, 0, 0, 0];
        let mut attributes = vec![0, 0];
        if let Some((class, method)) = mixin {
            let (own, ty) = (c.text("hopper$demo"), c.text("()V"));
            let inject = c.annotation("Lorg/spongepowered/asm/mixin/injection/Inject;", "method", method);
            members = [&[0, 0, 0, 1, 0, 2][..], &own, &ty, &inject].concat();
            attributes = c.annotation("Lorg/spongepowered/asm/mixin/Mixin;", "targets", class);
        }
        let head = [&[0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65][..], &(c.count + 1).to_be_bytes(), &c.pool].concat();
        // Access, this, super, then no interfaces.
        [&head[..], &[0, 33], &this, &[0, 0, 0, 0], &members, &attributes].concat()
    }
}

fn uses(names: &[(&str, &str)]) -> Vec<Name> {
    names.iter().map(|(c, m)| (c.to_string(), Some(m.to_string()))).collect()
}

fn fabric(id: &str) -> (String, Vec<u8>) {
    let json = format!(
        r#"{{"schemaVersion":1,"id":"{id}","version":"1.0","name":"Demo \"{id}\"","description":"A made-up mod.\nIt does nothing.","environment":"client","license":"MIT"}}"#
    );
    ("fabric.mod.json".into(), json.into_bytes())
}

const KEYS_JAVA: &str = r#"
package demo;

import com.mojang.brigadier.arguments.IntegerArgumentType;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
import net.fabricmc.fabric.api.client.command.v2.ClientCommands;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.fabricmc.fabric.api.client.message.v1.ClientReceiveMessageEvents;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerLifecycleEvents;
import net.minecraft.ChatFormatting;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.util.ARGB;
import org.lwjgl.glfw.GLFW;

import java.util.ArrayList;
import java.util.List;

public class Main implements ClientModInitializer {
    private static final Minecraft CLIENT = Minecraft.getInstance();
    private static KeyMapping open;

    @Override
    public void onInitializeClient() {
        open = KeyMappingHelper.registerKeyMapping(new KeyMapping("key.demo.open", GLFW.GLFW_KEY_K, KeyMapping.Category.MISC));
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (open.consumeClick()) {
                client.player.sendSystemMessage(Component.literal("Hello"));
            }
        });
        // A second listener on the same hook, and methods of the mod's own.
        ClientTickEvents.END_CLIENT_TICK.register(Main::tick);
        ClientCommandRegistrationCallback.EVENT.register((dispatcher, access) -> dispatcher.register(ClientCommands.literal("demo")
            .requires(source -> source.getPlayer() != null)
            .then(ClientCommands.argument("type", IntegerArgumentType.integer()).executes(context -> {
                context.getSource().sendFeedback(Component.literal("Type " + IntegerArgumentType.getInteger(context, "type")));
                return 1;
            }))));
        ClientReceiveMessageEvents.GAME.register((message, overlay) -> {
            if (!overlay) CLIENT.player.sendSystemMessage(message);
        });
        HudElementRegistry.addLast(Identifier.fromNamespaceAndPath("demo", "panel"), (graphics, delta) -> {
            int width = CLIENT.font.width("Panel");
            Panel.draw(graphics, CLIENT.font, width + 4);
            graphics.pose().pushMatrix();
            graphics.pose().translate(4, 40);
            graphics.pose().scale(2, 2);
            graphics.centeredText(CLIENT.font, Component.literal("Big"), width, 0, 0xFFFFFFFF);
            graphics.pose().popMatrix();
        });
        // An event that only the library knows.
        ServerLifecycleEvents.SERVER_STARTED.register(server -> server.getPlayerList().reloadResources());
    }

    private static void tick(Minecraft client) {
        if (CLIENT.level == null || client.isPaused()) return;
        greet(client.player, "Hi", open.isDown());
        Mark mark = new Mark(Side.LEFT.other(), "mark");
        int at = mark.steps(3);
        if (at > 2 && !client.isPaused()) Path.keep(mark.name, new BlockPos(at, 64, 0));
        client.player.sendSystemMessage(Component.literal(Path.last()));
        count(client.player, 7, 3);
    }

    // Whole numbers that become fractions, and text that is joined, changed and used again.
    private static void count(LocalPlayer player, float width, int columns) {
        double column = 5;
        column += 1;
        float half = columns / 2;
        String line = "At ";
        line = line + columns + ", " + open.isDown();
        line += 1;
        Component text = Component.literal(line);
        while (width / columns > column - half && open.consumeClick()) player.sendSystemMessage(text);
        player.sendSystemMessage(text);
        player.sendSystemMessage(Component.literal(line).withStyle(ChatFormatting.GOLD));
    }

    private static void greet(LocalPlayer player, String text, boolean again) {
        CLIENT.execute(() -> {
            if (!again) return;
            player.sendSystemMessage(Component.literal(text));
        });
        if (again) return;
        player.sendSystemMessage(Component.literal("Bye"));
    }

    // Classes that need little of the game, and what the listener keeps in them.
    enum Side {
        LEFT(-1), RIGHT(1);
        final int step;
        Side(int step) { this.step = step; }
        Side other() { return this == LEFT ? RIGHT : LEFT; }
    }

    record Mark(Side side, String name) {
        int steps(int count) { return side.step * count; }
    }

    static class Panel {
        private static final Identifier ICON = Identifier.fromNamespaceAndPath("demo", "textures/gui/icon.png");

        static void draw(GuiGraphicsExtractor graphics, Font font, int width) {
            graphics.enableScissor(0, 0, width, 32);
            graphics.fill(0, 0, width, 32, ARGB.color(128, 0x202020));
            graphics.fillGradient(0, 0, width, 8, 0xFF0000FF, 0x000000FF);
            graphics.outline(0, 0, width, 32, 0xFFFF0000);
            graphics.text(font, "Panel", 2, line(graphics, font, "Line", 2), ARGB.white(0.5f), false);
            graphics.blit(RenderPipelines.GUI_TEXTURED, ICON, 2, 22, 0, 0, 8, 8, 8, 8);
            graphics.disableScissor();
        }

        static int line(GuiGraphicsExtractor graphics, Font font, String text, int y) {
            graphics.text(font, text, graphics.guiWidth() / 2 - font.width(text) / 2, y, -1);
            return y + font.lineHeight + 1;
        }
    }

    static class Path {
        private static final List<String> KEPT = new ArrayList<>();
        private static BlockPos end;
        private int at;

        static void keep(String name, BlockPos pos) {
            if (end == null || !end.equals(pos)) KEPT.add(name);
            end = pos.above();
        }

        static String last() { return KEPT.isEmpty() ? "" : KEPT.get(KEPT.size() - 1); }

        int go(Side side, int steps) {
            for (int i = 0; i < steps; i++) at += side.step;
            return at;
        }

        String shown(String name) { return name.isEmpty() ? "none" : name + ": " + at * 2; }
    }
}
"#;

fn mods(library: &Library) -> Vec<Mod> {
    let lang = |id: &str| {
        let text = br#"{"key.demo.open":"Open","key.demo.close":"Close"}"#;
        vec![(format!("assets/{id}/lang/en_us.json"), text.to_vec())]
    };
    let keys = uses(&[
        ("net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper", "registerKeyMapping"),
        ("net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents", "END_CLIENT_TICK"),
        ("net.minecraft.client.KeyMapping", "consumeClick"),
    ]);
    let file = |path: &str| vec![(path.to_string(), b"made up".to_vec())];
    // Every name of the library, so every hook it can lead to is written.
    let all: Vec<Name> =
        library.entries.iter().flat_map(|e| e.keys().map(|(c, m)| (c.to_string(), m.map(str::to_string)))).collect();
    let mut everything = vec![fabric("everything")];
    for (i, names) in all.chunks(500).enumerate() {
        everything.push((format!("demo/Names{i}.class"), Class::file("demo.Names", names, None)));
    }
    let simple =
        |id, names: &[Name], mixin| vec![fabric(id), ("demo/Main.class".to_string(), Class::file("demo.Main", names, mixin))];
    vec![
        Mod { id: "keys", jar: [simple("keys", &keys, None), lang("keys")].concat(), java: None, hooks: &["client_tick_post"] },
        Mod {
            id: "converted",
            jar: [simple("converted", &keys, None), lang("converted")].concat(),
            java: Some(KEYS_JAVA),
            hooks: &["client_tick_post", "client_chat_received", "register_client_commands", "render_gui_post", "server_started"],
        },
        Mod {
            id: "hud",
            jar: simple(
                "hud",
                &uses(&[("net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry", "addLast")]),
                None,
            ),
            java: None,
            hooks: &["render_gui_post"],
        },
        Mod {
            id: "mixin",
            jar: simple("mixin", &[], Some(("net.minecraft.client.gui.Gui", "extractRenderState"))),
            java: None,
            hooks: &["render_gui_post"],
        },
        Mod {
            id: "neoforge",
            jar: vec![
                (
                    "META-INF/neoforge.mods.toml".into(),
                    b"modLoader=\"javafml\"\nlicense=\"MIT\"\n[[mods]]\nmodId=\"neoforge_demo\"\nversion=\"1.0\"\ndisplayName=\"NeoForge demo\"\n".to_vec(),
                ),
                (
                    "demo/Main.class".into(),
                    Class::file("demo.Main", &uses(&[("net.neoforged.neoforge.client.event.ClientTickEvent$Post", "<init>")]), None),
                ),
            ],
            java: None,
            hooks: &["client_tick_post"],
        },
        Mod { id: "nothing", jar: simple("nothing", &[], None), java: None, hooks: &[] },
        // Files of the original's: with code the port takes some of them, without it all.
        Mod {
            id: "files",
            jar: [
                simple("files", &[], None),
                file("assets/files/textures/item/gem.png"),
                file("assets/minecraft/textures/item/apple.png"),
                file("data/files/recipe/gem.json"),
            ]
            .concat(),
            java: None,
            hooks: &[],
        },
        Mod { id: "only_files", jar: vec![fabric("only_files"), file("data/only_files/recipe/gem.json").remove(0)], java: None, hooks: &[] },
        Mod { id: "everything", jar: everything, java: None, hooks: &["client_tick_post", "render_gui_post"] },
    ]
}

fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in files {
        z.start_file(name.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(bytes).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn project(library: &Library, m: &Mod, build: &Build, out: &Path) {
    let converted = m.java.map(|text| {
        let files = [JavaFile { path: "src/client/java/demo/Main.java".into(), text: text.into() }];
        convert::convert(library, &files, &generate::key_id)
    });
    let source = Source {
        title: m.id,
        url: "",
        license: "MIT",
        converted: converted.as_ref().map(|c| (c, "https://example.com/made-up")),
        unconverted: None,
        source_code: None,
        build,
        // Not the jar's: the check doesn't look for the jar.
        sha512: Some(&"0a".repeat(64)),
        private: false,
    };
    let made = generate::generate(library, &source, &zip(&m.jar)).unwrap_or_else(|e| panic!("{}: {e}", m.id));
    for (path, bytes) in &made.files {
        let path = out.join(m.id).join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    let lib = made.files.iter().find(|(n, _)| n == "src/lib.rs").map(|(_, b)| String::from_utf8_lossy(b)).unwrap();
    for hook in m.hooks {
        assert!(lib.contains(&format!("    fn {hook}(")), "{}: no {hook} hook in\n{lib}", m.id);
    }
    if m.java.is_some() {
        assert!(lib.contains("consume_click"), "{}: nothing converted in\n{lib}", m.id);
        assert!(made.files.iter().any(|(n, _)| n == "src/classes/main.rs"), "{}: no classes", m.id);
        assert!(lib.contains("classes::main::Panel::draw(graphics"), "{}: the listener doesn't draw with them", m.id);
        assert!(lib.contains("classes::main::Path::keep("), "{}: the listener doesn't call its classes", m.id);
    }
    println!("{}: {} hooks", out.join(m.id).display(), lib.matches("\n    fn ").count() - 1);
}

fn main() {
    let out = std::env::args().nth(1).expect("give the folder to write to");
    let out = Path::new(&out);
    assert!(!out.exists(), "{} already exists", out.display());
    let library = Library::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../library")).expect("the library");
    let mods = mods(&library);
    for target in Target::ALL {
        let all = builds::all(target);
        // The newest build of each Minecraft version: the last one of its game.
        let wanted = |(i, b): &(usize, &Build)| all[i + 1..].iter().all(|later| later.game != b.game);
        for (_, build) in all.iter().enumerate().filter(wanted) {
            let folder = out.join(format!("{}-{}", target.id(), build.short()));
            mods.iter().for_each(|m| project(&library, m, build, &folder));
        }
    }
}
