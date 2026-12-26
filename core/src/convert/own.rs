//! The mod's own classes: finds the method a listener's call or method reference runs, so that its code can
//! be converted where it is called. Only when it can be no other method: anything else stays a call.

use super::{resolve_type, text};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Tree};

/// The most Java of its own methods that one mod's calls may be written as, in bytes: methods that call
/// each other many times would be written without end.
pub(super) const MAX_OWN: usize = 1 << 20;

/// A parsed Java file.
pub(super) struct Source<'s> {
    pub path: &'s str,
    pub text: &'s str,
    pub tree: Tree,
}

/// Where a piece of code is: its file, and the class around it (none in a class without a name).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Place {
    pub file: usize,
    pub class: Option<usize>,
}

/// A method that has code.
#[derive(Clone, Copy)]
pub(super) struct Method<'t> {
    pub place: Place,
    pub node: Node<'t>,
    pub body: Node<'t>,
}

pub(super) struct Class<'t> {
    /// In full, with the classes around it: `demo.Main.Inner`.
    name: String,
    /// Its own name: `Inner`.
    pub written: &'t str,
    pub node: Node<'t>,
    pub place: Place,
    pub interface: bool,
    /// The game makes one of it, when it loads the mod.
    pub main: bool,
    /// It is a part of one of Minecraft's classes.
    pub mixin: bool,
    /// It has the methods and fields of a class it extends, too.
    extends: bool,
    /// Another class may have its own version of a method of it.
    pub open: bool,
    methods: BTreeMap<&'t str, Vec<Node<'t>>>,
    /// Its fields' types, by their names.
    pub fields: BTreeMap<&'t str, &'t str>,
    /// The same with their declaration, and their own part of it.
    pub declared: BTreeMap<&'t str, (Node<'t>, Node<'t>)>,
    /// An enum's values.
    pub constants: Vec<&'t str>,
}

impl<'t> Class<'t> {
    /// A place in it: `index` is its own.
    pub fn place(&self, index: usize) -> Place {
        Place { file: self.place.file, class: Some(index) }
    }

    /// Its methods, with or without code.
    pub fn all_methods(&self) -> impl Iterator<Item = Node<'t>> + '_ {
        self.methods.values().flatten().copied()
    }

    pub fn has_method(&self, name: &str) -> bool {
        self.methods.contains_key(name)
    }

    /// What it extends and implements, as it is written.
    pub fn parents(&self, own: &Own<'t>) -> String {
        let src = own.files[self.place.file].text;
        let parts = ["superclass", "interfaces"].iter().filter_map(|part| self.node.child_by_field_name(part));
        parts.map(|n| text(n, src)).collect::<Vec<_>>().join(" ")
    }
}

pub(super) struct Own<'t> {
    pub files: &'t [Source<'t>],
    /// What each file imports.
    pub imports: Vec<BTreeMap<String, String>>,
    packages: Vec<&'t str>,
    classes: Vec<Class<'t>>,
    /// The classes by their file and where their body starts.
    bodies: BTreeMap<(usize, usize), usize>,
    /// The classes by their full name; none for a name that two have.
    names: BTreeMap<String, Option<usize>>,
    /// How much more Java may be written in place of calls.
    left: Cell<usize>,
}

fn children<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    node.named_children(&mut node.walk()).collect()
}

/// Whether a class, field or method is declared `word`: `static`, `private`.
pub(super) fn is(node: Node, word: &str) -> bool {
    let modifiers = node.child(0).filter(|m| m.kind() == "modifiers");
    modifiers.is_some_and(|m| m.children(&mut m.walk()).any(|c| c.kind() == word))
}

/// A type without its package, outer classes and type arguments: `demo.Box<Item>` is `Box`.
pub(super) fn simple(ty: &str) -> &str {
    ty.split('<').next().unwrap_or(ty).trim().rsplit('.').next().unwrap_or(ty)
}

/// The names of a method's parameters; none for one that takes any number.
fn params<'t>(method: Node<'t>, src: &'t str) -> Option<Vec<&'t str>> {
    let params = children(method.child_by_field_name("parameters")?);
    let params = params.into_iter().filter(|p| !matches!(p.kind(), "line_comment" | "block_comment" | "receiver_parameter"));
    params.map(|p| p.child_by_field_name("name").filter(|_| p.kind() == "formal_parameter").map(|n| text(n, src))).collect()
}

