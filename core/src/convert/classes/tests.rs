use crate::convert::{JavaFile, convert};
use crate::library::Library;

/// The files written for these Java files, by their names.
fn classes(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let files: Vec<JavaFile> = files
        .iter()
        .map(|(name, text)| JavaFile { path: format!("demo/{name}.java"), text: format!("package demo; {text}") })
        .collect();
    convert(&Library::default(), &files, &crate::generate::key_id).classes.files
}

fn one(java: &str) -> String {
    classes(&[("Demo", java)]).pop().map_or(String::new(), |f| f.1)
}

/// What a method `static R f(P)` becomes, without its first and last line; empty if it stays Java.
fn body(signature: &str, code: &str) -> String {
    let rust = one(&format!("class Demo {{ static {signature} {{ {code} }} static int zz(int a) {{ return a + 1; }} }}"));
    let Some((_, rest)) = rust.split_once("pub fn f(") else { return String::new() };
    let (_, rest) = rest.split_once('\n').unwrap();
    let (body, _) = rest.split_once("\n    }").unwrap();
    body.lines().map(|l| l.strip_prefix("        ").unwrap_or(l)).collect::<Vec<_>>().join("\n")
}

#[test]
fn numbers_have_the_types_java_gives_them() {
    for (signature, java, rust) in [
        ("double f(int a, float b)", "return a / 2 + a / 2.0 * b;", "(a / 2) as f64 + a as f64 / 2.0 * b as f64"),
        ("float f(int a)", "return a * 0.5f;", "a as f32 * 0.5"),
        ("float f(int a)", "return 1 / 3f;", "1.0_f32 / 3.0_f32"),
        ("long f(int a)", "return a * 2L;", "a as i64 * 2"),
        ("boolean f(float a, long b)", "return (int) a < b;", "(a as i32 as i64) < b"),
        ("int f(int a)", "return a - (a - 1) - -a;", "a - (a - 1) - -a"),
        ("byte f(double a)", "return (byte) a;", "a as i32 as i8"),
        ("int f(double a)", "return Mth.floor(a) + Math.max(1, 2);", "f64::floor(a) as i32 + i32::max(1, 2)"),
        ("long f(double a)", "return Math.round(a);", "f64::floor(a + 0.5) as i64"),
        ("int f(int a)", "return (a ^ a >>> 13) * 31;", "i32::wrapping_mul(a ^ ((a as u32) >> 13) as i32, 31)"),
    ] {
        assert_eq!(body(signature, java), rust, "{java}");
    }
}

#[test]
fn names_as_rust_writes_them() {
    let rust = one(
        "class HUD_Demo { private int CHAT_WIDTH; private int maxHUDLines; int getHUDLine(int aB) { return CHAT_WIDTH + maxHUDLines * aB; } }",
    );
    for part in [
        "pub struct HUDDemo {",
        "pub chat_width: i32",
        "pub fn get_hud_line(&self, a_b: i32)",
        "self.chat_width + self.max_hud_lines * a_b",
    ] {
        assert!(rust.contains(part), "{part}\n{rust}");
    }
}

#[test]
fn statements() {
    let java = "int s = 0; for (int i = 0; i < n; i++) { if (i == 3) continue; s += i; } while (s > 9) s /= 2; return s;";
    let rust = "let mut s = 0;\nfor i in 0..n {\n    if i == 3 {\n        continue;\n    }\n    s += i;\n}\nwhile s > 9 {\n    s /= 2;\n}\ns";
    assert_eq!(body("int f(int n)", java), rust);
    // The body changes where the loop ends.
    let rust = body("int f(int n)", "for (int i = 0; i < n; i++) { if (i == 3) continue; n--; } return n;");
    assert!(rust.contains("while i < n {") && rust.contains("i += 1;\n            continue;"), "{rust}");
    let rust = body("int f(int n)", "switch (n) { case 1: case 2: n = 5; break; default: return 0; } return n;");
    assert_eq!(
        rust,
        "let mut n = n;\nmatch n {\n    1 | 2 => {\n        n = 5;\n    }\n    _ => {\n        return 0;\n    }\n}\nn"
    );
    let rust = body("int f(int[] a)", "int[] b = new int[a.length]; b[b.length - 1] = a[0]; return b[0];");
    assert!(rust.contains("let at = (b.len() as i32 - 1) as usize;"), "{rust}");
    assert_eq!(
        body("int f(int n)", "if (n < 0) throw new IllegalArgumentException(\"n\"); return n;"),
        "if n < 0 {\n    panic!(\"{}\", \"n\");\n}\nn"
    );
}

