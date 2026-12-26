<p align="center">
  <img src="assets/banner.png" alt="Hopper: port Fabric and NeoForge client mods to Horizon and Sunrise" width="100%">
</p>

<p align="center">
  <a href="https://usehopper.dev"><b>Website</b></a> ·
  <a href="https://usehopper.dev/docs"><b>Docs</b></a> ·
  <a href="https://usehopper.dev/library"><b>Library</b></a> ·
  <a href="https://usehopper.dev/survey"><b>Survey</b></a> ·
  <a href="ROADMAP.md"><b>Roadmap</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a> ·
  <a href="https://discord.gg/kKqTbptz2T"><b>Discord</b></a>
</p>

<p align="center">
  <a href="https://github.com/hopper-rust/hopper/actions/workflows/check.yml"><img src="https://github.com/hopper-rust/hopper/actions/workflows/check.yml/badge.svg" alt="Check"></a>
  <a href="https://discord.gg/kKqTbptz2T"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-d2602a" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/runs%20on-plain%20rules-3a3d42" alt="Runs on plain rules">
</p>

<p align="center">
  Hopper helps port Fabric and NeoForge client mods (Java, Kotlin) to <a href="https://github.com/horizon-rust/horizon">Horizon</a> and <a href="https://playsunrise.net">Sunrise</a> native mods (Rust).<br>
  Paste a Modrinth link: Hopper checks the license, says how much of the mod it knows,<br>
  and writes a Rust starter project with the hooks in place and TODOs for the rest.
</p>

<p align="center">
  <a href="https://usehopper.dev"><img src="https://img.shields.io/badge/Check%20a%20mod-usehopper.dev-d2602a?style=for-the-badge" alt="Check a mod on usehopper.dev"></a>
</p>

<p align="center"><sub>Hopper is not an official Horizon or Sunrise project. It is made by mod authors, for mod authors, and is not endorsed by the Horizon or Sunrise teams.</sub></p>

<h2 align="center">What it does</h2>

<table align="center">
  <tr>
    <td align="center" width="25%"><b>📚 Library</b><br><sub>More than 5,500 mappings: "this Fabric or NeoForge thing is this Horizon thing", one small file each.</sub></td>
    <td align="center" width="25%"><b>🔎 Checker</b><br><sub>Reads a mod's jar and gives a verdict: <i>fully portable</i>, <i>easy</i>, <i>partial</i> or <i>hard</i>. License first.</sub></td>
    <td align="center" width="25%"><b>🧰 Generator</b><br><sub>A Horizon or Sunrise project that builds, pinned to the build you play on.</sub></td>
    <td align="center" width="25%"><b>🔁 Converter</b><br><sub>Turns the code inside common events into Rust, from the mod's public source.</sub></td>
  </tr>
</table>

<p align="center">
  A few library entries, to give the idea:
</p>

<div align="center">

| Fabric or NeoForge | Horizon |
| --- | --- |
| `HudRenderCallback.EVENT` | `render_gui_post` hook |
| `ClientTickEvents.END_CLIENT_TICK` | `client_tick_post` hook |
| `ClientTickEvent.Post` (NeoForge) | `client_tick_post` hook |
| `KeyBindingHelper.registerKeyBinding` | `register_key_mapping` |
| `DrawContext.fill` | `draw.fill` |
| drawing your own body in first person | no Horizon API yet |

</div>

<h2 align="center">Where it stands</h2>

<p align="center">
  Hopper checked all <b>17,006</b> Fabric and NeoForge mods for Minecraft 26.x that run on the client:<br>
  <b>162</b> fully portable · <b>5,997</b> easy · <b>3,016</b> partial · <b>1,453</b> hard · <b>6,207</b> stopped by their license. 171 couldn't be read.<br>
  <a href="https://usehopper.dev/survey">See the mods ready to port and the most wanted mappings</a> · <a href="ROADMAP.md">What's next</a>
</p>

<h2 align="center">On the command line</h2>

<p align="center">
  Download it for <a href="https://github.com/hopper-rust/hopper/releases/download/cli-latest/hopper-windows-x64.zip"><b>Windows</b></a> or <a href="https://github.com/hopper-rust/hopper/releases/download/cli-latest/hopper-linux-x64.tar.gz"><b>Linux</b></a>, unpack it and run <code>hopper</code> in a terminal. <a href="https://usehopper.dev/docs#cli">How to use it</a><br>
  Or build it from this repository:
</p>

```sh
cargo run -q -p hopper-cli -- check https://modrinth.com/mod/commandkeys
cargo run -q -p hopper-cli -- port https://modrinth.com/mod/commandkeys --out commandkeys-horizon
cargo run -q -p hopper-cli -- port https://modrinth.com/mod/commandkeys --out commandkeys-sunrise --target sunrise
cargo run -q -p hopper-cli -- convert path/to/mod/src   # try the converter's rules on Java source
```

<p align="center">The website runs from <code>server/</code>; checks run in your browser, with Hopper's checker built to WebAssembly (<code>web/</code>).</p>

<h2 align="center">Rules</h2>

<table align="center">
  <tr>
    <td align="center" width="33%"><b>License first</b><br><sub>Never helps port a mod that is all rights reserved, has no license, or is obfuscated. Copyleft licenses are flagged.</sub></td>
    <td align="center" width="33%"><b>Credit the original</b><br><sub>Every generated project credits the mod it came from.</sub></td>
    <td align="center" width="33%"><b>Source only when allowed</b><br><sub>The checker reads only names, never decompiling. The converter reads public source under open licenses.</sub></td>
  </tr>
  <tr>
    <td align="center"><b>Honest output</b><br><sub>Hopper always says what wasn't ported. A project with TODOs is a start, not a finished mod.</sub></td>
    <td align="center"><b>Test in game</b><br><sub>A port is tested in game before it goes to the Horizon mod registry.</sub></td>
    <td align="center"><b>Runs without AI</b><br><sub>A library and a rulebook: nothing is sent to an AI model. AI coding tools help write them, and entries are checked against the SDKs.</sub></td>
  </tr>
</table>

<h2 align="center">Contributing</h2>

<p align="center">
  The easiest way to help is a library entry: one small TOML file.<br>
  Converter rules are welcome too.<br>
  Start with <a href="CONTRIBUTING.md">CONTRIBUTING.md</a>, and come say hi on <a href="https://discord.gg/kKqTbptz2T">Discord</a>.
</p>

<p align="center"><sub><a href="LICENSE">MIT License</a> · © 2026 the Hopper contributors</sub></p>