impl<'t> Method<'t> {
    pub fn params(&self, own: &Own<'t>) -> Option<Vec<&'t str>> {
        params(self.node, own.files[self.place.file].text)
    }

    /// The types of its parameters, as it writes them.
    pub fn types(&self, own: &Own<'t>) -> Vec<&'t str> {
        let params = self.node.child_by_field_name("parameters").map(children).unwrap_or_default();
        let types = params.iter().filter(|p| p.kind() == "formal_parameter").filter_map(|p| p.child_by_field_name("type"));
        types.map(|ty| text(ty, own.files[self.place.file].text)).collect()
    }

    /// What it is known by: its file, and where its code starts.
    pub fn key(&self) -> (usize, usize) {
        (self.place.file, self.body.start_byte())
    }
}

impl<'t> Own<'t> {
    /// `extended` has the names of the classes that others in the files extend.
    pub fn new(files: &'t [Source<'t>], imports: Vec<BTreeMap<String, String>>, extended: &BTreeSet<&str>) -> Self {
        let mut own = Own {
            files,
            imports,
            packages: Vec::new(),
            classes: Vec::new(),
            bodies: BTreeMap::new(),
            names: BTreeMap::new(),
            left: Cell::new(MAX_OWN),
        };
        for (i, file) in files.iter().enumerate() {
            let top = children(file.tree.root_node());
            let package = top.iter().find(|n| n.kind() == "package_declaration").and_then(|p| children(*p).pop());
            own.packages.push(package.map_or("", |p| text(p, file.text)));
            // Each class before the ones in it: a list, since classes can be nested any number deep.
            let mut found: Vec<(Node, Option<usize>)> = top.into_iter().map(|n| (n, None)).collect();
            while let Some((node, outer)) = found.pop() {
                let Some(class) = own.add(i, node, outer, extended) else { continue };
                let body = node.child_by_field_name("body").map(children).unwrap_or_default();
                found.extend(body.into_iter().map(|n| (n, Some(class))));
            }
        }
        own
    }

    fn add(&mut self, file: usize, node: Node<'t>, outer: Option<usize>, extended: &BTreeSet<&str>) -> Option<usize> {
        let kinds = ["class_declaration", "record_declaration", "enum_declaration", "interface_declaration"];
        let src = self.files[file].text;
        // An enum's methods are in a part of their own, after its constants.
        if let ("enum_body_declarations", Some(class)) = (node.kind(), outer) {
            self.members(class, children(node), src);
            return None;
        }
        if !kinds.contains(&node.kind()) {
            return None;
        }
        let (written, body) = (text(node.child_by_field_name("name")?, src), node.child_by_field_name("body")?);
        let within = outer.map_or(self.packages[file], |o| self.classes[o].name.as_str());
        let name = if within.is_empty() { written.to_string() } else { format!("{within}.{written}") };
        let interface = node.kind() == "interface_declaration";
        let loaded = node.child_by_field_name("interfaces").is_some_and(|i| text(i, src).contains("ModInitializer"));
        let marked = node.child(0).filter(|m| m.kind() == "modifiers").is_some_and(|m| {
            let marks = children(m).into_iter().filter_map(|a| a.child_by_field_name("name"));
            // Or it is part of a class of the game that there is one of.
            let one = ["Minecraft", "Hud", "Gui"].map(|class| format!("@Mixin({class}.class)"));
            marks.into_iter().any(|name| simple(text(name, src)) == "Mod")
                || children(m).iter().any(|a| one.iter().any(|mixin| text(*a, src) == mixin))
        });
        // Often abstract, but part of one class of the game.
        let mixin = super::mixin::annotations(node, src).iter().any(|(name, _)| *name == "Mixin");
        let index = self.classes.len();
        self.classes.push(Class {
            name: name.clone(),
            written,
            node,
            interface,
            main: loaded || marked,
            mixin,
            place: Place { file, class: outer },
            extends: interface || node.child_by_field_name("superclass").is_some(),
            open: interface || is(node, "abstract") && !mixin || extended.contains(written),
            methods: BTreeMap::new(),
            fields: BTreeMap::new(),
            declared: BTreeMap::new(),
            constants: children(body)
                .into_iter()
                .filter(|n| n.kind() == "enum_constant")
                .filter_map(|n| n.child_by_field_name("name").map(|name| text(name, src)))
                .collect(),
        });
        self.members(index, children(body), src);
        self.bodies.insert((file, body.start_byte()), index);
        self.names.entry(name).and_modify(|other| *other = None).or_insert(Some(index));
        Some(index)
    }

    fn members(&mut self, class: usize, members: Vec<Node<'t>>, src: &'t str) {
        for member in members {
            match member.kind() {
                "method_declaration" => {
                    let Some(name) = member.child_by_field_name("name") else { continue };
                    self.classes[class].methods.entry(text(name, src)).or_default().push(member);
                }
                "field_declaration" | "constant_declaration" => {
                    let Some(ty) = member.child_by_field_name("type") else { continue };
                    for own in children(member) {
                        let Some(name) = own.child_by_field_name("name").map(|n| text(n, src)) else { continue };
                        self.classes[class].fields.insert(name, text(ty, src));
                        self.classes[class].declared.insert(name, (member, own));
                    }
                }
                _ => {}
            }
        }
    }

    /// The bodies of a file's classes, each before the ones in it, with the class; none for a class without
    /// a name, or in a method. `nodes` are all the file's.
    pub fn bodies(&self, file: usize, nodes: &[Node]) -> Vec<(std::ops::Range<usize>, Option<usize>)> {
        let bodies = nodes.iter().filter(|n| matches!(n.kind(), "class_body" | "enum_body" | "interface_body"));
        bodies.map(|n| (n.byte_range(), self.bodies.get(&(file, n.start_byte())).copied())).collect()
    }

    /// Whether so much more Java may be written in place of calls; it then counts as written.
    pub fn take(&self, code: Node) -> bool {
        let left = self.left.get().checked_sub(code.byte_range().len());
        self.left.set(left.unwrap_or(0));
        left.is_some()
    }

    fn text(&self, place: Place, node: Node) -> &'t str {
        text(node, self.files[place.file].text)
    }