#[test]
fn texts_and_lists() {
    assert_eq!(body("String f(String a, int n)", "return \"{\" + a + n + \"!\";"), "format!(\"{{{}{}!\", a, n)");
    assert_eq!(body("boolean f(String a)", "return a.equals(\"x\") || a.isEmpty();"), "a == \"x\" || a.is_empty()");
    assert_eq!(body("String f(String a)", "return a;"), "a.to_string()");
    let java = "List<String> out = new ArrayList<>(); for (String s : in) { if (!out.contains(s)) out.add(s); } return out;";
    let rust = body("List<String> f(List<String> in)", java);
    assert!(rust.starts_with("let mut out: Vec<String> = Vec::new();\nfor s in in_.iter().cloned() {"), "{rust}");
    assert!(rust.contains("out.push(s.clone());") && rust.ends_with("\nout"), "{rust}");
}

#[test]
fn what_rust_does_otherwise_stays_java() {
    for (signature, java) in [
        // Whether they are the same object, or `null`.
        ("boolean f(String a, String b)", "return a == b;"),
        // `1.0E10`
        ("String f(double a)", "return \"\" + a;"),
        ("String f(double a)", "return String.format(\"%.1f\", a);"),
        // The caller's list would change, or have another name.
        ("void f(List<Integer> a)", "a.add(1);"),
        ("List<Integer> f(List<Integer> a)", "return a;"),
        ("int f(int a)", "List<Integer> x = new ArrayList<>(); List<Integer> y = x; return a;"),
        ("int f(int a)", "try { a++; } catch (Exception e) { } return a;"),
        ("int f(int a)", "return a++;"),
        ("int f(int a)", "switch (a) { case 1: a = 2; case 2: a = 3; } return a;"),
        ("int f(Minecraft a)", "return 1 + 1;"),
        ("int f(int a)", "return other + unknown(a);"),
    ] {
        assert_eq!(body(signature, java), "", "{java}");
    }
}

#[test]
fn enums_records_and_objects() {
    let rust = one(
        "class Demo {
            enum Side { LEFT(1), FAR_RIGHT(2); final int at; Side(int at) { this.at = at; } Side other() { return this == LEFT ? FAR_RIGHT : LEFT; } }
            record Point(int x, int y) { Point plus(Point o) { return new Point(x + o.x, y + o.y()); } }
            static class Counter { private int count; private ItemStack stack; int add(int n) { count += n; return count; } void none() { stack = null; } }
            static int all(Side side) { int n = 0; for (Side s : Side.values()) n += s.at; return n + side.at; }
        }",
    );
    for part in [
        "pub enum Side {\n    Left,\n    FarRight,\n}",
        "pub fn at(self) -> i32 {\n        match self {\n            Self::Left => 1,\n            Self::FarRight => 2,",
        "if self == Self::Left { Self::FarRight } else { Self::Left }",
        "Self { x: self.x + o.x, y: self.y + o.y }",
        "pub fn add(&mut self, n: i32) -> i32 {\n        self.count += n;\n        self.count\n    }",
        "    // TODO (Java): `stack` (no rule for `ItemStack`)",
        "    // TODO (Java): `none` (no rule for `ItemStack`)",
        "for s in Side::ALL.iter().copied() {",
    ] {
        assert!(rust.contains(part), "{part}\n{rust}");
    }
}

#[test]
fn classes_of_other_files() {
    let files = classes(&[
        (
            "Demo",
            "class Demo { static int f(int a) { return Helper.twice(a) + Helper.lost(a); } static int g(int a) { return Helper.twice(a) + 1; } }",
        ),
        ("Helper", "class Helper { static int twice(int a) { return a * 2; } static int lost(int a) { return Thing.of(a); } }"),
        ("Unused", "class Unused { static final int A = 1; int get() { return 1; } }"),
    ]);
    let names: Vec<&str> = files.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["demo", "helper"]);
    assert!(files[0].1.contains("use super::helper::Helper;") && files[0].1.contains("Helper::twice(a) + 1"));
    // It calls one that stays Java.
    assert!(files[0].1.contains("// TODO (Java): `f` (no rule for `lost()`)"), "{}", files[0].1);
}

