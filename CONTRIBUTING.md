# Contributing to Hopper

Thanks for helping! Hopper gets better one mapping and one rule at a time.
Questions and ideas: the [Discord](https://discord.gg/kKqTbptz2T) or an issue.

There are three ways to help, from easiest to hardest:

1. [Add a library entry](#1-library-entries): one small TOML file.
2. [Add a converter rule](#2-converter-rules): Rust, with a test.
3. [Other code](#3-other-code): open an issue first.

Before you start, read the [rules](#rules-for-every-contribution) at the bottom. PRs that break them
are closed, however good the rest is.

## Setting up

You need [Rust](https://rustup.rs) (stable) and Python 3.11+.

```sh
pip install jsonschema
python scripts/check_library.py      # checks every library entry
cargo test                           # the checker, generator and converter tests
cargo fmt                            # formats the code (CI checks it)
cargo clippy --workspace --all-targets --all-features   # hints about the code (CI allows none)
cargo run -q -p hopper-cli -- check https://modrinth.com/mod/commandkeys
cargo run -q -p hopper-server        # the website on http://127.0.0.1:8080
```

CI runs the same checks on every pull request. A PR is only merged when they pass.

## 1. Library entries

An entry says "this Fabric or NeoForge thing is this Horizon thing". The format and the folders are in
[library/README.md](library/README.md).

1. Find the Fabric or NeoForge thing (event, class, method, mixin target) and what it becomes on Horizon.
2. Add one TOML file in the right folder of `library/`, named after the Fabric or NeoForge side in kebab case (NeoForge ones start with `neoforge-`).
3. Run `python scripts/check_library.py`.
4. Open a pull request and say **how you checked** the mapping (see below).

Good entries:

- **One mapping per file.** Two events that both map to `client_tick_post` are two files.
- **Real names only.** Check every name, on both sides:
  - Fabric API: its source for the Minecraft version (Fabric renames things between versions: keep
    the old name as an alias).
  - NeoForge: its source for the Minecraft version (the `26.3.x` branch of neoforged/NeoForge).
    Events are nested classes, written with `$`: `ClientTickEvent$Post`. Start the file name with `neoforge-`.
  - Minecraft: the game's jar, with `javap -cp 26.3.jar <class>` (26.x jars aren't obfuscated). Old
    Yarn or intermediary names go in `aliases`.
  - Horizon: the hook must be in [core/data/hooks.txt](core/data/hooks.txt) (the check fails
    otherwise); host functions in the SDK's `src/host/`. Set `since_api` to the API you checked.
- **Honest status.** `direct` only when it behaves the same. If the Horizon side differs, use
  `partial` and say how in `notes`. If there's no API, use `missing` and link the Horizon issue
  asking for it (or `"unrequested"`).
- **Notes for a modder:** short, plain words, what to write on the Horizon side.

### Which entries to write first

[survey/README.md](survey/README.md) lists the names the library doesn't know yet, by how many of the
most downloaded client mods use them. `scripts/survey.py` makes it: it runs the checker on the top mods
on Modrinth (build the CLI with `cargo build --release -p hopper-cli` first) and keeps each mod's report
in `survey/reports/`, so a second run only checks new mods. After adding entries, run it with `--fresh
--compare survey/baseline.json` to see which mods moved from *hard* to *partial* or *easy*.

The big survey checks every mod instead of the top 100: `--mods all --scope client-only` (about 6,800
mods) or `--scope client` (about 16,900, mods for both sides too). It's run on Hopper's server, from the
`server-latest` release, which has the `hopper` command and the script. The first run downloads about 10 GB
of jars. What Hopper reads of them is kept in `jars/` (or the folder given with `--jars`), so the next runs
only ask Modrinth which mods have a new file, and take minutes. Those jars stay on that computer: they
never go into the repository or a release. The results are in
[survey/all/README.md](survey/all/README.md): the names at the top come up in over a thousand mods each,
so they're the entries that help the most.

Entries in `library/generated/` are written by `scripts/generate_library.py` from the SDKs (see
[library/README.md](library/README.md#generated-entries)). Don't edit them: write a hand entry in the right
folder instead, and the next run leaves that name alone.

## 2. Converter rules

The converter (`core/src/convert/`) turns Java inside Fabric and NeoForge event listeners into Rust, one
statement at a time. A statement is only converted when **every** part of it has a rule; anything
else stays as a `// TODO (Java):` line. Keep it that way: a wrong conversion that compiles is
worse than a TODO.

- `mod.rs`: which events it knows (`HookShape`: the hook, its parameters, what `return`
  becomes), key mappings, HUD elements. Fabric events are in `shape`; NeoForge ones in
  `neoforge_shape`, with the getters of the event (`getGuiGraphics` is the draw context) and
  whether `setCanceled(true)` becomes `return Flow::Cancel` (only as the listener's last step).
- `java.rs`: the statements and expressions (`Translator::call` for method calls, `expr` for the
  rest).
- `copies.rs`: which copy of a class counts when a repository has one per Minecraft version or loader.
- `commands.rs`: Brigadier client commands.
- `classes.rs` and `classes/writer.rs`: the mod's own classes that need little of the game (numbers,
  text, lists, enums, records), for the port's `src/classes/`. A method is converted as a whole, with
  the type of every value known, or stays Java. `classes/game.rs` has the things of the game they may
  use (positions, directions, ids, chat text), `classes/kept.rs` the static fields that change. A
  listener calls these classes where `java.rs` has no rule of its own. What draws on the screen
  (`GuiGraphicsExtractor`) becomes `classes::Graphics`, which a port gets when it draws:
  `classes/graphics.txt` for both games, and one more file for each.
- `tests.rs`: one test per rule. Add a test with a small, made-up Java snippet (not copied from a
  mod) and the exact Rust you expect.

A good rule PR also says: which real mods use the pattern, and that a port using it **compiles**
against the SDK (`cargo-horizon-mod horizon-mod check`, or `cargo check` with the SDK in
`.horizon/sdk`).

### Starter projects must compile

GitHub compiles starter projects with each game's own mod tool, against the real SDKs
(`.github/workflows/starters.yml`). They come from small made-up mods in `core/examples/starters.rs`;
one uses every name in the library, so every hook an entry can lead to is written. If your change
gives the generator something new to write, add a mod there. To run it yourself, with
`cargo horizon-mod` installed:

```sh
cargo run -p hopper-core --features convert --example starters -- starters
python scripts/check_starters.py starters horizon   # or sunrise
```

## 3. Other code

The website (`server/`), the CLI (`cli/`), the checker and generator (`core/`): open an issue first,
so we agree on the approach before you write it.

When a new Horizon build comes out:

1. `scripts/update_hooks.py` refreshes `core/data/hooks.txt` from the new build's SDK, and
   `core/data/sdk.toml` gets its pins.
2. `scripts/update_builds.py <launcher native folder>` refreshes `core/data/builds.toml`, the builds
   people can pick on the site, from the `sdk.json` and `surface.json` the Horizon launcher keeps of
   each build (`%APPDATA%/horizon-launcher/native` on Windows). It also writes `core/data/names.txt`,
   every name the newest build's API has. Each build is written as the newest
   one minus the hooks, host functions and handle methods it doesn't have yet. Read the names it
   prints: the newest build doesn't have them under that name. Give it the builds to list, and leave
   out those `cargo horizon-mod` can't fetch: the ones without `sdk-<commit>` in Horizon's signed
   list, https://dl.playhorizon.dev/dist/releases.json (its `payload` is base64). A release on
   Horizon's GitHub doesn't count.
3. Run `scripts/update_sunrise.py` again on the newest Sunrise SDK (see below). Sunrise's
   `core/data/sunrise/builds.toml` lists the Horizon hooks Sunrise doesn't have, so it goes stale
   whenever `core/data/hooks.txt` changes.
4. `scripts/closed_missing.py` lists the entries that are `missing` on Horizon while the Horizon issue
   they link is closed. The new build often has what such an issue asked for: read its SDK and
   rewrite those entries. Also search the new hooks for what the `unrequested` ones need.

When a new Sunrise SDK comes out (a release `sdk-<commit>` of sunrise-org/sunrise): download its
`sdk.json`, `surface.json` and `api-source.tar.xz`, unpack the archive next to them, and run
`scripts/update_sunrise.py <that folder>`. It refreshes `core/data/sunrise/hooks.txt` (from the SDK's
`mod_api_generated.rs`), `core/data/sunrise/names.txt` (every name in `surface.json`) and
`core/data/sunrise/builds.toml`, with what Sunrise lacks of what Hopper
writes for Horizon. Where Sunrise has its own way, the library entry's `[sunrise]` table and the
generator write it; what Sunrise has no way for is kept as comments in a Sunrise project.

After either update, `scripts/check_library.py` lists the entries that name something the new SDK no
longer has: look each up in the SDK's source and fix it. Then run `scripts/generate_library.py` again with the new SDK sources, the Minecraft
client jar and a NeoForge checkout (its `--help` says which folders). It rewrites `library/generated/`.

## Rules for every contribution

- **No AI inside Hopper.** Nothing in Hopper may call an AI model: it is plain rules and files.
- **Using AI to write a PR is up to you, but you are responsible for it.** Check every name and
  claim yourself, as above, and say how you checked. Made-up class names, hooks or methods get the
  PR closed. Keep PRs small and focused: one topic per PR. Coding agents read [AGENTS.md](AGENTS.md),
  which sums up these rules for them.
- **Licenses.** Knowledge may come from your own ports, the Horizon mod API and docs, the Fabric API and NeoForge,
  Minecraft's class and method names, and mods whose license allows reading and reusing them. Never
  from mods that are all rights reserved or whose license forbids it: don't copy their code into
  entries, notes, tests or examples, and don't decompile mods.
- **No Mojang mapping files** in the repo. Class and method names are fine.
- **Honest output.** Hopper never makes something unfinished look finished.
- Be kind: see the [code of conduct](CODE_OF_CONDUCT.md).

By contributing, you agree that your contribution is under the [MIT License](LICENSE).