    /// The classes around a place, from the inside out.
    fn around(&self, place: Place) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(place.class, |c| self.classes[*c].place.class)
    }

    /// The mod's class that `written` means there: `Helper`, `Main.Inner`, or a full name.
    pub fn class(&self, place: Place, written: &str) -> Option<usize> {
        let inside = self.around(place).map(|c| format!("{}.{written}", self.classes[c].name));
        let imported = resolve_type(written, &self.imports[place.file]);
        let package = self.packages[place.file];
        let beside = if package.is_empty() { written.to_string() } else { format!("{package}.{written}") };
        inside.chain([imported, beside]).find_map(|name| self.names.get(&name).copied())?
    }

    /// Code is written from the start again.
    pub fn start_again(&self) {
        self.left.set(MAX_OWN);
    }

    pub fn classes(&self) -> &[Class<'t>] {
        &self.classes
    }

    /// The field that `e` is, by its class and name.
    pub fn field(&self, place: Place, e: Node, variables: &BTreeSet<&str>) -> Option<(usize, &'t str)> {
        let (at, _) = self.declared(place, e, variables).filter(|_| matches!(e.kind(), "identifier" | "field_access"))?;
        let name = if e.kind() == "field_access" { e.child_by_field_name("field")? } else { e };
        Some((at.class?, self.text(place, name)))
    }

    /// The type a field, or what a call without arguments gives, is declared with, and where that is
    /// written. `variables` are the names that mean something else there.
    pub fn declared(&self, place: Place, e: Node, variables: &BTreeSet<&str>) -> Option<(Place, &'t str)> {
        let field = |class: usize, name: &str| {
            let of = &self.classes[class];
            Some((Place { file: of.place.file, class: Some(class) }, *of.fields.get(name)?))
        };
        match e.kind() {
            "identifier" => {
                let name = self.text(place, e);
                if variables.contains(name) {
                    return None;
                }
                for class in self.around(place) {
                    if let Some(found) = field(class, name) {
                        return Some(found);
                    }
                    if self.classes[class].extends {
                        return None;
                    }
                }
                None
            }
            "field_access" => {
                let class = self.object(place, e.child_by_field_name("object")?, variables)?.0;
                field(class, self.text(place, e.child_by_field_name("field")?))
            }
            "method_invocation" => {
                if let Some(method) = self.called(place, e, variables) {
                    return Some((method.place, self.text(method.place, method.node.child_by_field_name("type")?)));
                }
                // `HOLDER.get()` of a `ConfigHolder<Config>`: what it holds.
                let gives = matches!(self.text(place, e.child_by_field_name("name")?), "get" | "getConfig" | "instance");
                if !gives || !children(e.child_by_field_name("arguments")?).is_empty() {
                    return None;
                }
                let holder = e.child_by_field_name("object")?;
                // `AutoConfig.getConfigHolder(Config.class)`.
                if holder.kind() == "method_invocation"
                    && self.text(place, holder.child_by_field_name("name")?) == "getConfigHolder"
                {
                    let class = children(holder.child_by_field_name("arguments")?).into_iter().next()?;
                    return Some((place, self.text(place, class).strip_suffix(".class")?));
                }
                // Of a longer chain, looking at each part twice would double the work at each call.
                if holder.child_by_field_name("object").is_some_and(|o| o.kind() == "method_invocation") {
                    return None;
                }
                let (at, ty) = self.declared(place, holder, variables)?;
                let (of, held) = ty.split_once('<')?;
                let holds = matches!(simple(of), "ConfigHolder" | "ConfigClassHandler" | "Supplier" | "Lazy");
                Some((at, held.strip_suffix('>').filter(|held| holds && !held.contains(['<', ',']))?.trim()))
            }
            _ => None,
        }
    }

    /// The mod's class that `object` is, and whether it is the class itself: then only its static methods
    /// are meant.
    fn object(&self, place: Place, object: Node, variables: &BTreeSet<&str>) -> Option<(usize, bool)> {
        if object.kind() == "this" {
            return Some((place.class?, false));
        }
        let written = self.text(place, object);
        let first = written.split('.').next()?.trim();
        if matches!(object.kind(), "identifier" | "field_access")
            && !variables.contains(first)
            && let Some(class) = self.class(place, written)
        {
            return Some((class, true));
        }
        let (at, ty) = match object.kind() {
            "object_creation_expression" if !children(object).iter().any(|c| c.kind() == "class_body") => {
                (place, self.text(place, object.child_by_field_name("type")?))
            }
            _ => self.declared(place, object, variables)?,
        };
        Some((self.class(at, ty)?, false))
    }

    /// The mod's class that `e` is, or is an instance of.
    pub fn class_index(&self, place: Place, e: Node, variables: &BTreeSet<&str>) -> Option<usize> {
        self.object(place, e, variables).map(|(class, _)| class)
    }

    /// The mod's class that `e` is an instance of.
    pub fn instance(&self, place: Place, e: Node, variables: &BTreeSet<&str>) -> Option<usize> {
        self.object(place, e, variables).filter(|(_, of_class)| !of_class).map(|(class, _)| class)
    }

    /// What a method gives back, as it writes that.
    pub fn type_of(&self, method: Method<'t>) -> &'t str {
        method.node.child_by_field_name("type").map_or("", |ty| self.text(method.place, ty))
    }

    /// Where the mod's class that `e` is, or is an instance of, is written.
    pub fn class_of(&self, place: Place, e: Node, variables: &BTreeSet<&str>) -> Option<Place> {
        Some(self.classes[self.object(place, e, variables)?.0].place)
    }

    /// The one method of a class with this name that takes `takes` arguments, if that is known, unless a class
    /// that extends it may have another.
    fn method(&self, class: usize, of_class: bool, name: &str, takes: Option<usize>) -> Option<Method<'t>> {
        let Class { place, open, methods, .. } = &self.classes[class];
        let src = self.files[place.file].text;
        let fits = |m: &&Node<'t>| params(**m, src).is_some_and(|p| takes.is_none_or(|n| p.len() == n));
        let [node] = methods.get(name)?.iter().filter(fits).copied().collect::<Vec<_>>()[..] else { return None };
        let sure = is(node, "static") || !of_class && (!open || is(node, "private") || is(node, "final"));
        // In a mixin, a method of Minecraft's class only stands in for that.
        let shadow = super::mixin::annotations(node, src).iter().any(|(name, _)| *name == "Shadow");
        let body = node.child_by_field_name("body").filter(|_| sure && !shadow)?;
        Some(Method { place: Place { file: place.file, class: Some(class) }, node, body })
    }

    /// The class that has a method a call without an object runs.
    fn around_with(&self, place: Place, name: &str) -> Option<usize> {
        for class in self.around(place) {
            if self.classes[class].methods.contains_key(name) {
                return Some(class);
            }
            if self.classes[class].extends {
                return None;
            }
        }
        None
    }

    /// The mod's method that a call runs.
    pub fn called(&self, place: Place, call: Node, variables: &BTreeSet<&str>) -> Option<Method<'t>> {
        let name = self.text(place, call.child_by_field_name("name")?);
        let args = children(call.child_by_field_name("arguments")?);
        let takes = Some(args.iter().filter(|a| !a.kind().ends_with("comment")).count());
        let (class, of_class) = match call.child_by_field_name("object") {
            Some(object) => self.object(place, object, variables)?,
            None => (self.around_with(place, name)?, false),
        };
        self.method(class, of_class, name, takes)
    }

    /// The mod's method that a method reference names (`this::onTick`, `Handler::onTick`).
    pub fn referenced(
        &self,
        place: Place,
        reference: Node,
        takes: Option<usize>,
        variables: &BTreeSet<&str>,
    ) -> Option<Method<'t>> {
        let name = self.text(place, reference).rsplit("::").next()?.trim();
        let (class, of_class) = self.object(place, reference.named_child(0)?, variables)?;
        self.method(class, of_class, name, takes)
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::MAX_OWN;

    fn run(files: &[(&str, &str)]) -> Converted {
        let files: Vec<JavaFile> =
            files.iter().map(|(path, text)| JavaFile { path: path.to_string(), text: text.to_string() }).collect();
        convert(&Library::default(), &files, &crate::generate::key_id)
    }

    /// A class whose client tick runs `tick`, with `members` in it.
    fn ticking(tick: &str, members: &str) -> String {
        format!(
            r#"
package demo;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import demo.util.Helper;
class Main {{
    static final KeyMapping KEY = new KeyMapping("key.demo.go", GLFW.GLFW_KEY_G, "demo");
    void init() {{ ClientTickEvents.END_CLIENT_TICK.register({tick}); }}
    {members}
}}"#
        )
    }

    /// What the tick of [`ticking`] becomes, with `helper` in `demo.util.Helper`.
    fn tick_with(tick: &str, members: &str, helper: &str) -> Vec<String> {
        let helper = format!("package demo.util;\npublic class Helper {{ {helper} }}");
        let c = run(&[("Main.java", &ticking(tick, members)), ("util/Helper.java", &helper)]);
        c.hooks.get("client_tick_post").map_or(vec![], |blocks| blocks[0].lines.clone())
    }

    fn tick(tick: &str, members: &str) -> Vec<String> {
        tick_with(tick, members, "")
    }

    const GREET: &str = "client.player.sendSystemMessage(Component.literal(\"Hi\"));";
    const GREETS: &str = "let _ = host.chat_line(Text::literal(\"Hi\"));";

    #[test]
    fn an_own_methods_call_is_its_code() {
        let members = r#"
    private void greet(Minecraft mc, String text) {
        if (mc.player == null) return;
        mc.player.sendSystemMessage(Component.literal(text));
    }
    void quit() { running = false; }"#;
        assert_eq!(
            tick("client -> { greet(client, \"Hi\"); this.quit(); }", members),
            [
                "// greet(client, \"Hi\"):",
                "'in_greet: {",
                "    if host.local_player().is_none() {",
                "        break 'in_greet;",
                "    }",
                "    let _ = host.chat_line(Text::literal(\"Hi\"));",
                "}",
                // Nothing of it has a rule: the call says as much.
                "// TODO (Java): this.quit();",
            ]
        );
    }

    #[test]
    fn a_call_is_its_code_wherever_it_is() {
        let members = format!("static void greet(Minecraft client) {{ {GREET} }}");
        let greets = |pad: &str, call: &str| {
            [format!("{pad}// {call}:"), format!("{pad}{{"), format!("{pad}    {GREETS}"), format!("{pad}}}")]
        };
        assert_eq!(tick("client -> greet(client)", &members), greets("", "greet(client)"));
        assert_eq!(tick("client -> { Main.greet(client); }", &members), greets("", "Main.greet(client)"));
        let lines = tick("client -> { while (KEY.consumeClick()) greet(client); }", &members);
        assert_eq!(lines[1..5], greets("    ", "greet(client)"));
        let lines = tick("client -> { client.execute(() -> greet(client)); }", &members);
        assert_eq!(lines[1..5], greets("    ", "greet(client)"));
    }

    #[test]
    fn methods_in_methods() {
        let members = format!(
            "void a(Minecraft client) {{ if (client.player == null) return; b(client); }}
             void b(Minecraft client) {{ if (client.player == null) {{ return; }} {GREET} a(client); return; }}"
        );
        assert_eq!(
            tick("client -> { a(client); }", &members),
            [
                "// a(client):",
                "'in_a: {",
                "    if host.local_player().is_none() {",
                "        break 'in_a;",
                "    }",
                "    // b(client):",
                "    'in_b: {",
                "        if host.local_player().is_none() {",
                "            break 'in_b;",
                "        }",
                "        let _ = host.chat_line(Text::literal(\"Hi\"));",
                // It runs in itself: a call. And its last `return` has nothing to leave.
                "        // TODO (Java): a(client);",
                "    }",
                "}",
            ]
        );
    }

    #[test]
    fn what_a_method_gives_back() {
        let members = "
    static boolean on = true;
    static boolean isOn() { return on; }
    boolean isOff() { /* the other way */ return !isOn(); }
    static int twice(int n) { return n * 2; }
    static double half() { return 1; }
    static boolean off;
    static boolean both() { off = false; return off; }
    static boolean loops() { return loops(); }
    static final int LIMIT = 3;";
        let condition = |java: &str| tick(&format!("client -> {{ if ({java}) return; on = !on; }}"), members)[0].clone();
        assert_eq!(condition("Main.isOn()"), "if ON.load(Relaxed) {");
        assert_eq!(condition("isOff()"), "if !ON.load(Relaxed) {");
        assert_eq!(condition("twice(2) + 1 > LIMIT"), "if (2 * 2) + 1 > 3 {");
        assert_eq!(condition("half() > 0"), "if 1.0 > 0.0 {");
        // It does more than give a value: a call of it in the port's classes.
        assert_eq!(condition("both()"), "if classes::main::Main::both() {");
        assert_eq!(condition("loops()"), "if classes::main::Main::loops() {");
        assert_eq!(condition("twice(client.fps()) > 2"), "// TODO (Java): if (twice(client.fps()) > 2) return;");
    }

    #[test]
    fn a_call_that_could_be_of_two_methods_stays_java() {
        let two = format!("void greet(Minecraft client) {{ {GREET} }} void greet(Object client) {{ {GREET} }}");
        assert_eq!(tick("client -> { greet(client); }", &two), ["// TODO (Java): greet(client);"]);
        let many = format!("void greet(Minecraft client, Object... more) {{ {GREET} }}");
        assert_eq!(tick("client -> { greet(client); }", &many), ["// TODO (Java): greet(client);"]);
        // By how many it takes, one of them.
        let by_number = format!("void greet(Minecraft client) {{ {GREET} }} void greet(Minecraft client, int n) {{ }}");
        assert_eq!(tick("client -> { greet(client); }", &by_number)[2], format!("    {GREETS}"));
        // A subclass may have its own.
        let open = format!("void greet(Minecraft client) {{ {GREET} }} static class Loud extends Main {{ }}");
        assert_eq!(tick("client -> { greet(client); }", &open), ["// TODO (Java): greet(client);"]);
        let private = open.replacen("void greet", "private void greet", 1);
        assert_eq!(tick("client -> { greet(client); }", &private)[2], format!("    {GREETS}"));
    }

    #[test]
    fn arguments_keep_their_values() {
        let say = "void say(int n, int times, String text) { times++; if (n > times) client.player.sendSystemMessage(Component.literal(text)); }";
        let say = say.replace("client.player", "Minecraft.getInstance().player");
        assert_eq!(
            tick("client -> { int times = 3; say(times, 2, config.text()); }", &say),
            [
                "let times = 3;",
                "// say(times, 2, config.text()):",
                "{",
                "    let n = times;",
                "    let mut times = 2;",
                "    times += 1;",
                "    if n > times {",
                // What its text is, only the call says.
                "        // TODO (Java): Minecraft.getInstance().player.sendSystemMessage(Component.literal(text));",
                "    }",
                "}",
            ]
        );
        // Each would be read after the other was set.
        let lines = tick("client -> { int n = 1; int times = 2; say(times, n, \"\"); }", &say);
        assert_eq!(lines.last().unwrap(), "// TODO (Java): say(times, n, \"\");");
        // A click is taken once, by the call.
        let lines =
            tick("client -> { on(KEY.consumeClick()); }", &format!("void on(boolean pressed) {{ if (pressed) {{ {GREET} }} }}"));
        assert_eq!(lines, ["// TODO (Java): on(KEY.consumeClick());"]);
    }

    #[test]
    fn methods_of_other_classes() {
        let helper = format!(
            "public static final Helper INSTANCE = new Helper();
             public static Helper get() {{ return INSTANCE; }}
             public static void greet(Minecraft client) {{ {GREET} }}
             public void welcome(Minecraft client) {{ {GREET} count++; }}"
        );
        for (call, members) in [
            ("Helper.greet(client)", ""),
            ("demo.util.Helper.greet(client)", ""),
            ("Helper.INSTANCE.welcome(client)", ""),
            ("Helper.get().welcome(client)", ""),
            ("helper.welcome(client)", "private final Helper helper = Helper.get();"),
            ("this.helper.welcome(client)", "private final Helper helper = Helper.get();"),
        ] {
            let lines = tick_with(&format!("client -> {{ {call}; }}"), members, &helper);
            assert_eq!(lines[0], format!("// {call}, from util/Helper.java:"));
            assert_eq!(lines[2], format!("    {GREETS}"));
        }
        for (call, members) in [
            // Not a static one, no such class, and a variable that isn't the field.
            ("Helper.welcome(client)", ""),
            ("Other.greet(client)", ""),
            ("helper.welcome(client)", "private Other helper;"),
            ("Object helper = pick(); helper.welcome(client)", "private Helper helper;"),
        ] {
            let lines = tick_with(&format!("client -> {{ {call}; }}"), members, &helper);
            assert!(lines.iter().all(|l| l.starts_with("// TODO (Java): ")), "{call}: {lines:?}");
        }
    }

    #[test]
    fn a_listener_in_another_class() {
        let helper = format!("public static void tick(Minecraft client) {{ {GREET} }} public void other(Minecraft client) {{ }}");
        let java = ticking("Helper::tick", "void tick(Minecraft client) { return; } void other(Minecraft client) { return; }");
        let c = run(&[("Main.java", &java), ("util/Helper.java", &format!("package demo.util; class Helper {{ {helper} }}"))]);
        let block = &c.hooks["client_tick_post"][0];
        assert_eq!((block.file.as_str(), &block.lines[..]), ("util/Helper.java", &[GREETS.to_string()][..]));
        // Not a method of this file with the same name.
        assert!(tick_with("Unknown::tick", "void tick(Minecraft client) { return; }", &helper).is_empty());
        assert_eq!(
            tick_with("HANDLER::tick", "static final Main HANDLER = new Main(); void tick(Minecraft client) { return; }", ""),
            ["return;"]
        );
    }

    #[test]
    fn a_method_of_a_class_without_a_name_is_not_the_outer_ones() {
        let java = ticking("client -> { }", &format!("void greet(Minecraft client) {{ {GREET} }}"));
        let listener = "Runnable r = new Runnable() { public void run() {
            ClientTickEvents.START_CLIENT_TICK.register(client -> { greet(client); }); } void greet(Minecraft client) { } };";
        let c = run(&[("Main.java", &java.replacen("void init() {", &format!("void init() {{ {listener}"), 1))]);
        assert_eq!(c.hooks["client_tick_pre"][0].lines, ["// TODO (Java): greet(client);"]);
    }

    #[test]
    fn keys_given_to_a_method() {
        let members = format!(
            "static final KeyMapping other = new KeyMapping(\"key.demo.other\", GLFW.GLFW_KEY_H, \"demo\");
             void check(KeyMapping key, Minecraft client) {{ while (key.consumeClick()) {{ {GREET} }} }}
             void read(KeyMapping other) {{ if (other.isDown()) {{ }} }}"
        );
        assert_eq!(tick("client -> { check(KEY, client); }", &members)[2], "    while host.consume_click(ID, \"go\") {");
        // `other` is what it is given there, not the field.
        assert_eq!(tick("client -> { read(pick()); }", &members), ["// TODO (Java): read(pick());"]);
        assert_eq!(tick("client -> { read(KEY); }", &members)[2], "    if host.is_down(ID, \"go\") {");
        let local = "client -> { KeyMapping k = Main.KEY; while (k.consumeClick()) { client.player.sendSystemMessage(k); } }";
        assert_eq!(tick(local, "")[0], "while host.consume_click(ID, \"go\") {");
    }

    #[test]
    fn keys_of_the_same_name() {
        let java = |package: &str, key: &str| {
            let java = ticking("client -> { while (KEY.consumeClick()) { client.stop(); } }", "");
            java.replacen("package demo;", &format!("package {package};"), 1).replacen("key.demo.go", key, 1)
        };
        let user = ticking("client -> { while (Main.KEY.consumeClick()) { client.stop(); } }", "").replacen("KEY =", "USED =", 1);
        let user = user.replacen("class Main", "class User", 1);
        let of_a = user.replacen("package demo;", "package demo;\nimport a.Main;", 1);
        let c = run(&[
            ("a/Main.java", &java("a", "key.a.go")),
            ("b/Main.java", &java("b", "key.b.stop")),
            ("User.java", &user),
            ("OfA.java", &of_a),
        ]);
        let first: Vec<&str> = c.hooks["client_tick_post"].iter().map(|b| b.lines[0].as_str()).collect();
        assert_eq!(
            first,
            [
                "while host.consume_click(ID, \"go\") {",
                "while host.consume_click(ID, \"stop\") {",
                // Either of them, unless the file says which.
                "// TODO (Java): while (Main.KEY.consumeClick()) { client.stop(); }",
                "while host.consume_click(ID, \"go\") {",
            ]
        );
    }

    #[test]
    fn a_method_for_two_events() {
        let java = ticking("Main::tick", &format!("static void tick(Minecraft client) {{ {GREET} }}"));
        let twice =
            "ClientTickEvents.END_CLIENT_TICK.register(Main::tick); ClientTickEvents.START_CLIENT_TICK.register(Main::tick);";
        let c = run(&[("Main.java", &java.replacen("void init() {", &format!("void init() {{ {twice}"), 1))]);
        assert_eq!(c.hooks["client_tick_post"].len(), 1);
        assert_eq!(c.hooks["client_tick_pre"].len(), 1);
    }

    #[test]
    fn methods_in_methods_fit_a_small_stack() {
        // Each runs the next one, a few levels down.
        let methods: String = (0..200)
            .map(|i| format!("void m{i}(Minecraft client) {{ {GREET} if (true) {{ if (true) {{ m{}(client); }} }} }}\n", i + 1))
            .collect();
        let java = ticking("client -> { m0(client); }", &methods);
        let small = std::thread::Builder::new().stack_size(1 << 20);
        let c = small.spawn(move || run(&[("Main.java", &java)])).unwrap().join().unwrap();
        let lines = &c.hooks["client_tick_post"][0].lines;
        assert!(lines.iter().filter(|l| l.trim_start() == GREETS).count() > 5, "{lines:?}");
    }

    #[test]
    fn methods_calling_methods_end_at_the_limit() {
        // Each runs the next one fifty times.
        let methods: String = (0..40)
            .map(|i| format!("void m{i}(Minecraft client) {{ {GREET} {} }}\n", format!("m{}(client); ", i + 1).repeat(50)))
            .collect();
        let c = run(&[("Main.java", &ticking("client -> { m0(client); }", &methods))]);
        let size: usize = c.hooks["client_tick_post"][0].lines.iter().map(String::len).sum();
        assert!(size < 20 * MAX_OWN, "{size}");
    }

    #[test]
    fn an_event_cancelled_in_a_method_stays_java() {
        let c = run(&[(
            "Main.java",
            "import net.neoforged.neoforge.client.event.ClientChatReceivedEvent;
             class Main {
                 @SubscribeEvent static void chat(ClientChatReceivedEvent event) { hide(event); after(); }
                 static void hide(ClientChatReceivedEvent event) { if (event.isOverlay()) { event.setCanceled(true); } }
             }",
        )]);
        assert_eq!(
            c.hooks["client_chat_received"][0].lines,
            [
                "// hide(event):",
                "{",
                "    if event.overlay {",
                "        // TODO (Java): event.setCanceled(true);",
                "    }",
                "}",
                "// TODO (Java): after();",
            ]
        );
    }
}