#[test]
fn another_classs_own_version_is_not_called() {
    let files = classes(&[
        ("Demo", "class Demo { int size() { return 1; } int twice() { return size() * 2; } int own() { return 3 * 3; } }"),
        ("Big", "class Big extends Demo { int size() { return 5; } }"),
    ]);
    assert!(files[0].1.contains("pub fn own(&self)") && files[0].1.contains("`twice` (no rule for `size()`)"), "{}", files[0].1);
}

#[test]
fn calls_in_calls_end() {
    let call = (0..60).fold("a".to_string(), |inside, _| format!("g({inside})"));
    let java = format!(
        "class Demo {{ static int g(int a) {{ return a + 1; }} static int g(float a) {{ return 2 * 2; }} static int f(int a) {{ return {call}; }} }}"
    );
    assert!(one(&java).contains("`f` (no rule for `code too long`)"));
}

const IMPORTS: &str = "import net.minecraft.core.*; import net.minecraft.core.BlockPos; import net.minecraft.core.Direction;
    import net.minecraft.world.phys.Vec3; import net.minecraft.world.level.ChunkPos; import net.minecraft.resources.Identifier;
    import net.minecraft.network.chat.Component; import net.minecraft.network.chat.MutableComponent;";

/// The same as `body`, in a file that imports Minecraft's classes.
fn game(signature: &str, code: &str) -> String {
    let rust =
        one(&format!("{IMPORTS} class Demo {{ static {signature} {{ {code} }} static int zz(int a) {{ return a + 1; }} }}"));
    let Some((_, rest)) = rust.split_once("pub fn f(") else { return String::new() };
    let (_, rest) = rest.split_once('\n').unwrap();
    rest.split_once("\n    }").unwrap().0.replace("        ", "")
}

#[test]
fn the_games_simple_values() {
    for (signature, java, rust) in [
        ("BlockPos f(BlockPos p)", "return p.above(2).north();", "p.offset(0, 2, 0).offset(0, 0, -1)"),
        ("int f(BlockPos p)", "return p.getX() + new BlockPos(1, 2, 3).getY();", "p.x + mod_api::BlockPos::new(1, 2, 3).y"),
        ("boolean f(BlockPos p)", "return p.equals(BlockPos.ZERO);", "p == mod_api::BlockPos::new(0, 0, 0)"),
        (
            "int f(ChunkPos c)",
            "return c.getMinBlockX() + ChunkPos.containing(BlockPos.ZERO).z();",
            "c.x * 16 + mod_api::BlockPos::new(0, 0, 0).chunk().z",
        ),
        ("Vec3 f(Vec3 v)", "return v.scale(2);", "{ let (v, n) = (v, 2.0); std::array::from_fn::<f64, 3, _>(|i| v[i] * n) }"),
        ("double f(Vec3 v)", "return v.x + v.y();", "v[0] + v[1]"),
        ("boolean f(Direction d)", "return d.getOpposite() == Direction.UP;", "d.opposite() == mod_api::Direction::Up"),
        (
            "Identifier f(String s)",
            "return Identifier.fromNamespaceAndPath(\"demo\", s);",
            "mod_api::Identifier::from_parts(\"demo\", s).unwrap()",
        ),
        ("String f(Identifier id)", "return id + id.getPath();", "format!(\"{}{}\", id, id.path())"),
        (
            "Component f(int n)",
            "return Component.translatable(\"a.b\", n);",
            "mod_api::Text::translate(\"a.b\", vec![mod_api::Text::literal(format!(\"{}\", n))])",
        ),
        (
            "Component f(int n)",
            "return Component.literal(\"a\").withStyle(ChatFormatting.RED).append(\"b\");",
            "({ let mut t = mod_api::Text::literal(\"a\"); t.style.color = Some(\"red\".into()); t }).append(mod_api::Text::literal(\"b\"))",
        ),
    ] {
        assert_eq!(game(signature, java), rust, "{java}");
    }
}

#[test]
fn a_text_that_others_have_isnt_added_to() {
    let rust = game("Component f(int n)", "MutableComponent t = Component.literal(\"a\"); if (n > 1) t.append(\"b\"); return t;");
    assert!(rust.contains("t.children.push(mod_api::Text::literal(\"b\"));") && rust.ends_with("\nt"), "{rust}");
    for java in ["a.append(\"b\"); return a;", "MutableComponent t = a; t.append(\"b\"); return t;", "return a.append(\"b\");"] {
        assert_eq!(game("Component f(MutableComponent a)", java), "", "{java}");
    }
}

#[test]
fn another_class_of_the_same_name_stays_java() {
    let rust = one(
        "import java.awt.Component; class Demo { static int f(Component c) { return 1 + 1; } static int zz(int a) { return a + 1; } }",
    );
    assert!(rust.contains("`f` (no rule for `Component`)"), "{rust}");
}

#[test]
fn what_the_mod_keeps() {
    let rust = one(
        "class Demo { static int ticks; static String last = null; private static final List<Integer> SEEN = new ArrayList<>();
            static final int[] SLOTS = {1, 2};
            static void tick(int n) { ticks++; ticks += n; SEEN.add(n); SEEN.add(SEEN.size()); last = \"a\" + n; }
            static int size() { return SEEN.size() + ticks + SLOTS[1]; }
            static String shown() { if (last == null) return \"none\"; return last; } }",
    );
    for part in [
        "pub fn ticks() -> &'static super::Kept<i32> {",
        "super::Kept::new(|| None);",
        "Self::ticks().set(Self::ticks().get() + 1);",
        "Self::ticks().set(Self::ticks().get() + n);",
        "Self::seen().change(|all| all.push(n));",
        // `change` would wait for itself.
        "let a = Self::seen().read().len() as i32;\n            Self::seen().change(|all| all.push(a));",
        "Self::last().set(Some(format!(\"a{}\", n)));",
        "pub const SLOTS: &'static [i32] = &[1, 2];",
        "Self::seen().read().len() as i32 + Self::ticks().get() + Self::SLOTS[1]",
    ] {
        assert!(rust.contains(part), "{part}\n{rust}");
    }
}

#[test]
fn what_code_that_stays_java_changes_stays_java() {
    let read = "static int f(int a) { return N + a; } static int zz(int a) { return a + 1; }";
    for java in [
        format!("class Demo {{ static int N; static void set(Minecraft c) {{ N = c.fps; }} {read} }}"),
        format!("class Demo {{ static int N; static {{ N = 4; }} {read} }}"),
        // The first value would need itself.
        format!("class Demo {{ static int N = f(1); {read} }}"),
        "class Demo { static final int[] N = {1}; static void set(Minecraft c) { N[0] = c.fps; } static int f(int a) { return N[0] + a; } static int zz(int a) { return a + 1; } }".into(),
        "class Demo { static final List<Integer> N = new ArrayList<>(); static { N.add(1); } static int f(int a) { return N.size() + a; } static int zz(int a) { return a + 1; } }".into(),
    ] {
        let rust = one(&java);
        assert!(rust.contains("pub fn zz(") && !rust.contains("pub fn f("), "{java}\n{rust}");
    }
    let files = classes(&[
        ("Demo", &format!("class Demo {{ static int N; {read} }}")),
        ("Other", "class Other { void on(Minecraft c) { Demo.N = c.fps; } }"),
    ]);
    assert!(!files[0].1.contains("pub fn f("), "{}", files[0].1);
}

#[test]
fn values_that_can_be_null() {
    for (signature, java, rust) in [
        ("String f(int a)", "return a > 1 ? \"b\" : null;", "if a > 1 { Some(\"b\".to_string()) } else { None }"),
        (
            "int f(String a)",
            "if (a == null) return 0; return a.length();",
            "if a.is_none() {\nreturn 0;\n}\na.as_deref().unwrap().encode_utf16().count() as i32",
        ),
        ("boolean f(String a)", "return a != null && a.isEmpty();", "a.is_some() && a.as_deref().unwrap().is_empty()"),
        ("int f(Map<String, Integer> a)", "return a.get(\"b\");", "a.get(\"b\").cloned().unwrap()"),
        (
            "String f(Map<String, String> a)",
            "String b = a.get(\"b\"); return b != null ? b : \"\";",
            "let b = a.get(\"b\").cloned();\n(if b.is_some() { b.as_deref().unwrap() } else { \"\" }).to_string()",
        ),
    ] {
        let body = body(signature, java).lines().map(str::trim_start).collect::<Vec<_>>().join("\n");
        assert_eq!(body, rust, "{java}");
    }
    // It may be `null` where `a` can't.
    assert_eq!(
        body("int f(String b)", "if (b == null) { zz(1); } return g(b); } static int g(String a) { return a.length();"),
        ""
    );
}

#[test]
fn drawing() {
    let rust = one(r#"
        import net.minecraft.client.Minecraft; import net.minecraft.client.gui.Font; import net.minecraft.client.gui.GuiGraphicsExtractor; import net.minecraft.client.renderer.RenderPipelines; import net.minecraft.network.chat.Component; import net.minecraft.resources.Identifier; import org.joml.Matrix3x2fStack;
        class Demo {
            private static final Minecraft MC = Minecraft.getInstance();
            static final Identifier ICON = Identifier.fromNamespaceAndPath("demo", "textures/gui/icon.png");
            static int line(GuiGraphicsExtractor g, Font font, String text, int y) { g.text(font, text, 2, y, 0xFFFFFFFF); return y + font.lineHeight + 1; }
            static void draw(GuiGraphicsExtractor graphics, float size, String name, Component title) {
                Font font = MC.font;
                int x = graphics.guiWidth() / 2 - font.width(title) / 2;
                graphics.pose().pushMatrix();
                graphics.pose().translate(x, 4);
                graphics.pose().scale(size, size);
                graphics.fill(-2, -2, font.width(name) + 2, 10, 0x80000000);
                graphics.text(font, title, 0, 0, 0xFFFFFF55, false);
                graphics.pose().popMatrix();
                int y = line(graphics, font, name, font.width(name));
                line(graphics, font, name, line(graphics, font, "b", y));
                graphics.centeredText(font, name + y, MC.getWindow().getGuiScaledWidth() / 2, y, -1);
                graphics.blit(RenderPipelines.GUI_TEXTURED, ICON, x, y, 0, 0, 16, 16, 16, 16);
                graphics.blit(RenderPipelines.GUI_TEXTURED, ICON, x, y, 0, 0.5f, 16, 16, 8, 8, 32, 32, 0xFF00FF00);
                Matrix3x2fStack pose = graphics.pose();
                pose.rotate(0.5f);
                graphics.enableScissor(0, 0, line(graphics, font, "a", 1), 5);
                graphics.disableScissor();
                graphics.nextStratum();
            }
            static void other(GuiGraphicsExtractor graphics) { graphics.blitSprite(RenderPipelines.GUI_TEXTURED, ICON, 1, 2, 3, 4); }
        }"#);
    for line in [
        "pub fn line(g: &mut super::Graphics, font: super::Font, text: &str, y: i32) -> i32 {",
        "let x: i32 = i32::wrapping_sub(graphics.gui_width() / 2, graphics.width(title) / 2);",
        "graphics.push();",
        "graphics.translate(x as f32, 4.0);",
        "graphics.fill(-2, -2, graphics.width(&mod_api::Text::literal(name)).wrapping_add(2), 10, 0x80000000_u32 as i32);",
        "graphics.text(title.clone(), 0, 0, 0xFFFFFF55_u32 as i32, false);",
        "graphics.pop();",
        "{ let arg3 = Self::line(graphics, super::Font, \"b\", y); Self::line(graphics, super::Font, name, arg3) };",
        "graphics.centered_text(mod_api::Text::literal(format!(\"{}{}\", name, y)), graphics.gui_width() / 2, y, -1);",
        "graphics.blit(&Self::icon().get(), [x, y, 16, 16], [0.0, 0.0], [16, 16], [16, 16], -1);",
        "graphics.blit(&Self::icon().get(), [x, y, 16, 16], [0.0, 0.5], [8, 8], [32, 32], 0xFF00FF00_u32 as i32);",
        "graphics.rotate(0.5);",
        "{ let arg2 = Self::line(graphics, super::Font, \"a\", 1); graphics.enable_scissor(0, 0, arg2, 5) };",
        // A sprite's own file says how it is stretched, which Horizon doesn't tell.
        "// TODO (Java): `other` (no rule for `.blitSprite()`)",
    ] {
        assert!(rust.contains(line), "{line}\n{rust}");
    }
}

#[test]
fn colours() {
    for (signature, java, rust) in [
        ("int f(int a, int c)", "return ARGB.color(a, c);", "(a << 24) | (c & 0xFFFFFF)"),
        ("int f(float a)", "return ARGB.white(a / 2);", "((f32::floor((a / 2.0) * 255.0) as i32) << 24) | 0xFFFFFF"),
        ("int f(int c)", "return ARGB.red(c + 1) / 2;", "(((c + 1) >> 16) & 255) / 2"),
        ("int f(int r, int g)", "return ARGB.color(r, g, 0);", "-0x1000000 | ((r & 255) << 16) | ((g & 255) << 8) | (0 & 255)"),
    ] {
        assert_eq!(body(signature, java), rust, "{java}");
    }
}
