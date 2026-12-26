# Library survey

Hopper's checker run on the 17006 most downloaded Fabric and NeoForge mods that run on the client for Minecraft 26.x on Modrinth, on 2026-12-26, by `scripts/survey.py`. It counts the names the library doesn't know yet in the mods Hopper may port, so the entries worth writing first are at the top.

## Verdicts

| Verdict | Mods |
| --- | --- |
| can't port (license) | 6207 |
| easy | 5997 |
| partial | 3016 |
| hard | 1453 |
| error | 171 |
| fully portable with Hopper | 162 |

## Before and after (since 2026-12-26)

| Verdict | Before | After |
| --- | --- | --- |
| fully portable with Hopper | 0 | 162 |
| easy | 4524 | 5997 |
| partial | 4549 | 3016 |
| hard | 1699 | 1453 |
| can't port (license) | 6210 | 6207 |
| error | 25 | 171 |

Mods whose verdict changed:

- [FerriteCore](https://modrinth.com/mod/ferrite-core): hard → easy
- [Architectury API](https://modrinth.com/mod/architectury-api): partial → hard
- [[EMF] Entity Model Features](https://modrinth.com/mod/entity-model-features): partial → hard
- [Reese's Sodium Options](https://modrinth.com/mod/reeses-sodium-options): hard → partial
- [Just Enough Items (JEI)](https://modrinth.com/mod/jei): partial → hard
- [Continuity](https://modrinth.com/mod/continuity): partial → easy
- [Text Placeholder API](https://modrinth.com/mod/placeholder-api): partial → hard
- [Forge Config API Port](https://modrinth.com/mod/forge-config-api-port): partial → hard
- [Puzzles Lib](https://modrinth.com/mod/puzzles-lib): partial → hard
- [Konkrete](https://modrinth.com/mod/konkrete): hard → partial
- [No Chat Reports](https://modrinth.com/mod/no-chat-reports): partial → hard
- [Sound Physics Remastered](https://modrinth.com/mod/sound-physics-remastered): partial → hard
- [Melody](https://modrinth.com/mod/melody): partial → easy
- [BadOptimizations](https://modrinth.com/mod/badoptimizations): partial → easy
- [Bookshelf](https://modrinth.com/mod/bookshelf-lib): partial → easy
- [Language Reload](https://modrinth.com/mod/language-reload): partial → easy
- [Clumps](https://modrinth.com/mod/clumps): partial → hard
- [Shulker Box Tooltip](https://modrinth.com/mod/shulkerboxtooltip): partial → easy
- [Debugify](https://modrinth.com/mod/debugify): partial → easy
- [YUNG's API](https://modrinth.com/mod/yungs-api): partial → hard
- [libIPN](https://modrinth.com/mod/libipn): partial → easy
- [Cherished Worlds](https://modrinth.com/mod/cherished-worlds): hard → partial
- [Cubes Without Borders](https://modrinth.com/mod/cubes-without-borders): partial → easy
- [Euphoria Patches](https://modrinth.com/mod/euphoria-patches): hard → error
- [Carry On](https://modrinth.com/mod/carry-on): easy → hard
- [Falling Leaves](https://modrinth.com/mod/fallingleaves): partial → hard
- [Puzzle](https://modrinth.com/mod/puzzle): partial → easy
- [Sinytra Connector](https://modrinth.com/mod/connector): hard → partial
- [Roughly Enough Items (REI)](https://modrinth.com/mod/rei): partial → easy
- [e4mc](https://modrinth.com/mod/e4mc): hard → error
- [Fast IP Ping](https://modrinth.com/mod/fast-ip-ping): partial → easy
- [Athena](https://modrinth.com/mod/athena-ctm): partial → easy
- [spark](https://modrinth.com/mod/spark): partial → hard
- [Open Parties and Claims](https://modrinth.com/mod/open-parties-and-claims): partial → hard
- [Freecam](https://modrinth.com/mod/freecam): partial → easy
- [Kiwi 🥝](https://modrinth.com/mod/kiwi): partial → hard
- [Bobby](https://modrinth.com/mod/bobby): partial → hard
- [Chunky](https://modrinth.com/mod/chunky): partial → hard
- [Sodium Dynamic Lights](https://modrinth.com/mod/sodium-dynamic-lights): partial → hard
- [EnhancedVisuals](https://modrinth.com/mod/enhancedvisuals): hard → partial
- [Fabrishot](https://modrinth.com/mod/fabrishot): hard → partial
- [Paginated Advancements & Custom Frames](https://modrinth.com/mod/paginatedadvancements): partial → easy
- [I18nUpdateMod](https://modrinth.com/mod/i18nupdatemod): hard → partial
- [Tectonic](https://modrinth.com/mod/tectonic): partial → hard
- [InvMove](https://modrinth.com/mod/invmove): partial → easy
- [Skyboxify](https://modrinth.com/mod/skyboxify): hard → easy
- [Cardinal Components API](https://modrinth.com/mod/cardinal-components-api): hard → partial
- [Immersive Aircraft](https://modrinth.com/mod/immersive-aircraft): partial → hard
- [TxniLib](https://modrinth.com/mod/txnilib): partial → easy
- [Prickle](https://modrinth.com/mod/prickle): partial → easy
- [CraftPresence](https://modrinth.com/mod/craftpresence): partial → hard
- [Leaves Be Gone](https://modrinth.com/mod/leaves-be-gone): partial → hard
- [Shoulder Surfing Reloaded](https://modrinth.com/mod/shoulder-surfing-reloaded): partial → hard
- [Better Block Entities](https://modrinth.com/mod/better-block-entities): hard → partial
- [BCLib](https://modrinth.com/mod/bclib): partial → hard
- [Resource Pack Overrides](https://modrinth.com/mod/resource-pack-overrides): partial → hard
- [Respackopts](https://modrinth.com/mod/respackopts): partial → hard
- [AzureLib](https://modrinth.com/mod/azurelib): hard → partial
- [XaeroPlus](https://modrinth.com/mod/xaeroplus): hard → partial
- [LootJS: KubeJS Addon](https://modrinth.com/mod/lootjs): hard → partial
- [Carpet](https://modrinth.com/mod/carpet): partial → hard
- [Blur+](https://modrinth.com/mod/blur-plus): partial → easy
- [Paxi](https://modrinth.com/mod/paxi): partial → hard
- [UniLib](https://modrinth.com/mod/unilib): partial → easy
- [Nuit Interop](https://modrinth.com/mod/nuit-interop): hard → partial
- [Iron Furnaces](https://modrinth.com/mod/iron-furnaces): partial → easy
- [Regions Unexplored](https://modrinth.com/mod/regions-unexplored): partial → hard
- [Ambient Environment](https://modrinth.com/mod/ambient-environment): hard → easy
- [bad packets](https://modrinth.com/mod/badpackets): hard → partial
- [VillagersPlus](https://modrinth.com/mod/villagersplus): partial → hard
- [Smooth Swapping](https://modrinth.com/mod/smooth-swapping): partial → easy
- [Noxesium](https://modrinth.com/mod/noxesium): partial → hard
- [Animal Feeding Trough](https://modrinth.com/mod/animal_feeding_trough): partial → easy
- [GPUBooster](https://modrinth.com/mod/gputape): partial → hard
- [Illager Invasion](https://modrinth.com/mod/illager-invasion): partial → hard
- [Advanced Loot Info (ALI)](https://modrinth.com/mod/advanced-loot-info): hard → partial
- [Kambrik](https://modrinth.com/mod/kambrik): hard → error
- [Crawl](https://modrinth.com/mod/crawl): partial → easy
- [Immersive Armors](https://modrinth.com/mod/immersive-armors): easy → hard
- [LAN World Plug-n-Play (mcwifipnp)](https://modrinth.com/mod/mcwifipnp): partial → hard
- [AdventureZ](https://modrinth.com/mod/adventurez): partial → hard
- [Chat Patches](https://modrinth.com/mod/chatpatches): partial → easy
- [SmartBrainLib](https://modrinth.com/mod/smartbrainlib): partial → easy
- [Animatica Refabricated](https://modrinth.com/mod/animaticarefabricated): hard → partial
- [End Remastered](https://modrinth.com/mod/endrem): easy → hard
- [Held Item Info](https://modrinth.com/mod/held-item-info): partial → easy
- [Falling Leaves (NeoForge/Forge)](https://modrinth.com/mod/fallingleavesforge): partial → easy
- [Particular ✨ Reforged](https://modrinth.com/mod/particular-reforged): hard → partial
- [Music Notification](https://modrinth.com/mod/music-notification): partial → easy
- [In-Game Account Switcher](https://modrinth.com/mod/in-game-account-switcher): partial → hard
- [Better F1 Reborn](https://modrinth.com/mod/better-f1-reborn): partial → easy
- [The Graveyard (Fabric/Neoforge)](https://modrinth.com/mod/the-graveyard-fabric): partial → hard
- [Guard Villagers (Fabric/Quilt)](https://modrinth.com/mod/guard-villagers-fabricquilt): partial → hard
- [Silk](https://modrinth.com/mod/silk): partial → easy
- [Mindful Darkness](https://modrinth.com/mod/mindful-darkness): hard → partial
- [Wraith Waystones](https://modrinth.com/mod/fwaystones): partial → hard
- [Elytra Trims](https://modrinth.com/mod/elytra-trims): partial → easy
- [Chat Tools](https://modrinth.com/mod/chat-tools): partial → hard
- [Ranged Weapon API](https://modrinth.com/mod/ranged-weapon-api): partial → easy
- [lazy-language-loader](https://modrinth.com/mod/lazy-language-loader): hard → easy
- [Structure Pool API](https://modrinth.com/mod/structure-pool-api): partial → hard
- [Huge Structure Blocks](https://modrinth.com/mod/huge-structure-blocks): partial → hard
- [Nicer Skies](https://modrinth.com/mod/nicer-skies): hard → easy
- [ToadLib](https://modrinth.com/mod/toadlib): partial → hard
- [MacOS Input Fixes](https://modrinth.com/mod/macos-input-fixes): partial → hard
- [Storage Drawers](https://modrinth.com/mod/storagedrawers): partial → easy
- [Fast Item Frames](https://modrinth.com/mod/fast-item-frames): partial → hard
- [CraterLib](https://modrinth.com/mod/craterlib): partial → hard
- [Joy of Painting](https://modrinth.com/mod/joy-of-painting): hard → partial
- [TalkBubbles](https://modrinth.com/mod/talkbubbles): partial → easy
- [Lighty](https://modrinth.com/mod/lighty): partial → easy
- [Smooth Scrolling Refurbished](https://modrinth.com/mod/smooth-scrolling-refurbished): partial → easy
- [World Play Time](https://modrinth.com/mod/world-play-time): partial → easy
- [Building Wands](https://modrinth.com/mod/building-wands): hard → easy
- [Player Animation Library](https://modrinth.com/mod/player-animation-library): hard → partial
- [Pufferfish's Attributes](https://modrinth.com/mod/attributes): partial → easy
- [Inventory Management](https://modrinth.com/mod/inventory-management): partial → easy
- [Tiny Skeletons](https://modrinth.com/mod/tiny-skeletons): partial → hard
- [Delete Worlds To Trash](https://modrinth.com/mod/delete-worlds-to-trash): hard → easy
- [HerdsPanic](https://modrinth.com/mod/herdspanic): partial → easy
- [Better Climbing](https://modrinth.com/mod/better-climbing): partial → easy
- [Concurrent Chunk Management Engine (NeoForge)](https://modrinth.com/mod/c2me-neoforge): hard → partial
- [Command Keys](https://modrinth.com/mod/commandkeys): partial → hard
- [Packed Packs](https://modrinth.com/mod/packed-packs): partial → hard
- [Async Logger](https://modrinth.com/mod/asynclogger): hard → easy
- [Health Indicators](https://modrinth.com/mod/health-indicators): partial → easy
- [Better Animations Collection](https://modrinth.com/mod/better-animations-collection): hard → partial
- [Better End Sky](https://modrinth.com/mod/better-end-sky): hard → easy
- [Ender Dragon Fight Remastered](https://modrinth.com/mod/edf-remastered): hard → fully portable with Hopper
- [Stfu](https://modrinth.com/mod/shuttfup): partial → hard
- [Dark Paintings](https://modrinth.com/mod/dark-paintings): hard → fully portable with Hopper
- [XP Storage](https://modrinth.com/mod/xp-storage): partial → easy
- [Paragliders](https://modrinth.com/mod/paragliders): hard → easy
- [Combat Hitboxes](https://modrinth.com/mod/combat-hitboxes): partial → easy
- [XP Tome](https://modrinth.com/mod/xp-tome): easy → partial
- [Iron Chests](https://modrinth.com/mod/iron-chests): partial → easy
- [More Armor Trims](https://modrinth.com/mod/more-armor-trims): partial → easy
- [Raised](https://modrinth.com/mod/raised): partial → easy
- [Immersive Optimization](https://modrinth.com/mod/immersive-optimization): partial → easy
- [MonoLib](https://modrinth.com/mod/monolib): partial → easy
- [Elytra Physics](https://modrinth.com/mod/elytra-physics): partial → easy
- [Modular Golems](https://modrinth.com/mod/modular-golems): partial → hard
- [PneumonoCore](https://modrinth.com/mod/pneumono_core): partial → easy
- [BactroMod](https://modrinth.com/mod/bactromod): partial → easy
- [Immersive Hotbar](https://modrinth.com/mod/immersive-hotbar): easy → partial
- [Spyglass Astronomy](https://modrinth.com/mod/spyglass-astronomy): hard → partial
- [Mythic Upgrades](https://modrinth.com/mod/mythic-upgrades): partial → easy
- [Day Counter (Original)](https://modrinth.com/mod/daycounter): hard → fully portable with Hopper
- [XPlus Autofish (Fabric / Forge / NeoForge)](https://modrinth.com/mod/x-plus-autofish): partial → easy
- [Effect Timer Plus](https://modrinth.com/mod/effecttimerplus): easy → partial
- [Variant Crafting Tables](https://modrinth.com/mod/variant-crafting-tables): partial → easy
- [Placebo](https://modrinth.com/mod/placebo): partial → easy
- [Sound Controller](https://modrinth.com/mod/sound-controller): partial → easy
- [Bagus Lib](https://modrinth.com/mod/bagus-lib): partial → hard
- [ZConfig](https://modrinth.com/mod/zconfig): hard → easy
- [Data Anchor](https://modrinth.com/mod/data-anchor): partial → hard
- [Enderite Mod](https://modrinth.com/mod/enderite-mod): partial → easy
- [NBT Autocomplete](https://modrinth.com/mod/nbt-autocomplete): partial → hard
- [Camerapture](https://modrinth.com/mod/camerapture): hard → partial
- [Player Locator Plus](https://modrinth.com/mod/player-locator-plus): partial → hard
- [ARRP](https://modrinth.com/mod/arrp): partial → easy
- [Horseman](https://modrinth.com/mod/horseman): partial → hard
- [World Weaver](https://modrinth.com/mod/worldweaver): partial → hard
- [Improved Pillager Outpost](https://modrinth.com/mod/improved-pillager-outpost): hard → fully portable with Hopper
- [Pickup Notifications](https://modrinth.com/mod/pickup-notifications): partial → easy
- [Observable](https://modrinth.com/mod/observable): hard → easy
- [Renice Shot](https://modrinth.com/mod/renice-shot): hard → partial
- [Variants-CIT](https://modrinth.com/mod/variants-cit): partial → easy
- [Food Effect Tooltips [Fabric / NeoForge]](https://modrinth.com/mod/foodeffecttooltips): partial → easy
- [Explosive Enhancement: Reforged](https://modrinth.com/mod/explosive-enhancement-forge): partial → easy
- [LightSpeedRe](https://modrinth.com/mod/lightspeedre): hard → partial
- [Fish of Thieves](https://modrinth.com/mod/fish-of-thieves): partial → hard
- [Unsafe World Random Access Detector](https://modrinth.com/mod/uwrad): hard → error
- [Additional Additions: Vanilla+ QoL, Sniffers, Music, Food](https://modrinth.com/mod/addadd): hard → partial
- [Fancy Block Particles - Renewed](https://modrinth.com/mod/fbp-renewed): hard → partial
- [Raided](https://modrinth.com/mod/raided): partial → easy
- [AutoModpack](https://modrinth.com/mod/automodpack): hard → partial
- [Smoke Suppression](https://modrinth.com/mod/smoke-suppression): partial → easy
- [FrozenLib](https://modrinth.com/mod/frozenlib): partial → hard
- [RecipeRemover](https://modrinth.com/mod/reciperemover): partial → easy
- [Elytra Drag](https://modrinth.com/mod/elytra-drag): partial → easy
- [Quad](https://modrinth.com/mod/quad): partial → easy
- [Modern Warp Menu](https://modrinth.com/mod/modern-warp-menu): hard → partial
- [Custom FOV](https://modrinth.com/mod/custom-fov-illusive): partial → easy
- [Tiers](https://modrinth.com/mod/tiers): hard → partial
- [Adaptive Tooltips](https://modrinth.com/mod/adaptive-tooltips): partial → easy
- [Integrated API](https://modrinth.com/mod/integrated-api): partial → hard
- [Constant Music](https://modrinth.com/mod/constant-music): partial → easy
- [RevampedWolf](https://modrinth.com/mod/revampedwolf): partial → easy
- [Better Smithing Table](https://modrinth.com/mod/bettersmithingtable): hard → partial
- [Customizable Elytra](https://modrinth.com/mod/customizable-elytra): partial → easy
- [UI Lib](https://modrinth.com/mod/ui-lib): partial → easy
- [Visible Traders](https://modrinth.com/mod/visible-traders): partial → easy
- [Ears](https://modrinth.com/mod/ears): partial → easy
- [FleshZ](https://modrinth.com/mod/fleshz): partial → easy
- [Iris/Oculus Shader Folder](https://modrinth.com/mod/iris-shader-folder): hard → error
- [More Chests Variants (MCV)](https://modrinth.com/mod/more-chest-variants-lieonlion): partial → easy
- [Skyblock Builder](https://modrinth.com/mod/skyblock-builder): partial → hard
- [TLib](https://modrinth.com/mod/tlib): partial → easy
- [Gravestones](https://modrinth.com/mod/pneumono_gravestones): partial → hard
- [Vectorientation](https://modrinth.com/mod/vectorientation): partial → easy
- [Oritech](https://modrinth.com/mod/oritech): hard → partial
- [Achievements Optimizer](https://modrinth.com/mod/achievements-optimizer): partial → easy
- [Backpacks!](https://modrinth.com/mod/vanilla-backpacks): hard → partial
- [Fast Server Pings](https://modrinth.com/mod/fastserverpings): partial → easy
- [2D Projectiles ➵](https://modrinth.com/mod/twod_projectiles): partial → easy
- [Silent Lib](https://modrinth.com/mod/silent-lib): partial → easy
- [DamageTint (HitColor)](https://modrinth.com/mod/damagetint): hard → partial
- [Enchantment Glint Outline](https://modrinth.com/mod/enchantment-glint-outline): partial → easy
- [Cold Sweat](https://modrinth.com/mod/cold-sweat): hard → easy
- [Compost](https://modrinth.com/mod/compost): partial → easy
- [SkyBlock Enhancements](https://modrinth.com/mod/skyblock-enhancements): partial → hard
- [FindMe](https://modrinth.com/mod/findme): partial → easy
- [Sodium Core Shader Support](https://modrinth.com/mod/sodium-core-shader-support): partial → hard
- [Better Foliage Renewed](https://modrinth.com/mod/better-foliage-renewed): partial → easy
- [Better Hitreg](https://modrinth.com/mod/betterhitreg): partial → easy
- [Advancements Search](https://modrinth.com/mod/advancements-search): hard → partial
- [Faster Iris Shadow Mapper [FISM]](https://modrinth.com/mod/fism): hard → partial
- [Mekanism Additions](https://modrinth.com/mod/mekanism-additions): partial → hard
- [Audio Improvements](https://modrinth.com/mod/audio-improvements): partial → hard
- [Advancements Reloaded (AdvancementInfo)](https://modrinth.com/mod/advancements-reloaded): partial → easy
- [No Realms Button](https://modrinth.com/mod/no-realms-button): partial → easy
- [Glodium](https://modrinth.com/mod/glodium): partial → easy
- [Fast Trading](https://modrinth.com/mod/fast-trading): partial → easy
- [Occultism](https://modrinth.com/mod/occultism): partial → hard
- [Distant Friends](https://modrinth.com/mod/distant-friends): partial → easy
- [Dawn of Time](https://modrinth.com/mod/dawn-of-time): partial → easy
- [EntityJS](https://modrinth.com/mod/entityjs): partial → hard
- [View Model](https://modrinth.com/mod/no-ones-view-model): partial → easy
- [Locator Heads](https://modrinth.com/mod/locator-heads): partial → easy
- [Eternal Nether](https://modrinth.com/mod/eternal-nether): partial → hard
- [RPG-HUD](https://modrinth.com/mod/rpg-hud): partial → easy
- [Symbol Chat](https://modrinth.com/mod/symbol-chat): partial → hard
- [Stella | Hypixel Skyblock](https://modrinth.com/mod/stella): hard → partial
- [MinecraftCapes](https://modrinth.com/mod/minecraftcapes): partial → easy
- [Ice Boat Nerf](https://modrinth.com/mod/ice-boat-nerf): hard → easy
- [WorldEdit CUI](https://modrinth.com/mod/worldedit-cui): hard → partial
- [Smooth Boot](https://modrinth.com/mod/smooth-boot): partial → easy
- [OrthoCamera](https://modrinth.com/mod/orthocamera): partial → easy
- [Real Arrow Tip](https://modrinth.com/mod/real-arrow-tip): partial → easy
- [Kaffee's Dual Ride](https://modrinth.com/mod/kaffees_dual_ride): partial → easy
- [Autototem](https://modrinth.com/mod/autototem): partial → easy
- [Chat Notify](https://modrinth.com/mod/chatnotify): partial → easy
- [McJtyLib](https://modrinth.com/mod/mcjtylib): hard → partial
- [Neo Bee Fix](https://modrinth.com/mod/neo-bee-fix): hard → partial
- [Borderless Mining Updated](https://modrinth.com/mod/borderless-mining-updated): partial → hard
- [Mount Opacity](https://modrinth.com/mod/mountopacity): partial → easy
- [Zipline](https://modrinth.com/mod/zipline): partial → hard
- [Cyclops Core](https://modrinth.com/mod/cyclops-core): partial → hard
- [Simply No Shading](https://modrinth.com/mod/simply-no-shading): partial → easy
- [Countered's Smooth F5](https://modrinth.com/mod/countereds-smooth-f5): partial → easy
- [Better Smoke](https://modrinth.com/mod/better-smoke): partial → easy
- [Construction Sticks](https://modrinth.com/mod/construction-sticks): partial → easy
- [Carpet Org Addition](https://modrinth.com/mod/carpet-org-addition): partial → hard
- [Rustic Pancakes](https://modrinth.com/mod/rustic-pancakes): partial → easy
- [Too Many Paintings!](https://modrinth.com/mod/too-many-paintings): hard → fully portable with Hopper
- [Motion Capture](https://modrinth.com/mod/motion-capture): partial → easy
- [NoPackCompatCheck](https://modrinth.com/mod/nopackcompatcheck): hard → easy
- [Respawning Animals](https://modrinth.com/mod/respawning-animals): partial → hard
- [Lunar](https://modrinth.com/mod/lunar): hard → easy
- [woodwalkers](https://modrinth.com/mod/woodwalkers): partial → hard
- [Snuffles (Fabric)](https://modrinth.com/mod/snuffles-fabric): partial → easy
- [Bedrockoid](https://modrinth.com/mod/bedrockoid): partial → easy
- [Chest Tracker (Unofficial port)](https://modrinth.com/mod/chest-tracker-port): hard → partial
- [Real Camera](https://modrinth.com/mod/real-camera): partial → easy
- [Advanced Core Info (ACI)](https://modrinth.com/mod/advanced-core-info): partial → easy
- [Map Tooltip](https://modrinth.com/mod/map-tooltip): partial → easy
- [Genshin Instruments](https://modrinth.com/mod/genshin-instruments): partial → easy
- [CursorCentered Fix](https://modrinth.com/mod/cursorcentered-fix): hard → error
- [Better Hypixel Chat](https://modrinth.com/mod/better-hypixel-chat): partial → hard
- [Scoreboard Tweaks](https://modrinth.com/mod/scoreboardtweaks): partial → easy
- [Sound Physics Perfected](https://modrinth.com/mod/sound-physics-perfected): partial → hard
- [TNT Countdown (TNT Timer)](https://modrinth.com/mod/tntcountdown): hard → partial
- [Arrow In The Knee](https://modrinth.com/mod/aitk): partial → easy
- [Too Cheap!](https://modrinth.com/mod/too-cheap): partial → easy
- [Fabric Tailor](https://modrinth.com/mod/fabrictailor): partial → hard
- [Simple Block Overlay](https://modrinth.com/mod/simple-block-overlay): hard → partial
- [X to Xray](https://modrinth.com/mod/x-to-xray): partial → easy
- [Reimagined Intro v4](https://modrinth.com/mod/reimagined-intro): hard → easy
- [Progress Peek](https://modrinth.com/mod/progresspeek): hard → partial
- [Item Alchemy](https://modrinth.com/mod/item-alchemy): hard → error
- [Armored Elytra](https://modrinth.com/mod/elytra-armor): partial → easy
- [Default World Type](https://modrinth.com/mod/defaultworldtype): partial → hard
- [Slyde](https://modrinth.com/mod/slyde): hard → partial
- [Iris & Oculus Search](https://modrinth.com/mod/irissearch): hard → error
- [Tesseract API](https://modrinth.com/mod/tesseract-api): hard → partial
- [Recipe Book is Pain](https://modrinth.com/mod/rbip): partial → easy
- [Medieval Paintings](https://modrinth.com/mod/medieval-paintings): hard → fully portable with Hopper
- [Carpet AMS Addition](https://modrinth.com/mod/carpet-ams-addition): partial → hard
- [Villager In A Bucket](https://modrinth.com/mod/villager-in-a-bucket): partial → easy
- [ExploitPreventer](https://modrinth.com/mod/exploitpreventer): partial → hard
- [Revelationary](https://modrinth.com/mod/revelationary): partial → easy
- [Hold That Chunk V2](https://modrinth.com/mod/hold-that-chunk-v2): partial → easy
- [Countered's Terrain Slabs](https://modrinth.com/mod/countereds-terrain-slabs): partial → easy
- [Ravenclaw's Ping Equalizer](https://modrinth.com/mod/ravenclaws-ping-equalizer): partial → easy
- [VTDownloader](https://modrinth.com/mod/vtdownloader): partial → hard
- [Simple Music Control](https://modrinth.com/mod/simple-music-control): partial → hard
- [I See My Armored Hand](https://modrinth.com/mod/ismah): partial → easy
- [Not Enough Vulkan](https://modrinth.com/mod/not-enough-vulkan): partial → hard
- [Simple Uncrafting Table](https://modrinth.com/mod/simple-uncrafting-table): hard → error
- [Server Pack Unlocker](https://modrinth.com/mod/server-pack-unlocker): hard → easy
- [World Play Time Reborn](https://modrinth.com/mod/world-play-time-reborn): partial → easy
- [Borderless Windowed Vulkan](https://modrinth.com/mod/borderless-windowed-vulkan): partial → easy
- [Alex's Mobs Continued](https://modrinth.com/mod/alexs-mobs-continued): partial → hard
- [Weapons Expanded](https://modrinth.com/mod/weaponsexpanded): partial → easy
- [Map Link  (formerly Remote Player Waypoints for Xaero's Map)](https://modrinth.com/mod/maplink): hard → partial
- [No Enderman Grief](https://modrinth.com/mod/no-enderman-grief): hard → fully portable with Hopper
- [ImproperUI](https://modrinth.com/mod/improperui): hard → easy
- [Secure Skins](https://modrinth.com/mod/secureskins): hard → easy
- [Simple Resource Loader](https://modrinth.com/mod/simple-resource-loader): partial → easy
- [Simple Nick Hider](https://modrinth.com/mod/simple-nick-hider): partial → easy
- [Potion Bundles](https://modrinth.com/mod/potion-bundles): partial → easy
- [Better Tab Info](https://modrinth.com/mod/bettertabinfo): partial → hard
- [Stackable](https://modrinth.com/mod/stackable127): easy → hard
- [Chunky Border](https://modrinth.com/mod/chunkyborder): hard → partial
- [Super Factory Manager](https://modrinth.com/mod/super-factory-manager): hard → partial
- [CIT Resewn Continuation](https://modrinth.com/mod/cit-resewn-continuation): partial → easy
- [YANDO's Villager Names](https://modrinth.com/mod/villager-names): partial → easy
- [Craftable Horse Armour & Saddle [CHA&S]](https://modrinth.com/mod/cha-s): hard → fully portable with Hopper
- [Auto Reconnect Reforged](https://modrinth.com/mod/autoreconnectrf): partial → hard
- [Map In Slot](https://modrinth.com/mod/map-in-slot): partial → easy
- [Chunksmith](https://modrinth.com/mod/chunksmith): partial → hard
- [yyz's backpack](https://modrinth.com/mod/yyzs-backpack): partial → easy
- [BCLib: New Dawn](https://modrinth.com/mod/bclib-neoforge): partial → hard
- [Enchantments-Plus](https://modrinth.com/mod/enchantments-plus): partial → easy
- [Better Babies](https://modrinth.com/mod/better-babies): hard → fully portable with Hopper
- [Improved Signs](https://modrinth.com/mod/improved-signs): partial → easy
- [Underground Villages](https://modrinth.com/mod/underground-villages): partial → easy
- [Create Optical](https://modrinth.com/mod/create-optical): partial → hard
- [Hypixel AutoTip](https://modrinth.com/mod/hypixelautotip): easy → hard
- [SaveMod](https://modrinth.com/mod/savemod): partial → easy
- [Horse Statistics](https://modrinth.com/mod/horse-statistics): partial → easy
- [Bloxy's Structures](https://modrinth.com/mod/bloxys-structures): partial → easy
- [Boss Checklist](https://modrinth.com/mod/boss-checklist): easy → partial
- [Aggro Indicator](https://modrinth.com/mod/aggroindicator): partial → easy
- [Ender Zoology](https://modrinth.com/mod/ender-zoology): partial → hard
- [S-Lib](https://modrinth.com/mod/s-lib): partial → hard
- [Scannable](https://modrinth.com/mod/scannable): hard → partial
- [Now Playing](https://modrinth.com/mod/now-playing): partial → easy
- [Sprint Indicator](https://modrinth.com/mod/sprint-indicator): partial → easy
- [Some More Blocks](https://modrinth.com/mod/some-more-blocks): partial → easy
- [Telepistons](https://modrinth.com/mod/telepistons): partial → easy
- [Not So Essential](https://modrinth.com/mod/notsoessential): hard → error
- [Infinity Cave](https://modrinth.com/mod/infinity-cave): partial → easy
- [AlinLib](https://modrinth.com/mod/alinlib): partial → hard
- [SpeedRunIGT](https://modrinth.com/mod/speedrunigt): partial → hard
- [Yet Another World Protector](https://modrinth.com/mod/yawp): partial → hard
- [Tropicraft](https://modrinth.com/mod/tropicraft): partial → hard
- [Not interested!](https://modrinth.com/mod/not-interested): partial → easy
- [Vestiges of the Present](https://modrinth.com/mod/vestiges-of-the-present): partial → hard
- [Clearviews](https://modrinth.com/mod/clearviews): partial → easy
- [Shield Lib](https://modrinth.com/mod/shieldlib): partial → easy
- [Entity Pin Cushions](https://modrinth.com/mod/entity-pin-cushions): partial → easy
- [Terrastorage](https://modrinth.com/mod/terrastorage): partial → easy
- [Cobblemon Effectiveness](https://modrinth.com/mod/cobblemon-effectiveness): hard → error
- [BetterNether: New Dawn](https://modrinth.com/mod/betternether-neoforge): partial → hard
- [Nametag Tweaks](https://modrinth.com/mod/nametagtweaks): partial → easy
- [Talk Balloons](https://modrinth.com/mod/talk-balloons): hard → partial
- [Flowing Fluids](https://modrinth.com/mod/flowing-fluids): partial → hard
- [Accessible Step](https://modrinth.com/mod/accessible-step): partial → easy
- [Hybrid API [HAPI]](https://modrinth.com/mod/hybrid-api): partial → hard
- [Simple Shulker Preview](https://modrinth.com/mod/simple-shulker-preview): partial → easy
- [Potion Cauldron](https://modrinth.com/mod/potion-cauldron): easy → hard
- [Blocky Bubbles](https://modrinth.com/mod/blocky-bubbles): partial → hard
- [NoRecipeBook](https://modrinth.com/mod/norecipebook): hard → partial
- [StutterFix - Refurbished!](https://modrinth.com/mod/stutterfix-refurbished): partial → easy
- [Nicer Portals](https://modrinth.com/mod/nicer-portals): partial → easy
- [Balkon's WeaponMod: Legacy](https://modrinth.com/mod/balkons-weaponmod-legacy): partial → easy
- [Stormie's Spiders](https://modrinth.com/mod/stormies-spiders): partial → easy
- [MCMod Splashes PlusPlus](https://modrinth.com/mod/mcmod-splashes-plusplus): partial → easy
- [Technopig](https://modrinth.com/mod/technomodel): partial → easy
- [Big Sign Writer](https://modrinth.com/mod/bigsignwriter): partial → hard
- [Nirvana Library](https://modrinth.com/mod/nirvana-library): hard → partial
- [Slabbed](https://modrinth.com/mod/slabbed): partial → easy
- [5555ff-lib](https://modrinth.com/mod/lib-5555ff): hard → fully portable with Hopper
- [Vehicle Upgrade](https://modrinth.com/mod/vehicle-upgrade): partial → hard
- [Blockus](https://modrinth.com/mod/blockus): partial → easy
- [Mishang Urban Construction](https://modrinth.com/mod/mishang-urban-construction): partial → easy
- [Hands-On Delight](https://modrinth.com/mod/handson-delight): partial → hard
- [SlashBlade: Refabricated](https://modrinth.com/mod/slashblade-refabricated): partial → hard
- [Keep That Music](https://modrinth.com/mod/keepthatmusic): partial → easy
- [toNekoMod](https://modrinth.com/mod/tonekomod): partial → hard
- [FuelInfo](https://modrinth.com/mod/fuel-info): partial → easy
- [CB Multipart](https://modrinth.com/mod/cb-multipart): partial → hard
- [Squid No Glitch](https://modrinth.com/mod/squid-no-glitch): hard → easy
- [Held Item Tweaks (Custom Viewmodel)](https://modrinth.com/mod/held-item-tweaks): hard → partial
- [BandwidthOptimizer](https://modrinth.com/mod/bandwidthoptimizer): partial → hard
- [Villager API](https://modrinth.com/mod/villagerapi): partial → hard
- [Gunpowder Recipe Mod](https://modrinth.com/mod/gunpowder-recipe-mod): hard → fully portable with Hopper
- [Fancy Entity Renderer](https://modrinth.com/mod/fancy-entity-renderer): hard → partial
- [ArdaMaps](https://modrinth.com/mod/ardamaps): hard → partial
- [This Rocks! (Forge)](https://modrinth.com/mod/this-rocks-forge): partial → easy
- [BucketLib](https://modrinth.com/mod/bucketlib): partial → easy
- [Kirin](https://modrinth.com/mod/kirin): partial → easy
- [squaremap](https://modrinth.com/mod/squaremap): partial → hard
- [Signed Paintings](https://modrinth.com/mod/signed-paintings): partial → easy
- [Tab Tweaks](https://modrinth.com/mod/tabtweaks): easy → partial
- [HitBox+](https://modrinth.com/mod/hitboxplus): easy → partial
- [Face of Horror](https://modrinth.com/mod/face-of-horror): partial → hard
- [Stronger Skill Tree](https://modrinth.com/mod/stronger-skill-tree-for-pufferfishs-skills): hard → partial
- [Replant Swamp Trees](https://modrinth.com/mod/replant-swamp-trees): partial → easy
- [Animal Pens](https://modrinth.com/mod/animalpens): partial → easy
- [Wunderreich](https://modrinth.com/mod/wunderreich): partial → hard
- [GeOre](https://modrinth.com/mod/geore): partial → easy
- [Enchantment Disabler](https://modrinth.com/mod/enchantment-disabler): hard → partial
- [My Resource Pack, My Choice](https://modrinth.com/mod/my-resource-pack): partial → hard
- [Modern Networking](https://modrinth.com/mod/modernnetworking): partial → easy
- [Modern Dynamics](https://modrinth.com/mod/modern-dynamics): partial → easy
- [Better Boat Movement](https://modrinth.com/mod/better-boat-movement): partial → hard
- [Faster Shadow Mapper [FSM]](https://modrinth.com/mod/faster-shadow-mapper): hard → partial
- [One Click Join](https://modrinth.com/mod/one-click-join): partial → easy
- [ServerAddressSpaceFix](https://modrinth.com/mod/serveraddressspacefix): partial → easy
- [Mod Sets](https://modrinth.com/mod/mod-sets): hard → partial
- [Audio Engine Tweaks](https://modrinth.com/mod/audio-engine-tweaks): partial → hard
- [WayGL](https://modrinth.com/mod/waygl): partial → easy
- [Inventory Control Tweaks](https://modrinth.com/mod/inventory-control-tweaks): partial → easy
- [Fps Booster Command](https://modrinth.com/mod/fps-booster-command): hard → error
- [Better "Add Server"](https://modrinth.com/mod/betteraddserver): partial → easy
- [Datapack/Gamerule Menus](https://modrinth.com/mod/packrule-menus): partial → easy
- [Structure Expansion](https://modrinth.com/mod/structure-expansion): partial → easy
- [Hey Wiki](https://modrinth.com/mod/hey-wiki): partial → easy
- [AI Player](https://modrinth.com/mod/ai-player): partial → hard
- [Fluid Void Fading](https://modrinth.com/mod/fluidvoidfading): partial → easy
- [Treeplacer](https://modrinth.com/mod/treeplacer): partial → easy
- [Repeatable Trial Vaults](https://modrinth.com/mod/repeatable-trial-vaults): partial → easy
- [SelectiveBounds](https://modrinth.com/mod/selectivebounds): partial → easy
- [Glow Trims](https://modrinth.com/mod/glow-trims): partial → easy
- [Player Health Indicators (ANIMATED)](https://modrinth.com/mod/healthindicators): hard → partial
- [OpenBoatUtils](https://modrinth.com/mod/openboatutils): partial → hard
- [Countered's Smooth Steps](https://modrinth.com/mod/countereds-smooth-steps): partial → easy
- [Elemental enchantments](https://modrinth.com/mod/elemental-enchantments): partial → easy
- [Emotecraft Recording Addon](https://modrinth.com/mod/emotecraft-recording-addon): hard → partial
- [Illagers Wear Armor](https://modrinth.com/mod/illagers-wear-armor): partial → easy
- [Cable Facades](https://modrinth.com/mod/cable-facades): partial → hard
- [Armor Stands](https://modrinth.com/mod/armor-stands): partial → hard
- [Fancy Health Bar](https://modrinth.com/mod/fancy-health-bar): partial → easy
- [Classic Minecraft Icon](https://modrinth.com/mod/classic-minecraft-icon): hard → easy
- [FastChest Revived](https://modrinth.com/mod/fastchest-revived): partial → easy
- [Ex Deorum](https://modrinth.com/mod/ex-deorum): hard → partial
- [Retraining](https://modrinth.com/mod/retraining): partial → easy
- [Client Maps](https://modrinth.com/mod/client-maps): partial → easy
- [Neo Origins](https://modrinth.com/mod/neo-origins): partial → hard
- [ReArm: Combat Overhaul](https://modrinth.com/mod/rearm): partial → hard
- [EssentialClient](https://modrinth.com/mod/essentialclient): partial → hard
- [EvilCraft](https://modrinth.com/mod/evilcraft): partial → hard
- [Motion Blur X](https://modrinth.com/mod/motion-blur-x): hard → easy
- [Perspective API](https://modrinth.com/mod/perspective-api): hard → easy
- [Stack Size Tweaks](https://modrinth.com/mod/stacksizetweaks): partial → hard
- [FPS Overlay](https://modrinth.com/mod/fps-overlay): hard → easy
- [Pack Manager](https://modrinth.com/mod/pack-manager): partial → hard
- [SkyCubed](https://modrinth.com/mod/skycubed): hard → partial
- [Colorful Trims](https://modrinth.com/mod/colorful-trims): hard → fully portable with Hopper
- [Mica](https://modrinth.com/mod/mica): partial → easy
- [Andromeda](https://modrinth.com/mod/andromeda): partial → hard
- [FireHud](https://modrinth.com/mod/firehud): partial → easy
- [MaceBot](https://modrinth.com/mod/macebot): partial → easy
- [Nemo's Woodcutter](https://modrinth.com/mod/nemos-woodcutter): partial → easy
- [Detexturify | Hypixel Skyblock](https://modrinth.com/mod/detexturify): partial → hard
- [Block'oMorph](https://modrinth.com/mod/block-o-morph): partial → hard
- [Discontinuous Beacon Beams](https://modrinth.com/mod/discontinuous-beacon-beams): partial → easy
- [Reply Mod](https://modrinth.com/mod/replymod): partial → easy
- [Rabbit Pathfinding Fixed](https://modrinth.com/mod/rabbit-pathfinding-fix): partial → hard
- [Red Bits](https://modrinth.com/mod/red-bits): partial → easy
- [Blabber](https://modrinth.com/mod/blabber): partial → hard
- [Smithing Template Viewer](https://modrinth.com/mod/smithing-template-viewer): partial → easy
- [Progressive Bosses](https://modrinth.com/mod/progressive-bosses): partial → hard
- [Unlimited Enchantments](https://modrinth.com/mod/unlimited-enchantments): hard → fully portable with Hopper
- [HUD Manager](https://modrinth.com/mod/hud-manager): partial → easy
- [Accelerated Recoiling](https://modrinth.com/mod/accelerated-recoiling): partial → hard
- [Spartan Weaponry Unofficial](https://modrinth.com/mod/spartan-weaponry-unofficial): partial → hard
- [Ziplines: Rezipped!](https://modrinth.com/mod/ziplines-rezipped): partial → hard
- [Visual Health](https://modrinth.com/mod/visualhealth): hard → easy
- [CAD Editor](https://modrinth.com/mod/cad-editor): partial → hard
- [Shut Up Dead Entities](https://modrinth.com/mod/shut-up-dead-entities): partial → easy
- [No Command Confirm](https://modrinth.com/mod/nocc): partial → easy
- [Wavify](https://modrinth.com/mod/wavify): partial → easy
- [enchant-golden-apple-reborn](https://modrinth.com/mod/enchant-golden-apple-reborn): partial → easy
- [IndyPets - Independent Pets](https://modrinth.com/mod/indypets): partial → easy
- [Item Zoomer](https://modrinth.com/mod/itemzoomer): hard → partial
- [Button Fix](https://modrinth.com/mod/buttonfix): hard → error
- [Additional Entity Attributes](https://modrinth.com/mod/additionalentityattributes): partial → easy
- [OffersHUD](https://modrinth.com/mod/offershud): partial → easy
- [Cobblebase](https://modrinth.com/mod/cobblebase): hard → error
- [ExperienceLib](https://modrinth.com/mod/experiencelib): hard → partial
- [oneaura's CPS Counter](https://modrinth.com/mod/oneauras-cps-counter): partial → error
- [Experimentalist](https://modrinth.com/mod/experimentalist): hard → partial
- [Fake Players](https://modrinth.com/mod/fake-players): partial → hard
- [Solid Mobs](https://modrinth.com/mod/solid_mobs): partial → hard
- [Trial Spawner Timer](https://modrinth.com/mod/trial-spawner-timer): partial → easy
- [PartialHearts](https://modrinth.com/mod/partialhearts): hard → easy
- [First Steps](https://modrinth.com/mod/first-step-mod): hard → easy
- [Tick Sync](https://modrinth.com/mod/tick-sync): partial → easy
- [RFTools Dimensions](https://modrinth.com/mod/rftools-dimensions): hard → partial
- [Dense Ores](https://modrinth.com/mod/dense-ores): partial → easy
- [Clickthrough 2.0](https://modrinth.com/mod/clickthrough2.0): partial → easy
- [MatLib](https://modrinth.com/mod/matlib): partial → hard
- [EnchantWithMob](https://modrinth.com/mod/enchantwithmob): partial → hard
- [Switchy](https://modrinth.com/mod/switchy): partial → hard
- [G4mespeed](https://modrinth.com/mod/g4mespeed): partial → hard
- [Knot](https://modrinth.com/mod/knot): partial → hard
- [Splitscreen Support](https://modrinth.com/mod/mc-splitscreen): partial → easy
- [KeyBind Bundles](https://modrinth.com/mod/keybind-bundles): hard → partial
- [Cool Elytra Roll](https://modrinth.com/mod/cool-elytra-roll): partial → easy
- [CraftSense](https://modrinth.com/mod/craftsense): partial → easy
- [The Backrooms](https://modrinth.com/mod/backrooms): partial → easy
- [Wet sand](https://modrinth.com/mod/wet-sand): easy → hard
- [Anti-Smooth](https://modrinth.com/mod/anti-smooth): hard → easy
- [DualBar](https://modrinth.com/mod/dualbar): hard → easy
- [ScreenFX](https://modrinth.com/mod/screenfx): partial → easy
- [Shadow Drop](https://modrinth.com/mod/shadow-drop): hard → easy
- [Aligner](https://modrinth.com/mod/aligner-mod): hard → partial
- [Trims Overhaul](https://modrinth.com/mod/trims-overhaul): hard → fully portable with Hopper
- [Vertigo](https://modrinth.com/mod/vertigo): partial → hard
- [Fresh Armor Bar](https://modrinth.com/mod/fresh-armor-bar): hard → easy
- [Slideshow(Fabric)](https://modrinth.com/mod/slideshow-fabric): hard → partial
- [Primal Magick](https://modrinth.com/mod/primal-magick): partial → hard
- [ExtraPvP](https://modrinth.com/mod/extrapvp): hard → partial
- [Multiworld](https://modrinth.com/mod/multiworld): hard → error
- [One Click Crafting](https://modrinth.com/mod/oneclickcrafting): partial → easy
- [FOVU - FOV Unbound!](https://modrinth.com/mod/fovu): partial → easy
- [Extended ItemView (EIV)](https://modrinth.com/mod/eiv): hard → easy
- [Markdown Manual](https://modrinth.com/mod/markdownmanual): partial → easy
- [IllagerBlabber](https://modrinth.com/mod/illagerblabber): hard → partial
- [Movement In GUI](https://modrinth.com/mod/movement-in-gui): partial → easy
- [Additional Placements](https://modrinth.com/mod/additional-placements): partial → hard
- [BugFixerUpper](https://modrinth.com/mod/bugfixerupper): partial → hard
- [Timeless](https://modrinth.com/mod/timeless): partial → hard
- [Fishing Rod Fix](https://modrinth.com/mod/fishing-rod-fix): partial → easy
- [Ride Together](https://modrinth.com/mod/ride-together): partial → hard
- [Axolotl Bucket Fix](https://modrinth.com/mod/axolotl-bucket-fix): partial → easy
- [Llama Steeds](https://modrinth.com/mod/llama-steeds): hard → partial
- [More Sniffer Flowers](https://modrinth.com/mod/more-sniffer-flowers): partial → hard
- [ModernRegSyncFix](https://modrinth.com/mod/modernregsyncfix): hard → easy
- [Solar Apocalypse](https://modrinth.com/mod/solar-apocalypse): partial → hard
- [Reg's More Foods](https://modrinth.com/mod/reg-more-foods): hard → partial
- [Player Armor Stands](https://modrinth.com/mod/player-armor-stands): hard → partial
- [RegSyncFix](https://modrinth.com/mod/regsyncfix): hard → easy
- [WAIG: Where Am I Going](https://modrinth.com/mod/waig): partial → easy
- [More Smoker Variants](https://modrinth.com/mod/more-smoker-variants): partial → easy
- [Text Animator](https://modrinth.com/mod/text-animator): partial → hard
- [Simple Item Editor](https://modrinth.com/mod/simple-item-editor): partial → easy
- [Totemic](https://modrinth.com/mod/fenns_totemic): hard → partial
- [Config API](https://modrinth.com/mod/config-api): partial → hard
- [Just Coordinates](https://modrinth.com/mod/just-coordinates): partial → easy
- [AlphaSkins](https://modrinth.com/mod/alphaskins): hard → easy
- [MixinTrace Reloaded](https://modrinth.com/mod/mixintrace-reloaded): hard → error
- [TipTheScales](https://modrinth.com/mod/tipthescales): hard → partial
- [I18nAutoUpdateMod](https://modrinth.com/mod/i18nautoupdatemod): hard → error
- [Immersive Horse Riding](https://modrinth.com/mod/immersive-horse-riding): partial → hard
- [Signs Faster](https://modrinth.com/mod/sf-plus): partial → easy
- [Snowy Weather](https://modrinth.com/mod/snowy-weather): hard → fully portable with Hopper
- [pv-addon-flashback](https://modrinth.com/mod/pv-addon-flashback): partial → hard
- [Optimized Cushions](https://modrinth.com/mod/optimized-cushions): partial → easy
- [Ametrin API](https://modrinth.com/mod/ametrin): partial → easy
- [Icon Exporter](https://modrinth.com/mod/icon-exporter): hard → partial
- [CList](https://modrinth.com/mod/clist): partial → hard
- [Yamato Gun](https://modrinth.com/mod/yamato-gun): hard → error
- [Sensible Stackables](https://modrinth.com/mod/sensible-stackables): partial → hard
- [Gravity Changer Unofficial Port](https://modrinth.com/mod/gravity-changer-unofficial-port): partial → hard
- [Amethyst Shield](https://modrinth.com/mod/amethyst-shield): hard → partial
- [elytra pitch helper](https://modrinth.com/mod/elytrapitchhelper): hard → easy
- [UtilitiX](https://modrinth.com/mod/utilitix): partial → hard
- [Stable FPS](https://modrinth.com/mod/stablefps-xyz): hard → partial
- [Mob Variants](https://modrinth.com/mod/fryc-mob-variants): partial → hard
- [Polaroid Camera ](https://modrinth.com/mod/polaroidcamera): hard → easy
- [WorldComment](https://modrinth.com/mod/world-comment): hard → partial
- [Component Viewer](https://modrinth.com/mod/component-viewer): partial → easy
- [Lava Vision Enchantment](https://modrinth.com/mod/lava-vision-enchantment): partial → easy
- [Light Emitting Diode](https://modrinth.com/mod/led): partial → easy
- [Unlit Campfire](https://modrinth.com/mod/unlit-campfire): partial → easy
- [totem-highlight](https://modrinth.com/mod/totem-highlight-mod): partial → easy
- [OptiPlus-Anchor](https://modrinth.com/mod/optiplusanchor): hard → error
- [Big Pony](https://modrinth.com/mod/big-pony): partial → hard
- [FixBookGUI](https://modrinth.com/mod/fixbookgui): hard → easy
- [Trim Patcher](https://modrinth.com/mod/trim-patcher): hard → easy
- [V-Tweaks](https://modrinth.com/mod/v-tweaks): partial → hard
- [Custom Paintings](https://modrinth.com/mod/custom-paintings-mod): hard → easy
- [Heads](https://modrinth.com/mod/heads): partial → easy
- [ToroHealth Damage Indicators Continued](https://modrinth.com/mod/torohealth-continued): partial → easy
- [Alive Well](https://modrinth.com/mod/alive-well): partial → easy
- [ReAnimated](https://modrinth.com/mod/re-animated): partial → easy
- [Ohmega](https://modrinth.com/mod/ohmega): partial → easy
- [Recipe Book Access API](https://modrinth.com/mod/recipe-book-access-api): partial → easy
- [[IU] Industrial Upgrade](https://modrinth.com/mod/industrialupgrade): hard → partial
- [SkinMC: Minecraft Capes](https://modrinth.com/mod/skinmc): partial → easy
- [EasyVillagerTrade](https://modrinth.com/mod/easyvillagertrade): partial → easy
- [Tropics](https://modrinth.com/mod/tropics): partial → easy
- [Easy Homes](https://modrinth.com/mod/easy-homes): partial → easy
- [More Tools and Armor](https://modrinth.com/mod/more_tools_and_armor): partial → easy
- [Caupona](https://modrinth.com/mod/caupona): hard → easy
- [Easy Model Entities](https://modrinth.com/mod/easy-model-entities): hard → partial
- [SmoothCoasters](https://modrinth.com/mod/smoothcoasters): partial → easy
- [Craft Saddles](https://modrinth.com/mod/craftsaddles): hard → fully portable with Hopper
- [Potatoptimize](https://modrinth.com/mod/potatoptimize): hard → partial
- [Ayame PaperDoll](https://modrinth.com/mod/ayame-paperdoll): hard → easy
- [Motion Blur](https://modrinth.com/mod/afkz-motion-blur): partial → hard
- [PieChart](https://modrinth.com/mod/piechart): partial → hard
- [Phantasmic Flight](https://modrinth.com/mod/phantasmic-flight): partial → hard
- [No Phantoms](https://modrinth.com/mod/bat-membrane): hard → fully portable with Hopper
- [Tor-MC](https://modrinth.com/mod/mcovertor): partial → hard
- [Motion Blur](https://modrinth.com/mod/motionblur-plus): hard → easy
- [[LDS] Lazy Display System](https://modrinth.com/mod/lazy_display_system): easy → partial
- [DiscCord](https://modrinth.com/mod/disccord): partial → easy
- [Neo Language Reload](https://modrinth.com/mod/neo-language-reload): partial → easy
- [Infinity Item Editor Re](https://modrinth.com/mod/infinity-item-editor-re): easy → partial
- [Happy ghast and ghast origins](https://modrinth.com/mod/origins-happy-and-normal-ghast): hard → partial
- [Carpet IGNY Addition](https://modrinth.com/mod/carpet-igny-addition): partial → hard
- [Reroll-Trades](https://modrinth.com/mod/reroll-trades): partial → easy
- [Invocore (Code Library)](https://modrinth.com/mod/invocore-utility-mod): hard → easy
- [No Build Limit](https://modrinth.com/mod/no-build-limit): hard → fully portable with Hopper
- [ctjs](https://modrinth.com/mod/ctjs): partial → hard
- [Crystal Optimizer](https://modrinth.com/mod/fleckycrystaloptimizer): partial → easy
- [Quickcraft](https://modrinth.com/mod/quickcraft): partial → easy
- [HighLightItem](https://modrinth.com/mod/highlightitem): partial → easy
- [Realistic Rowing](https://modrinth.com/mod/realistic-rowing): hard → easy
- [No Crop Trample](https://modrinth.com/mod/nocroptrample): partial → easy
- [I've Spoken](https://modrinth.com/mod/ive-spoken): partial → easy
- [Iron's Simple Blood](https://modrinth.com/mod/irons-simple-blood): hard → easy
- [Gauges, Switches & Modules](https://modrinth.com/mod/rsgauges): partial → easy
- [Splasher!](https://modrinth.com/mod/splasher): partial → easy
- [Soft Glow Ores](https://modrinth.com/mod/soft-glow-ores): partial → easy
- [Legacy Potion Colors](https://modrinth.com/mod/legacy-potion-colors): partial → easy
- [Redomesticate](https://modrinth.com/mod/redomesticate): partial → hard
- [LevelHearts](https://modrinth.com/mod/levelhearts): easy → hard
- [WindowFix](https://modrinth.com/mod/window-fix): hard → partial
- [CombatEdit](https://modrinth.com/mod/combatedit): partial → easy
- [Coordinate Manager](https://modrinth.com/mod/coordinate-manager): hard → easy
- [Angry Mobs](https://modrinth.com/mod/angry-mobs): partial → easy
- [Oh My, Meteors! - A meteorites mod](https://modrinth.com/mod/ohmymeteors): partial → hard
- [mixson](https://modrinth.com/mod/mixson): hard → easy
- [Will's Farming Tweaks](https://modrinth.com/mod/wills-farming-tweaks): partial → easy
- [Redstone Multimeter Fabric](https://modrinth.com/mod/redstone-multimeter): partial → hard
- [Seamless Trading](https://modrinth.com/mod/seamlesstrading): hard → partial
- [No Gaps in Yo Items](https://modrinth.com/mod/no-gaps-in-yo-items): hard → easy
- [Sneaky Curses](https://modrinth.com/mod/sneaky-curses): hard → partial
- [Nemo's Creatures](https://modrinth.com/mod/nemos-creatures): partial → hard
- [Exline's Wool to String](https://modrinth.com/mod/exlines-wool-to-string): hard → fully portable with Hopper
- [Garden Trails](https://modrinth.com/mod/garden-trails): partial → easy
- [Pet Armor](https://modrinth.com/mod/pet-armor): partial → easy
- [RayvaxMod:More Ores](https://modrinth.com/mod/rayvaxmodmore_ores): partial → easy
- [Additional Placements Fabric](https://modrinth.com/mod/additional-placements-fabric): partial → hard
- [Atlas Core](https://modrinth.com/mod/atlas-core): partial → easy
- [Agritech: Evolved (ATE)](https://modrinth.com/mod/agritech-evolved): partial → easy
- [Better MC Screenshots](https://modrinth.com/mod/better-mc-screenshots): hard → easy
- [FPS-Sync (FPS Limiter)](https://modrinth.com/mod/fps-sync): partial → easy
- [All The Heads](https://modrinth.com/mod/all-the-heads): hard → partial
- [Stat Tinkerer](https://modrinth.com/mod/stat-tinkerer): partial → easy
- [No Peeking!](https://modrinth.com/mod/nopeeking): easy → partial
- [FIrst Aid New](https://modrinth.com/mod/first-aid-new): hard → easy
- [Cozy's Improved Cats](https://modrinth.com/mod/cozys-improved-cats): partial → hard
- [Vectorientation Reforged](https://modrinth.com/mod/vectorientation-reforged): partial → easy
- [Nemo's Vertical Slabs](https://modrinth.com/mod/nemos-vertical-slabs): partial → easy
- [No More Pop-ups](https://modrinth.com/mod/no-more-popups): partial → easy
- [Cape Command](https://modrinth.com/mod/cape-command): partial → hard
- [Tiny Redstone](https://modrinth.com/mod/tiny-redstone): partial → easy
- [Litematica-Printer-Hana](https://modrinth.com/mod/litematica-printer-hana): hard → partial
- [JsonEM](https://modrinth.com/mod/jsonem): partial → easy
- [Neo Vitae](https://modrinth.com/mod/neovitae): partial → hard
- [XDBar](https://modrinth.com/mod/xdbar): partial → easy
- [The Graveyard (Unofficial Port)](https://modrinth.com/mod/the-graveyard-unofficial-port): partial → hard
- [Nekoma's Fixed](https://modrinth.com/mod/nekomas-fixed): partial → hard
- [Launchpad](https://modrinth.com/mod/launchpad): hard → partial
- [R3CT Daily Quests & Rewards](https://modrinth.com/mod/r3ct-daily-quests-rewards): partial → easy
- [AfkPlus](https://modrinth.com/mod/afkplus): partial → hard
- [AxolotlClient Rendering](https://modrinth.com/mod/axolotlclient-rendering): hard → partial
- [No Worldborder Tint](https://modrinth.com/mod/noworldbordertint): hard → easy
- [Petting - Tame any mob!](https://modrinth.com/mod/petting): partial → easy
- [The Sound Of Walking (A.K.A. Presence Footsteps Lite)](https://modrinth.com/mod/the-sound-of-walking): easy → hard
- [Held item info(Neoforge port)](https://modrinth.com/mod/held-item-info-neoforge): partial → easy
- [Create Fly: Steam 'n' Rails Continued](https://modrinth.com/mod/create-fly-steam-n-rails-continued): partial → hard
- [Simple Blueprints](https://modrinth.com/mod/simple-blueprints): hard → easy
- [Lyrics](https://modrinth.com/mod/lyrics): hard → easy
- [Unfocused](https://modrinth.com/mod/unfocused): partial → hard
- [Many More Banners](https://modrinth.com/mod/many-more-banners): hard → fully portable with Hopper
- [Experience Progress](https://modrinth.com/mod/experience-progress): partial → easy
- [Continuity: NeoForged](https://modrinth.com/mod/continuity-neoforged): partial → easy
- [Lighter End](https://modrinth.com/mod/lighterend): partial → hard
- [Flower Map](https://modrinth.com/mod/flowermap): hard → easy
- [Sophisticated Backpacks easier upgrade](https://modrinth.com/mod/sophisticated-backpacks-easier-upgrade): hard → partial
- [Burger Mod](https://modrinth.com/mod/burger-mod): partial → easy
- [!lag](https://modrinth.com/mod/lag): hard → easy
- [MapSyncer-for-XaeroWorldmap](https://modrinth.com/mod/mapsyncer-for-xaeroworldmap): partial → easy
- [Olafs Relatively Placed Blocks](https://modrinth.com/mod/olafs-relatively-placed-blocks): partial → easy
- [No Spawner](https://modrinth.com/mod/no-spawner): hard → easy
- [Daily Dad](https://modrinth.com/mod/daily-dad): partial → easy
- [NoDynamicFps](https://modrinth.com/mod/nodynamicfps): partial → hard
- [ImageFrame Client](https://modrinth.com/mod/imageframeclient): partial → easy
- [Hide Your Armor](https://modrinth.com/mod/hide-armor-mod): partial → easy
- [Leashable Collars (Unofficial Port)](https://modrinth.com/mod/leashable-collars-unofficial-port): partial → hard
- [DynamicPack](https://modrinth.com/mod/dynamicpack): partial → hard
- [Tooltip Tweaks](https://modrinth.com/mod/tooltiptweaks): partial → easy
- [[ASW] Adaptive Skin Weathering](https://modrinth.com/mod/adaptive-skin-weathering): easy → hard
- [Player Radar](https://modrinth.com/mod/player-radar): partial → easy
- [Verticality](https://modrinth.com/mod/verticality): partial → hard
- [Bear Minimum](https://modrinth.com/mod/bear-minimum): partial → easy
- [Async Hotbars](https://modrinth.com/mod/hotbar-lag-fixer): partial → easy
- [Human Reborn](https://modrinth.com/mod/human-reborn): partial → easy
- [Death Locator](https://modrinth.com/mod/death-locator-bar): hard → fully portable with Hopper
- [AutoHarvest](https://modrinth.com/mod/autoharvest): partial → easy
- [Simple Musket](https://modrinth.com/mod/simple-musket): partial → easy
- [Biology Dictionary](https://modrinth.com/mod/biology-dictionary): partial → hard
- [Beginner's Delight](https://modrinth.com/mod/beginners-delight): partial → easy
- [Millager (Village Defenders)](https://modrinth.com/mod/millager): partial → hard
- [Preventer](https://modrinth.com/mod/preventer): partial → easy
- [Server Unpacker](https://modrinth.com/mod/server-unpacker): partial → hard
- [Gouge](https://modrinth.com/mod/gouge): partial → easy
- [HitParticles](https://modrinth.com/mod/hit_particles): partial → easy
- [Enchant the Rainbow](https://modrinth.com/mod/enchant-the-rainbow): partial → easy
- [CaribouStonks • Hypixel SkyBlock](https://modrinth.com/mod/cariboustonks): hard → partial
- [VisorEssentials](https://modrinth.com/mod/visoressentials): partial → hard
- [Smooth Motion Blur](https://modrinth.com/mod/smooth-motion-blur): hard → partial
- [Dynamic App Icon](https://modrinth.com/mod/dynamic-app-icon): hard → easy
- [Old 2D Items](https://modrinth.com/mod/old-2d-items): partial → easy
- [SecondChat](https://modrinth.com/mod/secondchat): partial → easy
- [Ore Veines+](https://modrinth.com/mod/ore-veines-plus): partial → easy
- [Blueprints](https://modrinth.com/mod/blueprints): hard → easy
- [LoTAS-Light](https://modrinth.com/mod/lotas-light): partial → easy
- [Random Item Speedrun](https://modrinth.com/mod/random-item-speedrun): hard → partial
- [Cozy's Improved Wolves](https://modrinth.com/mod/cozys-improved-wolves): partial → hard
- [Hide Arrows](https://modrinth.com/mod/hide-arrows): partial → easy
- [SplashFox](https://modrinth.com/mod/splashfox): partial → easy
- [Precise-gui-scale](https://modrinth.com/mod/precise-gui-scale): hard → easy
- [Nemo's Mossy Blocks](https://modrinth.com/mod/nemos-mossy-blocks): partial → easy
- [Pochatok](https://modrinth.com/mod/pochatok): hard → easy
- [Create: Nerfad](https://modrinth.com/mod/create-nerfad): hard → fully portable with Hopper
- [SpecSpoof](https://modrinth.com/mod/specspoof): partial → hard
- [Super Apple](https://modrinth.com/mod/super-apple): partial → easy
- [NeoToolTipFix](https://modrinth.com/mod/neotooltipfix): partial → easy
- [MCEF Modern](https://modrinth.com/mod/mcef-modern): hard → partial
- [Chest Stealer](https://modrinth.com/mod/cheststealer): partial → easy
- [Assorted Lib](https://modrinth.com/mod/assorted-lib): partial → hard
- [Level Text Fix](https://modrinth.com/mod/level-text-fix): hard → partial
- [Lifesteal](https://modrinth.com/mod/lifestealmods): partial → easy
- [TradeHacker](https://modrinth.com/mod/tradehacker): partial → easy
- [The Copper Rail](https://modrinth.com/mod/thecopperrail): partial → easy
- [Is It VERITY?](https://modrinth.com/mod/is-it-verity): partial → easy
- [Oreberries Replanted](https://modrinth.com/mod/oreberries-replanted): partial → easy
- [Absolute Order: Custom Chest Auto-Sorter](https://modrinth.com/mod/absolute-order): partial → easy
- [CreativeInv](https://modrinth.com/mod/creative-inv): partial → easy
- [CIT Resewn fork](https://modrinth.com/mod/cit-resewn-fork): partial → easy
- [JEI / REI Trades](https://modrinth.com/mod/jei-trades): partial → easy
- [Mapart Helper](https://modrinth.com/mod/mapart-helper): hard → easy
- [LANLock](https://modrinth.com/mod/lanlock): easy → hard
- [Lost Trinkets Renewed](https://modrinth.com/mod/lost-trinkets-renewed): partial → easy
- [ClarityMod](https://modrinth.com/mod/clarity-mod): partial → easy
- [Movement Plus](https://modrinth.com/mod/movement_plus): partial → easy
- [Yunbei Urban Construction](https://modrinth.com/mod/yunbeiuc): partial → easy
- [Configurable Everything](https://modrinth.com/mod/configurable-everything): hard → partial
- [Item Signs](https://modrinth.com/mod/item-signs): partial → hard
- [Bundled](https://modrinth.com/mod/bundled_): partial → easy
- [AvoMod](https://modrinth.com/mod/avomod): partial → easy
- [Window Size](https://modrinth.com/mod/window-size): partial → easy
- [Better Happy Ghast Movement](https://modrinth.com/mod/bhgm): hard → error
- [Brick Furnace](https://modrinth.com/mod/brick-furnace): partial → easy
- [pv-addon-voice-messages](https://modrinth.com/mod/pv-addon-voice-messages): hard → partial
- [Cobblemon Mike Skills](https://modrinth.com/mod/cobblemon-mike-skills): hard → error
- [Cluttered (Unofficial Fabric Port)](https://modrinth.com/mod/cluttered-unofficial-fabric-port): partial → easy
- [[MTS/IV] Sphase Vehicle Mashup Pack (SVMP)](https://modrinth.com/mod/svmp): hard → partial
- [Hammers by Juix](https://modrinth.com/mod/hammers-by-juix): hard → partial
- [Emerald Equipment](https://modrinth.com/mod/fantazs-emerald-equipment): hard → fully portable with Hopper
- [DaylightChangerStruggle](https://modrinth.com/mod/daylightchangerstruggle): partial → easy
- [Aspects](https://modrinth.com/mod/corrupted-aspects): hard → fully portable with Hopper
- [Dangerous Stone Cutter](https://modrinth.com/mod/dangerousstonecutter): partial → easy
- [Raid Bar](https://modrinth.com/mod/raid-bar): hard → fully portable with Hopper
- [Overly Realistic](https://modrinth.com/mod/wilos-overly-realistic): hard → partial
- [Architecture Craft - TridentMC Version](https://modrinth.com/mod/architecture-craft): partial → hard
- [Inspect Animations](https://modrinth.com/mod/inspect-animations): partial → easy
- [Carbasa: More Vanilla Paintings](https://modrinth.com/mod/carbasa): hard → fully portable with Hopper
- [True Adaptive Music API](https://modrinth.com/mod/trueadaptivemusicapi): hard → error
- [Dynamic Height](https://modrinth.com/mod/dynamic-height): partial → hard
- [DynamicHUD](https://modrinth.com/mod/dynamichud): hard → partial
- [Enhanced Farming](https://modrinth.com/mod/enhanced-farming): partial → easy
- [Tiny Flowers](https://modrinth.com/mod/tiny-flowers): partial → easy
- [Command Aliases](https://modrinth.com/mod/commandaliases): hard → partial
- [Simple Structures: Caves](https://modrinth.com/mod/simple-structures-caves): hard → fully portable with Hopper
- [Wrapped](https://modrinth.com/mod/wrapped): hard → easy
- [Reload Server List](https://modrinth.com/mod/reload-server-list): partial → easy
- [Effortless Crafting](https://modrinth.com/mod/effortless-crafting): hard → easy
- [Show My Maps](https://modrinth.com/mod/show-my-maps): hard → easy
- [MapMipMapMod](https://modrinth.com/mod/mapmipmapmod): hard → partial
- [Fabwork](https://modrinth.com/mod/fabwork): partial → easy
- [Stone Chest](https://modrinth.com/mod/stone-chest): partial → easy
- [HephaesTools](https://modrinth.com/mod/hephaestools): hard → fully portable with Hopper
- [Where Is It (Unofficial Port)](https://modrinth.com/mod/where-is-it-port): hard → partial
- [PVP Hittracking](https://modrinth.com/mod/pvp-hittracking): hard → error
- [Stackable Items MOD](https://modrinth.com/mod/stackable-items-mod): partial → easy
- [DeckedOutOBS](https://modrinth.com/mod/deckedoutobs): partial → easy
- [Enemy Armor Hud](https://modrinth.com/mod/enemy-armor-hud): hard → error
- [Hands-On Furniture](https://modrinth.com/mod/handson-furniture): partial → hard
- [Dungeons Perspective](https://modrinth.com/mod/dungeons-perspective): partial → hard
- [Trusted Clients](https://modrinth.com/mod/trustedclients): partial → easy
- [Two Dimensional: Reloaded](https://modrinth.com/mod/two-dimensional-reloaded): partial → hard
- [Enhanced Quarries](https://modrinth.com/mod/enhancedquarries): hard → error
- [Better Vanilla F3](https://modrinth.com/mod/bettervanillaf3): partial → hard
- [Horizon](https://modrinth.com/mod/horizon-port): hard → easy
- [Random Crafts](https://modrinth.com/mod/random-crafts): partial → easy
- [simpletranslation](https://modrinth.com/mod/simpletranslation): partial → hard
- [Sharpness VI](https://modrinth.com/mod/sharpness6): partial → easy
- [Bombs by Juix](https://modrinth.com/mod/bombs-by-juix): hard → partial
- [Clay Soldiers Remake](https://modrinth.com/mod/clay-soldiers-remake): partial → hard
- [CreatureCorner](https://modrinth.com/mod/creaturecorner): partial → hard
- [Simple Atlas](https://modrinth.com/mod/simple-atlas): partial → easy
- [Chrono Dawn](https://modrinth.com/mod/chrono-dawn): partial → easy
- [Lifesteal Utils](https://modrinth.com/mod/lifestealutils): partial → hard
- [Subtly Dungeons](https://modrinth.com/mod/subtly-dungeons): partial → hard
- [Pets Mod](https://modrinth.com/mod/pets-mod): hard → partial
- [ViewBoard](https://modrinth.com/mod/viewboard): partial → easy
- [Brewin' And Chewin' Fly](https://modrinth.com/mod/brewin-and-chewin-fly): hard → partial
- [[RPF] Resource Packs Fusion](https://modrinth.com/mod/rpf): hard → partial
- [Awesome Sheep Swell](https://modrinth.com/mod/awesome-sheep-swell): partial → easy
- [SmoothMaps](https://modrinth.com/mod/smoothmaps): hard → easy
- [BetterDeco: Vanilla Furniture Mod](https://modrinth.com/mod/better_deco): partial → hard
- [VillagerUnknown's Platform](https://modrinth.com/mod/villagerunknown-platform): partial → easy
- [Persistent Gamemode Switcher](https://modrinth.com/mod/persistentgamemodeswitcher): partial → easy
- [Hot-Reload Resource Packs](https://modrinth.com/mod/hot-reload-resource-packs): hard → error
- [FastChest Update](https://modrinth.com/mod/fastchest-update): partial → easy
- [VerdantVibes Unofficial Port](https://modrinth.com/mod/verdantvibes-unofficial-port): partial → easy
- [Simple Structures: Desert](https://modrinth.com/mod/simple-structures-desert): hard → fully portable with Hopper
- [Spooki's Unique Mobs](https://modrinth.com/mod/unique-mobs): partial → hard
- [SXP](https://modrinth.com/mod/sxp): partial → hard
- [Melee Weapons Extended](https://modrinth.com/mod/melee-weapons-extended): hard → fully portable with Hopper
- [Ambient Creatures](https://modrinth.com/mod/ambient-creatures): partial → easy
- [Stargate: Wellspring, a The Sift Dimension](https://modrinth.com/mod/mc-stargate): partial → hard
- [Loot Explorer](https://modrinth.com/mod/lootexplorer): partial → easy
- [Direbats (Vampire Bats!)](https://modrinth.com/mod/direbats): partial → hard
- [The Magic Doorknob](https://modrinth.com/mod/the-magic-doorknob): partial → easy
- [DonutSMP Streamer Utilitys](https://modrinth.com/mod/donutsmp-streamer-utilitys): hard → partial
- [Big Swords R](https://modrinth.com/mod/big-swords-r): partial → easy
- [Hudder](https://modrinth.com/mod/hudder): hard → partial
- [lowonfire[no fire on screen]](https://modrinth.com/mod/proslowonfire): hard → error
- [Ender Christmas Plus](https://modrinth.com/mod/ender-christmas-plus): hard → easy
- [FSit Continued](https://modrinth.com/mod/fsit-continued): partial → easy
- [Cyberware: Reforged](https://modrinth.com/mod/cyberware-reforged): partial → easy
- [Trident](https://modrinth.com/mod/trident-mcci): partial → hard
- [Beautify: ReFoxed](https://modrinth.com/mod/beautify-refoxed): partial → easy
- [Doped Horses - Faster, Enchantable & Configurable horses](https://modrinth.com/mod/doped-horses): partial → hard
- [Countered's Accurate Hitboxes](https://modrinth.com/mod/countereds-accurate-hitboxes): partial → easy
- [AnkiNBT](https://modrinth.com/mod/ankinbt): easy → hard
- [Shift-Scroll Fix for macOS](https://modrinth.com/mod/shift-scroll-fix): hard → error
- [Harou's Leashed Fences](https://modrinth.com/mod/harous-leashed-fences): partial → hard
- [Elib](https://modrinth.com/mod/elib): partial → easy
- [OneBar](https://modrinth.com/mod/onebar): easy → hard
- [converse](https://modrinth.com/mod/converse): easy → hard
- [ReplayMod Audio Render](https://modrinth.com/mod/replaymod-audio-render): partial → hard
- [Hats Renewed](https://modrinth.com/mod/hats-renewed): partial → easy
- [Planetarium](https://modrinth.com/mod/planetarium): hard → easy
- [Morphling](https://modrinth.com/mod/morphling): partial → easy
- [Humanoid Villagers](https://modrinth.com/mod/humanoid-villagers): hard → fully portable with Hopper
- [TAM Cobblemon Bridge](https://modrinth.com/mod/tam-cobblemon-bridge): hard → error
- [More of Yearn: Enchants & Crafts](https://modrinth.com/mod/myec): hard → fully portable with Hopper
- [Azalea Wood Set](https://modrinth.com/mod/azalea-wood-set): partial → easy
- [Tasty Supplies](https://modrinth.com/mod/tasty-supplies): hard → fully portable with Hopper
- [Faster Copper Golem](https://modrinth.com/mod/faster-copper-golem): partial → easy
- [The Silver Age](https://modrinth.com/mod/the-silver-age): partial → hard
- [Crystals](https://modrinth.com/mod/crystals): partial → easy
- [Better Saved Hotbars Forked](https://modrinth.com/mod/better-saved-hotbars-forked): partial → easy
- [HCsCR](https://modrinth.com/mod/hcscr): partial → easy
- [Inventory Extended](https://modrinth.com/mod/inventory-extended): hard → partial
- [Easy Brewing](https://modrinth.com/mod/easy-brewing): partial → easy
- [Intelium](https://modrinth.com/mod/intelium-mod): partial → hard
- [Flatter Entities](https://modrinth.com/mod/flatter-entities): partial → easy
- [WesterosContinuity](https://modrinth.com/mod/westeroscontinuity): partial → easy
- [ChainVeinFabric](https://modrinth.com/mod/chainveinfabric): hard → partial
- [Damage Numbers](https://modrinth.com/mod/damage-numbers): easy → hard
- [Just A Raft Mod](https://modrinth.com/mod/just-a-raft-mod): easy → hard
- [Builder's Inventory](https://modrinth.com/mod/builders-inventory): partial → hard
- [SeamlessChunks](https://modrinth.com/mod/schunks): partial → easy
- [PVP Arena](https://modrinth.com/mod/pvp-arena): hard → fully portable with Hopper
- [Stringer Things](https://modrinth.com/mod/stringer-things): partial → easy
- [Dense Trees](https://modrinth.com/mod/dense-trees): hard → partial
- [Seed Atlas for Xaero's World Map](https://modrinth.com/mod/seed-atlas): hard → partial
- [Buried Wrecks](https://modrinth.com/mod/buried-wrecks): partial → easy
- [Chest Search](https://modrinth.com/mod/chestsearch): partial → easy
- [Bingo](https://modrinth.com/mod/bingo-mod): partial → hard
- [Fishing Frenzy](https://modrinth.com/mod/fishingfrenzy): partial → easy
- [MineBackup](https://modrinth.com/mod/minebackup): partial → hard
- [Door Jam](https://modrinth.com/mod/door-jam): partial → easy
- [BBL Core](https://modrinth.com/mod/bbl-core): partial → hard
- [Ronco Record Vault](https://modrinth.com/mod/record-vault): partial → easy
- [Mini Music Tweaks](https://modrinth.com/mod/mini-music-tweaks): partial → hard
- [Durability Visibility Options](https://modrinth.com/mod/durability_visibility_options): easy → partial
- [Fake Creative Mode](https://modrinth.com/mod/fake-creative-mode): hard → error
- [CombatRadar](https://modrinth.com/mod/combatradar): partial → easy
- [Drinking Flask](https://modrinth.com/mod/drinking-flask): partial → easy
- [PeterWolf’s Planes](https://modrinth.com/mod/peterwolfs-planes): partial → hard
- [Scannable-Unofficial](https://modrinth.com/mod/scannable-unofficial): hard → easy
- [Resclone](https://modrinth.com/mod/resclone): partial → hard
- [Remapped](https://modrinth.com/mod/remapped): partial → easy
- [Pehkui Rebuilt](https://modrinth.com/mod/pehkui-rebuilt): partial → hard
- [Useful Carts](https://modrinth.com/mod/useful-carts): easy → hard
- [Greedy Meshing Mod](https://modrinth.com/mod/greedy-meshing-mod): partial → hard
- [BotArmy](https://modrinth.com/mod/botarmy): partial → hard
- [EnderDrives](https://modrinth.com/mod/enderdrives): hard → partial
- [Sky TierTagger](https://modrinth.com/mod/sky-tiertagger): hard → error
- [RedFX (Blood Particle)](https://modrinth.com/mod/redfx-blood-particle): partial → easy
- [Skinned Carts](https://modrinth.com/mod/skinned-carts): partial → easy
- [Simple Boats](https://modrinth.com/mod/simple-boats): easy → hard
- [Death Note](https://modrinth.com/mod/death_note): hard → fully portable with Hopper
- [Sound Control](https://modrinth.com/mod/sound_control): easy → hard
- [Lost Worlds LC](https://modrinth.com/mod/lost-worlds-lc): partial → hard
- [ClipboardScreenshot](https://modrinth.com/mod/clipboardscreenshot): hard → easy
- [Item Transform Helper](https://modrinth.com/mod/item-transform-helper): partial → easy
- [Translate_AllinOne(fork)](https://modrinth.com/mod/translate_allinone-fork): partial → hard
- [Musket Mod Reloaded](https://modrinth.com/mod/musket-mod-reloaded): partial → easy
- [Aki Lib](https://modrinth.com/mod/architects-akilib): partial → easy
- [More Spear Enchantments](https://modrinth.com/mod/more-spear-enchantments): partial → easy
- [ClearVision](https://modrinth.com/mod/clearvision): partial → easy
- [AntiDeath-Survival-Assistant](https://modrinth.com/mod/antideath-survival-assistant): partial → hard
- [Variant Barrels](https://modrinth.com/mod/variant-barrels): partial → easy
- [MobEffectsVFX](https://modrinth.com/mod/mobeffectsvfx): easy → hard
- [Transparent Nametags](https://modrinth.com/mod/transparent-nametags): partial → easy
- [Old Walking Animation Reborn](https://modrinth.com/mod/old-walking-animation-reborn): partial → easy
- [Slab Machines](https://modrinth.com/mod/slab-machines): partial → easy
- [Not Enough Bandwidth Fabric](https://modrinth.com/mod/notenoughbandwidthfabric): partial → hard
- [Dark Loading Screen Neoforge](https://modrinth.com/mod/dark-loading-screen-neoforge): partial → easy
- [Tiny Pickup Animation](https://modrinth.com/mod/tiny-pickup-animation): partial → easy
- [Simple Structures: Pale Garden](https://modrinth.com/mod/simple-structure-pale-garden): hard → fully portable with Hopper
- [Language Whitelist](https://modrinth.com/mod/language-whitelist): hard → easy
- [Remote Resource Pack](https://modrinth.com/mod/remote-resource-pack): partial → easy
- [Auroral](https://modrinth.com/mod/auroral): hard → partial
- [CraftEngine Client Mod](https://modrinth.com/mod/craftengine-client-mod): partial → easy
- [Pokeball](https://modrinth.com/mod/pokeball_datapack): hard → fully portable with Hopper
- [TellusCN](https://modrinth.com/mod/telluscn): partial → hard
- [Arcana Novum](https://modrinth.com/mod/arcana-novum): partial → hard
- [Fast Projectiles](https://modrinth.com/mod/fast-projectiles): partial → easy
- [Hendrix's Better Christmas Chests](https://modrinth.com/mod/hendrixs-better-christmas-chests): hard → partial
- [Advanced Locate](https://modrinth.com/mod/advancedlocate): partial → easy
- [BuildCraft Community Edition](https://modrinth.com/mod/buildcraft-community-edition): hard → partial
- [StickyKeys](https://modrinth.com/mod/stickykeys): partial → easy
- [customspeed](https://modrinth.com/mod/customspeed): partial → easy
- [Stackable Trims](https://modrinth.com/mod/stackable-trims): partial → easy
- [Mortar (and Pastels)](https://modrinth.com/mod/mortar): partial → hard
- [The Bible](https://modrinth.com/mod/the-bible): partial → easy
- [AutoMessage [1.21]](https://modrinth.com/mod/automessage): hard → error
- [Wither Turns Skeletons](https://modrinth.com/mod/witherturnsskeletons): partial → easy
- [2D Minecraft](https://modrinth.com/mod/2d-minecraft): partial → hard
- [Head Locator](https://modrinth.com/mod/headlocator): partial → easy
- [Custom Recipe](https://modrinth.com/mod/custom-recipes-mod): partial → easy
- [YetAnotherCarpetAddition](https://modrinth.com/mod/yaca): partial → hard
- [Allomancy](https://modrinth.com/mod/allomancy): hard → partial
- [noresourcepack](https://modrinth.com/mod/noresourcepack): partial → easy
- [Salt's Animal Farm](https://modrinth.com/mod/salts-animal-farm): partial → easy
- [Toast Remover](https://modrinth.com/mod/toast-remover): hard → partial
- [CodeClient](https://modrinth.com/mod/codeclient): partial → hard
- [Chest on a Ghast](https://modrinth.com/mod/chest-on-a-ghast): partial → easy
- [Spring Lotus](https://modrinth.com/mod/springlotus): partial → hard
- [OfflineSkins Reloaded](https://modrinth.com/mod/offlineskins-reloaded): partial → easy
- [Endium Enhanced](https://modrinth.com/mod/endium-enhanced): partial → easy
- [Create Fly: Steam 'n' Rails (Unofficial Port)](https://modrinth.com/mod/create-fly-steam-n-rails-unofficial-port): partial → hard
- [Scattered Shards](https://modrinth.com/mod/scattered-shards): hard → partial
- [Mob Heads Collection](https://modrinth.com/mod/mob-heads-collection): hard → fully portable with Hopper
- [Vein Pickaxe by Juix](https://modrinth.com/mod/vein-pickaxe-by-juix): hard → partial
- [TNT extension](https://modrinth.com/mod/tnt-extension): hard → fully portable with Hopper
- [NarrativeCraft](https://modrinth.com/mod/narrativecraft): partial → hard
- [Balanced Recall](https://modrinth.com/mod/balancedrecall): partial → easy
- [Beam Be Gone](https://modrinth.com/mod/beam-be-gone): hard → easy
- [QuickMäth](https://modrinth.com/mod/quickmath): hard → partial
- [Create Fly: Bits 'n' Bobs](https://modrinth.com/mod/create-fly-bits-n-bobs-unofficial-port): partial → hard
- [Random Loot](https://modrinth.com/mod/randomloot): partial → easy
- [DeathLog-Fork](https://modrinth.com/mod/deathlog-fork): hard → partial
- [ForceCraft](https://modrinth.com/mod/forcecraft): partial → easy
- [Render Distance+](https://modrinth.com/mod/render-distance-plus): hard → partial
- [Villager Tweaks](https://modrinth.com/mod/villager-tweaks-plus): hard → partial
- [Proxy Server Updated](https://modrinth.com/mod/proxy-server-updated): easy → hard
- [Mace Variants](https://modrinth.com/mod/mace-variants): hard → fully portable with Hopper
- [More Nuke TNT](https://modrinth.com/mod/more-nuke-tnt): hard → error
- [ToLaserBlade](https://modrinth.com/mod/tolaserblade): partial → easy
- [FishyAddons](https://modrinth.com/mod/fishyaddons): partial → easy
- [Attributification [Attribute Unification]](https://modrinth.com/mod/attributification): hard → easy
- [Craftable Items MOD](https://modrinth.com/mod/craftable-items-mod): hard → fully portable with Hopper
- [WraithArmy](https://modrinth.com/mod/wraitharmy): easy → hard
- [Defensive Measures Mod](https://modrinth.com/mod/defensive-measures): partial → easy
- [Create Fly: Power Grid (Unofficial Port)](https://modrinth.com/mod/create-fly-power-grid-unofficial-port): partial → hard
- [World Stripper](https://modrinth.com/mod/world-stripper): partial → hard
- [Space Cube](https://modrinth.com/mod/spacecube): hard → error
- [Sniffers Sniffs Delights! (SSD) (A Farmer's Delight Add-on)](https://modrinth.com/mod/sniffers-sniffs-delights): hard → partial
- [Show My World](https://modrinth.com/mod/show-my-world): hard → partial
- [Music Player](https://modrinth.com/mod/custom-music-player): hard → partial
- [Modern Minecarts](https://modrinth.com/mod/modern-minecarts): partial → easy
- [QuickBinds](https://modrinth.com/mod/quickbinds): partial → error
- [m4lib](https://modrinth.com/mod/m4lib): partial → easy
- [peterwolf's Splinecart](https://modrinth.com/mod/pw_splinecart): easy → hard
- [SimpleMainMenu Lib](https://modrinth.com/mod/smm-lib): partial → easy
- [More Affordable Than Ever - Never Too Expensive](https://modrinth.com/mod/more-affordable-than-ever): partial → easy
- [Floralis](https://modrinth.com/mod/floralis): partial → easy
- [Worldgen Devtools](https://modrinth.com/mod/worldgen-devtools): partial → hard
- [Amethyst Equipment](https://modrinth.com/mod/fantazs-amethyst-equipment): hard → fully portable with Hopper
- [GUI Scale Keys](https://modrinth.com/mod/guiscalekeys): partial → easy
- [safeserver](https://modrinth.com/mod/safeserver): partial → easy
- [Fractal](https://modrinth.com/mod/fractal-lib): partial → easy
- [Mob Flow Utilities](https://modrinth.com/mod/mob-flow-utilities): easy → partial
- [Blockify](https://modrinth.com/mod/blockify): partial → easy
- [Vanilla Gun Mod](https://modrinth.com/mod/vanilla-guns-mod): partial → easy
- [Simple Pocket Machines](https://modrinth.com/mod/pocketmachines): partial → easy
- [Vanilla Paxels](https://modrinth.com/mod/vanilla-paxels): hard → fully portable with Hopper
- [Grab Villager](https://modrinth.com/mod/grabvillager): easy → hard
- [Tree Axes By Juix](https://modrinth.com/mod/tree-axes-by-juix): hard → partial
- [Useful Ores](https://modrinth.com/mod/useful-ores): partial → easy
- [Physics Swapping](https://modrinth.com/mod/physics-swapping): hard → easy
- [Camo Creepers](https://modrinth.com/mod/camo-creepers): partial → easy
- [Optis](https://modrinth.com/mod/optis): partial → easy
- [FancyLoot](https://modrinth.com/mod/fancyloot): hard → error
- [Curiosities!](https://modrinth.com/mod/pbcuriosities): partial → hard
- [MapStitch](https://modrinth.com/mod/mapstitch): hard → partial
- [Chroma Key - Green Screen](https://modrinth.com/mod/chromakey-green-screen): hard → fully portable with Hopper
- [Warden Slayer Enchantment](https://modrinth.com/mod/wardenslayerenchantment): hard → fully portable with Hopper
- [Villager Reroll](https://modrinth.com/mod/villager-reroll): partial → easy
- [Only Zombies Spawn](https://modrinth.com/mod/only-zombies-spawn): partial → easy
- [fweigel-util-lib](https://modrinth.com/mod/fweigel-util-lib): easy → hard
- [Between Tools](https://modrinth.com/mod/between-tools): hard → error
- [Halfbright](https://modrinth.com/mod/halfbright): hard → partial
- [PulseNet](https://modrinth.com/mod/pulsenet): partial → hard
- [StorageBox for Fabric](https://modrinth.com/mod/storagebox-fabric): easy → partial
- [ProxLib](https://modrinth.com/mod/proxlib): partial → easy
- [World Install Button](https://modrinth.com/mod/worldinstaller): partial → easy
- [VillagerXP](https://modrinth.com/mod/villagerxp): partial → easy
- [Lazyboy's No Fire Spread](https://modrinth.com/mod/lazyboys-no-fire-spread): hard → fully portable with Hopper
- [GamemodeOverhaul](https://modrinth.com/mod/gamemodeoverhaul): partial → easy
- [Gunpowder Crafting](https://modrinth.com/mod/gunpowder-crafting): hard → fully portable with Hopper
- [Mar Mar's Enhanced Ore Variety](https://modrinth.com/mod/mar-mars-enhanced-ore-variety): partial → easy
- [Ambient Camera](https://modrinth.com/mod/ambient-camera): hard → easy
- [Breed Parrots With Seeds](https://modrinth.com/mod/breed-parrots-with-seeds): partial → easy
- [Villager Coin](https://modrinth.com/mod/villagercoin): partial → hard
- [Circular Rendering](https://modrinth.com/mod/circular-rendering): partial → easy
- [Couplings Revamped](https://modrinth.com/mod/couplings-revamped): partial → easy
- [Animal Info](https://modrinth.com/mod/animal-info): partial → easy
- [Client Carts](https://modrinth.com/mod/clientcarts): partial → easy
- [Grafted Creaking](https://modrinth.com/mod/grafted-creaking): hard → partial
- [Threateningly Mobs Continued](https://modrinth.com/mod/threateningly-mobs-continued): partial → easy
- [Minecraft: Ragebait Edition (AMTJMTGMA)](https://modrinth.com/mod/amtjmtgma): partial → hard
- [I Editor](https://modrinth.com/mod/i-editor): hard → fully portable with Hopper
- [BetterEndCities](https://modrinth.com/mod/betterendcities): hard → fully portable with Hopper
- [Chunk Editor - MCA-Selector](https://modrinth.com/mod/mca-selector): partial → hard
- [MCPFabric](https://modrinth.com/mod/mcpfabric): hard → easy
- [Health Indicators Fairplay](https://modrinth.com/mod/health-indicators-fairplay): partial → easy
- [Chunk Animator Plus](https://modrinth.com/mod/chunk-animator-plus): partial → easy
- [CraftCoreLIB](https://modrinth.com/mod/craftcorelib): partial → easy
- [KeepThatInventoryOpen](https://modrinth.com/mod/keepthatinventoryopen): partial → easy
- [Multi Line Action Bar](https://modrinth.com/mod/multi-line-action-bar): partial → easy
- [Pickup HUD](https://modrinth.com/mod/pickup-hud): hard → easy
- [SleepCycle](https://modrinth.com/mod/sleepcycle): partial → easy
- [Hendrix's Better Spring to Life](https://modrinth.com/mod/hendrixs-better-spring-to-life): partial → easy
- [Ancient Artifacts](https://modrinth.com/mod/ancient_artifacts): partial → hard
- [ServerPingFixer](https://modrinth.com/mod/pingfixer): hard → partial
- [Snowy Weaponry](https://modrinth.com/mod/snowy-weaponry): partial → easy
- [Mob Heads: Powers](https://modrinth.com/mod/mob-heads-powers): hard → fully portable with Hopper
- [WebGUI](https://modrinth.com/mod/webgui): hard → partial
- [View Model Customizer (Animations)](https://modrinth.com/mod/viewmodel-customizer): hard → easy
- [Lazyboy's No Global Sounds](https://modrinth.com/mod/lazyboys-no-global-sounds): hard → fully portable with Hopper
- [SulfurCubes+](https://modrinth.com/mod/sulfurcubesplus): partial → easy
- [Visible Entities](https://modrinth.com/mod/visible-entities): partial → easy
- [More Redstone Torches](https://modrinth.com/mod/redstone-torch-update): hard → fully portable with Hopper
- [Water In Nether](https://modrinth.com/mod/water-in-nether): hard → easy
- [Flight Speed Changer](https://modrinth.com/mod/flight-speed-changer): hard → error
- [Datapack Downloader (fork)](https://modrinth.com/mod/datapack-downloader-fork): partial → easy
- [Survival Instinct Skills](https://modrinth.com/mod/survival-instinct-skills): hard → partial
- [One in the Chamber [MTS/IV] Quick and Powerful Guns!](https://modrinth.com/mod/one-in-the-chamber): hard → partial
- [Instrumental Mobs](https://modrinth.com/mod/instrumental-mobs): partial → easy
- [WHAT (Spyglass meme)](https://modrinth.com/mod/what-spyglass-mod): partial → easy
- [Not Enough Pages](https://modrinth.com/mod/not-enough-pages): hard → partial
- [Pride Craft](https://modrinth.com/mod/pride-craft): partial → easy
- [OptiPlus-Crystal](https://modrinth.com/mod/optipluscrystal): hard → error
- [XaeroNav](https://modrinth.com/mod/xaeronav): hard → partial
- [-FakePlayer-](https://modrinth.com/mod/fakeplayer-jfyx2025): partial → hard
- [[FOER] FishOnMC Extras R](https://modrinth.com/mod/fishonmc-extras-r): partial → hard
- [Colorful Lighting](https://modrinth.com/mod/colorful-lighting): partial → hard
- [Frank](https://modrinth.com/mod/frank): partial → easy
- [Textualizer](https://modrinth.com/mod/textualizer): hard → partial
- [Better Trialchamber Loot](https://modrinth.com/mod/better-trialchamber-loot): hard → fully portable with Hopper
- [Fox Friend Remastered](https://modrinth.com/mod/fox-friend-remastered): partial → easy
- [1.20 New Panorama](https://modrinth.com/mod/1.20-new-panorama): hard → fully portable with Hopper
- [MacOS Input Fixes (Neoforged)](https://modrinth.com/mod/mac-input-fixes-neoforged): partial → easy
- [Hendrix's Better Pale Garden](https://modrinth.com/mod/hendrixs-better-pale-garden): partial → easy
- [Locator Border](https://modrinth.com/mod/locator-border): partial → easy
- [HighTide's Hypixel SkyBlock Commands](https://modrinth.com/mod/htsbcommands): partial → easy
- [Create Style Scaffolding](https://modrinth.com/mod/create-style-scaffolding): partial → easy
- [Wallet](https://modrinth.com/mod/wallet): partial → easy
- [VerseCraft](https://modrinth.com/mod/versecraft): partial → hard
- [Chest Boat Patch](https://modrinth.com/mod/chest-boat-patch): partial → easy
- [EarthMC Map Addon](https://modrinth.com/mod/emcmap-addon): hard → partial
- [Ok Zoomer Addon: Spyglass Trinket Slot](https://modrinth.com/mod/spyglass-trinket-slot): hard → partial
- [Ancestral Archetypes](https://modrinth.com/mod/ancestral-archetypes): partial → hard
- [Fog Toggle](https://modrinth.com/mod/nether-fog-removed): partial → easy
- [Stamina!](https://modrinth.com/mod/stamina): hard → fully portable with Hopper
- [Melodix Music Player](https://modrinth.com/mod/imac2007-music-player): partial → hard
- [ServerLens](https://modrinth.com/mod/serverlens): partial → hard
- [Simple Structures: Mushroom Fields](https://modrinth.com/mod/simplestructure-mushroom-fields): hard → fully portable with Hopper
- [DonutPlus](https://modrinth.com/mod/donutplus): hard → error
- [Block Counter](https://modrinth.com/mod/block-counter): hard → partial
- [McPvP.com Tier Tagger](https://modrinth.com/mod/mcpvp.com-tier-tagger): hard → error
- [Simple Gunpowder](https://modrinth.com/mod/simple-gunpowder): partial → easy
- [Real Filing Reborn](https://modrinth.com/mod/real-filing-reborn-cabinet-based-item-storage): partial → easy
- [Ectoluminescence](https://modrinth.com/mod/ectoluminescence): partial → easy
- [Ancient Debris Tweak(NEED JSON THINGS)](https://modrinth.com/mod/ancient-debris-tweak): hard → partial
- [Lucky Break](https://modrinth.com/mod/lucky-break): partial → easy
- [SitLog](https://modrinth.com/mod/sitlog): partial → easy
- [Assorted Decor](https://modrinth.com/mod/assorted-decor): partial → hard
- [Chunky McChunkFace](https://modrinth.com/mod/chunky-mcchunkface): partial → easy
- [tweak mouse sensitivity](https://modrinth.com/mod/tweak-mouse-sensitivity): partial → easy
- [Auto Sprint Plus](https://modrinth.com/mod/auto-sprint-plus): partial → easy
- [Notica](https://modrinth.com/mod/notica): partial → hard
- [Advanced Fishing](https://modrinth.com/mod/advanced-fishing): partial → easy
- [Dimension Follow](https://modrinth.com/mod/dimension-follow): partial → easy
- [Voluminous Energy](https://modrinth.com/mod/voluminous_energy): partial → easy
- [Chalk: Chars](https://modrinth.com/mod/chalk-chars): hard → partial
- [Small Stairs Updated](https://modrinth.com/mod/small-stairs119): hard → error
- [Dark Sky](https://modrinth.com/mod/dark-sky): easy → partial
- [MenuKit](https://modrinth.com/mod/menukit): hard → easy
- [Metallics](https://modrinth.com/mod/metallics): partial → easy
- [Enhanced Overlay](https://modrinth.com/mod/enhanced-overlay): partial → easy
- [Ticks](https://modrinth.com/mod/ticks): partial → easy
- [Catppuccin Theme Addon](https://modrinth.com/mod/catppuccin-theme-addon): hard → partial
- [One in 2000 Skeleton](https://modrinth.com/mod/skeleton-running): hard → easy
- [ibarn's quartet origins addon](https://modrinth.com/mod/ibarns-quartet-origins-addon): partial → easy
- [SeedMapper-CevAPI](https://modrinth.com/mod/seedmapper-cevapi): hard → partial
- [Aspects: Reclaimed](https://modrinth.com/mod/corrupted-aspects-reclaimed): hard → partial
- [ReMonitor](https://modrinth.com/mod/remonitor): partial → easy
- [Roses](https://modrinth.com/mod/roses-fabric): partial → easy
- [Combat Hitboxes: Players Only](https://modrinth.com/mod/combat-hitboxes-players-only): easy → partial
- [Affogato Core](https://modrinth.com/mod/affogato-core): partial → hard
- [cat ears & meows](https://modrinth.com/mod/cat-ears-n-meows): partial → easy
- [Animated Logo](https://modrinth.com/mod/animated-logo): hard → error
- [Locator Bar Removed](https://modrinth.com/mod/locator-bar-removed): hard → fully portable with Hopper
- [Useless Upgrade Template](https://modrinth.com/mod/uselessupgradetemplate): hard → fully portable with Hopper
- [Sneaky Capes](https://modrinth.com/mod/sneaky_capes): partial → easy
- [habitable end mod](https://modrinth.com/mod/habitable-end-mod): partial → hard
- [The Nether Reactor](https://modrinth.com/mod/nether-reactor): hard → fully portable with Hopper
- [Milk Lib](https://modrinth.com/mod/milk-lib): partial → easy
- [TheZenithSword](https://modrinth.com/mod/thezenithsword): partial → hard
- [ClientCommands](https://modrinth.com/mod/clientcommands): partial → easy
- [Shulkers In Bundles](https://modrinth.com/mod/shulkers-in-bundles): partial → easy
- [CISTierTagger](https://modrinth.com/mod/cistiertagger): partial → easy
- [The Lead Age](https://modrinth.com/mod/the-lead-age): partial → hard
- [Enchantment Calculator](https://modrinth.com/mod/enchantment-calculator): partial → easy
- [Bygone Fortress Plus](https://modrinth.com/mod/bygone-fortress): partial → easy
- [TrulyRandom](https://modrinth.com/mod/trulyrandom): partial → hard
- [Attack Cooldown Sync](https://modrinth.com/mod/attack-cooldown-sync): partial → easy
- [Smart NPC [Fabric & Forge & NeoForge]](https://modrinth.com/mod/smart-npc): partial → hard
- [HerosGotMotion](https://modrinth.com/mod/herosgotmotion): easy → hard
- [Cheats+](https://modrinth.com/mod/cheats-plus): hard → error
- [Unionized Villagers](https://modrinth.com/mod/unionized-villagers): partial → easy
- [Yori3o's Relics 'n Jewelry](https://modrinth.com/mod/yori3os-relics): partial → hard
- [CubesideMod](https://modrinth.com/mod/cubesidemod): partial → hard
- [F34](https://modrinth.com/mod/f34): hard → easy
- [ReFabrishot](https://modrinth.com/mod/refabrishot): hard → partial
- [Modern Morph](https://modrinth.com/mod/modern-morph): partial → hard
- [The End Update](https://modrinth.com/mod/ritro-the-end-update): partial → hard
- [TorchOK](https://modrinth.com/mod/torchok): partial → easy
- [Power Screenshot](https://modrinth.com/mod/panoramic-screenshot): hard → easy
- [Straw Bed Backport](https://modrinth.com/mod/straw-bed-backport): partial → easy
- [Leashable Collars (Unofficial Port)](https://modrinth.com/mod/leashable-collars-unofficial-port-filmorae): partial → hard
- [Void dimension](https://modrinth.com/mod/void-dimension-fabric): partial → easy
- [O.F.Device (Ore Farming Device)](https://modrinth.com/mod/o-f-device): partial → easy
- [Archive World Downloader](https://modrinth.com/mod/wdl): partial → hard
- [Config Search](https://modrinth.com/mod/config-search): partial → easy
- [Deep Dark Dimension](https://modrinth.com/mod/deep-dark-dimensions): hard → partial
- [Better Item Frames](https://modrinth.com/mod/better-invisible-item-frames): hard → easy
- [CatoAPI](https://modrinth.com/mod/catoapi): hard → easy
- [Doppler](https://modrinth.com/mod/doppler): partial → hard
- [NightVisionAlways](https://modrinth.com/mod/nightvisionalways): hard → error
- [Deselect](https://modrinth.com/mod/deselect): partial → easy
- [Expandability](https://modrinth.com/mod/expandability): partial → easy
- [Wool Pressure Plates](https://modrinth.com/mod/wool-pressure-plates): partial → easy
- [Tired](https://modrinth.com/mod/tired): partial → easy
- [Chat Copy](https://modrinth.com/mod/better-chat-copy): partial → easy
- [Map Direction](https://modrinth.com/mod/map-direction): hard → easy
- [Better HUD widgets](https://modrinth.com/mod/hud-better-widgets): hard → easy
- [Fable-Mod](https://modrinth.com/mod/fable-mod): partial → easy
- [more gunpowder (creeper)](https://modrinth.com/mod/more-gunpowder-creeper): hard → fully portable with Hopper
- [Items Stack](https://modrinth.com/mod/items-stack): partial → hard
- [Nametag Ping](https://modrinth.com/mod/nametag-ping): partial → easy
- [Better Harnesses](https://modrinth.com/mod/better-harnesses): hard → fully portable with Hopper
- [Health Indicators Port](https://modrinth.com/mod/health-indicators-port): partial → easy
- [Advanced Fake Player](https://modrinth.com/mod/advanced-fake-player): partial → hard
- [TrimEffects](https://modrinth.com/mod/trimeffects): hard → fully portable with Hopper
- [No redstone lag](https://modrinth.com/mod/no-redstone-lag): partial → easy
- [Simple Structures: Nostalgia](https://modrinth.com/mod/simple-structure-nostalgia): hard → fully portable with Hopper
- [Language Translator](https://modrinth.com/mod/language-translator): partial → easy
- [Enchanting-Plus+](https://modrinth.com/mod/enchanting-plus-plus): partial → easy
- [Carpet Shadow Legacy](https://modrinth.com/mod/carpet-shadow-legacy): partial → hard
- [No Surface Lava](https://modrinth.com/mod/nosurfacelava): hard → fully portable with Hopper
- [WorldTools-update](https://modrinth.com/mod/worldtools-update): partial → hard
- [Enhanced Darkness](https://modrinth.com/mod/enhanced-darkness): hard → easy
- [Panorandom](https://modrinth.com/mod/panorandom): partial → easy
- [Carpet SDK Additon](https://modrinth.com/mod/carpet-sdk-additon): partial → hard
- [Anvil Crushing Recipes](https://modrinth.com/mod/anvil-crushing-recipes): partial → easy
- [ItemPickupNotifier](https://modrinth.com/mod/itempickupnotifier): hard → error
- [World Downloader²](https://modrinth.com/mod/worlddownloader): partial → hard
- [StackUpper](https://modrinth.com/mod/stackupper): partial → hard
- [Antideath-Carpet-addition](https://modrinth.com/mod/antideath-carpet-addition): hard → partial
- [Latitude](https://modrinth.com/mod/latitude): partial → hard
- [Origins Legacy: NeoForged](https://modrinth.com/mod/origins-legacy-neoforged): hard → partial
- [Rubiks Cube](https://modrinth.com/mod/rubiks-cube): hard → fully portable with Hopper
- [Eido-Flora ( trees and plants )](https://modrinth.com/mod/4vegetation): partial → easy
- [Obtainable End](https://modrinth.com/mod/obtainable-end): partial → easy
- [Bomb Disposal Expert](https://modrinth.com/mod/bde): partial → easy
- [ViveMonkeCraft](https://modrinth.com/mod/vivemonkecraft): easy → hard
- [Do Another Barrel Roll](https://modrinth.com/mod/do-another-barrel-roll): partial → hard
- [Item Framen't](https://modrinth.com/mod/item-frament): hard → partial
- [Remove Reloading Bar](https://modrinth.com/mod/rrlb): hard → easy
- [Sweet Potato Reborn](https://modrinth.com/mod/spmreborn): partial → easy
- [Cleaner Tooltips](https://modrinth.com/mod/cleaner-tooltips): partial → easy
- [CHUD - Hypixel Skyblock](https://modrinth.com/mod/chud): hard → partial
- [Fcitx5 Enhancer](https://modrinth.com/mod/fcitx5-enhancer): partial → easy
- [Auto-Hide Hotbar](https://modrinth.com/mod/autohidehotbar): partial → easy
- [FPV Freecam](https://modrinth.com/mod/fpv-freecam): easy → hard
- [No Chat Delay](https://modrinth.com/mod/no-chat-delay): partial → easy
- [Graceful Packets](https://modrinth.com/mod/graceful-packets): easy → hard
- [Sit and Lay](https://modrinth.com/mod/sit-and-lay): easy → hard
- [Enchantment Freedom](https://modrinth.com/mod/enchantment-freedom): hard → fully portable with Hopper
- [Auto Torch](https://modrinth.com/mod/auto-torch-skr): partial → easy
- [Colored Lightning](https://modrinth.com/mod/colored-lightning): hard → partial
- [Crash Guard: Client Recovery](https://modrinth.com/mod/crash-guard-client-recovery): easy → partial
- [LocalizedWeather](https://modrinth.com/mod/localizedweather): partial → easy
- [Double Jump Boost](https://modrinth.com/mod/double-jump-boost): partial → easy
- [Laseredstone](https://modrinth.com/mod/laseredstone): partial → easy
- [Yori3o's Grappling Hooks & Enderite CJ Edition](https://modrinth.com/mod/yori3os-grappling-hooks-enderite-addon): hard → partial
- [Extrabiomes](https://modrinth.com/mod/extrabiome): partial → hard
- [World Playtime](https://modrinth.com/mod/world-playtime): partial → easy
- [Anti Chunkbans](https://modrinth.com/mod/anti-chunkbans): partial → hard
- [Magical Foods Pack](https://modrinth.com/mod/magicalfoods): hard → fully portable with Hopper
- [Uncraftable No More](https://modrinth.com/mod/uncraftable-no-more): hard → fully portable with Hopper
- [Knots & Rings](https://modrinth.com/mod/knots-and-rings): partial → easy
- [Aspects: Filcher's Limbo](https://modrinth.com/mod/corrupted-aspects-filchers-limbo): hard → partial
- [Allay Follow Always](https://modrinth.com/mod/allay-follow-always): partial → easy
- [WynnStacks](https://modrinth.com/mod/wynnstacks): hard → error
- [LimaCore](https://modrinth.com/mod/limacore): hard → easy
- [Assorted Discoveries](https://modrinth.com/mod/assorted-discoveries): partial → easy
- [Structure Voidable](https://modrinth.com/mod/structurevoidable): partial → easy
- [Extended Beacon Range](https://modrinth.com/mod/extended-beacon-range): partial → easy
- [Furnaces Galore](https://modrinth.com/mod/furnaces-galore): partial → easy
- [FastPipes](https://modrinth.com/mod/fast-pipes): partial → easy
- [Nosey](https://modrinth.com/mod/nosey): partial → easy
- [No Scaffolding Down](https://modrinth.com/mod/no-scaffolding-down): partial → easy
- [Ordinary Crook](https://modrinth.com/mod/ordinary-crook): hard → error
- [Runeforged](https://modrinth.com/mod/runeforged): partial → easy
- [Slime Buckets](https://modrinth.com/mod/slime-buckets): partial → easy
- [AcroWield - Dual Wield, Sneak Shield, Parry, Dodge & More](https://modrinth.com/mod/acrowield): partial → easy
- [SmoothMenu Reloaded](https://modrinth.com/mod/smoothmenu): hard → partial
- [viafabricplus-bedrock](https://modrinth.com/mod/viafabricplus-bedrock): partial → hard
- [Teleporters By Juix](https://modrinth.com/mod/teleporters-by-juix): hard → partial
- [Prygin's Weapons](https://modrinth.com/mod/prygins-weapons): hard → partial
- [Phonon](https://modrinth.com/mod/phonon): easy → hard
- [AutoTame](https://modrinth.com/mod/autotame): partial → easy
- [Did I Get Robbed?](https://modrinth.com/mod/didigetrobbed): easy → hard
- [Chowder Express](https://modrinth.com/mod/chowder-express): partial → hard
- [Simple Trash Slot](https://modrinth.com/mod/simple-trash-slot): partial → easy
- [Colorful Skies](https://modrinth.com/mod/colorful-skies): hard → easy
- [More Cloud Layers](https://modrinth.com/mod/more-cloud-layers): partial → hard
- [Lead Break Alert](https://modrinth.com/mod/lead-break-alert): partial → easy
- [Twitch Chat Bridge](https://modrinth.com/mod/twitch-chat-bridge): partial → hard
- [ClickThroug](https://modrinth.com/mod/clickthroug): hard → error
- [Monsters in the Closet Reborn](https://modrinth.com/mod/monsters-in-the-closet-reborn): partial → easy
- [Instant TNT](https://modrinth.com/mod/instant-tnt): hard → fully portable with Hopper
- [Fontrast [Text Customization]](https://modrinth.com/mod/fontrast): partial → hard
- [Auto Disconnect](https://modrinth.com/mod/auto-disconnect): partial → easy
- [Superflat Plus](https://modrinth.com/mod/superflat-plus-a5ho9999): partial → hard
- [Who Stopped The Music](https://modrinth.com/mod/whostoppedthemusic): partial → hard
- [Zombie Outbreak](https://modrinth.com/mod/zombie-outbreak): partial → easy
- [Half-Life Menu](https://modrinth.com/mod/halflifemenu): partial → easy
- [Game Rules](https://modrinth.com/mod/game-rules): partial → easy
- [Maglev](https://modrinth.com/mod/maglev): partial → easy
- [Vanilla Expanded: Gadgets](https://modrinth.com/mod/vanilla-expanded-gadgets): hard → fully portable with Hopper
- [Madoku Craft: Core](https://modrinth.com/mod/madoku-craft-core): partial → easy
- [Item Finder](https://modrinth.com/mod/item_finder): partial → hard
- [Diorama Maps](https://modrinth.com/mod/diorama-maps): partial → easy
- [Beds Don't Explode](https://modrinth.com/mod/beds-dont-explode): partial → easy
- [UCUtils](https://modrinth.com/mod/ucutils): hard → partial
- [Gedrite Mod](https://modrinth.com/mod/gedrite-mod): partial → easy
- [Ender Cane](https://modrinth.com/mod/ender-cane): hard → error
- [Kaffee's Dual Ride (Updated)](https://modrinth.com/mod/kaffees_dual_ride_-updated): partial → easy
- [cheattoggle](https://modrinth.com/mod/cheattoggle): partial → easy
- [beyondheights](https://modrinth.com/mod/beyondheights): partial → easy
- [Toggleable Pie Chart](https://modrinth.com/mod/toggleablepiechart): partial → hard
- [Quacky's Better Keybinds](https://modrinth.com/mod/quackys-better-keybinds): hard → error
- [reconfigure](https://modrinth.com/mod/reconfigure): partial → easy
- [CamHeads](https://modrinth.com/mod/camera-head): hard → partial
- [Minecraft 26.x -> 1.2x](https://modrinth.com/mod/minecraft-26.1-1.22): hard → partial
- [Zombification](https://modrinth.com/mod/zombification): partial → easy
- [Item Blocker](https://modrinth.com/mod/item-blocker): partial → hard
- [ControlifyEnhanced](https://modrinth.com/mod/controlifyenhanced): hard → error
- [Cyanstone](https://modrinth.com/mod/cyanstone): partial → easy
- [Anvil on a Stick](https://modrinth.com/mod/anvil-on-a-stick-dp): hard → fully portable with Hopper
- [Adrift](https://modrinth.com/mod/adrift-sb): hard → partial
- [WEGui](https://modrinth.com/mod/wegui): hard → partial
- [DeepNull Reforged (DankNull) [NeoForge/Fabric]](https://modrinth.com/mod/deepnull-reforged): hard → partial
- [Old Name Tags](https://modrinth.com/mod/old-name-tags): partial → easy
- [ArmorVisibility](https://modrinth.com/mod/armorvisibility): partial → easy
- [Crosshair Addons But Centered](https://modrinth.com/mod/crosshair-addons-but-centered): hard → partial
- [Emote](https://modrinth.com/mod/emote): partial → hard
- [Let Me Click And Send for Server](https://modrinth.com/mod/let-me-click-and-send-for-server): partial → easy
- [Banner Capes](https://modrinth.com/mod/banner-capes-reforged): partial → easy
- [TNT Slimes](https://modrinth.com/mod/tnt-slimes): partial → easy
- [Everything Japanese](https://modrinth.com/mod/everything-japanese): partial → hard
- [Villager Ordinance](https://modrinth.com/mod/villager-ordinance): partial → hard
- [AutoMeow](https://modrinth.com/mod/automeow): hard → partial
- [Vibranium](https://modrinth.com/mod/vibranium): partial → easy
- [Jesus' Totem](https://modrinth.com/mod/godly-totem): partial → easy
- [Realistic Mechanics - Vanilla+ Physics](https://modrinth.com/mod/realistic-mechanics-vanilla-plus-physics): partial → easy
- [DAG Mod](https://modrinth.com/mod/dag-mod): partial → easy
- [Show map Id](https://modrinth.com/mod/show-map-id): partial → easy
- [Message Display Time](https://modrinth.com/mod/message-display-time): partial → easy
- [Tread Lightly](https://modrinth.com/mod/tread-lightly-aspctt): easy → hard
- [Battle Music](https://modrinth.com/mod/battle-music): partial → hard
- [Forged Lead](https://modrinth.com/mod/forged-lead): partial → hard
- [Villager Trading Predictor](https://modrinth.com/mod/villager-trading-predictor): partial → hard
- [Phantoms in the End](https://modrinth.com/mod/phantoms-in-the-end): partial → easy
- [Iron Signs](https://modrinth.com/mod/ironsigns): partial → easy
- [Steam 'n' Rails Fly](https://modrinth.com/mod/steam-n-rails-fly): partial → hard
- [Xerca's Building Blocks](https://modrinth.com/mod/xerca-blocks): partial → easy
- [Easy Log Stripper](https://modrinth.com/mod/easy-log-stripper): partial → easy
- [APEx - A Proper Equipment expansion](https://modrinth.com/mod/apex-a-proper-equipment-expansion): partial → easy
- [Inventory Size Attributes](https://modrinth.com/mod/inventory-size-attributes): hard → partial
- [So Let's Set The Ore On Fire](https://modrinth.com/mod/so-lets-set-the-ore-on-fire): partial → easy
- [Kxffies TP](https://modrinth.com/mod/kxffies-tp): hard → error
- [Refined Flow Analytics](https://modrinth.com/mod/refined-flow-analytics): hard → partial
- [Legacy Itemmodels](https://modrinth.com/mod/legacyitemmodels): partial → easy
- [Simple Gravel Ores](https://modrinth.com/mod/simple-gravel-ores): hard → partial
- [Assorted World](https://modrinth.com/mod/assorted-world): partial → hard
- [Accelerating happy ghasts](https://modrinth.com/mod/accelerating-happy-ghasts): hard → easy
- [Meticulous](https://modrinth.com/mod/meticulous): partial → easy
- [Ryan'sRenderingLib](https://modrinth.com/mod/ryansrenderingkit): hard → easy
- [Fireballs by Juix](https://modrinth.com/mod/fireballs-by-juix): hard → partial
- [CTMLib](https://modrinth.com/mod/ctmlib): partial → easy
- [Endless Stacks](https://modrinth.com/mod/endless-stacks): partial → hard
- [unlimitedVault](https://modrinth.com/mod/unlimitedvault): hard → partial
- [Better menu buttons](https://modrinth.com/mod/better-menu-buttons): partial → easy
- [OmniIsle](https://modrinth.com/mod/omniisle): partial → easy
- [Handy Trader](https://modrinth.com/mod/handy-trader): partial → easy
- [Throwable Toasts](https://modrinth.com/mod/throwable-toasts-fork): partial → easy
- [Invasion-Mod (Fork)](https://modrinth.com/mod/invasion-mod-unofficial): partial → hard
- [Lumina](https://modrinth.com/mod/lumina-fullbright): partial → easy
- [Better Spawner](https://modrinth.com/mod/better-spawner): hard → error
- [IrisRenderFix](https://modrinth.com/mod/irisrenderfix): hard → partial
- [The Wax gourd](https://modrinth.com/mod/the-wax-gourd): partial → easy
- [The Little Guys](https://modrinth.com/mod/the-little-guys): easy → hard
- [AlwaysOpenWater](https://modrinth.com/mod/alwaysopenwater): hard → partial
- [Atomics Client](https://modrinth.com/mod/atomics-client): partial → easy
- [Hardcore Revive+](https://modrinth.com/mod/hardcore-revive-plus-continued): hard → fully portable with Hopper
- [Trade Reset](https://modrinth.com/mod/tradereset-by-holmityd): partial → easy
- [Storage Tracker](https://modrinth.com/mod/storage-tracker): partial → hard
- [Duck Mod](https://modrinth.com/mod/mcduckmod): partial → hard
- [Wooly Trees](https://modrinth.com/mod/wooly-trees): partial → easy
- [PlayerControl++](https://modrinth.com/mod/playercontrol-plus-plus): hard → partial
- [EasierVillagerTradingReloaded](https://modrinth.com/mod/easiervillagertradingreloaded): partial → easy
- [Invisible Item Frame](https://modrinth.com/mod/invisible-item-frame-recipe): hard → fully portable with Hopper
- [GiveMeSomeLight](https://modrinth.com/mod/givemesomelight): easy → hard
- [Chunklocked](https://modrinth.com/mod/chunk-locked): hard → easy
- [ForceExitOnShutdown](https://modrinth.com/mod/forceexitonshutdown): partial → hard
- [No Hat For Da Ground](https://modrinth.com/mod/no-hat-for-da-ground): partial → easy
- [Packet Exception Logger](https://modrinth.com/mod/packet-exception-logger): hard → error
- [Stonks](https://modrinth.com/mod/stonks): partial → easy
- [Modest flint overhaul](https://modrinth.com/mod/modest-flint-overhaul): partial → easy
- [Photography Redeveloped](https://modrinth.com/mod/photography-redeveloped): hard → easy
- [No Border](https://modrinth.com/mod/no-border): hard → partial
- [Roleplayer's Atlas](https://modrinth.com/mod/roleplayers-atlas): hard → partial
- [Ageratum](https://modrinth.com/mod/ageratum): partial → hard
- [You Must Have The Rain](https://modrinth.com/mod/you-must-have-the-rain): hard → easy
- [CommandFallingBlock](https://modrinth.com/mod/commandfallingblock): partial → easy
- [Horsing Around](https://modrinth.com/mod/horsing-around): easy → partial
- [Classic Gamerule](https://modrinth.com/mod/classic-gamerule): partial → easy
- [Pixel Carpet](https://modrinth.com/mod/pixel-carpet): partial → hard
- [Client-side Custom Music Disc Fix](https://modrinth.com/mod/client-side-custom-music-disc-fix): partial → easy
- [Just Tiers](https://modrinth.com/mod/just-tiers): partial → easy
- [No Too Expensive Anvil](https://modrinth.com/mod/no-too-expensive-anvil): hard → partial
- [Old Debug Screen](https://modrinth.com/mod/old-debug-screen): hard → partial
- [Orbit](https://modrinth.com/mod/orbit-key): hard → partial
- [Skyblock Ultima Tools](https://modrinth.com/mod/skyblock-ultima-tools): partial → easy
- [EasierCrafting updated](https://modrinth.com/mod/easiercrafting-updated): partial → easy
- [Bodycam](https://modrinth.com/mod/bodycam-mod): partial → easy
- [Rails Revamped](https://modrinth.com/mod/rails-revamped): partial → easy
- [Mob Numerical Indicator](https://modrinth.com/mod/mob-numerical-indicator): partial → hard
- [BBL Colors](https://modrinth.com/mod/bbl-colors): partial → hard
- [Warudo Downloader](https://modrinth.com/mod/warudo-downloader): partial → hard
- [Spear+CombatHitboxes](https://modrinth.com/mod/spear-plus-combat-hitboxes): partial → easy
- [Effectification [Effect Unification]](https://modrinth.com/mod/effectification): hard → easy
- [FakeNameEnhanced](https://modrinth.com/mod/fakenameenhanced): partial → easy
- [Resource Pandas](https://modrinth.com/mod/resource-pandas): partial → easy
- [Sculk Redstone Components](https://modrinth.com/mod/sculkredstonecomponents): partial → easy
- [CBW Chili Peppers and Foods](https://modrinth.com/mod/cbw-chili-peppers-and-foods): partial → easy
- [Cubic Turret](https://modrinth.com/mod/cubicturret): hard → error
- [Oraclium](https://modrinth.com/mod/oraclium): partial → easy
- [Eclipse](https://modrinth.com/mod/eclipse_client): hard → easy
- [Fishing Indicators](https://modrinth.com/mod/fishing-indicators): partial → easy
- [Necromancers Shadow](https://modrinth.com/mod/necromancers-shadow): partial → easy
- [Diamond Glass](https://modrinth.com/mod/diamond-glass): partial → easy
- [Excavators by Juix](https://modrinth.com/mod/excavators-by-juix): hard → partial
- [Roomopolis](https://modrinth.com/mod/roomopolis): partial → hard
- [PeterWolfs Boats & Ships](https://modrinth.com/mod/peterwolfs-boats-ships): partial → hard
- [Sound Acoustic Physics](https://modrinth.com/mod/sound-acoustic-physics): partial → hard
- [Simple Resourcepack Downloader](https://modrinth.com/mod/simple-resourcepack-downloader): easy → hard
- [Death Logger](https://modrinth.com/mod/death-logger): hard → partial
- [Streamer Mode](https://modrinth.com/mod/streaming): partial → easy
- [Jammies](https://modrinth.com/mod/jammies): partial → easy
- [Horse Powered](https://modrinth.com/mod/horse-powered): partial → hard
- [Distance Travel](https://modrinth.com/mod/distance-travel): partial → easy
- [Wisp Minigames](https://modrinth.com/mod/wisp-minigames): hard → easy
- [Fly Speed Modifier](https://modrinth.com/mod/fly-speed-modifier): partial → easy
- [Isle of Berk: Fabric Port](https://modrinth.com/mod/isle-of-berk-fabric-port): partial → hard
- [AhhPvP](https://modrinth.com/mod/ahh-pvp): partial → hard
- [IDELogin](https://modrinth.com/mod/idelogin): hard → error
- [Retrial Key](https://modrinth.com/mod/retrial-key): partial → easy
- [Cape randomizer](https://modrinth.com/mod/cape-randomizer): partial → easy
- [AutoSprint Mod](https://modrinth.com/mod/autosprint-mod): hard → partial
- [AutoSwap](https://modrinth.com/mod/autoswap-qol): hard → easy
- [Titan](https://modrinth.com/mod/titan): hard → partial
- [Villager Trade Tweaks](https://modrinth.com/mod/villager-trade-tweaks): partial → easy
- [Transparent Window](https://modrinth.com/mod/transparent-window): partial → hard
- [Origins: Giant and dwarf](https://modrinth.com/mod/origins-giant-and-dwarf): hard → partial
- [Hardcore winter](https://modrinth.com/mod/hardcore-winter): partial → easy
- [Item Use Delay Fixer](https://modrinth.com/mod/item-use-delay-fixer): partial → easy
- [FilloaxLib](https://modrinth.com/mod/filloaxlib): partial → hard
- [Bigger Boats](https://modrinth.com/mod/bigger-boats): partial → hard
- [Emerald Isle Flora](https://modrinth.com/mod/emerald-isle-flora): partial → easy
- [Immersive Enchanting](https://modrinth.com/mod/tnpl-immersive-enchanting): partial → easy
- [Client Functions](https://modrinth.com/mod/clientfunctions): partial → easy
- [Pale](https://modrinth.com/mod/pale-mod): easy → partial
- [Xaero's Biome Filter](https://modrinth.com/mod/xaeros-biome-filter): hard → partial
- [Fishbone Trehalose](https://modrinth.com/mod/fishbone-trehalose): hard → partial
- [YANDO's Vorpal Enchantment](https://modrinth.com/mod/vorpal_enchantment): partial → easy
- [PartialIdAutocomplete](https://modrinth.com/mod/partialidautocomplete): partial → easy
- [Double Ender Chest](https://modrinth.com/mod/real-double-ender-chest): partial → easy
- [Productive Slimes 2](https://modrinth.com/mod/productive-slimes): partial → hard
- [Insoluble Concrete](https://modrinth.com/mod/insoluble-concrete): partial → easy
- [PVP helper](https://modrinth.com/mod/pvp-helper): partial → easy
- [Flashback Recording To World](https://modrinth.com/mod/fbr-to-world): partial → hard
- [Persistent Options](https://modrinth.com/mod/persistent-options): partial → easy
- [Blindspot](https://modrinth.com/mod/blindspot): partial → hard
- [Harou's Netherite Shulkers](https://modrinth.com/mod/harous-netherite-shulkers): partial → easy
- [Mson](https://modrinth.com/mod/mson): partial → easy
- [Hudifyy](https://modrinth.com/mod/hudifyy): partial → easy
- [Gales&Storms](https://modrinth.com/mod/galesandstorms): partial → easy
- [SPWorlds Pay](https://modrinth.com/mod/spwp): hard → partial
- [Chimera Morph](https://modrinth.com/mod/chimera-morph): partial → hard
- [Better Sulfur Cubes](https://modrinth.com/mod/better-sulfur-cubes): partial → hard
- [Graveless](https://modrinth.com/mod/graveless): partial → hard
- [Diagonal Corners](https://modrinth.com/mod/diagonal-corners): partial → easy
- [Automatic replacement](https://modrinth.com/mod/automatic-replacement): easy → hard
- [Caged and Boxed](https://modrinth.com/mod/caged-and-boxed): easy → partial
- [Modern Foundry](https://modrinth.com/mod/modern-foundry): partial → hard
- [Advanced Classroom Furniture](https://modrinth.com/mod/advanced-classroom-furniture): easy → hard
- [Debrand](https://modrinth.com/mod/ld-debrand): hard → partial
- [Grid World Generator](https://modrinth.com/mod/gwg): partial → hard
- [Amethyst Elevator](https://modrinth.com/mod/amethyst-elevator): hard → fully portable with Hopper
- [Utility Golems](https://modrinth.com/mod/utility-golems): partial → easy
- [Sticker Frames](https://modrinth.com/mod/sticker-frames): partial → easy
- [Mob Locator](https://modrinth.com/mod/mob-locator): partial → hard
- [SneakSprint Toggle](https://modrinth.com/mod/sneaksprint-toggle): easy → hard
- [Elytra Drag Revitalized](https://modrinth.com/mod/elytra-drag-revitalized): partial → easy
- [It Follows](https://modrinth.com/mod/it-follows-jacobfromnm): partial → easy
- [Facet](https://modrinth.com/mod/facet-fabric): hard → easy
- [Better Worlds - Map Finder](https://modrinth.com/mod/world): partial → hard
- [Unhidden Advancements](https://modrinth.com/mod/unhidden_advancements): partial → easy
- [Wearable Lanterns (Unofficial Port)](https://modrinth.com/mod/wearable-lanterns-unofficial-port): hard → partial
- [Resource Tree](https://modrinth.com/mod/resource-tree-mod): partial → hard
- [Kielson's API](https://modrinth.com/mod/kielsons-api): partial → easy
- [better brightness setup](https://modrinth.com/mod/better-brightness-setup): partial → easy
- [Additional Small Stairs](https://modrinth.com/mod/additional-small-stairs): hard → error
- [ReadStar](https://modrinth.com/mod/readstar): hard → easy
- [Bunny Boots](https://modrinth.com/mod/bunny-boots): hard → fully portable with Hopper
- [Chromatic Subtitles](https://modrinth.com/mod/chromatic-subtitles): partial → easy
- [More Breeze Rods](https://modrinth.com/mod/more-breeze-rods): hard → fully portable with Hopper
- [SimpleLoot](https://modrinth.com/mod/simpleloot): partial → easy
- [VPNOnly](https://modrinth.com/mod/vpnonly): partial → easy
- [Fletchery Expanded](https://modrinth.com/mod/fletchery-expanded): partial → easy
- [Bores](https://modrinth.com/mod/bores): hard → easy
- [Cool Functions](https://modrinth.com/mod/coolfunctions): hard → partial
- [Hangul 한글](https://modrinth.com/mod/hangul): partial → hard
- [Bonemeal Sugarcane](https://modrinth.com/mod/sugarcane-bonemeal): hard → error
- [Water World - Atolls](https://modrinth.com/mod/water-world-atolls): easy → hard
- [Steel Got It](https://modrinth.com/mod/steel-got-it): partial → easy
- [Hardcore Revive](https://modrinth.com/mod/hardcorerevive): partial → easy
- [PeanutCraft](https://modrinth.com/mod/peanutcraft): partial → easy
- [ArbiterLib](https://modrinth.com/mod/arbiterlib): hard → fully portable with Hopper
- [JMXL](https://modrinth.com/mod/jmxl): hard → easy
- [Hide Server IPs](https://modrinth.com/mod/hide-server-ips): partial → easy
- [Ice Age](https://modrinth.com/mod/ice-age): hard → easy
- [Cold nether](https://modrinth.com/mod/cold-nether): partial → easy
- [Locked & Loaded](https://modrinth.com/mod/locked-loaded): partial → easy
- [Countered's Floating Tree Decay](https://modrinth.com/mod/countereds-floating-tree-decay): partial → easy
- [Tradeloot](https://modrinth.com/mod/tradeloot): partial → easy
- [Trident Enchantments Overhaul](https://modrinth.com/mod/tridentenchantmentsoverhaul): partial → easy
- [Cushions Into The Past](https://modrinth.com/mod/cushions-into-the-past): hard → fully portable with Hopper
- [PingTag](https://modrinth.com/mod/pingtag): partial → easy
- [The Complete Drop Randomizer Mod](https://modrinth.com/mod/the-complete-drop-randomizer-mod): partial → easy
- [FactionApi](https://modrinth.com/mod/factionapi): hard → partial
- [Devil May Craft](https://modrinth.com/mod/devil-may-craft): easy → hard
- [Chunkis](https://modrinth.com/mod/chunkis): partial → hard
- [PetPhraseX](https://modrinth.com/mod/petphrasex): hard → error
- [Lia's media Player](https://modrinth.com/mod/lias-media-player): hard → easy
- [Adabranium](https://modrinth.com/mod/adabranium): partial → easy
- [Pulsar](https://modrinth.com/mod/pulsar): hard → partial
- [Chalk: Extras](https://modrinth.com/mod/chalk-extras): hard → partial
- [Pillager Deterrent](https://modrinth.com/mod/pillager-deterrent): partial → easy
- [Dyeable Saplings](https://modrinth.com/mod/dyeable-saplings): hard → fully portable with Hopper
- [Chest Cavity Reborn](https://modrinth.com/mod/chest-cavity-reborn): partial → easy
- [Toby's Camera](https://modrinth.com/mod/tobys-camera): hard → easy
- [Visually Waxed Golems](https://modrinth.com/mod/visually-waxed-golems): hard → partial
- [Text Effects](https://modrinth.com/mod/text-effects): partial → easy
- [Coolest Hardcore](https://modrinth.com/mod/coolest-hardcore): partial → easy
- [Renderra](https://modrinth.com/mod/renderra): hard → partial
- [BindAlias](https://modrinth.com/mod/bind-alias): hard → easy
- [World of Silence](https://modrinth.com/mod/world-of-silence): partial → easy
- [Marked Goats](https://modrinth.com/mod/marked-goats): hard → partial
- [Soft Deepslate](https://modrinth.com/mod/soft-deepslate): partial → easy
- [Rawlands](https://modrinth.com/mod/rawlands): partial → hard
- [Resource Tracker](https://modrinth.com/mod/resourcetracker): hard → error
- [SeedScout](https://modrinth.com/mod/seed-scout): partial → hard
- [Resin Cookie](https://modrinth.com/mod/resin-cookie): partial → easy
- [This Matters](https://modrinth.com/mod/this-matters): partial → easy
- [Advancement Multiplier Mod](https://modrinth.com/mod/advancement-multiplier-mod): partial → easy
- [Fabric API MCP Server](https://modrinth.com/mod/fabric-api-mcp-server): hard → partial
- [Sign Fix](https://modrinth.com/mod/sign-fix): partial → easy
- [EatMob](https://modrinth.com/mod/eatmob): hard → partial
- [I See Your Chunks](https://modrinth.com/mod/i-see-your-chunks): hard → partial
- [Increased Chat Height](https://modrinth.com/mod/increased-chat-height): partial → easy
- [Incendium Build Height](https://modrinth.com/mod/incendium-build-height): hard → fully portable with Hopper
- [Simple Crosshair](https://modrinth.com/mod/simple.crosshair): hard → error
- [O123456789f](https://modrinth.com/mod/o123456789f): partial → easy
- [Vertical Slabs](https://modrinth.com/mod/lexwomy_vertical_slabs): partial → easy
- [No More Gap](https://modrinth.com/mod/no-more-gap): partial → easy
- [Sanctum](https://modrinth.com/mod/sanctum): partial → hard
- [Control Freak](https://modrinth.com/mod/control-freak): hard → partial
- [Sound Awareness](https://modrinth.com/mod/sound-awareness): partial → easy
- [Open In Inventory](https://modrinth.com/mod/open-in-inventory): partial → easy
- [Coordinated Command Blocks](https://modrinth.com/mod/coordinated-command-blocks): partial → easy
- [Dynamic Trims Updated](https://modrinth.com/mod/dynamic-trims): partial → easy
- [Wildcards](https://modrinth.com/mod/wildcards): partial → hard
- [OldVisuals](https://modrinth.com/mod/oldvisuals): partial → easy
- [World Templates](https://modrinth.com/mod/world-templates): partial → hard
- [Windows 11](https://modrinth.com/mod/windows-11): hard → error
- [Villager Trade Reset](https://modrinth.com/mod/villager-trade-reset): partial → easy
- [Nugget](https://modrinth.com/mod/nuggetmod): partial → easy
- [Fantasy DNA](https://modrinth.com/mod/fantasy-dna): partial → hard
- [Saved Commands](https://modrinth.com/mod/savedcommands): partial → easy
- [New Custom Music Client Side Player](https://modrinth.com/mod/new-custom-music-client-side-player): partial → hard
- [Custom Block Sounds](https://modrinth.com/mod/custom-block-sounds): partial → easy
- [Mineable Trial Spawner & Vault](https://modrinth.com/mod/mineable-trial-spawner-and-vault): partial → easy
- [Ravengard Plus](https://modrinth.com/mod/ravengardplus): partial → hard
- [Third Person Death Continued](https://modrinth.com/mod/thirdpersondeath-continued): partial → easy
- [Nemo's Quartz](https://modrinth.com/mod/nemos-quartz): partial → easy
- [No Smithing Template ReFabriced](https://modrinth.com/mod/no-smithing-template-refabriced): partial → easy
- [Magnets by Juix](https://modrinth.com/mod/magnets-by-juix): hard → partial
- [CrosshairBobbingMod](https://modrinth.com/mod/crosshairbobbingmod): partial → easy
- [Iskandert's Utilities](https://modrinth.com/mod/iska-utils): hard → partial
- [Tog yk's cards](https://modrinth.com/mod/tog-yks-cards): partial → easy
- [Lattice](https://modrinth.com/mod/lattice): partial → hard
- [PacketInspector](https://modrinth.com/mod/packetinspector): partial → hard
- [XPlus KeyHints](https://modrinth.com/mod/xplus-keyhints): hard → partial
- [Omni Wheel](https://modrinth.com/mod/omni-wheel): hard → easy
- [RankSpoof](https://modrinth.com/mod/rankspoof): easy → partial
- [HailWall](https://modrinth.com/mod/hailwall): hard → partial
- [Tall Lands](https://modrinth.com/mod/mixin-subproject.tall-lands): hard → easy
- [PurpleStone](https://modrinth.com/mod/purplestone): partial → easy
- [Glint Everything](https://modrinth.com/mod/glint-everything): partial → easy
- [ZundaMod](https://modrinth.com/mod/zundamod): hard → partial
- [Solid Grass Block](https://modrinth.com/mod/solid-grass-block): partial → easy
- [Emi's Kiln](https://modrinth.com/mod/emis-kiln): partial → easy
- [TAM Serene Seasons Bridge](https://modrinth.com/mod/tam-serene-seasons-bridge): hard → error
- [Precise FPS](https://modrinth.com/mod/precise-fps): partial → easy
- [Catify](https://modrinth.com/mod/catify): hard → partial
- [Enchantments EX](https://modrinth.com/mod/enchantments-ex): partial → easy
- [LavaSweeper](https://modrinth.com/mod/lavasweeper): hard → partial
- [AetherTune](https://modrinth.com/mod/aethertune): easy → hard
- [Cherished Trades](https://modrinth.com/mod/cherished-trades): partial → easy
- [Sleep Healing](https://modrinth.com/mod/sleep-healing): hard → error
- [Auto apply crafter Pattern](https://modrinth.com/mod/crafter-auto-slot-apply): hard → error
- [CrosshairTarget Filter](https://modrinth.com/mod/crosshairtarget-filter): hard → error
- [Expanden Inventory](https://modrinth.com/mod/expandedinventory): partial → easy
- [Poem o' Star Wars](https://modrinth.com/mod/poem-of-star-wars): partial → easy
- [Auto LAN](https://modrinth.com/mod/auto-lan): partial → easy
- [Starlit](https://modrinth.com/mod/starlit-sky): hard → easy
- [Minecarts Overhaul](https://modrinth.com/mod/minecarts-overhaul): partial → easy
- [Place on Path (PoP)](https://modrinth.com/mod/placeonpath-pop): partial → easy
- [Retouch Brush](https://modrinth.com/mod/retouch-brush): partial → easy
- [Mega Beacon Beams](https://modrinth.com/mod/megabeaconbeams): partial → easy
- [ScreenAPI](https://modrinth.com/mod/screenapi): easy → hard
- [Disconnect Timer](https://modrinth.com/mod/disconnect-timer): partial → easy
- [Ultimate AntiCrasher](https://modrinth.com/mod/ultimate-anticrasher): partial → easy
- [Shatter My Eyes](https://modrinth.com/mod/shattermyeyes): partial → easy
- [IbukiGourd](https://modrinth.com/mod/ibukigourd): hard → partial
- [Universal Wrench](https://modrinth.com/mod/universal-wrench): hard → error
- [Better Beacon Effects](https://modrinth.com/mod/better-beacon-effects): partial → easy
- [TileFinder](https://modrinth.com/mod/tilefinder): hard → partial
- [ExcaMate](https://modrinth.com/mod/excamate): partial → easy
- [C.I.M.I.H.](https://modrinth.com/mod/cimih): partial → error
- [China Hat](https://modrinth.com/mod/chinahat): hard → easy
- [Emotify](https://modrinth.com/mod/emotify): partial → easy
- [Version Mod Sorter](https://modrinth.com/mod/version-mod-sorter): hard → easy
- [Plague's Noisy Creepers](https://modrinth.com/mod/plagues-noisy-creepers): partial → easy
- [iamzombieq](https://modrinth.com/mod/iamzombieq): partial → hard
- [SquidCraft](https://modrinth.com/mod/squidcraft): partial → easy
- [Bushier Flowers Continuation](https://modrinth.com/mod/bushier-flowers-continuation): partial → easy
- [Stew Detective](https://modrinth.com/mod/stew-detective): partial → easy
- [Fix-level](https://modrinth.com/mod/fix-level): hard → fully portable with Hopper
- [X-Bar Theory](https://modrinth.com/mod/x-bar-theory): partial → easy
- [Enchanted Enchanting Table](https://modrinth.com/mod/enchanted-enchanting-table): partial → easy
- [Luwu's Wayfarer's Capsule](https://modrinth.com/mod/luwus-wayfarers-capsule): hard → fully portable with Hopper
- [Enchantment Preview](https://modrinth.com/mod/enchantmentpreview): partial → easy
- [noshake](https://modrinth.com/mod/noshake): partial → easy
- [Tool Attribute Tooltips](https://modrinth.com/mod/tool-attribute-tooltips): partial → easy
- [That Makes Sense](https://modrinth.com/mod/that-makes-sense): partial → hard
- [Calamari](https://modrinth.com/mod/squid-calamari): partial → easy
- [Level 10 Enchantments](https://modrinth.com/mod/level-10-enchantments): partial → easy
- [Chat Remastered](https://modrinth.com/mod/chat-remastered): hard → easy
- [Drop2Inv](https://modrinth.com/mod/drop2inv): partial → easy
- [YT Party](https://modrinth.com/mod/ytparty): hard → partial
- [AccountLarp](https://modrinth.com/mod/accountlarp): hard → easy
- [Key Filter](https://modrinth.com/mod/key-filter): partial → easy
- [Firewall](https://modrinth.com/mod/firewall): partial → hard
- [Dyeable](https://modrinth.com/mod/dyeable): partial → easy
- [BetterBundleHUD](https://modrinth.com/mod/betterbundlehud): partial → easy
- [Hardcore Disabled Fix](https://modrinth.com/mod/hardcore_disabled_fix): hard → partial
- [Cortex](https://modrinth.com/mod/cortex): partial → hard
- [Aeonis](https://modrinth.com/mod/aeonis): partial → hard
- [Reverb Compass](https://modrinth.com/mod/reverb-compass): partial → easy
- [#MyServer](https://modrinth.com/mod/myserver): partial → easy
- [Schmanguage Fabric Mod](https://modrinth.com/mod/schmanguage-mod): partial → easy
- [Minecart+](https://modrinth.com/mod/minecart-plus): partial → easy
- [RealSize](https://modrinth.com/mod/realsize): partial → easy
- [Custom Better Beacon](https://modrinth.com/mod/custom-better-beacons): partial → easy
- [Airbender Glider](https://modrinth.com/mod/airbender-glider): partial → easy
- [Lovely Bites](https://modrinth.com/mod/lovely-bites): partial → easy
- [MCP Server mod](https://modrinth.com/mod/mcp-server-mod): hard → easy
- [Zeo's Click Bot](https://modrinth.com/mod/zcb-live): partial → hard
- [useless buttons be gone(ubbg)](https://modrinth.com/mod/ubbg): partial → easy
- [Universal Config](https://modrinth.com/mod/universal-config): easy → hard
- [Carpet (Aternos version)](https://modrinth.com/mod/carpet-aternos-version): partial → hard
- [SLT's Redstone Golems](https://modrinth.com/mod/redstone-golem): hard → partial
- [WorldStudios World](https://modrinth.com/mod/worldstudios-world): partial → hard
- [Wildbound](https://modrinth.com/mod/wildbound): partial → easy
- [CrystalParticleRemover](https://modrinth.com/mod/crystalparticelremover): partial → easy
- [Datapack Error Viewer](https://modrinth.com/mod/datapack-error-viewer): hard → partial
- [unbound items](https://modrinth.com/mod/misemise-unbound-items): partial → easy
- [Felixs OrbitalStrike](https://modrinth.com/mod/felixsorbitalstrike): hard → fully portable with Hopper
- [Simple Animal Pens](https://modrinth.com/mod/simple-animal-pens): hard → fully portable with Hopper
- [GulliverLite](https://modrinth.com/mod/gulliverlite): easy → hard
- [Old Debug Rendering](https://modrinth.com/mod/old-debug-rendering): partial → easy
- [AmbiClick](https://modrinth.com/mod/ambiclick): partial → easy
- [Annoying Villagers](https://modrinth.com/mod/annoying-villagers): partial → hard
- [Grave Robber](https://modrinth.com/mod/grave-robber): hard → error
- [Cozy Christmas](https://modrinth.com/mod/cozy-christmas): partial → hard
- [HutierTagger](https://modrinth.com/mod/hutiertagger): partial → easy
- [Five Duration Swing](https://modrinth.com/mod/five-duration-swing): hard → easy
- [SAH Project "No Falame&Smoke"](https://modrinth.com/mod/sah-project-nofalamesmoke): partial → easy
- [Mod List](https://modrinth.com/mod/mod-list-was-taken): partial → error
- [More Shields and Enchantments](https://modrinth.com/mod/more-shields-and-enchantments): partial → easy
- [Still Chopper](https://modrinth.com/mod/still-chopper): hard → error
- [Vulcade](https://modrinth.com/mod/vulcade): partial → hard
- [Gamemode Shortener](https://modrinth.com/mod/gamemode-shortener): hard → error
- [Vanilla Expansion](https://modrinth.com/mod/vanilla-expansion1): partial → hard
- [Gokis](https://modrinth.com/mod/gokis): partial → easy
- [Actual Shelf Mushrooms](https://modrinth.com/mod/actualshelfmushrooms): partial → easy
- [Craore](https://modrinth.com/mod/craore): hard → fully portable with Hopper
- [Glyph](https://modrinth.com/mod/glyph_): partial → easy
- [Stone Craft](https://modrinth.com/mod/stone-craft): partial → easy
- [CraftcloudClient](https://modrinth.com/mod/craftcloudclient): easy → hard
- [Hendrix's Better Copper Age](https://modrinth.com/mod/hendrixs-better-copper-age): partial → easy
- [Miner's Market](https://modrinth.com/mod/miners-market): partial → easy
- [Biomes Were Already Plenty](https://modrinth.com/mod/biomes-were-already-plenty): partial → easy
- [Oushii](https://modrinth.com/mod/oushii): partial → easy
- [Ancient City Renovation Project](https://modrinth.com/mod/ancient-city-renovation-project): hard → fully portable with Hopper
- [Rooted Trees](https://modrinth.com/mod/rooted-trees): partial → easy
- [VintageHauled](https://modrinth.com/mod/vhauled): hard → fully portable with Hopper
- [Text Randomizer](https://modrinth.com/mod/text-randomizer): partial → easy
- [Graphene](https://modrinth.com/mod/grapheneui): hard → partial
- [Section 31](https://modrinth.com/mod/section-31): partial → hard
- [Indexed Enchanting](https://modrinth.com/mod/indexed-enchanting): partial → easy
- [Only Flax](https://modrinth.com/mod/only-flax): partial → easy
- [npc2](https://modrinth.com/mod/npc2): partial → hard
- [intruder alerts](https://modrinth.com/mod/intruder-alerts): easy → partial
- [Organize](https://modrinth.com/mod/organize): partial → hard
- [FlowChat](https://modrinth.com/mod/flowchat): hard → error
- [Village Spirits](https://modrinth.com/mod/village-spirits): partial → easy
- [Map Rendering Disabler](https://modrinth.com/mod/map-rendering-disabler): hard → easy
- [Hotdognald's](https://modrinth.com/mod/hotdognalds): partial → easy
- [Yama Copper Pressure Plates](https://modrinth.com/mod/yama-copper-pressure-plates): partial → easy
- [Dap ur Homies (unofficially ported)](https://modrinth.com/mod/dap-ur-homies-unofficially-ported): hard → partial
- [Obsidian Glass Mod](https://modrinth.com/mod/obsidian-glass-mod): hard → error
- [Item Frame](https://modrinth.com/mod/item-frame): partial → easy
- [Jukebox GUI](https://modrinth.com/mod/jukebox-gui): easy → hard
- [OP pickaxes](https://modrinth.com/mod/op-pickaxes): partial → easy
- [InstantXP](https://modrinth.com/mod/instantxp): partial → easy
- [Unplugged AFK - NeoForge](https://modrinth.com/mod/unplugged-afk-neoforge): partial → easy
- [Text Placeholder API (Neoforge edition)](https://modrinth.com/mod/tpan): partial → hard
- [Phoenix Wings](https://modrinth.com/mod/phoenix-wings): hard → fully portable with Hopper
- [Riftbone](https://modrinth.com/mod/riftbone): partial → hard
- [Farmer](https://modrinth.com/mod/farmer): hard → error
- [Return By Death Fabric](https://modrinth.com/mod/return-by-death-fabric): partial → hard
- [Mystical Agriculture Plus](https://modrinth.com/mod/mystical-agriculture-plus): hard → partial
- [Village and Pillage Tweaks](https://modrinth.com/mod/village-pillage-tweaks): partial → easy
- [Modset Policy Enforcement (MPE)](https://modrinth.com/mod/modset-policy-enforcement-mpe): partial → error
- [better orbital strike cannon](https://modrinth.com/mod/better-orbital-strike-cannon): partial → easy
- [The Woodcutter](https://modrinth.com/mod/the-woodcutter): partial → easy
- [CarpetSkyAdditions-Reborn-2](https://modrinth.com/mod/carpetskyadditions-reborn-2): partial → hard
- [Etaerio Eaterie](https://modrinth.com/mod/etaerio-eaterie): partial → easy
- [Batoru Academia](https://modrinth.com/mod/batoru): hard → partial
- [Bridge Eggs by Juix](https://modrinth.com/mod/bridge-eggs-by-juix): hard → partial
- [RotProxy](https://modrinth.com/mod/rotproxy): partial → easy
- [Easy Drop](https://modrinth.com/mod/easy-drop): partial → easy
- [Extra Chests](https://modrinth.com/mod/extra-chests): partial → easy
- [ImagineMoreFun](https://modrinth.com/mod/imagine-more-fun): hard → partial
- [Multi Language Item Search](https://modrinth.com/mod/multilangsearch): partial → easy
- [Not Only Stone](https://modrinth.com/mod/notonlystone): hard → fully portable with Hopper
- [Registrar](https://modrinth.com/mod/registrar): partial → easy
- [Vehicle Reeling](https://modrinth.com/mod/vehicle-reeling): hard → error
- [Uncharted Upgrades](https://modrinth.com/mod/uncharted-upgrades): partial → easy
- [Creaking Chopper Enchantment](https://modrinth.com/mod/creakingchopperenchantment): hard → fully portable with Hopper
- [ColorMixing](https://modrinth.com/mod/colormixing): hard → fully portable with Hopper
- [Right click harvester](https://modrinth.com/mod/right-click-harvester): partial → easy
- [SuSuFeatures](https://modrinth.com/mod/susufeatures): partial → hard
- [No Item Bounce](https://modrinth.com/mod/no-item-bounce): partial → easy
- [Mob Tactics: Combat AI](https://modrinth.com/mod/mob-tactics-combat-ai): partial → easy
- [Autofisher Net! 🐟](https://modrinth.com/mod/autofisher): hard → partial
- [Text Styles](https://modrinth.com/mod/text_styles): easy → hard
- [Piglins Like Netherite](https://modrinth.com/mod/piglins-like-netherite): hard → fully portable with Hopper
- [Locked Villager Trades](https://modrinth.com/mod/locked-villager-trades): partial → easy
- [RoundTreesCompanion](https://modrinth.com/mod/roundtreescompanion): partial → easy
- [SpearAnimationJab Fix](https://modrinth.com/mod/spearanimationjab-fix): partial → easy
- [One in 5000 Elephant Green Screen](https://modrinth.com/mod/one-in-5000-elephant-green-screen): hard → easy
- [Simplify Tool Config Lib](https://modrinth.com/mod/simplify-tools-configuration-library): partial → easy
- [WE Selection Overlay](https://modrinth.com/mod/wg-selection-overlay): hard → error
- [Loot Beams Reforged](https://modrinth.com/mod/lb-reforged): hard → easy
- [Magic Revamped](https://modrinth.com/mod/magic-revamped): partial → easy
- [Image Viewer](https://modrinth.com/mod/image-viewer): hard → partial
- [Ceketrum Enough Items](https://modrinth.com/mod/ceketrum-enough-items): partial → easy
- [Builder's Paradise](https://modrinth.com/mod/builders-paradise): partial → hard
- [Insta Grow](https://modrinth.com/mod/insta-grow): hard → fully portable with Hopper
- [nixStats](https://modrinth.com/mod/nixstats): partial → easy
- [Magic Conch Shell](https://modrinth.com/mod/magic-conch-shell): partial → easy
- [VNNhatTruongneee's Armor Hud](https://modrinth.com/mod/vnnhattruongneees-armor-hud): hard → error
- [Deepslate Dungeons](https://modrinth.com/mod/deepslate-dungeons): partial → hard
- [Tier It](https://modrinth.com/mod/tier-it): easy → hard
- [FastMapCodec](https://modrinth.com/mod/fastmapcodec): partial → easy
- [Tupenter](https://modrinth.com/mod/tupenter): partial → easy
- [AST-Tweaks](https://modrinth.com/mod/ast-tweaks): partial → hard
- [Hostile Mob Better Configuration - HMBC](https://modrinth.com/mod/hostile-mob-better-configuration-hmbc): partial → easy
- [LeaveMyCamera](https://modrinth.com/mod/leavemycamera): hard → error
- [Iron Age Furniture](https://modrinth.com/mod/iron-age-furniture): partial → hard
- [HoloSigns](https://modrinth.com/mod/holosigns): partial → easy
- [EasyRottenFleshToLeather](https://modrinth.com/mod/easyrottenfleshtoleather): hard → fully portable with Hopper
- [Farseek](https://modrinth.com/mod/farseek): partial → hard
- [Smart Copper Golems](https://modrinth.com/mod/smart-copper-golems): hard → easy
- [Super CPVP Practice](https://modrinth.com/mod/super-cpvp-practice): partial → easy
- [FlightAssistant Continued](https://modrinth.com/mod/flightassistant-continued): partial → hard
- [Smoothie Mod](https://modrinth.com/mod/smoothie-mod): hard → easy
- [Streams](https://modrinth.com/mod/streams): partial → hard
- [Pridge](https://modrinth.com/mod/pridge): hard → easy
- [The Rettington Companion](https://modrinth.com/mod/the-rettington-companion): hard → partial
- [Tinker's Continuum](https://modrinth.com/mod/tinkers-continuum): partial → hard
- [Viper Proxy](https://modrinth.com/mod/viperproxy): easy → hard
- [Minecart-Visualizer](https://modrinth.com/mod/minecart-visualizer): partial → easy
- [Hopper Bucket](https://modrinth.com/mod/hopper-bucket): partial → easy
- [Unique Wardens](https://modrinth.com/mod/unique-wardens): partial → easy
- [FeaturedBefore](https://modrinth.com/mod/featuredbefore): hard → fully portable with Hopper
- [Handy Indicator](https://modrinth.com/mod/handy-indicator): partial → easy
- [Cursed Coins for Villager Coin](https://modrinth.com/mod/villagercoin-cursedcoins): hard → partial
- [Shelf Numbers](https://modrinth.com/mod/shelf-numbers): partial → easy
- [Hotbar Presets](https://modrinth.com/mod/hotbar-presets): hard → error
- [Haven Pebbles](https://modrinth.com/mod/haven-pebbles): partial → easy
- [uncap render distance](https://modrinth.com/mod/uncam-render-distance): hard → partial
- [Total Water World](https://modrinth.com/mod/totalwaterworld): hard → fully portable with Hopper
- [Golden Dandelion Indicator](https://modrinth.com/mod/golden-dandelion-indicator): partial → easy
- [Retro Tweaks](https://modrinth.com/mod/retro-tweaks): hard → easy
- [Reden Reforged](https://modrinth.com/mod/reden-reforged): partial → hard
- [Better Difficulty](https://modrinth.com/mod/better-difficulty): partial → easy
- [PatPat-everything](https://modrinth.com/mod/patpat-everything): partial → hard
- [HoneyPots](https://modrinth.com/mod/honeypots): partial → easy
- [Ariente World](https://modrinth.com/mod/ariente-world): hard → partial
- [Liroth: Revamped](https://modrinth.com/mod/liroth-revamped): hard → partial
- [Proteus](https://modrinth.com/mod/proteus): hard → partial
- [ArrBrants' Custom Splash Texts](https://modrinth.com/mod/arrbrants-custom-splash-texts): partial → easy
- [Gnome](https://modrinth.com/mod/gnome): partial → easy
- [Deeper Delvings](https://modrinth.com/mod/deeper-delvings): partial → hard
- [Inventory Pets](https://modrinth.com/mod/downloadableduck-inventory-pets): hard → easy
- [DevJG's Fullbright](https://modrinth.com/mod/devjgs-fullbright): easy → hard
- [Lively Bends](https://modrinth.com/mod/lively_bends): hard → partial
- [SubSens](https://modrinth.com/mod/subsens): partial → easy
- [Tom's Loot](https://modrinth.com/mod/toms-loot): hard → fully portable with Hopper
- [LocateMore](https://modrinth.com/mod/locatemore): partial → hard
- [Iskandert's Library](https://modrinth.com/mod/iska-lib): partial → easy
- [Client Movement](https://modrinth.com/mod/client-movement): partial → easy
- [Gamma Cagadota](https://modrinth.com/mod/gcmod): easy → hard
- [More Keybinds](https://modrinth.com/mod/more--keybinds): hard → partial
- [Seasonal: The Wicked Harvest](https://modrinth.com/mod/seasonal-the-wicked-harvest): partial → hard
- [LlamaPalooza](https://modrinth.com/mod/llamapalooza): partial → easy
- [Immersive Chests](https://modrinth.com/mod/immersivechests): partial → easy
- [Bedrock Texture Loader](https://modrinth.com/mod/bedrock-texture-loader): hard → error
- [Balanced Anvils](https://modrinth.com/mod/balanced-anvils): partial → easy
- [DonutSMP Balance Tag](https://modrinth.com/mod/donutsmp-balance-tag): hard → error
- [Temporal Disjunction](https://modrinth.com/mod/temporaldisjunction): partial → hard
- [BBL Portals](https://modrinth.com/mod/bbl-portals): partial → hard
- [Persona 3 Reload Menu](https://modrinth.com/mod/persona-3-reload-menu): partial → hard
- [Omniscience Awakened](https://modrinth.com/mod/omniscience-awakened): partial → easy
- [Item Regex](https://modrinth.com/mod/item-regex): hard → partial
- [Underbloom](https://modrinth.com/mod/underbloom): partial → hard
- [OpenFlares - Flare Guns!](https://modrinth.com/mod/openflares): hard → easy
- [Stream Tweaks](https://modrinth.com/mod/stream-tweaks): hard → easy
- [Extra Villager Professions - Miner](https://modrinth.com/mod/evp-miner): hard → fully portable with Hopper
- [WaterLightingFix](https://modrinth.com/mod/waterlightingfix): partial → easy
- [Size shifter/Antman origin](https://modrinth.com/mod/size-shifterantman-origin): hard → partial
- [Obtainable Trial Chamber](https://modrinth.com/mod/obtainable-trial-chamber): partial → easy
- [PVP entertaining sounds](https://modrinth.com/mod/pvp-entertaining-sounds): hard → error
- [AnvilCraftDogePlus](https://modrinth.com/mod/anvilcraft_doge_plus): partial → hard
- [DeclutterUI](https://modrinth.com/mod/declutterui): partial → hard
- [Friend Creeper](https://modrinth.com/mod/friendcreeper): partial → easy
- [ClickManaita: Hopperable](https://modrinth.com/mod/clickmanaita-hopperable): partial → easy
- [Iron Oak](https://modrinth.com/mod/iron-oak): partial → easy
- [Minecraft but you're a fish](https://modrinth.com/mod/minecraft-but-youre-a-fish): hard → fully portable with Hopper
- [m2paxel](https://modrinth.com/mod/m2paxel): partial → easy
- [Shear Pocket](https://modrinth.com/mod/shear-pocket): partial → easy
- [Stellarity x True Ending ~ Patch](https://modrinth.com/mod/stellarity_x_true_ending_patch): hard → partial
- [Randomizer](https://modrinth.com/mod/fesuoy-randomizer): hard → partial
- [HoverBoard](https://modrinth.com/mod/hover-board): easy → hard
- [Ent's Armor Trim Expanded](https://modrinth.com/mod/ents-armor-trim-expanded): partial → easy
- [Baobab Tree](https://modrinth.com/mod/baobab-tree): partial → easy
- [Craftman's Bows for NeoForge](https://modrinth.com/mod/craftmans-bows): partial → easy
- [Villager Self Defense](https://modrinth.com/mod/villager-self-defense): partial → easy
- [Bedder Mod](https://modrinth.com/mod/bedder-mod): partial → easy
- [ChatFilter](https://modrinth.com/mod/chatfilter_): partial → easy
- [hudified](https://modrinth.com/mod/hudified): partial → hard
- [there is no border](https://modrinth.com/mod/there-is-no-border): partial → hard
- [Potion of Caring](https://modrinth.com/mod/potion-of-caring): partial → easy
- [Dualist](https://modrinth.com/mod/dualist): partial → easy
- [HeadPulseSSC](https://modrinth.com/mod/headpulsessc): partial → easy
- [Exploration Reloaded](https://modrinth.com/mod/exploration-reloaded): partial → hard
- [Open To Multiplayer](https://modrinth.com/mod/opentomultiplayer): hard → partial
- [Diamond Rails Fork](https://modrinth.com/mod/diamond-rails-fork): partial → easy
- [Neo Hammers](https://modrinth.com/mod/neo-hammers): partial → easy
- [Syncy Winky](https://modrinth.com/mod/syncy-winky): partial → easy
- [Fix Shift Twice](https://modrinth.com/mod/fix-shift-twice): partial → easy
- [InvisibleX](https://modrinth.com/mod/invisiblex): partial → easy
- [Functional Spyglass](https://modrinth.com/mod/functional-spyglass): hard → error
- [Allay Companion](https://modrinth.com/mod/allay-companion): hard → fully portable with Hopper
- [SulfurSphere](https://modrinth.com/mod/sulfursphere): partial → easy
- [Builders Bundles](https://modrinth.com/mod/builders-bundles): hard → fully portable with Hopper
- [Leather from Rotten Flesh](https://modrinth.com/mod/leather-from-rotten-flesh): hard → fully portable with Hopper
- [Flora Expansion](https://modrinth.com/mod/flora-expansion): partial → easy
- [Jesus' Intervention Just Arrived  - JIJA](https://modrinth.com/mod/jija): easy → hard
- [Cull Display Entities](https://modrinth.com/mod/cull-display-entities): hard → easy
- [Mace Smash Glass](https://modrinth.com/mod/mace-smash-glass): partial → easy
- [ReviveGraves](https://modrinth.com/mod/revivegraves): partial → easy
- [Build Blueprint Preview](https://modrinth.com/mod/build-blueprint-overlay): partial → easy
- [Redstone Expansion](https://modrinth.com/mod/redstone-expansion): partial → easy
- [NearVanilla Shop Directory](https://modrinth.com/mod/nearvanilla-shop-directory): hard → partial
- [Recipe Book Plus](https://modrinth.com/mod/recipe-book-plus): partial → easy
- [Simple Woodcutter](https://modrinth.com/mod/zebatek-simple-woodcutter): partial → easy
- [Dynamic Outlines](https://modrinth.com/mod/dynamic-outlines): partial → hard
- [UniversalWood — Wood Variants](https://modrinth.com/mod/universalwood): partial → easy
- [Animated health bar](https://modrinth.com/mod/animated-health-bar): hard → easy
- [Horse Power](https://modrinth.com/mod/horse-power): partial → easy
- [Extra Villager Professions - Pyrotechnician](https://modrinth.com/mod/evp-pyrotechnician): hard → fully portable with Hopper
- [Fogxy](https://modrinth.com/mod/fogxy): partial → hard
- [Wick](https://modrinth.com/mod/wick-lights): partial → hard
- [KubeUI](https://modrinth.com/mod/kubeui): hard → partial
- [Baby Model Rewind](https://modrinth.com/mod/ar-baby-model-rewind): hard → easy
- [Tick Counter | Smart Counter](https://modrinth.com/mod/smart-counter): partial → easy
- [Nutritional](https://modrinth.com/mod/nutritional): partial → easy
- [PreciseMainHandSynchronizationMod](https://modrinth.com/mod/mainhandsynchronization): partial → easy
- [Rainbow Cushion](https://modrinth.com/mod/rainbowcushion): hard → partial
- [Offer Flowers Faster](https://modrinth.com/mod/offer-flowers-faster): hard → error
- [Predicted lag overlay](https://modrinth.com/mod/predicted-lag-overlay): partial → easy
- [MMD OreSpawn](https://modrinth.com/mod/mmd-orespawn): partial → hard
- [Diamond Food](https://modrinth.com/mod/diamond-food): partial → easy
- [Tinted Grove](https://modrinth.com/mod/tinted-grove): partial → easy
- [Bedbugs](https://modrinth.com/mod/bedbugs): partial → easy
- [You Died! (Reborn)](https://modrinth.com/mod/you-died-rb): partial → hard
- [More Mining Stages](https://modrinth.com/mod/more-mining-stages): partial → easy
- [CleanedCraft](https://modrinth.com/mod/cleanedcraft): partial → easy
- [XP Tonic](https://modrinth.com/mod/xp-tonic): partial → easy
- [Russian Localization Extended](https://modrinth.com/mod/russian-localization-extended): partial → easy
- [zombie+](https://modrinth.com/mod/laps-zombie-variants): partial → easy
- [soundcloud player - cloudbeats](https://modrinth.com/mod/cloudbeats-solana): hard → error
- [Charcoal+](https://modrinth.com/mod/charcoalplus): partial → easy
- [Doomscroll](https://modrinth.com/mod/doomscrolling): hard → easy
- [Biospheres Renewed](https://modrinth.com/mod/yatta-biospheres): easy → partial
- [Super Recipes](https://modrinth.com/mod/super-recipes): partial → easy
- [Steel Progression](https://modrinth.com/mod/steel-progression): partial → hard
- [SoulsCrafter](https://modrinth.com/mod/soulscrafter): partial → easy
- [Better Pillager](https://modrinth.com/mod/better-pillager): hard → error
- [Expiration Dates](https://modrinth.com/mod/expiration-dates): partial → easy
- [Peekaboo!](https://modrinth.com/mod/peekaboo-disguises): partial → hard
- [IronSkellyIronElytra](https://modrinth.com/mod/ironskellyironelytra): hard → fully portable with Hopper
- [MCAPIBridge](https://modrinth.com/mod/mcapibridge): hard → easy
- [VanillaCrafting+](https://modrinth.com/mod/vanillacraftingplus): hard → fully portable with Hopper
- [Assorted Structures](https://modrinth.com/mod/assorted-structures): partial → hard
- [Public Teleport](https://modrinth.com/mod/public-teleport): partial → easy
- [EnhanceM](https://modrinth.com/mod/enhancem): partial → easy
- [Pale World](https://modrinth.com/mod/pale-world): hard → fully portable with Hopper
- [Dye Mob Dye](https://modrinth.com/mod/dye-mob-dye): partial → easy
- [AugmaSkyblockFixes](https://modrinth.com/mod/augmaskyblockfixes): hard → easy
- [Pakko](https://modrinth.com/mod/pakko): partial → hard
- [Potions Stack](https://modrinth.com/mod/potions-stack): partial → hard
- [Mosquito Menace](https://modrinth.com/mod/mosquito-menace): hard → fully portable with Hopper
- [Echo Rod](https://modrinth.com/mod/pvaf): partial → easy
- [Countered's Nether Portals](https://modrinth.com/mod/countereds-nether-portals): hard → easy
- [DripStone Recipe FIX](https://modrinth.com/mod/dripstonerecipefix): hard → fully portable with Hopper
- [Name Color Editor](https://modrinth.com/mod/name-color-editor): hard → error
- [Fabulous Birds](https://modrinth.com/mod/fabulous-birds): partial → easy
- [Better Netherite Upgrade Recipe](https://modrinth.com/mod/better-upgrade-template): hard → fully portable with Hopper
- [ViewLock](https://modrinth.com/mod/viewlock-fabric): partial → easy
- [burial backups](https://modrinth.com/mod/burial-backups): hard → partial
- [Critical Crates](https://modrinth.com/mod/critical-crates): partial → easy
- [TNTier / TNT Tier](https://modrinth.com/mod/tntier): partial → easy
- [Edible Coins for Villager Coin](https://modrinth.com/mod/villagercoin-ediblecoins): hard → partial
- [ServerListSync](https://modrinth.com/mod/serverlistsync): partial → easy
- [Autumn Drop Backport](https://modrinth.com/mod/autumn-drop-backport): partial → easy
- [Old School Wool](https://modrinth.com/mod/old-school-wool): hard → error
- [Chat Upgrade](https://modrinth.com/mod/chat-upgrade): hard → partial
- [Mending Bob](https://modrinth.com/mod/mending-bob): partial → easy
- [Quadra Gen](https://modrinth.com/mod/quadra-gen): partial → hard
- [Factory Mechanics](https://modrinth.com/mod/factory-mechanics): hard → fully portable with Hopper
- [Soyjak Spotter](https://modrinth.com/mod/soyjak-spotter): hard → easy
- [Fast Items Fork](https://modrinth.com/mod/fast-items-26.2): partial → easy
- [MCLabs Addons](https://modrinth.com/mod/mclabs-addons): easy → partial
- [Ally Effect](https://modrinth.com/mod/ally-effect): partial → easy
- [Descriptive](https://modrinth.com/mod/descriptive): easy → hard
- [MwonMod](https://modrinth.com/mod/mwonmod): hard → easy
- [AutoLogin](https://modrinth.com/mod/autologin_to_server): partial → easy
- [Golem Patrol](https://modrinth.com/mod/golem-patrol): partial → easy
- [Waddle PvP Mod](https://modrinth.com/mod/waddle-pvp-mod): partial → easy
- [Elytra Without the End](https://modrinth.com/mod/elytra-without-the-end): hard → fully portable with Hopper
- [PlexMod - Mineplex](https://modrinth.com/mod/plexmod): partial → hard
- [ChatAddons](https://modrinth.com/mod/chatlookup): partial → easy
- [Rougher Environment](https://modrinth.com/mod/rougher-environment): partial → easy
- [Hostile World](https://modrinth.com/mod/hostile-world): partial → hard
- [Unlimited Chatbox](https://modrinth.com/mod/unlimited-chatbox): hard → error
- [BeyondNetherite](https://modrinth.com/mod/beyondnetherite): partial → easy
- [Weight of Steel](https://modrinth.com/mod/weight-of-steel): hard → error
- [Projectile Camera](https://modrinth.com/mod/projectile-camera): partial → easy
- [eXc Skyblock Builder](https://modrinth.com/mod/exc-skyblock-builder): partial → easy
- [Better Piglin Trades](https://modrinth.com/mod/better-piglin-trades): partial → easy
- [Better Stacking](https://modrinth.com/mod/better-stacking): partial → easy
- [FreeCushionPlacement](https://modrinth.com/mod/freecushionplacement): hard → fully portable with Hopper
- [Zap's Enhanced Enchantment Glints](https://modrinth.com/mod/zeeg): partial → easy
- [Quality of Horse](https://modrinth.com/mod/quality-of-horse): hard → error
- [Spyglass Zoom 26](https://modrinth.com/mod/spyzoom-26): partial → easy
- [Pathwright](https://modrinth.com/mod/pathwright): partial → easy
- [Jukebox Fix](https://modrinth.com/mod/jukebox-fix): partial → hard
- [Feeding Trough](https://modrinth.com/mod/feeding-trough): hard → fully portable with Hopper
- [Tenth Slot](https://modrinth.com/mod/tenth-slot): partial → easy
- [All-powerful_Translator_Mod](https://modrinth.com/mod/all-powerful_translator_mod): partial → easy
- [Photographica](https://modrinth.com/mod/photographica): hard → easy
- [Stellaria](https://modrinth.com/mod/stellaria-astronomy): hard → easy
- [Advanced UI Scale - Continued](https://modrinth.com/mod/ui-scale): hard → partial
- [Dummy Items](https://modrinth.com/mod/hyper-dummy-items): partial → easy
- [Valhalla Echoes](https://modrinth.com/mod/valhalla-echoes): partial → easy
- [Tuanzi'sMod](https://modrinth.com/mod/tuanzismod): partial → hard
- [Tellurium](https://modrinth.com/mod/tellurium): easy → hard
- [Starter Kit: Balanced](https://modrinth.com/mod/starterkit-balanced): hard → fully portable with Hopper
- [Netherite Buckets](https://modrinth.com/mod/netherite-buckets-mod): partial → easy
- [ToolTiers](https://modrinth.com/mod/tooltiers): partial → easy
- [Selective Render](https://modrinth.com/mod/selective-render): hard → partial
- [Continue Button Continued](https://modrinth.com/mod/continue-button-continued): partial → easy
- [Cobalt Age](https://modrinth.com/mod/cobaltage): partial → hard
- [Petal](https://modrinth.com/mod/fabric_petal): partial → hard
- [Jumping Boats](https://modrinth.com/mod/jumping-boats): partial → easy
- [projectBEA](https://modrinth.com/mod/projectbea): hard → partial
- [Sodium Profiles](https://modrinth.com/mod/sodiumprofiles): hard → partial
- [BlxckoutFX](https://modrinth.com/mod/blxckoutfx): partial → easy
- [Debug Screen Option Profiles](https://modrinth.com/mod/debug-screen-option-profiles): partial → easy
- [Mirage](https://modrinth.com/mod/mirage_deserts): partial → easy
- [nobody.jar](https://modrinth.com/mod/nobody.jar): partial → easy
- [Peaceful Aura](https://modrinth.com/mod/peaceful-aura): partial → easy
- [HarderCover](https://modrinth.com/mod/hardercover): partial → hard
- [Rideable Sulphur Cubes](https://modrinth.com/mod/rdsc): partial → easy
- [InterChat](https://modrinth.com/mod/interchat): partial → hard
- [Coloured Hearts](https://modrinth.com/mod/coloured-hearts): partial → easy
- [WorldBinder](https://modrinth.com/mod/worldbinder): partial → easy
- [Happy Ghast Whistle](https://modrinth.com/mod/happyghastwhistle): partial → easy
- [boundless-botany](https://modrinth.com/mod/boundless-botany): partial → easy
- [NoServerSideResPacksMod](https://modrinth.com/mod/noserversiderespacksmod): hard → easy
- [Weeping Creeper](https://modrinth.com/mod/weeping-creeper): partial → easy
- [AuthmePasswordHider](https://modrinth.com/mod/authmepasswordhider): hard → error
- [RequiredMods](https://modrinth.com/mod/requiredmods): partial → easy
- [Resourceful](https://modrinth.com/mod/resource-ful): partial → hard
- [Bad Ores](https://modrinth.com/mod/bad-ores): partial → easy
- [Actually Amazing Config Screen](https://modrinth.com/mod/actually-amazing-config-screen): hard → easy
- [Jumping Boat](https://modrinth.com/mod/jumping-boat): partial → easy
- [Librarian Insight](https://modrinth.com/mod/librarian-insight): partial → easy
- [Tooltips improved](https://modrinth.com/mod/tooltips-improved): partial → easy
- [ChristCraft](https://modrinth.com/mod/christcraft): partial → hard
- [Better Resource Pack Menu](https://modrinth.com/mod/better-resource-pack-menu): partial → hard
- [Pie Chart Ban](https://modrinth.com/mod/pie-chart-ban): easy → hard
- [YANDO's BRUH Mod](https://modrinth.com/mod/bruh): partial → easy
- [Old Continents Slider](https://modrinth.com/mod/old-continents): partial → easy
- [Mob Spawn Indicator](https://modrinth.com/mod/msi): partial → easy
- [ReLib](https://modrinth.com/mod/relib): partial → easy
- [AnvilOrder](https://modrinth.com/mod/anvilorder): partial → easy
- [Potassium](https://modrinth.com/mod/doves-enderite): partial → hard
- [Redstone overpower](https://modrinth.com/mod/redstone-overpower): partial → easy
- [Land's Utilities](https://modrinth.com/mod/lands-utilities): partial → hard
- [Coordinates Display HUD](https://modrinth.com/mod/coordinatesdisplay): hard → fully portable with Hopper
- [Foxes & Stuff](https://modrinth.com/mod/foxes-and-stuff): partial → easy
- [MCAI Assistant](https://modrinth.com/mod/mcai_mod): partial → easy
- [PlayerLocatorPlus 26.1 Port](https://modrinth.com/mod/playerlocatorplus-26.1-port): partial → hard
- [Accurate Block Outline](https://modrinth.com/mod/accurate-block-outline): partial → easy
- [Stack Size Plus](https://modrinth.com/mod/stack-size-plus): partial → easy
- [Scorch](https://modrinth.com/mod/scorch): partial → easy
- [Improved Inventory Tabs](https://modrinth.com/mod/improved-inventory-tabs): partial → easy
- [Illager Scouts](https://modrinth.com/mod/illager-scouts): partial → easy
- [Mimicry](https://modrinth.com/mod/mimicry): partial → hard
- [Wolf Rules](https://modrinth.com/mod/wolf-rules): easy → hard
- [Toggleable Clouds](https://modrinth.com/mod/toggleable-clouds): easy → hard
- [Cheap tnt](https://modrinth.com/mod/easier-tnt): hard → fully portable with Hopper
- [MonkeyCraft](https://modrinth.com/mod/monkeycraft): hard → partial
- [Space Station Craft 14](https://modrinth.com/mod/space-station-craft-14): hard → partial
- [Uncrackable](https://modrinth.com/mod/uncrackable): partial → easy
- [golem](https://modrinth.com/mod/golem-ai): partial → easy
- [Dinged](https://modrinth.com/mod/dinged): hard → partial
- [SleepVote](https://modrinth.com/mod/bedcheck): hard → error
- [Gazetteer](https://modrinth.com/mod/gazetteer): hard → easy
- [Snowball on a Stick](https://modrinth.com/mod/snowball-on-a-stick): hard → fully portable with Hopper
- [Tab+](https://modrinth.com/mod/tabplus): easy → hard
- [Soft Loader](https://modrinth.com/mod/soft-loader): hard → partial
- [Upgradeable Utilities](https://modrinth.com/mod/upgradeable-utilities): partial → easy
- [Quartermaster](https://modrinth.com/mod/quartermaster): partial → easy
- [Experience Durability](https://modrinth.com/mod/experience-durability): partial → easy
- [Restore Mouse Acceleration](https://modrinth.com/mod/restore_mouse_acceleration): partial → hard
- [Stab Animation Restorer](https://modrinth.com/mod/stab-animation-restorer): partial → easy
- [Merl](https://modrinth.com/mod/downloadableducks-merl): partial → easy
- [SeeThrough - Second Person Minecraft](https://modrinth.com/mod/seethrough): partial → easy
- [RealAPI](https://modrinth.com/mod/realapi): partial → hard
- [T88](https://modrinth.com/mod/t88): partial → hard
- [Project - New Wind](https://modrinth.com/mod/project-new-wind): partial → easy
- [Better String](https://modrinth.com/mod/better-string): partial → easy
- [RDPFIX](https://modrinth.com/mod/rdpfix): partial → error
- [Enderman Chaos](https://modrinth.com/mod/enderman-chaos): partial → easy
- [Advancement Progress Tracker](https://modrinth.com/mod/advancement-progress-tracker): hard → partial
- [SplinecartUnlocked](https://modrinth.com/mod/splinecartunlocked): easy → hard
- [Forced Render Distance](https://modrinth.com/mod/forced-render-distance): hard → fully portable with Hopper
- [Sophisticated wolves](https://modrinth.com/mod/sophisticated-wolves): partial → easy
- [Letter Banners](https://modrinth.com/mod/letter-banners): partial → easy
- [SkyBlock Item List + Enhanced Storage Compatibility](https://modrinth.com/mod/skyblock-item-list-enhanced-storage-compatibility): partial → easy
- [Genshin Impact: Lunar Expansion](https://modrinth.com/mod/genshin-impact-lunar-expansion): partial → hard
- [Ender Crop: Regrown](https://modrinth.com/mod/ender-crop-regrown): partial → easy
- [Control Swap](https://modrinth.com/mod/control-swap): partial → hard
- [Return by Death](https://modrinth.com/mod/return-by-death-codecraft): partial → easy
- [SuperAccessTransformer](https://modrinth.com/mod/superaccesstransformer): hard → error
- [Hand Alike](https://modrinth.com/mod/hand-alike): partial → easy
- [Rift Gun](https://modrinth.com/mod/rift-gun): hard → partial
- [corpseorigin](https://modrinth.com/mod/corpseorigin): partial → hard
- [Auto Backup](https://modrinth.com/mod/auto-backup): partial → easy
- [DialogFix](https://modrinth.com/mod/dialogfix): hard → partial
- [MineralSeeds](https://modrinth.com/mod/mineralseeds): partial → easy
- [KeepTheFOV](https://modrinth.com/mod/keepmyfov): hard → error
- [Map Maker Utils](https://modrinth.com/mod/map-maker-utils): partial → easy
- [NeoFoxPort](https://modrinth.com/mod/neofoxport): partial → easy
- [Perfectionist](https://modrinth.com/mod/perfectionist): partial → easy
- [Padlocked](https://modrinth.com/mod/padlocked): partial → easy
- [Live Villages](https://modrinth.com/mod/live-villages): partial → hard
- [Hover Hints](https://modrinth.com/mod/hover-hints): partial → easy
- [Clientcommands NeoForged](https://modrinth.com/mod/clientcommands-neoforged): partial → hard
- [Book Extractor](https://modrinth.com/mod/book-extractor): partial → easy
- [Even Faster Happy Ghasts](https://modrinth.com/mod/efhg): partial → easy
- [Village Doctor](https://modrinth.com/mod/village-doctor): partial → easy
- [Lodestone Warps and Tp](https://modrinth.com/mod/lodestone-warps-and-tp): partial → easy
- [Helpful Fletcher](https://modrinth.com/mod/helpful-flecthers): partial → easy
- [Storage Sacks](https://modrinth.com/mod/storagesacks): partial → easy
- [Friend+](https://modrinth.com/mod/friend-plus): hard → partial
- [Faster Block Entities](https://modrinth.com/mod/faster-block-entities): partial → easy
- [Client Base](https://modrinth.com/mod/client_base): partial → easy
- [Gear Balancer](https://modrinth.com/mod/gear-balancer): partial → easy
- [ZJS](https://modrinth.com/mod/zjs.): partial → hard
- [FootLib](https://modrinth.com/mod/footlib): partial → easy
- [Sheep Efficiency](https://modrinth.com/mod/sheep-efficiency): hard → easy
- [HideModded Continued](https://modrinth.com/mod/hidemodded-continued): hard → easy
- [Juix Resources (mod version)](https://modrinth.com/mod/juix-resources-mod-version): hard → partial
- [PackFixer](https://modrinth.com/mod/packfixer): hard → easy
- [TotemLibrary](https://modrinth.com/mod/totemlibrary): easy → hard
- [PhantomsBegone](https://modrinth.com/mod/phantomsbegone): hard → fully portable with Hopper
- [InstantSleep](https://modrinth.com/mod/instantsleep): partial → easy
- [Doumi](https://modrinth.com/mod/doumi): hard → partial
- [Brewing and Baking](https://modrinth.com/mod/brewing-and-baking): partial → easy
- [Classic Notch Apple Recipe](https://modrinth.com/mod/classic-notch-apple-recipe): hard → fully portable with Hopper
- [Throw Alike](https://modrinth.com/mod/throw-alike): partial → easy
- [NoShieldSlot](https://modrinth.com/mod/noshieldslot): partial → easy
- [Way Better Leads](https://modrinth.com/mod/way-better-leads): hard → fully portable with Hopper
- [Lucky Fishing](https://modrinth.com/mod/lucky-fishing): partial → easy
- [TotemSkin](https://modrinth.com/mod/totemskin): hard → easy
- [Project Niflheim](https://modrinth.com/mod/project-niflheim): partial → easy
- [GUI Inspector](https://modrinth.com/mod/gui-inspector): hard → partial
- [Keep Swimming](https://modrinth.com/mod/keep-swimming): partial → easy
- [Hopeful: Enchanting](https://modrinth.com/mod/hopeful-enchanting): partial → easy
- [Display Entity Hitboxes](https://modrinth.com/mod/display-entity-hitboxes): easy → hard
- [Health Fixer](https://modrinth.com/mod/healthfixer): partial → easy
- [MC-122477 Fix](https://modrinth.com/mod/mc-122477-fix): partial → easy
- [SplashCycle](https://modrinth.com/mod/splashcycle): partial → easy
- [SkyUP+](https://modrinth.com/mod/skyupplus): partial → hard
- [Bat Friend](https://modrinth.com/mod/bat-friend): partial → easy
- [HealthTag](https://modrinth.com/mod/healthtag): partial → easy
- [Give Me Back MC-80476](https://modrinth.com/mod/give-me-back-mc-80476): partial → easy
- [HiRes](https://modrinth.com/mod/hires): hard → partial
- [Obsidian Compass](https://modrinth.com/mod/obsidian-compass): hard → fully portable with Hopper
- [RealTimeClockUz](https://modrinth.com/mod/realtimeclockuz): partial → error
- [MapCanvas](https://modrinth.com/mod/mapcanvas): partial → easy
- [Capey](https://modrinth.com/mod/capey): hard → partial
- [Mouse Screen Keybinds](https://modrinth.com/mod/mouse-screen-keybinds): partial → easy
- [Chiseled Enchanting Table — Unofficial Port](https://modrinth.com/mod/chiseled-enchanting-table-unofficial-port): partial → easy
- [⎓ᒷ⍊ᒷ∷ ↸∷ᒷᔑᒲ](https://modrinth.com/mod/fever-dream): partial → easy
- [Addity](https://modrinth.com/mod/addity): partial → hard
- [CozyBirds](https://modrinth.com/mod/cozybirds): easy → hard
- [Paxi Extra](https://modrinth.com/mod/paxi-extra): partial → hard
- [fidgetz](https://modrinth.com/mod/fidgetz): partial → easy
- [Lysten](https://modrinth.com/mod/lysten): partial → easy
- [Totem of Undying Crafting Recipe](https://modrinth.com/mod/totem-of-undying-crafting-recipe): hard → fully portable with Hopper
- [Luminous Wool](https://modrinth.com/mod/luminous-wool): partial → easy
- [TeamLifeBind](https://modrinth.com/mod/teamlifebind): partial → easy
- [RabbitFixMod](https://modrinth.com/mod/rabbitfixmod): partial → easy
- [Enchantment Level Language Patch – Arabic Numerals Addon](https://modrinth.com/mod/ellp-arabic): hard → partial
- [Cabezones!](https://modrinth.com/mod/cabezones): partial → easy
- [FlexiBook](https://modrinth.com/mod/flexibook): hard → easy
- [Researcher](https://modrinth.com/mod/researcher): hard → partial
- [ChestNet](https://modrinth.com/mod/chestnet): easy → partial
- [Fall Potion](https://modrinth.com/mod/fall-potion): partial → easy
- [Discord Chat Link](https://modrinth.com/mod/discord-chat-link): hard → partial
- [RandomlyCutscene](https://modrinth.com/mod/randomlycutscene): easy → partial
- [Sign Preview](https://modrinth.com/mod/sign-preview): partial → easy
- [Old Vertical Bobbing](https://modrinth.com/mod/old-vertical-bobbing): partial → easy
- [MirrorMod](https://modrinth.com/mod/mirrormod): partial → easy
- [Ores Renewed](https://modrinth.com/mod/ores-renewed): partial → easy
- [Wandering Trades Manager](https://modrinth.com/mod/wandering-trades-manager): hard → easy
- [The Vanilla Expansion](https://modrinth.com/mod/the-vanilla-expansion): partial → easy
- [Advanced GUI Manager](https://modrinth.com/mod/advanced-gui-manager): easy → hard
- [Farlands Nostalgia](https://modrinth.com/mod/farlands-nostalgia): hard → fully portable with Hopper
- [Useful TNT](https://modrinth.com/mod/useful_tnt): partial → easy
- [Nitroito's MobHeads](https://modrinth.com/mod/nitroito-mobheads): partial → easy
- [Offers+](https://modrinth.com/mod/offersplus): partial → easy
- [Jeb_ Cushions](https://modrinth.com/mod/jeb-cushions): partial → easy
- [VCoasters](https://modrinth.com/mod/vcoasters): hard → partial
- [SkyTrader](https://modrinth.com/mod/skytrader): partial → easy
- [Debug Properties Plus](https://modrinth.com/mod/debug-properties-plus): partial → hard
- [FoxyFriends](https://modrinth.com/mod/foxyfriends): partial → easy
- [AnvilCraft: Lite](https://modrinth.com/mod/anvilcraft-lite): partial → hard
- [Quick_Start](https://modrinth.com/mod/quick_start): hard → easy
- [Aedans Unicorns](https://modrinth.com/mod/aedans-unicorns): partial → easy
- [Jump Right In!](https://modrinth.com/mod/jump-right-in): hard → partial
- [Simple Changes](https://modrinth.com/mod/simple-changes): partial → easy
- [Harpooned](https://modrinth.com/mod/harpooned): partial → easy
- [CGC Compat: PackLoader](https://modrinth.com/mod/cgc-compat-packloader): partial → easy
- [Chat Hider](https://modrinth.com/mod/galactuschathider): hard → error
- [Quick-Chat](https://modrinth.com/mod/quickchatting): hard → easy
- [f3-sides](https://modrinth.com/mod/f3-sides): partial → hard
- [Baby Potion](https://modrinth.com/mod/baby-potion): partial → hard
- [Consistant Crafting](https://modrinth.com/mod/consistant-crafting): hard → fully portable with Hopper
- [Click Pearl](https://modrinth.com/mod/click-pearl): hard → error
- [Command Runner1](https://modrinth.com/mod/command-runner1): hard → fully portable with Hopper
- [Wynnrot](https://modrinth.com/mod/wynnrot): partial → hard
- [Quick Container Insert](https://modrinth.com/mod/quick-container-insert): partial → easy
- [Kelp Slime Balls](https://modrinth.com/mod/kelp-slime-balls): hard → fully portable with Hopper
- [Ash's Biome Blocks](https://modrinth.com/mod/biome-blocks): partial → easy
- [Just Clean F1](https://modrinth.com/mod/just-clean-f1): partial → easy
- [Nifte Mod](https://modrinth.com/mod/nifte): partial → easy
- [Chest deposit](https://modrinth.com/mod/chest-deposit): partial → easy
- [Naturalist Patched](https://modrinth.com/mod/naturalist-patched): partial → hard
- [Entity Trajectory](https://modrinth.com/mod/entity-trajectory): hard → error
- [Jay's Monsters](https://modrinth.com/mod/jays-monsters): partial → easy
- [Pantry](https://modrinth.com/mod/pantry): partial → hard
- [AFK Cinematics](https://modrinth.com/mod/afkcinematics): easy → hard
- [PxIgnis](https://modrinth.com/mod/pxignis): partial → easy
- [Enchantment Level Language Patch – Roman Numerals Addon](https://modrinth.com/mod/ellp-roman): hard → partial
- [Manhunt Wildcard](https://modrinth.com/mod/manhunt-wildcard): easy → partial
- [Underwater Torch](https://modrinth.com/mod/underwater-torch): partial → easy
- [TotemBurst](https://modrinth.com/mod/totemburst): hard → easy
- [SBSShot](https://modrinth.com/mod/sbsshot): hard → easy
- [Asistant](https://modrinth.com/mod/asistant): hard → easy
- [Server Side Blood Moon](https://modrinth.com/mod/server-side-blood-moon): hard → partial
- [Solo-Lifesteal](https://modrinth.com/mod/solo-lifesteal): partial → easy
- [No Render XP](https://modrinth.com/mod/no-render-xp): partial → easy
- [VegiLib](https://modrinth.com/mod/vegilib): partial → hard
- [Smoky Firewood](https://modrinth.com/mod/smoky-firewood): partial → easy
- [f3 time display](https://modrinth.com/mod/f3-time-display): partial → easy
- [Transparent Item Model](https://modrinth.com/mod/transparency-puddingiv): partial → easy
- [Instant Actions](https://modrinth.com/mod/instant-actions): partial → easy
- [Stop Enderman Picking Up Blocks](https://modrinth.com/mod/stop-enderman-picking-up-blocks): hard → fully portable with Hopper
- [CursedAddons](https://modrinth.com/mod/cursedaddons): partial → easy
- [Uglifier](https://modrinth.com/mod/uglifier): partial → easy
- [Less Tedium](https://modrinth.com/mod/less-tedium): partial → easy
- [Daniel's Tweaks: Skyblock Mod](https://modrinth.com/mod/daniels-tweaks): hard → easy
- [Improved Crystals](https://modrinth.com/mod/improved-crystals): partial → easy
- [Fancy Lanterns](https://modrinth.com/mod/fancy-lanterns): partial → easy
- [Dropvision](https://modrinth.com/mod/dropvision): partial → hard
- [Hide Models](https://modrinth.com/mod/hide-models): partial → easy
- [RavenNest](https://modrinth.com/mod/ravennest): hard → partial
- [Phantom Membrane Recipe](https://modrinth.com/mod/phantom-membrane-recipe): hard → fully portable with Hopper
- [Don't Break My Ender Eyes](https://modrinth.com/mod/dont-break-my-ender-eyes): partial → easy
- [Skylist](https://modrinth.com/mod/skylist): partial → easy
- [RetroConsole](https://modrinth.com/mod/retroconsole): hard → easy
- [Melancholic Beds](https://modrinth.com/mod/melancholic_beds): partial → easy
- [Starve No More](https://modrinth.com/mod/starve-no-more): partial → easy
- [Nickname Manager](https://modrinth.com/mod/nickname-manager): partial → easy
- [Durability Alerts](https://modrinth.com/mod/durability-alerts-irojas): hard → error
- [SimpleQoL](https://modrinth.com/mod/simpleqolmod): hard → easy
- [CoVisualiser](https://modrinth.com/mod/covisualiser): hard → easy
- [It's Donuts!](https://modrinth.com/mod/its-donuts): partial → easy
- [Currents of Trade](https://modrinth.com/mod/currents-of-trade): partial → hard
- [Panda Genetics](https://modrinth.com/mod/panda-genetics): partial → easy
- [Wikicraft Spotlight](https://modrinth.com/mod/wikicraft-spotlight): hard → partial
- [Music Viewer](https://modrinth.com/mod/music-viewer): hard → easy
- [Transportation+](https://modrinth.com/mod/transportation-plus): partial → hard
- [Vanilla Fullbright](https://modrinth.com/mod/gamma5): partial → easy
- [PlaneBirch Coal Tools](https://modrinth.com/mod/planebirch012s-coal-tools): hard → error
- [Mob Rate](https://modrinth.com/mod/mob-rate): easy → hard
- [Vein Mining modern port](https://modrinth.com/mod/vein-mining-modern-port): hard → error
- [Prismarine Trident Recipe](https://modrinth.com/mod/prismarine-trident-recipe): hard → fully portable with Hopper
- [Elite Ores](https://modrinth.com/mod/elite-ores): partial → hard
- [NoInvis](https://modrinth.com/mod/noinvis-yesdev): hard → error
- [No Superflat Slimes](https://modrinth.com/mod/no-superflat-slimes): partial → easy
- [Simple Flight Rings](https://modrinth.com/mod/simple-flight-rings): partial → hard
- [Color Correction](https://modrinth.com/mod/color-correction): hard → easy
- [Name History](https://modrinth.com/mod/name-history): partial → error
- [PGP-Chat](https://modrinth.com/mod/pgp-chat): partial → easy
- [Potions Addon](https://modrinth.com/mod/potions-addon): partial → easy
- [Mortem](https://modrinth.com/mod/mortem): partial → easy
- [Uncrafting MC](https://modrinth.com/mod/uncrafting-mc): hard → fully portable with Hopper
- [Awesome TNT](https://modrinth.com/mod/awesome-tnt): partial → easy
- [Color Apocalypse](https://modrinth.com/mod/color-apocalypse): partial → easy
- [Simple Elytra Bounce](https://modrinth.com/mod/simple-elytra-bounce): partial → easy
- [SkyNames](https://modrinth.com/mod/skynames): partial → easy
- [EnchantedMounts - Saddle & Pet Armor Enchantment Expansion](https://modrinth.com/mod/enchantedmounts-saddle-pet-armor-enchantment-expansion): partial → easy
- [SplitRightClick](https://modrinth.com/mod/splitrightclick): partial → easy
- [Applied Flow Analytics](https://modrinth.com/mod/applied-flow-analytics): hard → partial
- [Hastewalk Enchantment](https://modrinth.com/mod/hastewalk-enchantment): hard → fully portable with Hopper
- [Conduit](https://modrinth.com/mod/conduit-connect): partial → easy
- [Fix Calcite Deepslate and Tuff Rework](https://modrinth.com/mod/fix-calcite-deepslate-and-tuff-rework): hard → fully portable with Hopper
- [Asset Browser](https://modrinth.com/mod/asset-browser): partial → hard
- [CraftNotch](https://modrinth.com/mod/craftnotch): hard → error
- [InstantQuit](https://modrinth.com/mod/instantquit): partial → easy
- [YouDiedReforged](https://modrinth.com/mod/youdiedreforged): partial → easy
- [Withered Lands](https://modrinth.com/mod/withered-lands): partial → easy
- [Upfall](https://modrinth.com/mod/upfall): partial → hard
- [Pollen!](https://modrinth.com/mod/pollen): partial → easy
- [Boshy's BTE Utils](https://modrinth.com/mod/boshys-bte-utils): hard → easy
- [Wayfarer's Landmarks](https://modrinth.com/mod/wayfarers-landmarks): hard → easy
- [Placeable Plants: Expanded](https://modrinth.com/mod/placeable-plants-expanded): partial → easy
- [Sulfur Expansion](https://modrinth.com/mod/sulfur-expansion): hard → partial
- [WTEM](https://modrinth.com/mod/wtem): partial → hard
- [Peach Crisp (桃酥)](https://modrinth.com/mod/peach-crisp): partial → easy
- [Better Flames](https://modrinth.com/mod/better-flames): partial → easy
- [The Next Generation](https://modrinth.com/mod/thenextgeneration): partial → easy
- [Makemoney](https://modrinth.com/mod/makemoney): partial → easy
- [OregClient](https://modrinth.com/mod/oregclient): partial → hard
- [LiveMIDI](https://modrinth.com/mod/livemidi): partial → easy
- [Server Utility Commands](https://modrinth.com/mod/server-utility-commands): partial → hard
- [Log Obfuscator](https://modrinth.com/mod/log-obfuscator): partial → easy
- [Stunstick](https://modrinth.com/mod/stunstick): hard → error
- [Fancy Spore Blossom Forked](https://modrinth.com/mod/fancysporeblossom-forked): hard → error
- [Pickpocket](https://modrinth.com/mod/ilove_pickpocket): hard → error
- [Craft Overhaul](https://modrinth.com/mod/craft-overhaul): partial → easy
- [Prevent Villager Hitting](https://modrinth.com/mod/prevent-villager-hitting): partial → easy
- [Rideable Blazes](https://modrinth.com/mod/rideable-blazes): easy → hard
- [Parrot Sit on ArmorStand](https://modrinth.com/mod/parrot-sit-on-armorstand): partial → hard
- [XandeEnchantments](https://modrinth.com/mod/xandeenchantments): hard → fully portable with Hopper
- [Block Variant Swapper](https://modrinth.com/mod/block-variant-swapper): partial → easy
- [Just Enough Accidents (JEA)](https://modrinth.com/mod/just-enough-accidents): partial → hard
- [Moblets!](https://modrinth.com/mod/moblets): partial → easy
- [proxy-mod](https://modrinth.com/mod/proxy-mod): partial → hard
- [Anon Chat](https://modrinth.com/mod/anon-chat): partial → easy
- [Mini Model](https://modrinth.com/mod/mini-model): easy → partial
- [Camera Plugin Helper](https://modrinth.com/mod/camera-plugin-helper): hard → partial
- [Assorted Mobs](https://modrinth.com/mod/assorted-mobs): partial → hard
- [Mice'n Cheese](https://modrinth.com/mod/cheesies): partial → easy
- [Dormix's Blocks](https://modrinth.com/mod/dormixs-blocks): partial → easy
- [Screenshot Path](https://modrinth.com/mod/screenshot-path): hard → easy
- [StorageBox Adapter](https://modrinth.com/mod/storagebox-adapter): hard → error
- [Frosty's Sorting Depot](https://modrinth.com/mod/frostys-sorting-depot): partial → easy
- [RedCheck](https://modrinth.com/mod/redcheck): partial → easy
- [Arcforge](https://modrinth.com/mod/arcforge): hard → partial
- [CubeCraft Level + Rank](https://modrinth.com/mod/cubecraft-level-rank): partial → easy
- [Structurable Void](https://modrinth.com/mod/structurable-void): partial → easy
- [Mount Armor Recipes](https://modrinth.com/mod/mount-armor-recipes): hard → fully portable with Hopper
- [Clearness](https://modrinth.com/mod/clearness): partial → easy
- [Vanilla Options API](https://modrinth.com/mod/embin-vanilla_options_api): hard → partial
- [The weeping rift](https://modrinth.com/mod/the-weeping-rift): easy → hard
- [MappyWall](https://modrinth.com/mod/mappywall): easy → hard
- [Slick](https://modrinth.com/mod/slick-ui): partial → easy
- [Mo' Milk](https://modrinth.com/mod/mo-milk): partial → easy
- [Old attack animation](https://modrinth.com/mod/old-attack-animation): partial → easy
- [bratok-crosshair](https://modrinth.com/mod/bratok-crosshair): hard → error
- [NoFakeHitEffects](https://modrinth.com/mod/nofakehiteffects): partial → easy
- [MonoAudio](https://modrinth.com/mod/monoaudio): partial → easy
- [Compatibility layer for VoiceMessages and ChatAnimation](https://modrinth.com/mod/compatibility-layer-for-voicemessages-and-chatanimation): partial → easy
- [Improved Tooltips](https://modrinth.com/mod/improved-tooltips): partial → easy
- [ServerTabs (TMFS)](https://modrinth.com/mod/servertabs): partial → easy
- [Assorted Hangeables](https://modrinth.com/mod/assorted-hangeables): partial → hard
- [Corner Log](https://modrinth.com/mod/corner-log): partial → easy
- [MC-Networking](https://modrinth.com/mod/mc-networking): hard → easy
- [NoIpLeak](https://modrinth.com/mod/noipleak): partial → easy
- [Millie's Server Additions](https://modrinth.com/mod/useful-fun-server-tweaks): partial → hard
- [Repair Command](https://modrinth.com/mod/repair-command): hard → error
- [Stallies Totem Counter](https://modrinth.com/mod/stallies-totem-counter): hard → error
- [Sophisticated Backpacks: Digital Storage](https://modrinth.com/mod/sophisticated-backpacks-digital-storage): hard → partial
- [Locator Display](https://modrinth.com/mod/locator-display): partial → easy
- [Village Stats](https://modrinth.com/mod/village-stats): hard → fully portable with Hopper
- [KaizoMC](https://modrinth.com/mod/kaizomc): partial → easy
- [Hide My Base](https://modrinth.com/mod/hide-my-base): partial → easy
- [Exile Respawn](https://modrinth.com/mod/exile-respawn): partial → easy
- [Portals & Dimensions](https://modrinth.com/mod/portals-dimensions): partial → easy
- [World Size](https://modrinth.com/mod/world-size): partial → easy
- [Chat History Tracker](https://modrinth.com/mod/chat-history-tracker): partial → easy
- [PocketBrowser](https://modrinth.com/mod/pocketbrowser): hard → easy
- [FusionFix](https://modrinth.com/mod/fusionfix): hard → partial
- [Slow Rockets](https://modrinth.com/mod/slow-rockets): partial → easy
- [Paritem](https://modrinth.com/mod/paritem): partial → easy
- [GameCorruptor9000](https://modrinth.com/mod/gamecorruptor9000): partial → hard
- [Anti InstaBreak](https://modrinth.com/mod/anti-instabreak): partial → error
- [Phantomanta](https://modrinth.com/mod/phantomanta): partial → easy
- [BetterGeysers](https://modrinth.com/mod/bettergeysers): partial → easy
- [RB's Survival Tweaks](https://modrinth.com/mod/rbs-survival-tweaks): partial → easy
- [Jabs Fixed Transport](https://modrinth.com/mod/jabs-fixed-transport): partial → hard
- [Locolourtor](https://modrinth.com/mod/locolourtor): partial → hard
- [Celestial Adventure](https://modrinth.com/mod/celestial_adventure): partial → easy
- [Ultimate YouTube Mod](https://modrinth.com/mod/ultimate-youtube-mod): hard → easy
- [Vanilla Plus Enchantments](https://modrinth.com/mod/vanilla-plus-enchantments): partial → easy
- [FixMySpawnR](https://modrinth.com/mod/fixmyspawnr): hard → partial
- [MC 305535](https://modrinth.com/mod/mc-305535): partial → easy
- [PorcuPack](https://modrinth.com/mod/porcupack): partial → easy
- [Remind Me](https://modrinth.com/mod/remind-me): partial → easy
- [Cured Flesh](https://modrinth.com/mod/cured-flesh): hard → error
- [NotEnoughPalette](https://modrinth.com/mod/notenoughpalette): hard → partial
- [mapsyncer-rebuild](https://modrinth.com/mod/mapsyncer-rebuild): partial → easy
- [Boss Rifts](https://modrinth.com/mod/boss-rifts): partial → easy
- [Bloomworks](https://modrinth.com/mod/bloomworks): partial → easy
- [Cytooxien Tooltips](https://modrinth.com/mod/cytooxientooltips): partial → easy
- [SoundSight](https://modrinth.com/mod/soundsight): easy → hard
- [fixpot's Server Playtime](https://modrinth.com/mod/fixpots-server-playtime): partial → hard
- [Pyro](https://modrinth.com/mod/pyros): partial → easy
- [nullie's FPS Benchmark](https://modrinth.com/mod/nullies-fps-tester): partial → hard
- [mTLS](https://modrinth.com/mod/mtls): partial → hard
- [CGC Tab Pack](https://modrinth.com/mod/cgc-tab-pack): hard → partial
- [Admin Command Block](https://modrinth.com/mod/admin-command-block): partial → easy
- [Bedrock Recipes Arrows](https://modrinth.com/mod/bedrock-recipes): partial → easy
- [Creatures & Features+](https://modrinth.com/mod/useless-mobs-overhaul): partial → easy
- [RetroEra](https://modrinth.com/mod/retroera): hard → fully portable with Hopper
- [Echoes](https://modrinth.com/mod/farlands-echoes): partial → hard
- [Mycelium Leather](https://modrinth.com/mod/mycelium-leather): partial → hard
- [Bat & Blooms](https://modrinth.com/mod/bat-blooms): partial → easy
- [Hendrix's Better Chaos Cubed](https://modrinth.com/mod/hendrixs-better-chaos-cubed): partial → easy
- [Terrarian Reforging](https://modrinth.com/mod/terrarian-reforging): partial → easy
- [Endrise](https://modrinth.com/mod/endrise): partial → easy
- [Cornerstones](https://modrinth.com/mod/cornerstones): partial → easy
- [Anti client crasher](https://modrinth.com/mod/anti-client-crasher): partial → easy
- [Choccy](https://modrinth.com/mod/choccy): partial → easy
- [Witless Additions](https://modrinth.com/mod/witless-additions): partial → easy
- [Avali Nexus](https://modrinth.com/mod/avalinexus): partial → hard
- [Beacon Tinted Glass](https://modrinth.com/mod/beacon-tinted-glass): partial → easy
- [Satiscraftory](https://modrinth.com/mod/satisfactory-mod): hard → partial
- [Misc Mining](https://modrinth.com/mod/misc-mining): hard → partial
- [letterblock](https://modrinth.com/mod/letterblock): hard → error
- [Ent's Copper Rails](https://modrinth.com/mod/ents-copper-rails): partial → easy
- [QuickGlance](https://modrinth.com/mod/quickglance): partial → easy
- [AutoFly](https://modrinth.com/mod/autofly): easy → partial
- [QuickPing](https://modrinth.com/mod/quickping-ash): hard → error
- [MineSino](https://modrinth.com/mod/minesino): hard → easy
- [Tab Name Dimmer](https://modrinth.com/mod/tab-name-dimmer): partial → easy
- [Falensa Enchants](https://modrinth.com/mod/falensa-enchants): hard → fully portable with Hopper
- [Midi Player: Brass Edition](https://modrinth.com/mod/midi-player-brass-edition): partial → easy
- [LMT](https://modrinth.com/mod/lmt): partial → easy
- [Enchantment Broker](https://modrinth.com/mod/enchantment-broker): partial → easy
- [Laser Excavator](https://modrinth.com/mod/laser-excavator): hard → partial
- [Music to my Ears](https://modrinth.com/mod/music-to-my-ears): partial → easy
- [Window to Reality](https://modrinth.com/mod/window-to-reality): partial → hard
- [[SSCL] Smile's Simple Config Library](https://modrinth.com/mod/sscl): partial → easy
- [More Debug Info!](https://modrinth.com/mod/moref3): partial → hard
- [Alignment Keys](https://modrinth.com/mod/alignment-keys): partial → easy
- [Lous temperature](https://modrinth.com/mod/lous-temperature): hard → error
- [Teyvat Cartographia](https://modrinth.com/mod/teyvat-cartographia): hard → partial
- [API Bridge](https://modrinth.com/mod/api-bridge): hard → easy
- [Pocket Tunes](https://modrinth.com/mod/pocket-tunes): partial → easy
- [Cukkoo's Quality of Life](https://modrinth.com/mod/cukkoos-quality-of-life): easy → hard
- [RemoveDeepDark](https://modrinth.com/mod/removedeepdark): partial → easy
- [Missingno Fix](https://modrinth.com/mod/missingno-fix): hard → partial
- [Super Drag Drop](https://modrinth.com/mod/superdragdrop): partial → easy
- [unlimited sign text](https://modrinth.com/mod/unlimitedsigntext): hard → easy
- [Copper Blocker](https://modrinth.com/mod/copper-blocker): partial → easy
- [Jabs Fixed Enchanting](https://modrinth.com/mod/jabs-fixed-enchanting): partial → hard
- [Refreshed Advancements](https://modrinth.com/mod/refreshed-advancements): partial → easy
- [Miner Creepers](https://modrinth.com/mod/miner-creepers): easy → hard
- [Talking mobs](https://modrinth.com/mod/talking-mobs): hard → easy
- [Clear Bobber](https://modrinth.com/mod/clear-bobber): partial → easy
- [World Share](https://modrinth.com/mod/share-world): partial → easy
- [Dandruff](https://modrinth.com/mod/dandruff): easy → partial
- [OldEndGen (end rings)](https://modrinth.com/mod/oldendgen): partial → easy
- [old-gui](https://modrinth.com/mod/old-gui): partial → hard
- [Caustics](https://modrinth.com/mod/caustics): hard → partial
- [Faster Minecarts 69](https://modrinth.com/mod/faster-minecarts-69): partial → easy
- [Faerie Realm](https://modrinth.com/mod/faerie-realm): partial → easy
- [Hide Downgrade Warning](https://modrinth.com/mod/hide-downgrade-warning): hard → error
- [CTD Screenie](https://modrinth.com/mod/ctd-screenie): hard → easy
- [I hate trophy fishing](https://modrinth.com/mod/i-hate-trophy-fishing): hard → partial
- [Mending Tracker](https://modrinth.com/mod/mending-tracker): easy → hard
- [CopyPasteBooks](https://modrinth.com/mod/copypastebooks): partial → easy
- [Cheaper glass bottles](https://modrinth.com/mod/cheaper-glass-bottles): hard → fully portable with Hopper
- [New Treasure Maps](https://modrinth.com/mod/new-treasure-maps): easy → hard
- [Leadlight](https://modrinth.com/mod/leadlight): partial → easy
- [WorldTweaker](https://modrinth.com/mod/worldtweaker): partial → easy
- [Warped Wart](https://modrinth.com/mod/warped-wart): easy → hard
- [Cozy Campfire](https://modrinth.com/mod/cozy-campfire-sincerelyuq): hard → fully portable with Hopper
- [Loot Protection](https://modrinth.com/mod/loot-protection): partial → easy
- [Mod Menu Click Sound Fix](https://modrinth.com/mod/mod-menu-click-sound-fix): partial → easy
- [SerendiModGuarder](https://modrinth.com/mod/serendimodguarder): partial → easy
- [MyChatEmotes](https://modrinth.com/mod/mychatemotes): hard → easy
- [AutoPlayer](https://modrinth.com/mod/autoplayer): hard → easy
- [Resin Gun](https://modrinth.com/mod/resin-gun): hard → fully portable with Hopper
- [Don't Break Straw Beds](https://modrinth.com/mod/dont-break-straw-beds): partial → easy
- [Smaller Maps](https://modrinth.com/mod/smaller-maps): partial → easy
- [Player Skin Extension-ETF](https://modrinth.com/mod/player_skin_extension-etf): partial → easy
- [LocalCape](https://modrinth.com/mod/local-cape): partial → easy
- [MicroTimingReplay](https://modrinth.com/mod/microtimingreplay): partial → easy
- [Aqua Aspect](https://modrinth.com/mod/aqua-aspect): hard → fully portable with Hopper
- [Harder than Hard](https://modrinth.com/mod/harder-than-hard): partial → easy
- [Blacksmith's Library](https://modrinth.com/mod/blacksmiths-library): hard → fully portable with Hopper
- [Start Reroll](https://modrinth.com/mod/start-reroll): partial → easy
- [Discify](https://modrinth.com/mod/discify-2): partial → easy
- [ImproveMyMenus](https://modrinth.com/mod/improvemymenus): partial → hard
- [Jabs Fixed World and UI](https://modrinth.com/mod/jabs-fixed-world-and-ui): partial → hard
- [Cheaper Spyglasses](https://modrinth.com/mod/cheaper-spyglasses): hard → fully portable with Hopper
- [Player Golems](https://modrinth.com/mod/player-golems): partial → easy
- [SimpleEyeLine](https://modrinth.com/mod/simpleeyeline): partial → easy
- [Emeralds to Rubies](https://modrinth.com/mod/emeralds-to-rubies): hard → error
- [Zombification Potion](https://modrinth.com/mod/zombification-potion): partial → easy
- [Fab's Server Tweaks](https://modrinth.com/mod/fabs-server-tweaks): partial → hard
- [Axolotl Bucket Fix](https://modrinth.com/mod/axolotl-bucket-fix-enc): partial → easy
- [Easy Item Positions](https://modrinth.com/mod/easy-item-positions): hard → partial
- [Frappé](https://modrinth.com/mod/frappe): hard → partial
- [Mistborn Curios](https://modrinth.com/mod/mistborn-curios): hard → partial
- [Mediumcore Gamemode](https://modrinth.com/mod/mediumcore-gamemode): partial → hard
- [Mac Integration](https://modrinth.com/mod/mac-integration): partial → hard
- [LumaClear](https://modrinth.com/mod/lumaclear): partial → easy
- [Singleplayer Anticheat](https://modrinth.com/mod/singleplayer-anticheat): partial → easy
- [ParticleResizer](https://modrinth.com/mod/particleresizer): partial → error
- [Subtly Wild](https://modrinth.com/mod/subtly-wild): partial → hard
- [Tiny Ghasts](https://modrinth.com/mod/tiny-ghasts): partial → hard
- [BetterChat](https://modrinth.com/mod/better_chat): easy → hard
- [Hopper Filter](https://modrinth.com/mod/hopper-filter-1zidy3bc): hard → error
- [QuietFrame](https://modrinth.com/mod/quietframe): easy → hard
- [Connector Recipe Bridge](https://modrinth.com/mod/connector-recipe-bridge): partial → easy
- [BenchBurner](https://modrinth.com/mod/benchburner): hard → error
- [Freecam (MoonVale)](https://modrinth.com/mod/freecam-moonvale): partial → easy
- [Command Pouch](https://modrinth.com/mod/command-pouch): partial → easy
- [Jabs Fixed Mobs and Blocks](https://modrinth.com/mod/jabs-fixed-mobs-and-blocks): partial → hard
- [Hardcore Additions](https://modrinth.com/mod/snakich-hardcore-additions): partial → easy
- [LetMeSymlink (Resource Packs)](https://modrinth.com/mod/letmesymlinkresourcepacks): hard → easy
- [Custom GUI Resizer](https://modrinth.com/mod/custom-gui-size): hard → easy
- [LegacySneak](https://modrinth.com/mod/legacysneak): partial → hard
- [Villager Lead](https://modrinth.com/mod/villager-lead): partial → easy
- [Vexo](https://modrinth.com/mod/vexo-mod): hard → partial
- [Quick Switch (S,W)](https://modrinth.com/mod/quick-switch-sw): partial → easy
- [Retrospect · Dimensions](https://modrinth.com/mod/retrospect-dimensions): hard → easy
- [Entangled Chests](https://modrinth.com/mod/entangled-chests): partial → easy
- [Enchanting - Chiseled](https://modrinth.com/mod/enchanting-chiseled): partial → easy
- [Bricks N' Blocks](https://modrinth.com/mod/bricks-n-blocks): partial → easy
- [Meshify](https://modrinth.com/mod/meshify): partial → easy
- [Spore Nexus](https://modrinth.com/mod/spore-nexus): partial → easy
- [Day Bed](https://modrinth.com/mod/day_night_bed): partial → easy
- [Hitbox Focus](https://modrinth.com/mod/hitbox-focus): partial → easy
- [Command Whisperer](https://modrinth.com/mod/command-whisperer): partial → easy
- [Bucket of Ender Dragon](https://modrinth.com/mod/bucket-of-ender-dragon): partial → easy
- [StaticProperties](https://modrinth.com/mod/staticproperties): partial → easy
- [LeftRightInventory](https://modrinth.com/mod/leftrightinventory): partial → easy
- [Inconvenient Inventory](https://modrinth.com/mod/inconvenient-inventory): partial → easy
- [Craftable Light Blocks](https://modrinth.com/mod/craftable-light-blocks-von_to): partial → easy
- [Sherd Stories](https://modrinth.com/mod/sherd-stories): partial → easy
- [Item Frame Anywhere](https://modrinth.com/mod/item-frame-anywhere): partial → easy
- [MCCI Tweaks](https://modrinth.com/mod/mcci-tweaks): partial → easy
- [creative-hit-mod](https://modrinth.com/mod/creative-hit-mod): hard → error
- [DoubaoAI](https://modrinth.com/mod/doubaoai): partial → hard
- [Craftrock](https://modrinth.com/mod/craftrock): hard → error
- [Spear Skeletons](https://modrinth.com/mod/spear-skeletons): hard → easy
- [MinePaperEngine](https://modrinth.com/mod/minepaper-engine): partial → easy
- [Blue...](https://modrinth.com/mod/blue...): partial → easy
- [Placeable Maps](https://modrinth.com/mod/placeable-maps): partial → easy
- [Durable Sponges](https://modrinth.com/mod/durable-sponges): partial → easy
- [Loquat Madness](https://modrinth.com/mod/loquat-madness): partial → easy
- [PlayerActionLogger (PAL)](https://modrinth.com/mod/playeractionlogger): easy → hard
- [Trade School](https://modrinth.com/mod/tradeschool): partial → easy
- [Bodyguard Reinvented](https://modrinth.com/mod/bodyguard-reinvented): partial → easy
- [Block Tales Discs](https://modrinth.com/mod/block-tales-discs): partial → easy
- [Date Your Ponies](https://modrinth.com/mod/dyp): partial → easy
- [Bouncy as a Sulfur Cube](https://modrinth.com/mod/bouncy-as-a-sulfur-cube): hard → fully portable with Hopper
- [BetterChatReborn](https://modrinth.com/mod/betterchatreborn): partial → hard
- [TitleMenuFix](https://modrinth.com/mod/titlemenufix): partial → easy
- [Stacked Actionbar Messages](https://modrinth.com/mod/stacked-actionbar-messages): easy → partial
- [PetMod](https://modrinth.com/mod/petmod): easy → hard
- [Shulker Stalker](https://modrinth.com/mod/shulkerstalker): partial → easy
- [No Elytra Flight](https://modrinth.com/mod/better-no-elytra-flight): hard → easy
- [Only Silk Touch Ender Chest](https://modrinth.com/mod/only-silk-touch-ender-chest): hard → error
- [Crossy Blocks](https://modrinth.com/mod/crossyblocks): hard → easy
- [The World Has Achievements](https://modrinth.com/mod/the-world-has-achievements): partial → easy
- [Linked Vanilla Chests](https://modrinth.com/mod/linked-vanilla-chests): partial → easy
- [Intrinsic](https://modrinth.com/mod/intrinsic): hard → easy
- [Tepox Trade Cycler](https://modrinth.com/mod/tepox-trade-cycler): partial → easy
- [Amber](https://modrinth.com/mod/amber-fork): hard → partial
- [Tea Paradise](https://modrinth.com/mod/tea-paradise): partial → easy
- [TNT Optimiser](https://modrinth.com/mod/tntoptimiser): partial → easy
- [Omnixerio Building](https://modrinth.com/mod/omnixerio-building): partial → easy
- [Modern port of ToolTip Fix](https://modrinth.com/mod/modern-port-of-tooltip-fix): partial → easy
- [Game Mod](https://modrinth.com/mod/game_mod): hard → error
- [Christmas Jolly 2026](https://modrinth.com/mod/xmasjolly26): partial → hard
- [GIF Screenshots](https://modrinth.com/mod/gif-screenshots): hard → easy
- [Bundle Tab](https://modrinth.com/mod/bundle-tab): partial → easy
- [Ghost Sky](https://modrinth.com/mod/ghost-sky): partial → hard
- [Rebased Numbers](https://modrinth.com/mod/rebased_numbers): partial → easy
- [Better Game Rules](https://modrinth.com/mod/better-game-rules): partial → hard
- [All The Logs](https://modrinth.com/mod/all-the-logs): hard → partial
- [Darkness Engine](https://modrinth.com/mod/darkness-engine): partial → easy
- [Dimension Level Weather](https://modrinth.com/mod/dimension-level-weather): partial → easy
- [Death Note MC](https://modrinth.com/mod/death-note-mc): easy → partial
- [Maces+](https://modrinth.com/mod/maces-plus): partial → easy
- [Universal Voice Chat](https://modrinth.com/mod/uvc): partial → easy
- [P&Z x LambDynamicLigths](https://modrinth.com/mod/pz-compatibility-with-lamb): hard → partial
- [Biome in a Bottle](https://modrinth.com/mod/biomemancy): partial → easy
- [Exchange](https://modrinth.com/mod/exchange): partial → hard
- [Better Than Boats](https://modrinth.com/mod/better_than_boats): partial → easy
- [Suppressed](https://modrinth.com/mod/suppressed): partial → hard
- [Brewing Insight](https://modrinth.com/mod/brewing-insight): partial → easy
- [No See Through Text Displays](https://modrinth.com/mod/no-see-through-text-displays): partial → easy
- [Alternate Dimension](https://modrinth.com/mod/alternatedimension): hard → partial
- [Reap](https://modrinth.com/mod/reap): partial → easy
- [Loomed Cushions](https://modrinth.com/mod/loomed-cushions): partial → easy
- [Mod List Packet Disabler](https://modrinth.com/mod/mod-list-packet-disabler): partial → easy
- [No-Fly Zone](https://modrinth.com/mod/noflyzone): partial → easy
- [fishstiz' Game Rules](https://modrinth.com/mod/fishstiz-gamerules): partial → hard
- [Just Enough Fire!](https://modrinth.com/mod/just-enough-fire): partial → easy
- [Dark Universe](https://modrinth.com/mod/dark-universe): hard → easy
- [Pocket Mansion](https://modrinth.com/mod/pocket-mansion): easy → hard
- [Resume](https://modrinth.com/mod/resume): hard → easy
- [F3 Editor](https://modrinth.com/mod/f3-editor): partial → hard
- [FlowRanks](https://modrinth.com/mod/flowranks): hard → error
- [BearMetal Carts](https://modrinth.com/mod/bearmetal-carts): partial → easy
- [Mods Updater](https://modrinth.com/mod/mods_updater): partial → easy
- [Auto block crafter](https://modrinth.com/mod/auto-block-crafter-mod): hard → easy
- [Invisible Item Frames](https://modrinth.com/mod/invisible-item-frames-von_to): partial → easy
- [Simulated Apothic Spawners](https://modrinth.com/mod/simulated-apothic-spawners): partial → hard
- [Oxaze](https://modrinth.com/mod/oxaze): partial → easy
- [Craftable honey bottles](https://modrinth.com/mod/craftable-honey-bottles): hard → fully portable with Hopper
- [Client Entities Lib](https://modrinth.com/mod/client-entities): partial → easy
- [Highlight 'em all](https://modrinth.com/mod/highlight-em-all): partial → easy
- [Cleanshot, No F1.](https://modrinth.com/mod/cleanshot-no-f1.): hard → error
- [Mellifera](https://modrinth.com/mod/mellifera): partial → easy
- [Configurable Sponge](https://modrinth.com/mod/configurable-sponge): hard → partial
- [Magic Bell (Terraria's Magic Mirror)](https://modrinth.com/mod/magic-bell-mirror-mod): hard → fully portable with Hopper
- [MChangeHighlighter](https://modrinth.com/mod/mchangehighlighter): hard → easy
- [Riffle](https://modrinth.com/mod/riffle): partial → easy
- [Ants, Ants and more Ants](https://modrinth.com/mod/ants-ants-and-more-ants): hard → easy
- [Stream Chat Overlay](https://modrinth.com/mod/sco): hard → easy
- [GTB Tab Stats](https://modrinth.com/mod/gtb-tab-stats): partial → easy
- [Smooth Screens](https://modrinth.com/mod/smooth-screens): partial → easy
- [World Date Formatter](https://modrinth.com/mod/world-date-formatter): partial → easy
- [QuestBridge](https://modrinth.com/mod/questbridge): partial → easy
- [The Start Mod](https://modrinth.com/mod/the-start-mod): partial → easy
- [Waypoints Vanillafied](https://modrinth.com/mod/waypoints-vanillafied): partial → easy
- [Locatix](https://modrinth.com/mod/locatix): easy → hard
- [Balance Silverfishes](https://modrinth.com/mod/balance-silverfishes): hard → fully portable with Hopper
- [XRush](https://modrinth.com/mod/xrush): partial → hard
- [Milkable Ghast](https://modrinth.com/mod/milkable-ghast): partial → easy
- [Better Safe Bed modern port](https://modrinth.com/mod/better-safe-bed-modern-port): partial → easy
- [What Is He Doing? (Discord Webhook)](https://modrinth.com/mod/what-is-he-doing): hard → partial
- [TCE: Unofficial Port](https://modrinth.com/mod/tce-unofficial-port): hard → fully portable with Hopper
- [True Seed Randomizer](https://modrinth.com/mod/true-seed-randomizer): partial → easy
- [Stairstone](https://modrinth.com/mod/stairstone): partial → easy
- [Hide filled sulfurcubes](https://modrinth.com/mod/hide-filled-sulfurcubes): hard → fully portable with Hopper
- [Better Blood Moon](https://modrinth.com/mod/better-blood-moon): hard → easy
- [Forbidden Portals](https://modrinth.com/mod/forbidden-portals): partial → easy
- [Classic Potion+](https://modrinth.com/mod/classic-potion): hard → error
- [RegionCast](https://modrinth.com/mod/regioncast): hard → easy
- [Zap's Model Only Resources](https://modrinth.com/mod/zmor): partial → easy
- [adaptive advancements](https://modrinth.com/mod/adaptive-advancements): hard → partial
- [Dynamic Chests](https://modrinth.com/mod/dynamic-chests): easy → partial
- [Cauldron Thaw](https://modrinth.com/mod/cauldron-thaw): partial → easy
- [Consistent Quartz and Amethyst](https://modrinth.com/mod/consistent-quartz): partial → easy
- [DIfficulty Overhaul](https://modrinth.com/mod/difficulty-overhaul): partial → hard
- [Radium Scoreboard Spoofer](https://modrinth.com/mod/radium-scoreboard-spoofer): partial → easy
- [Heavy Cannonworks](https://modrinth.com/mod/heavy-cannonworks): hard → fully portable with Hopper
- [Cursed Compass](https://modrinth.com/mod/cursed-compass): partial → easy
- [Sound Mixer](https://modrinth.com/mod/sound-mixer): partial → easy
- [LD Particles](https://modrinth.com/mod/ld-particles): partial → easy
- [Ender Tools](https://modrinth.com/mod/ender-tools): easy → hard
- [Fool's Barrel](https://modrinth.com/mod/foolsbarrel): hard → fully portable with Hopper
- [Biome Grid Viewer](https://modrinth.com/mod/bgv): hard → easy
- [Copper Golems: Mend ’Em & Send ’Em](https://modrinth.com/mod/copper-golems-mend-em-send-em): partial → easy
- [RedBandna's Fixed](https://modrinth.com/mod/redbandnas-fixed): partial → hard
- [Pangu Spacing](https://modrinth.com/mod/pangu-spacing): partial → hard
- [Arca1n's Pacifist Nightmare](https://modrinth.com/mod/arca1ns-pacifist-nightmare): partial → easy
- [NonUpdateReForged](https://modrinth.com/mod/nonupdatereforged): hard → error
- [I Wanna Spawn There](https://modrinth.com/mod/i-wanna-spawn-there): easy → hard
- [Gourmand](https://modrinth.com/mod/gourmand): partial → hard
- [Happy Ghast Pro](https://modrinth.com/mod/happy-ghast-pro): partial → easy
- [Better Trim Tooltips modern port](https://modrinth.com/mod/better-trim-tooltips-modern-port): partial → easy
- [Notch's Versioning](https://modrinth.com/mod/notchs-versioning): hard → partial
- [Polite Creeper](https://modrinth.com/mod/polite-creeper): easy → hard
- [Frog Eat Any Entity](https://modrinth.com/mod/frog-eat-any-entity): partial → easy
- [Hypixel Old Symbols](https://modrinth.com/mod/hypixel-old-symbols): hard → easy
- [Solid Cubes](https://modrinth.com/mod/solid-cubes): hard → easy
- [Feature Remover](https://modrinth.com/mod/feature-remover): partial → easy
- [Who Provide This Keybind?](https://modrinth.com/mod/who-provide-this-keybind): partial → easy
- [Beacon Blocker](https://modrinth.com/mod/beacon-blocker): partial → easy
- [Toggle Chat Mod](https://modrinth.com/mod/toggle-chat-mod): partial → easy
- [Panorium](https://modrinth.com/mod/panorium): hard → easy
- [Zoberr's Overhaul](https://modrinth.com/mod/zoberrstoolsandarmour): hard → error
- [Forged In Damasucs (Now on 1.21.1)](https://modrinth.com/mod/forged-in-damasucs): partial → easy
- [chikiwapis-economy](https://modrinth.com/mod/chikiwapis-economy): partial → easy
- [Genie Lamp Unofficial  port](https://modrinth.com/mod/genie-lamp-1.21.1-neoforge-port): partial → easy
- [Ancient Tomes](https://modrinth.com/mod/ancient_tomes): partial → easy
- [Polypore](https://modrinth.com/mod/polypore): partial → easy
- [Extra Enchantry](https://modrinth.com/mod/extra-enchantry): partial → easy
- [Purge Chat Rectangle](https://modrinth.com/mod/purge_chat_rectangle): hard → partial
- [Shareware Vision](https://modrinth.com/mod/shareware): partial → hard
- [Durability Minus](https://modrinth.com/mod/durability-minus): partial → easy
- [Handy Tables](https://modrinth.com/mod/handy-tables): partial → easy
- [FastCraft](https://modrinth.com/mod/fastcraftmod): partial → easy
- [Disable Command History](https://modrinth.com/mod/disable-command-history): partial → hard
- [WorldVault](https://modrinth.com/mod/worldvault): partial → easy
- [Underground Beacon](https://modrinth.com/mod/underground-beacon): partial → easy
- [Scyap's Fog Begone Mod](https://modrinth.com/mod/scyap-fog-begone-mod): easy → partial
- [Assorted 8-Bit Mobs](https://modrinth.com/mod/assorted-8-bit-mobs): partial → hard
- [ThrowAnything - mod](https://modrinth.com/mod/throwanything-mod): partial → easy
- [XPlicious](https://modrinth.com/mod/xplicious): partial → easy
- [Block Image Renderer](https://modrinth.com/mod/block-image-renderer): hard → easy
- [Fireside](https://modrinth.com/mod/fireside): partial → easy
- [Skyblock Itemtracker](https://modrinth.com/mod/skyblock-itemtracker): hard → error
- [Winter Wonderland](https://modrinth.com/mod/winter-dimensions): hard → easy
- [Iron Quarry](https://modrinth.com/mod/iron-quarry): hard → partial
- [Chicharrones](https://modrinth.com/mod/chicharrones): partial → easy
- [Smart Maid](https://modrinth.com/mod/smartmaid): partial → hard
- [Ghast Glide](https://modrinth.com/mod/ghast-glide): partial → hard
- [Community Fluid API](https://modrinth.com/mod/community-fluid-api): hard → partial
- [RegSyncFix Reborn](https://modrinth.com/mod/regsyncfix-reborn): hard → easy
- [Pet Harness](https://modrinth.com/mod/pet-harness): partial → easy
- [QuickClock](https://modrinth.com/mod/quickclock): hard → error
- [Display Shelves](https://modrinth.com/mod/display-shelves): partial → easy
- [Better Health Indicators](https://modrinth.com/mod/better-health-indicators): hard → easy
- [Despawn Blink](https://modrinth.com/mod/despawn-blink): partial → easy
- [Legacy Logo](https://modrinth.com/mod/legacy-logo): partial → easy
- [VoidWeaverMod](https://modrinth.com/mod/voidweavermod): partial → hard
- [GBM](https://modrinth.com/mod/gbm): hard → partial
- [Tater](https://modrinth.com/mod/tater): partial → easy
- [Ender Undertow](https://modrinth.com/mod/ender-undertow): partial → easy
- [ServerPresets](https://modrinth.com/mod/serverpresets): hard → partial
- [SpecialModelLoader Updated](https://modrinth.com/mod/specialmodelloader-updated): hard → partial
- [SpideySense](https://modrinth.com/mod/spideysense): hard → partial
- [SmartScreenshot](https://modrinth.com/mod/smartscreenshot): hard → error
- [Improved Advancements Screen](https://modrinth.com/mod/improved-advancements-screen): partial → easy
- [Real18](https://modrinth.com/mod/real18): partial → easy
- [Hostility Staff](https://modrinth.com/mod/hostility-staff): hard → easy
- [Doze](https://modrinth.com/mod/doze-by-banci): partial → easy
- [ViewMap](https://modrinth.com/mod/viewmap): partial → easy
- [Insanity Difficulty](https://modrinth.com/mod/insanity-difficulty): partial → hard
- [Exodus 14:26 (Fork of Exodus 14:27)](https://modrinth.com/mod/exodus-14-26): hard → easy
- [Bloody Name Tag](https://modrinth.com/mod/bloody-name-tag): partial → easy
- [deterministic-enchanting](https://modrinth.com/mod/deterministic-enchanting): partial → easy
- [Clock Mod](https://modrinth.com/mod/clock-mod): easy → partial
- [InfectCraft](https://modrinth.com/mod/infectcraft): partial → easy
- [Reductive](https://modrinth.com/mod/reductive): partial → easy
- [67 Mod](https://modrinth.com/mod/mod-67): partial → hard
- [Map+](https://modrinth.com/mod/mapplus): partial → easy
- [The OverWiki](https://modrinth.com/mod/the-overwiki): hard → easy
- [MC-307012-Fix (Legacy)](https://modrinth.com/mod/mc-307012-fix): partial → easy
- [Compass Rework](https://modrinth.com/mod/compass-rework): hard → fully portable with Hopper
- [Durability Percentage](https://modrinth.com/mod/durability-percentage): partial → easy
- [Polychrome](https://modrinth.com/mod/polychrome-terrxrize): hard → easy
- [Graves and Golems](https://modrinth.com/mod/graves-and-golems): partial → easy
- [old Elytra recipe](https://modrinth.com/mod/old-elytra-recipe): hard → fully portable with Hopper
- [InGameBlocks](https://modrinth.com/mod/ingameblocks): easy → hard
- [Tums](https://modrinth.com/mod/tums): partial → hard
- [Behind The Blood...](https://modrinth.com/mod/behind-the-blood...): hard → easy
- [MobWalk](https://modrinth.com/mod/mobwalk): hard → partial
- [Wheelbarrow Forked](https://modrinth.com/mod/wheelbarrow-forked): easy → hard
- [Crazymotives](https://modrinth.com/mod/crazymotives): partial → easy
- [Copper Golem: Speed Upgrades](https://modrinth.com/mod/copper-golem-speed-upgrades): partial → easy
- [Stable Foundation](https://modrinth.com/mod/stable-foundation): partial → easy
- [Snaptapmod](https://modrinth.com/mod/snaptap-for-minecraft): partial → easy
- [Unbreakable Resource Packs](https://modrinth.com/mod/unbreakable-resource-packs): hard → partial
- [One More Dungeon](https://modrinth.com/mod/one-more-dungeon): partial → easy
- [Origins of Life](https://modrinth.com/mod/origins-of-life): partial → easy
- [mc_mod-hp-output](https://modrinth.com/mod/mc_mod-hp-output): hard → error
- [Biome Picker](https://modrinth.com/mod/biome-picker): partial → easy
- [Marshmallow man](https://modrinth.com/mod/marshmallow-man): partial → easy
- [Growly](https://modrinth.com/mod/growly): partial → easy
- [whops](https://modrinth.com/mod/whops): partial → hard
- [Yonder](https://modrinth.com/mod/yonder): hard → partial
- [Creeper warning](https://modrinth.com/mod/creeper-warning-gtgmc8): easy → hard
- [Lost In Time](https://modrinth.com/mod/lostintime): partial → hard
- [Portable Jukebox](https://modrinth.com/mod/portablejukebox): partial → easy
- [AutoSoup](https://modrinth.com/mod/autosoup): partial → easy
- [Enchanted Golden Apple Crafting And Achievement 附魔金苹果合成与成就](https://modrinth.com/mod/egac): hard → fully portable with Hopper
- [Mercenaries](https://modrinth.com/mod/mercenaries): partial → easy
- [Jukebox 360°](https://modrinth.com/mod/jukebox360): easy → hard
- [Totem Stack: Make totems of undying stack to 16](https://modrinth.com/mod/jahus-totem-stack): partial → easy
- [Bauen](https://modrinth.com/mod/bauen): partial → easy
- [Esprits Mod](https://modrinth.com/mod/esprits-mod): partial → easy
- [GeckoBoyArrowTweaks](https://modrinth.com/mod/geckoboyarrowtweaks): partial → easy
- [Halcyon map](https://modrinth.com/mod/halcyon-map): hard → partial
- [神界传说 | Legend of Divine Realm](https://modrinth.com/mod/shenjiechuanshuo): hard → easy
- [plants and zombies extension](https://modrinth.com/mod/plants-and-zombies-extension): hard → partial
- [Vertical slabs for everyone](https://modrinth.com/mod/vertical-slabs-for-everyone): partial → easy
- [BirbAddons](https://modrinth.com/mod/birbaddons): hard → easy
- [Rusty Badlands](https://modrinth.com/mod/rusty-badlands): partial → easy
- [Deep Pockets Enchant](https://modrinth.com/mod/deep-pockets-enchant): partial → easy
- [Ryzen 4070](https://modrinth.com/mod/ryzen-4070): partial → hard
- [NoString](https://modrinth.com/mod/nostrings): partial → easy
- [Sunflower](https://modrinth.com/mod/sunflower-_eeast): partial → easy
- [Alt Gr(eatness)](https://modrinth.com/mod/alt-greatness): hard → error
- [Journaling](https://modrinth.com/mod/journaling): partial → easy
- [MC Wiki Mod](https://modrinth.com/mod/minecraft-wiki-mod): hard → partial
- [SimpleChatEmotes](https://modrinth.com/mod/simple-chat-emotes): hard → easy
- [Evolution Tier Tagger](https://modrinth.com/mod/evolution-tier-tagger): hard → error
- [Functional Slabs](https://modrinth.com/mod/functional-slabs): partial → easy
- [Client Side Inventory Filter](https://modrinth.com/mod/client-side-inventory-filter): partial → easy
- [Your Colorblindness](https://modrinth.com/mod/your-colorblindness): hard → easy
- [Re-Inverted Hotbar Scroll](https://modrinth.com/mod/reinverted-scroll): hard → easy
- [Living Oceans](https://modrinth.com/mod/living-oceans): partial → easy
- [RecipeBookPlus](https://modrinth.com/mod/recipebookplus): partial → easy
- [BetterOverworld](https://modrinth.com/mod/betteroverworld): partial → hard
- [Magnet Enchant](https://modrinth.com/mod/magnet-enchant): partial → easy
- [QuickCompass](https://modrinth.com/mod/quickcompass): hard → error
- [Blast Travel: Enhanced](https://modrinth.com/mod/blast-travel-enhanced): easy → hard
- [DoomLikeDungeons](https://modrinth.com/mod/doomlikedungeons): partial → easy
- [Chroma Text](https://modrinth.com/mod/chroma-text): partial → hard
- [Weirdo-Mod](https://modrinth.com/mod/weirdo-mod): partial → easy
- [Mod Disabler](https://modrinth.com/mod/mod-disabler): hard → easy
- [TrashCan Utilities](https://modrinth.com/mod/trashcan-utilities): partial → easy
- [CapeCanvas](https://modrinth.com/mod/capecanvas): hard → easy
- [CloseButton](https://modrinth.com/mod/closebutton): partial → easy
- [Luminance Enchantment](https://modrinth.com/mod/luminance-enchantment): partial → easy
- [PortalButtons](https://modrinth.com/mod/portalbuttons): partial → easy
- [The Landmine](https://modrinth.com/mod/the-landmine): partial → easy
- [More Pumpkin Variants](https://modrinth.com/mod/more-pumpkin-variants): partial → easy
- [City Buses: Automobility Unofficial Port](https://modrinth.com/mod/city-buses-automobility): hard → partial
- [Easy Craftable Barriers](https://modrinth.com/mod/easy-craftable-barriers): hard → fully portable with Hopper
- [KnolPower Coin Systeem](https://modrinth.com/mod/knolpower-coin-systeem): partial → easy
- [Don't Break My Straw Bed! (Straw Bed Overhaul)](https://modrinth.com/mod/straw-bed-overhaul): partial → easy
- [Extravachanted](https://modrinth.com/mod/extravachanted): partial → easy
- [Escortation MC](https://modrinth.com/mod/escortation-mc): partial → hard
- [Hanging Horses](https://modrinth.com/mod/hanginghorses): hard → easy
- [Datapack Viewer](https://modrinth.com/mod/datapack-viewer): partial → hard
- [Chunk Forward Wind](https://modrinth.com/mod/chunk-forward-wind): partial → easy
- [talium](https://modrinth.com/mod/taliummc): partial → hard
- [Spawner Upgrades](https://modrinth.com/mod/spawnerupgrades): partial → easy
- [KarmancosGen 2.5](https://modrinth.com/mod/karmancosgen-2.5): hard → error
- [Carpet Masks](https://modrinth.com/mod/carpet-masks): partial → hard
- [Mount Opacity](https://modrinth.com/mod/mount-opacity): partial → easy
- [RoadMap](https://modrinth.com/mod/road-map): hard → easy
- [Matter Manipulator Reborn](https://modrinth.com/mod/matter-manipulator-reborn): hard → partial
- [Бурмалдинский Язык](https://modrinth.com/mod/burmaldynskyy): hard → easy
- [CHzK](https://modrinth.com/mod/chzk): partial → hard
- [Enderman Head](https://modrinth.com/mod/enderman-head): partial → easy
- [Death Drops](https://modrinth.com/mod/death-drops): partial → easy
- [Chest Highlighter](https://modrinth.com/mod/chest-highlighter): hard → easy
- [Fishing Loot Helper API](https://modrinth.com/mod/fishing-loot-helper-api): partial → easy
- [Lan Server Version](https://modrinth.com/mod/lan-server-version): partial → easy
- [Fusion_420](https://modrinth.com/mod/fusion_420): partial → easy
- [TinyInfo](https://modrinth.com/mod/tinyinfo): partial → easy
- [BetterImage2Map](https://modrinth.com/mod/betterimage2map): hard → partial
- [Potions Plus](https://modrinth.com/mod/potions-plus): hard → easy
- [hypfix307012fix](https://modrinth.com/mod/hypfix307012fix): partial → easy
- [Mattt Donalds - Combined](https://modrinth.com/mod/mattt-donalds-combined): hard → fully portable with Hopper
- [Tanya's EchoDepth](https://modrinth.com/mod/tanyas-echodepth): hard → easy
- [Astria: The Invasion...](https://modrinth.com/mod/astrium): hard → easy
- [Snod's slightly more useful Snow Golems](https://modrinth.com/mod/snod-snow-golems): hard → fully portable with Hopper
- [Tree Resources](https://modrinth.com/mod/resourcetrees): partial → easy
- [Patched](https://modrinth.com/mod/patched-likecapitalism): partial → easy
- [Official Server List](https://modrinth.com/mod/official-server-list): hard → partial
- [MaceQuake](https://modrinth.com/mod/macequake): hard → easy
- [[HSR] Honkai:Star rail Pause Menu](https://modrinth.com/mod/hsr-pause-menu): partial → easy
- [Hide friends button](https://modrinth.com/mod/hide-friends-button): partial → hard
- [Auto sprint fixed](https://modrinth.com/mod/auto-sprint-fixed): easy → partial
- [ZonedClimate](https://modrinth.com/mod/zonedclimate): partial → easy
- [Magmatic Fireflies](https://modrinth.com/mod/magmatic-fireflies): partial → hard
- [Cull Me Please!](https://modrinth.com/mod/cull-me-please): hard → fully portable with Hopper
- [Death Location +](https://modrinth.com/mod/death-location-plus): partial → easy
- [Elytra Drag Renewed](https://modrinth.com/mod/elytradragrenewed): partial → easy
- [Brojang logo](https://modrinth.com/mod/brojang-logo): hard → partial
- [BiomeTunes](https://modrinth.com/mod/biometunes): easy → hard
- [Custom Treasure Maps](https://modrinth.com/mod/custom-treasure-maps-mixxam): partial → easy
- [Salvage](https://modrinth.com/mod/salvage): partial → easy
- [World Origin](https://modrinth.com/mod/world-origin): partial → easy
- [Increased Tool Damage](https://modrinth.com/mod/increased-tool-damage): partial → easy
- [My Melody & Melorite](https://modrinth.com/mod/my-melody-melorite): easy → hard
- [Forever Tools](https://modrinth.com/mod/forever-tools): partial → easy
- [Jukebox Redstone Control](https://modrinth.com/mod/jukebox-redstone-control): partial → easy
- [Fireward](https://modrinth.com/mod/fireward): partial → easy
- [RedStone Soul Lamp](https://modrinth.com/mod/redstone-soul-lamp): partial → easy
- [Qubit Item Patches](https://modrinth.com/mod/qubit-item-patches): partial → easy
- [Eternal Rage](https://modrinth.com/mod/blegh): partial → easy
- [Bedrock Elytra Brake](https://modrinth.com/mod/bedrock-elytra-brake): partial → easy
- [Take Show](https://modrinth.com/mod/take-show): partial → easy
- [Charming Notes](https://modrinth.com/mod/charming-notes): hard → fully portable with Hopper
- [Gamemode1](https://modrinth.com/mod/gamemode1): partial → easy
- [Wildercord](https://modrinth.com/mod/wildercord): partial → hard
- [FarmMergeCraft](https://modrinth.com/mod/farmmergecraft): partial → hard
- [Potion of Flight](https://modrinth.com/mod/potionofflight): partial → easy
- [Lazy Arm Fix](https://modrinth.com/mod/lazy-arm-fix): hard → error
- [Pack Repos](https://modrinth.com/mod/pack-repos): partial → easy
- [Starquest](https://modrinth.com/mod/starquest): partial → easy
- [Faceland Utils](https://modrinth.com/mod/flutils): partial → easy
- [Better Minecarts](https://modrinth.com/mod/better-minecarts-linkered): partial → easy
- [Craft & Block Lock](https://modrinth.com/mod/craft-block-lock): partial → easy
- [Hunters log](https://modrinth.com/mod/hunters-log): hard → easy
- [Submerged Blocks](https://modrinth.com/mod/submerged-blocks): partial → easy
- [Progress Renderer](https://modrinth.com/mod/progress-renderer): hard → easy
- [SimpleCalc](https://modrinth.com/mod/simple_calc): partial → easy
- [Saddle Stack: Make saddles stack to 16](https://modrinth.com/mod/jahus-saddle-stack): partial → easy
- [[RHV] Region History Viewer](https://modrinth.com/mod/region-history-viewer): hard → easy
- [Quick Belt](https://modrinth.com/mod/quick-belt): partial → easy
- [Vanilla Encore](https://modrinth.com/mod/vanilla-encore): hard → easy
- [Nova's Music Mod](https://modrinth.com/mod/novas-music-mod): hard → partial
- [Spy's Core](https://modrinth.com/mod/spys-core): easy → partial
- [Rotten Flesh to Leather](https://modrinth.com/mod/rftl): hard → fully portable with Hopper
- [Riverside Mini: Wooden Trims](https://modrinth.com/mod/riverside-mini-wooden-trims): partial → easy
- [组合药水](https://modrinth.com/mod/combinablepotion): partial → easy
- [EnhancedInteractions](https://modrinth.com/mod/enhancedinteractions): partial → easy
- [Aechronis Essentials](https://modrinth.com/mod/aechronis-essentials): partial → hard
- [Better Tooltips: Durability](https://modrinth.com/mod/bettertooltipsdurability): easy → partial
- [Unobstructive View](https://modrinth.com/mod/unobstructive-view): partial → easy
- [PC and Money Super Scam](https://modrinth.com/mod/pc-and-money-super-scam): hard → easy
- [SnapView](https://modrinth.com/mod/snapview): hard → easy
- [Ravager Warn](https://modrinth.com/mod/ravager-warn): hard → easy
- [Music Disc Stack: Make music discs stackable](https://modrinth.com/mod/jahus-music-disc-stack): partial → easy
- [RokxClient](https://modrinth.com/mod/rokxclient): easy → hard
- [No Farlands Fluid Generation (NFLFG)](https://modrinth.com/mod/nflfg): partial → easy
- [ShulkerGames](https://modrinth.com/mod/shulkergames): partial → easy
- [EnyoMod](https://modrinth.com/mod/enyomod): partial → hard
- [Brick Notifier](https://modrinth.com/mod/brick-notifier): hard → error
- [Server Grid Layout](https://modrinth.com/mod/server-grid-layout): hard → partial
- [Slayer Swords](https://modrinth.com/mod/slayer-swords): partial → easy
- [Tourmaline](https://modrinth.com/mod/tourmaline): partial → easy
- [Phantom Familiars](https://modrinth.com/mod/phantom-familiars): hard → fully portable with Hopper
- [More Bushes](https://modrinth.com/mod/more-bushes): partial → easy
- [Super Simple Currency](https://modrinth.com/mod/supersimplecurrency): hard → partial
- [Builder's Toolkit](https://modrinth.com/mod/builderstoolkit): partial → easy
- [Living Lights](https://modrinth.com/mod/living-lights): partial → hard
- [Everfall](https://modrinth.com/mod/yo-everfall): easy → hard
- [HACKER WOLF](https://modrinth.com/mod/hacker-wolf): hard → easy
- [ShizeesMod](https://modrinth.com/mod/shizeesmod): partial → easy
- [Ether Craft](https://modrinth.com/mod/ether-craft): partial → hard
- [Quick Menu](https://modrinth.com/mod/quickmenu): easy → hard
- [Better Anvils](https://modrinth.com/mod/better-anvils): easy → partial
- [Useful Cotton Candy](https://modrinth.com/mod/useful-cotton-candy): partial → easy
- [SkyCustomizer](https://modrinth.com/mod/skycustomizer): hard → easy
- [MCHOL](https://modrinth.com/mod/mchol): hard → easy
- [Pixel Craft Mod](https://modrinth.com/mod/pixel-craft-mod): hard → partial
- [Happy Day!](https://modrinth.com/mod/happy-day): partial → easy
- [Better Geysers](https://modrinth.com/mod/better-geysers): partial → easy
- [YourCustomHud](https://modrinth.com/mod/yourcustomhud): hard → easy
- [Communal Pets](https://modrinth.com/mod/communal-pets): partial → easy
- [Death Details](https://modrinth.com/mod/death-details): easy → hard
- [Quiet World](https://modrinth.com/mod/quiet-world): partial → easy
- [WorldTime](https://modrinth.com/mod/worldtime-suheckii): partial → easy
- [Lava Fried Chicken](https://modrinth.com/mod/lava-fried-chicken): partial → easy
- [SuperLead](https://modrinth.com/mod/superlead-zhongbai233): partial → hard
- [MinecartRevolution](https://modrinth.com/mod/minecartrevolution): partial → hard
- [bonker's Snowball Fight](https://modrinth.com/mod/bonkers-snowball-fight): partial → easy
- [SkyHarvest](https://modrinth.com/mod/skyharvest): hard → easy
- [Shift Preview](https://modrinth.com/mod/shift-preview): partial → easy
- [Festive Seasons](https://modrinth.com/mod/festive-seasons): hard → partial
- [Blazing Coal](https://modrinth.com/mod/blazing-coal): partial → easy
- [GuiLogger](https://modrinth.com/mod/guilogger): partial → easy
- [Super Storage](https://modrinth.com/mod/super-storage): partial → easy
- [Twinned Effigy](https://modrinth.com/mod/twinned-effigy): partial → easy
- [Real tnt](https://modrinth.com/mod/real-tnt): hard → easy
- [BVengo ModCore](https://modrinth.com/mod/bvengo-modcore): partial → easy
- [Slime Minibiome Deobfuscated](https://modrinth.com/mod/slime-minibiome-deobfuscated): partial → easy
- [BetterInvis](https://modrinth.com/mod/betterinvis): partial → easy
- [Spookiness](https://modrinth.com/mod/spookiness): partial → hard
- [CAdvancements](https://modrinth.com/mod/cadvancements): partial → easy
- [Friendly Creeper](https://modrinth.com/mod/friendly-creeper-akbaqer): partial → hard
- [MintyIRL Planets](https://modrinth.com/mod/mintyirl-planets): partial → easy
- [Recipe Remainders](https://modrinth.com/mod/recipe-remainders): partial → easy
- [Bad Creeper, No Griefing!](https://modrinth.com/mod/bad-creeper-no-griefing): hard → easy
- [CompostableRottenFlesh](https://modrinth.com/mod/compostablerottenflesh): partial → easy
- [Csone Mod](https://modrinth.com/mod/csone-mod): partial → hard
- [Wither Skeleton Tweaks Refabricated](https://modrinth.com/mod/wither-skeleton-tweaks-refabricated): partial → easy
- [Ovomorphosis](https://modrinth.com/mod/ovomorphosis): partial → hard
- [MirrorLib](https://modrinth.com/mod/mirror-lib): partial → easy
- [kv^2 falloff](https://modrinth.com/mod/kv2falloff): partial → easy
- [Checkback](https://modrinth.com/mod/checkback): partial → easy
- [Ardinyo's Dishes](https://modrinth.com/mod/ardinyos-dishes): partial → easy
- [Ill-equipped](https://modrinth.com/mod/ill-equipped): partial → easy
- [Winter Workers](https://modrinth.com/mod/winter-workers): partial → easy
- [InfiniteVersus](https://modrinth.com/mod/infiniteversus): partial → easy
- [Seasons](https://modrinth.com/mod/living-seasons): partial → hard
- [Thin Ice](https://modrinth.com/mod/thin-ice): partial → easy
- [Randomusert's Utils](https://modrinth.com/mod/randomuserts-utils): partial → easy
- [Region Packs](https://modrinth.com/mod/region-packs): hard → partial
- [Monitor Timer Remainder](https://modrinth.com/mod/monitor-timer-remainder): partial → easy
- [Taski: Your Personal Productivity Pal](https://modrinth.com/mod/taski): hard → easy
- [Heliosphere](https://modrinth.com/mod/heliosphere-faileezy): hard → easy
- [Astrocraft: Reborn](https://modrinth.com/mod/astrocraft-reborn): hard → partial

Unknown classes across all mods: 161958 before, 35337 after (126635 fewer).

## Unknown Minecraft, Fabric and NeoForge classes

In how many mods each one comes up, with its members used most.

| Class | Mods | Members used most |
| --- | --- | --- |
| `net.minecraft.server.level.ServerPlayer` | 605 | `startRiding` (49), `onClimbable` (35), `resetLastActionTime` (30), `hasCorrectToolForDrops` (29), `isSwimming` (26), `getAttackStrengthScale` (22) |
| `net.minecraft.server.level.ServerLevel` | 376 | `findFreePosition` (48), `containsAnyLiquid` (28), `getStructureManager` (26), `getFreeMapId` (18), `getData` (17), `hasNearbyAlivePlayer` (17) |
| `net.minecraft.client.multiplayer.ClientPacketListener` | 322 | `getAdvancements` (56), `getCommands` (48), `commandSuggestions` (46), `levels` (35), `searchTrees` (25), `getLevel` (25) |
| `net.minecraft.world.level.Level` | 283 | `hasSignal` (30), `noBlockCollision` (26), `containsAnyLiquid` (24), `globalLevelEvent` (14), `isAreaLoaded` (12), `getData` (12) |
| `net.minecraft.server.MinecraftServer` | 257 | `getStructureManager` (32), `sendSystemMessage` (29), `getSingleplayerProfile` (27), `executeIfPossible` (23), `getPlayerNames` (17), `getMotd` (16) |
| `net.minecraft.world.item.Item` | 199 | `mineBlock` (45), `getUseDuration` (25), `getUseAnimation` (24), `getBarColor` (16), `hashCode` (15), `isBarVisible` (15) |
| `net.minecraft.world.effect.MobEffect` | 159 | `getColor` (60), `addAttributeModifier` (49), `createModifiers` (22), `isInstantenous` (19), `removeAttributeModifiers` (17), `addAttributeModifiers` (13) |
| `net.minecraft.world.entity.PathfinderMob` | 157 | `travel` (26), `canAttack` (16), `getPassengerRidingPosition` (14), `snapTo` (13), `distanceTo` (12), `causeFallDamage` (10) |
| `net.minecraft.client.gui.components.AbstractWidget` | 148 | `isVisible` (85), `setRectangle` (27), `isHoveredOrFocused` (18), `getAlpha` (6), `hashCode` (5), `getCurrentFocusPath` (4) |
| `net.minecraft.world.item.enchantment.EnchantmentHelper` | 130 | `getDamageProtection` (24), `modifyKnockback` (20), `doPostAttackEffectsWithItemSourceOnBreak` (18), `getFishingLuckBonus` (15), `getFishingTimeReduction` (15), `getEnchantmentCost` (14) |
| `net.minecraft.client.gui.Gui` | 127 | `setOverlayMessage` (49), `setTitle` (17), `getGuiTicks` (14), `setTimes` (12), `setSubtitle` (11), `extractDeferredSubtitles` (10) |
| `net.minecraft.client.Camera` | 123 | `getViewRotationProjectionMatrix` (30), `getNearPlane` (26), `<init>` (18), `isPanoramicMode` (16), `getViewRotationMatrix` (15), `yaw` (14) |
| `net.minecraft.client.player.AbstractClientPlayer` | 117 | `isRemoved` (16), `isInvisibleTo` (15), `xOld` (13), `yOld` (13), `zOld` (13), `getAttribute` (9) |
| `net.minecraft.client.server.IntegratedServer` | 114 | `submit` (21), `getAverageTickTimeNanos` (12), `isRunning` (11), `setUsesAuthentication` (8), `getPort` (8), `isShutdown` (6) |
| `net.minecraft.world.level.WorldGenLevel` | 110 | `getRandom` (29), `getHeightmapPos` (25), `addFreshEntityWithPassengers` (23), `getCurrentDifficultyAt` (22), `dimensionType` (7), `getBrightness` (5) |
| `net.minecraft.client.model.player.PlayerModel` | 104 | `<init>` (81), `renderToBuffer` (14), `getHead` (8), `translateToHead` (6), `getArm` (6), `renderType` (4) |
| `net.minecraft.client.gui.Hud` | 103 | `extractDeferredSubtitles` (31), `getDebugOverlay` (22), `setNowPlaying` (13), `getWaypointStyles` (13), `leftHeight` (8), `getCameraPlayer` (5) |
| `net.minecraft.client.animation.KeyframeAnimations` | 102 | `posVec` (102) |
| `net.minecraft.client.multiplayer.PlayerInfo` | 102 | `getGameMode` (69), `showHat` (26), `<init>` (14), `getTabListOrder` (11), `setTabListDisplayName` (6), `hasVerifiableChat` (6) |
| `net.minecraft.stats.Stats` | 102 | `DAMAGE_DEALT` (12), `WALK_ONE_CM` (11), `DAMAGE_BLOCKED_BY_SHIELD` (9), `DAMAGE_TAKEN` (9), `INSPECT_HOPPER` (9), `INTERACT_WITH_SMOKER` (8) |
| `net.minecraft.world.level.chunk.LevelChunk` | 100 | `getInhabitedTime` (19), `findBlocks` (16), `getAllStarts` (14), `getFluidState` (11), `getBiome` (9), `getAllReferences` (9) |
| `net.minecraft.world.level.ServerLevelAccessor` | 99 | `getCurrentDifficultyAt` (37), `canSeeSky` (26), `getBrightness` (24), `getSeaLevel` (15), `getMinY` (12), `getChunk` (10) |
| `net.minecraft.commands.CommandSourceStack` | 94 | `getRotation` (30), `getUnsidedLevel` (27), `enabledFeatures` (8), `checkPermission` (8), `source` (8), `getOnlinePlayerNames` (7) |
| `net.minecraft.client.renderer.LevelRenderer` | 91 | `collectPerFrameRenderThreadGizmos` (15), `hasRenderedAllSections` (14), `setBlocksDirty` (10), `entityRenderDispatcher` (7), `resize` (5), `nearbyVisibleSections` (5) |
| `net.minecraft.world.level.material.Fluid` | 86 | `getFluidType` (50), `<init>` (24), `getLightEmission` (8), `getDescription` (7), `getSound` (6), `getAmount` (5) |
| `net.minecraft.world.level.chunk.ChunkAccess` | 83 | `getInhabitedTime` (12), `getBiome` (11), `setBlockEntity` (10), `removeBlockEntity` (8), `findBlocks` (8), `markPosForPostprocessing` (6) |
| `net.minecraft.world.inventory.AbstractContainerMenu` | 82 | `broadcastFullState` (28), `quickMoveStack` (12), `getQuickcraftMask` (11), `checkContainerSize` (9), `getQuickcraftType` (5), `hashCode` (5) |
| `net.minecraft.world.item.BucketItem` | 81 | `getContent` (33), `content` (25), `getEmptySuccessItem` (15), `checkExtraContent` (10), `appendHoverText` (4), `useOn` (4) |
| `net.minecraft.client.player.RemotePlayer` | 78 | `<init>` (66), `yBodyRot` (6), `getEntityData` (6), `setYRot` (5), `setPos` (5), `getSkin` (5) |
| `net.minecraft.world.entity.player.Inventory` | 78 | `getMaxStackSize` (34), `createInventoryUpdatePacket` (14), `save` (9), `getSlot` (8), `spliterator` (4), `stillValid` (4) |
| `net.minecraft.gizmos.GizmoProperties` | 76 | `setAlwaysOnTop` (70), `persistForMillis` (6), `fadeOut` (2) |
| `net.minecraft.client.particle.SingleQuadParticle$Layer` | 75 | `<init>` (33), `bySprite` (19), `textureAtlasLocation` (15), `translucent` (12), `TRANSLUCENT_TERRAIN` (10), `OPAQUE_TERRAIN` (6) |
| `net.minecraft.network.protocol.game.ClientboundSetTitlesAnimationPacket` | 74 | `<init>` (69) |
| `net.minecraft.world.inventory.ContainerInput` | 74 | `ordinal` (50), `name` (14), `equals` (9), `id` (7), `hashCode` (4), `STREAM_CODEC` (2) |
| `net.minecraft.world.level.LevelAccessor` | 73 | `holderOrThrow` (55), `setBlockAndUpdate` (6), `getClass` (4), `containsAnyLiquid` (3), `getSkyDarken` (3), `getUncachedNoiseBiome` (2) |
| `net.minecraft.world.item.enchantment.Enchantment` | 72 | `matchingSlot` (21), `getMaxCost` (17), `equals` (8), `toString` (7), `modifyDamageProtection` (7), `damageContext` (6) |
| `net.minecraft.world.ticks.LevelTickAccess` | 72 | `hasScheduledTick` (56), `willTickThisTick` (17), `schedule` (7), `count` (2) |
| `net.minecraft.core.particles.DustParticleOptions` | 71 | `REDSTONE` (57), `getColor` (13), `getScale` (7), `REDSTONE_PARTICLE_COLOR` (1) |
| `net.minecraft.world.attribute.BedRule` | 70 | `canSleep` (22), `CAN_SLEEP_WHEN_DARK` (17), `explodes` (15), `canSetSpawn` (13), `destroyOnUse` (13), `<init>` (11) |
| `net.minecraft.world.level.block.entity.BlockEntity` | 69 | `getPersistentData` (28), `getData` (8), `setComponents` (8), `hashCode` (6), `typeHolder` (5), `setData` (5) |
| `net.minecraft.world.level.block.entity.BaseContainerBlockEntity` | 68 | `preRemoveSideEffects` (15), `collectImplicitComponents` (12), `applyImplicitComponents` (12), `getBlockPos` (9), `canPlaceItem` (9), `removeComponentsFromTag` (7) |
| `net.minecraft.core.component.DataComponentType` | 67 | `toString` (24), `equals` (24), `streamCodec` (12), `PERSISTENT_CODEC` (4), `VALUE_MAP_CODEC` (4), `getClass` (2) |
| `net.minecraft.world.inventory.InventoryMenu` | 66 | `broadcastFullState` (15), `clicked` (12), `getStateId` (12), `incrementStateId` (6), `resumeRemoteUpdates` (5), `findSlot` (4) |
| `net.minecraft.world.level.levelgen.feature.configurations.OreConfiguration` | 65 | `<init>` (65) |
| `net.minecraft.world.entity.projectile.throwableitemprojectile.Snowball` | 64 | `<init>` (37), `level` (14), `getOwner` (12), `shoot` (9), `setPos` (7), `onHitEntity` (7) |
| `com.mojang.blaze3d.PrimitiveTopology` | 63 | `QUADS` (46), `TRIANGLES` (18), `LINES` (7), `TRIANGLE_STRIP` (5), `TRIANGLE_FAN` (4), `DEBUG_LINES` (4) |
| `net.minecraft.client.animation.KeyframeAnimation` | 63 | `applyWalk` (62), `applyStatic` (9) |
| `net.minecraft.client.gui.GuiPipeline` | 63 | `of` (42), `pipeline` (34), `END_PORTAL` (2), `hashCode` (1), `getSortKey` (1) |
| `net.minecraft.core.RegistryAccess` | 63 | `holderOrThrow` (24), `registries` (20), `freeze` (8), `equals` (4), `listRegistryKeys` (3), `getClass` (3) |
| `net.minecraft.server.level.ServerChunkCache` | 63 | `sendToTrackingPlayersAndSelf` (30), `addTicket` (9), `removeEntity` (8), `deactivateTicketsOnClosing` (6), `addEntity` (6), `getChunkFutureMainThread` (2) |
| `net.minecraft.client.data.models.blockstates.MultiPartGenerator` | 62 | `multiPart` (62), `with` (60), `create` (2), `block` (1) |
| `net.minecraft.core.RegistryCodecs` | 62 | `homogeneousList` (62) |
| `net.minecraft.client.gui.components.AbstractSliderButton` | 61 | `setTooltip` (23), `setValue` (22), `visible` (4), `value` (3), `playDownSound` (3), `isValidClickButton` (2) |
| `net.minecraft.core.dispenser.DispenseBehavior` | 61 | `consumeWithRemainder` (13), `dispense` (5), `codec` (3), `playDefaultAnimation` (3), `playAnimation` (1), `playSuccessSound` (1) |
| `net.minecraft.world.scores.Scoreboard` | 61 | `<init>` (31), `getTrackedPlayers` (19), `onObjectiveAdded` (3), `forAllObjectives` (2), `asComponentProvider` (1), `playerScores` (1) |
| `net.neoforged.neoforge.registries.DeferredBlock` | 61 | `key` (33), `toStack` (18), `getKey` (15), `is` (2), `isBound` (1) |
| `net.minecraft.client.data.models.blockstates.PropertyDispatch$C1` | 60 | `generate` (60), `initial` (1), `getDefinedProperties` (1) |
| `net.minecraft.client.gui.screens.options.OptionsSubScreen` | 59 | `removed` (36), `tick` (6), `mouseReleased` (4), `layout` (4), `width` (3), `addTitle` (3) |
| `net.fabricmc.fabric.api.client.message.v1.ClientSendMessageEvents` | 58 | `ALLOW_COMMAND` (28), `COMMAND` (21), `MODIFY_COMMAND` (17) |
| `net.minecraft.world.inventory.PlayerEnderChestContainer` | 57 | `getItem` (23), `setItem` (16), `<init>` (10), `fromSlots` (8), `getItems` (7), `clearContent` (6) |

## Unknown mixin targets

| Target | Mods |
| --- | --- |
| `net.minecraft.client.renderer.LevelRenderer` | 88 |
| `net.minecraft.server.MinecraftServer` | 82 |
| `net.minecraft.world.level.Level` | 70 |
| `net.minecraft.client.Camera` | 65 |
| `net.minecraft.server.level.ChunkMap` | 65 |
| `net.minecraft.client.gui.Hud` | 64 |
| `net.minecraft.client.renderer.entity.LivingEntityRenderer` | 62 |
| `net.minecraft.server.level.ServerLevel` | 62 |
| `net.minecraft.server.level.ServerPlayer` | 54 |
| `net.minecraft.world.inventory.AbstractContainerMenu` | 53 |
| `net.minecraft.client.gui.screens.inventory.AbstractRecipeBookScreen` | 52 |
| `net.minecraft.client.gui.components.BossHealthOverlay` | 51 |
| `net.minecraft.client.sounds.SoundManager` | 51 |
| `net.minecraft.client.gui.Gui` | 50 |
| `net.minecraft.network.Connection` | 45 |
| `net.minecraft.server.network.ServerCommonPacketListenerImpl` | 45 |
| `net.minecraft.world.item.Item` | 45 |
| `net.minecraft.client.multiplayer.ClientPacketListener` | 43 |
| `net.minecraft.client.gui.components.PlayerTabOverlay` | 42 |
| `net.minecraft.client.gui.components.AbstractWidget` | 39 |
| `net.minecraft.client.particle.ParticleEngine` | 38 |
| `net.minecraft.world.entity.player.Inventory` | 34 |
| `net.minecraft.world.level.block.entity.BlockEntity` | 34 |
| `net.minecraft.client.renderer.entity.EntityRenderDispatcher` | 33 |
| `net.minecraft.client.player.AbstractClientPlayer` | 32 |
| `net.minecraft.client.player.ClientInput` | 32 |
| `net.minecraft.client.gui.components.CommandSuggestions` | 31 |
| `net.minecraft.world.inventory.MerchantMenu` | 31 |
| `net.minecraft.server.network.ServerGamePacketListenerImpl` | 29 |
| `net.minecraft.world.level.block.entity.AbstractFurnaceBlockEntity` | 29 |

## Library mods the ports would depend on

Packages of code from other mods and libraries (config libraries, APIs), by how many mods use them.

| Package | Mods |
| --- | --- |
| `mezz.jei.api` | 377 |
| `snownee.jade.api` | 142 |
| `net.irisshaders.iris` | 123 |
| `fi.dy.masa` | 116 |
| `net.caffeinemc.mods` | 114 |
| `me.shedaniel.rei` | 101 |
| `com.geckolib.renderer` | 92 |
| `dev.isxander.yacl3` | 92 |
| `fuzs.puzzleslib.common` | 90 |
| `com.geckolib.animatable` | 88 |
| `com.geckolib.util` | 86 |
| `com.geckolib.animation` | 80 |
| `eu.pb4.trinkets` | 79 |
| `top.theillusivec4.curios` | 76 |
| `com.grim3212.assorted` | 72 |
| `com.geckolib.model` | 71 |
| `me.shedaniel.clothconfig2` | 66 |
| `com.terraformersmc.modmenu` | 65 |
| `me.fzzyhmstrs.fzzy_config` | 65 |
| `appeng.api.stacks` | 62 |
| `com.geckolib.constant` | 59 |
| `team.reborn.energy` | 59 |
| `appeng.api.networking` | 56 |
| `folk.sisby.kaleido` | 52 |
| `appeng.api.config` | 51 |
| `net.kyori.adventure` | 51 |
| `appeng.api.storage` | 49 |
| `me.lucko.fabric` | 49 |
| `de.maxhenkel.voicechat` | 48 |
| `org.polyfrost.oneconfig` | 48 |
| `cc.cassian.rrv` | 45 |
| `appeng.util` | 42 |
| `net.hypixel.modapi` | 42 |
| `org.ladysnake.cca` | 41 |
| `appeng.client.gui` | 38 |
| `me.shedaniel.autoconfig` | 38 |
| `appeng.menu` | 37 |
| `io.wispforest.owo` | 37 |
| `com.zigythebird.playeranimcore` | 36 |
| `appeng.core.definitions` | 35 |

## Other mods they require

Mods the library doesn't map yet, by their id and how many mods can't run without them.

| Mod id | Mods |
| --- | --- |
| `puzzleslib` | 88 |
| `malilib` | 80 |
| `assortedlib` | 72 |
| `geckolib` | 66 |
| `fzzy_config` | 57 |
| `ae2` | 51 |
| `sodium` | 46 |
| `create` | 32 |
| `carpet` | 30 |
| `litematica` | 30 |
| `hypixel-mod-api` | 29 |
| `oneconfigv1` | 25 |
| `farmersdelight` | 20 |
| `player_animation_library` | 20 |
| `flib` | 19 |
| `refinedstorage` | 19 |
| `terrablender` | 19 |
| `walksylib` | 19 |
| `cyclopscore` | 18 |
| `mcjtylib` | 18 |
| `owo` | 17 |
| `nymnux-bland-ui` | 16 |
| `ukulib` | 16 |
| `voicechat` | 16 |
| `curios` | 15 |
| `prickle` | 15 |
| `trinkets` | 15 |
| `oneconfig` | 12 |
| `asphodel_api` | 11 |
| `balm-fabric` | 11 |
| `bookshelf` | 11 |
| `flashback` | 11 |
| `iris` | 11 |
| `jei` | 11 |
| `plasmovoice` | 11 |
| `anvianslib` | 10 |
| `balm` | 10 |
| `creativecore` | 10 |
| `cucumber` | 10 |
| `trinkets_updated` | 10 |

## Mapped, but no Horizon API yet

| Library entry | Mods |
| --- | --- |
| `missing/gpu-commands` | 342 |
| `missing/gpu-backends` | 157 |
| `missing/data-fixers-add-fixers` | 152 |
| `missing/gpu-device-get-device-info` | 144 |
| `types/entity-set-id` | 130 |
| `missing/chunk-storage` | 107 |
| `missing/light-engine-internals` | 101 |
| `types/baked-glyph` | 96 |
| `types/entity-move-function` | 93 |
| `missing/user-get-access-token` | 89 |
| `missing/vanilla-structure-pieces` | 88 |
| `types/entity-is-pushable` | 82 |
| `missing/noise-chunk` | 81 |
| `types/texture-filtering-method` | 76 |
| `types/debug-screen-entry-status` | 68 |
| `types/user-api-service` | 68 |
| `missing/data-fixer-builder` | 66 |
| `missing/connection-pipeline` | 63 |
| `missing/device-limits` | 59 |
| `missing/datafix-schemas` | 56 |

## Mods

The 500 most downloaded; all 17,006 are in `survey.json`.

| Mod | Downloads | Loader | Verdict | Unknown names |
| --- | --- | --- | --- | --- |
| [Fabric API](https://modrinth.com/mod/fabric-api) | 308,102,656 | fabric | hard | 236 |
| [Sodium](https://modrinth.com/mod/sodium) | 269,823,137 |  | can't port (license) | 0 |
| [Iris Shaders](https://modrinth.com/mod/iris) | 205,803,279 | fabric | hard | 22 |
| [Entity Culling](https://modrinth.com/mod/entityculling) | 203,675,549 |  | can't port (license) | 0 |
| [Cloth Config API](https://modrinth.com/mod/cloth-config) | 198,399,603 | fabric | easy | 2 |
| [FerriteCore](https://modrinth.com/mod/ferrite-core) | 178,391,254 | fabric | easy | 0 |
| [Mod Menu](https://modrinth.com/mod/modmenu) | 172,378,761 | fabric | partial | 0 |
| [Lithium](https://modrinth.com/mod/lithium) | 155,057,725 | fabric | hard | 51 |
| [ImmediatelyFast](https://modrinth.com/mod/immediatelyfast) | 147,912,290 | fabric | hard | 1 |
| [YetAnotherConfigLib (YACL)](https://modrinth.com/mod/yacl) | 143,491,036 | fabric | partial | 4 |
| [Fabric Language Kotlin](https://modrinth.com/mod/fabric-language-kotlin) | 138,769,851 | fabric | hard | 0 |
| [Xaero's Minimap](https://modrinth.com/mod/xaeros-minimap) | 126,475,932 |  | can't port (license) | 0 |
| [[ETF] Entity Texture Features](https://modrinth.com/mod/entitytexturefeatures) | 118,449,053 | fabric | hard | 6 |
| [VeinMiner](https://modrinth.com/mod/veinminer) | 117,631,241 | fabric | partial | 5 |
| [Architectury API](https://modrinth.com/mod/architectury-api) | 114,701,668 | fabric | hard | 14 |
| [Sodium Extra](https://modrinth.com/mod/sodium-extra) | 114,590,938 | fabric | hard | 4 |
| [[EMF] Entity Model Features](https://modrinth.com/mod/entity-model-features) | 112,240,428 | fabric | hard | 4 |
| [Xaero's World Map](https://modrinth.com/mod/xaeros-world-map) | 111,228,858 |  | can't port (license) | 0 |
| [AppleSkin](https://modrinth.com/mod/appleskin) | 104,901,169 | fabric | easy | 1 |
| [Not Enough Animations](https://modrinth.com/mod/not-enough-animations) | 99,472,431 |  | can't port (license) | 0 |
| [Reese's Sodium Options](https://modrinth.com/mod/reeses-sodium-options) | 93,783,410 | fabric | partial | 0 |
| [Just Enough Items (JEI)](https://modrinth.com/mod/jei) | 90,547,184 | fabric | hard | 15 |
| [3D Skin Layers](https://modrinth.com/mod/3dskinlayers) | 89,529,573 |  | can't port (license) | 0 |
| [ModernFix](https://modrinth.com/mod/modernfix) | 88,562,972 | neoforge | hard | 51 |
| [VeinMiner Hotkey](https://modrinth.com/mod/veinminer-client) | 88,336,752 | fabric | partial | 1 |
| [Continuity](https://modrinth.com/mod/continuity) | 84,217,850 | fabric | easy | 1 |
| [Geckolib](https://modrinth.com/mod/geckolib) | 82,965,356 | fabric | hard | 3 |
| [Text Placeholder API](https://modrinth.com/mod/placeholder-api) | 82,144,521 | fabric | hard | 1 |
| [Simple Voice Chat](https://modrinth.com/mod/simple-voice-chat) | 81,918,542 |  | can't port (license) | 0 |
| [More Culling](https://modrinth.com/mod/moreculling) | 81,114,328 | fabric | partial | 5 |
| [Jade 🔍](https://modrinth.com/mod/jade) | 78,126,562 |  | can't port (license) | 0 |
| [Zoomify (Zoom)](https://modrinth.com/mod/zoomify) | 77,178,238 | fabric | partial | 0 |
| [Dynamic FPS](https://modrinth.com/mod/dynamic-fps) | 76,793,744 | fabric | hard | 3 |
| [Forge Config API Port](https://modrinth.com/mod/forge-config-api-port) | 75,604,190 | fabric | hard | 8 |
| [Collective](https://modrinth.com/mod/collective) | 75,462,493 |  | can't port (license) | 0 |
| [FancyMenu](https://modrinth.com/mod/fancymenu) | 73,134,116 |  | can't port (license) | 0 |
| [Puzzles Lib](https://modrinth.com/mod/puzzles-lib) | 69,874,715 | fabric | hard | 39 |
| [Konkrete](https://modrinth.com/mod/konkrete) | 69,000,992 | fabric | partial | 1 |
| [Mouse Tweaks](https://modrinth.com/mod/mouse-tweaks) | 68,709,575 | fabric | easy | 0 |
| [Balm](https://modrinth.com/mod/balm) | 68,085,574 |  | can't port (license) | 0 |
| [LambDynamicLights - Dynamic Lights](https://modrinth.com/mod/lambdynamiclights) | 67,969,355 |  | can't port (license) | 0 |
| [No Chat Reports](https://modrinth.com/mod/no-chat-reports) | 64,876,855 | fabric | hard | 13 |
| [Sound Physics Remastered](https://modrinth.com/mod/sound-physics-remastered) | 59,957,337 | fabric | hard | 1 |
| [CreativeCore](https://modrinth.com/mod/creativecore) | 58,650,911 | fabric | hard | 21 |
| [Kotlin for Forge](https://modrinth.com/mod/kotlin-for-forge) | 57,213,204 |  | error: no fabric.mod.json or neoforge.mods.toml: Hopper reads Fabric and NeoForge mods | 0 |
| [Chat Heads](https://modrinth.com/mod/chat-heads) | 55,882,865 | fabric | hard | 7 |
| [Melody](https://modrinth.com/mod/melody) | 55,840,145 | fabric | easy | 1 |
| [oωo (owo-lib)](https://modrinth.com/mod/owo-lib) | 53,468,905 | fabric | hard | 67 |
| [BadOptimizations](https://modrinth.com/mod/badoptimizations) | 51,930,024 | fabric | easy | 4 |
| [Essential Mod](https://modrinth.com/mod/essential) | 51,701,271 |  | can't port (license) | 0 |
| [Bookshelf](https://modrinth.com/mod/bookshelf-lib) | 51,277,674 | fabric | easy | 13 |
| [Fzzy Config](https://modrinth.com/mod/fzzy-config) | 48,109,480 |  | can't port (license) | 0 |
| [Krypton](https://modrinth.com/mod/krypton) | 47,910,780 | fabric | hard | 1 |
| [Language Reload](https://modrinth.com/mod/language-reload) | 46,648,442 | fabric | easy | 7 |
| [TerraBlender](https://modrinth.com/mod/terrablender) | 45,904,118 | fabric | hard | 5 |
| [Clumps](https://modrinth.com/mod/clumps) | 45,750,704 | fabric | hard | 0 |
| [Moonlight Lib](https://modrinth.com/mod/moonlight) | 45,675,891 |  | can't port (license) | 0 |
| [Searchables](https://modrinth.com/mod/searchables) | 45,487,225 | fabric | easy | 0 |
| [Controlling](https://modrinth.com/mod/controlling) | 45,368,310 | fabric | partial | 2 |
| [Concurrent Chunk Management Engine (Fabric)](https://modrinth.com/mod/c2me-fabric) | 45,051,378 | fabric | hard | 52 |
| [Shulker Box Tooltip](https://modrinth.com/mod/shulkerboxtooltip) | 44,008,768 | fabric | easy | 20 |
| [Inventory Profiles Next](https://modrinth.com/mod/inventory-profiles-next) | 43,950,950 | fabric | partial | 11 |
| [AmbientSounds](https://modrinth.com/mod/ambientsounds) | 43,085,584 | fabric | partial | 7 |
| [Presence Footsteps](https://modrinth.com/mod/presence-footsteps) | 42,988,058 |  | can't port (license) | 0 |
| [Debugify](https://modrinth.com/mod/debugify) | 42,019,900 | fabric | easy | 7 |
| [Enchantment Descriptions](https://modrinth.com/mod/enchantment-descriptions) | 41,898,969 | fabric | partial | 0 |
| [MaLiLib](https://modrinth.com/mod/malilib) | 41,620,652 | fabric | hard | 29 |
| [Distant Horizons](https://modrinth.com/mod/distanthorizons) | 40,278,677 | fabric | hard | 11 |
| [Biomes O' Plenty](https://modrinth.com/mod/biomes-o-plenty) | 40,200,181 |  | can't port (license) | 0 |
| [Iceberg](https://modrinth.com/mod/iceberg) | 39,828,216 |  | can't port (license) | 0 |
| [Resourceful Lib](https://modrinth.com/mod/resourceful-lib) | 39,272,236 | fabric | partial | 3 |
| [Patchouli](https://modrinth.com/mod/patchouli) | 38,717,327 |  | can't port (license) | 0 |
| [YUNG's API](https://modrinth.com/mod/yungs-api) | 38,445,081 | fabric | hard | 13 |
| [libIPN](https://modrinth.com/mod/libipn) | 38,425,718 | fabric | easy | 9 |
| [BetterF3](https://modrinth.com/mod/betterf3) | 37,959,543 | fabric | hard | 5 |
| [SuperMartijn642's Config Lib](https://modrinth.com/mod/supermartijn642s-config-lib) | 35,764,398 |  | can't port (license) | 0 |
| [Curios API](https://modrinth.com/mod/curios) | 35,621,158 | neoforge | partial | 13 |
| [Cherished Worlds](https://modrinth.com/mod/cherished-worlds) | 35,524,551 | fabric | partial | 8 |
| [CoroUtil](https://modrinth.com/mod/coroutil) | 33,760,761 |  | can't port (license) | 0 |
| [MidnightLib](https://modrinth.com/mod/midnightlib) | 33,375,269 | fabric | easy | 0 |
| [Packet Fixer](https://modrinth.com/mod/packet-fixer) | 33,199,370 | fabric | hard | 5 |
| [Forgified Fabric API](https://modrinth.com/mod/forgified-fabric-api) | 32,343,110 | neoforge | hard | 279 |
| [Visuality](https://modrinth.com/mod/visuality) | 32,245,833 | fabric | easy | 1 |
| [Cubes Without Borders](https://modrinth.com/mod/cubes-without-borders) | 32,181,166 | fabric | easy | 2 |
| [More Chat History](https://modrinth.com/mod/morechathistory) | 31,858,065 | fabric | easy | 0 |
| [Euphoria Patches](https://modrinth.com/mod/euphoria-patches) | 31,512,754 |  | error: This jar is for Minecraft 1.21.11 or older: its code uses names that newer versions no longer have (class_1011). Check the mod's file for Minecraft 26.1 or later. | 0 |
| [Supplementaries](https://modrinth.com/mod/supplementaries) | 30,558,784 |  | can't port (license) | 0 |
| [Remove Reloading Screen](https://modrinth.com/mod/rrls) | 30,243,027 | fabric | hard | 10 |
| [Litematica](https://modrinth.com/mod/litematica) | 29,957,619 | fabric | hard | 16 |
| [Waystones](https://modrinth.com/mod/waystones) | 29,798,581 |  | can't port (license) | 0 |
| [Carry On](https://modrinth.com/mod/carry-on) | 29,570,239 | fabric | hard | 0 |
| [OptiGUI](https://modrinth.com/mod/optigui) | 29,283,494 | fabric | partial | 3 |
| [Falling Leaves](https://modrinth.com/mod/fallingleaves) | 29,209,298 | fabric | hard | 6 |
| [Better Advancements](https://modrinth.com/mod/better-advancements) | 29,021,959 |  | can't port (license) | 0 |
| [Resourceful Config](https://modrinth.com/mod/resourceful-config) | 28,944,785 | fabric | hard | 3 |
| [Nature's Compass](https://modrinth.com/mod/natures-compass) | 28,911,928 |  | can't port (license) | 0 |
| [Puzzle](https://modrinth.com/mod/puzzle) | 28,691,872 | fabric | easy | 2 |
| [Sinytra Connector](https://modrinth.com/mod/connector) | 28,473,719 | neoforge | partial | 28 |
| [Roughly Enough Items (REI)](https://modrinth.com/mod/rei) | 28,302,649 | fabric | easy | 29 |
| [Visual Workbench](https://modrinth.com/mod/visual-workbench) | 28,290,889 | fabric | partial | 0 |
| [e4mc](https://modrinth.com/mod/e4mc) | 28,281,079 |  | error: This jar is for Minecraft 1.21.11 or older: its code uses names that newer versions no longer have (class_124). Check the mod's file for Minecraft 26.1 or later. | 0 |
| [Fast IP Ping](https://modrinth.com/mod/fast-ip-ping) | 27,899,952 | fabric | easy | 0 |
| [Lithostitched](https://modrinth.com/mod/lithostitched) | 27,612,156 | fabric | hard | 32 |
| [Sodium Shadowy Path Blocks (SSPB)](https://modrinth.com/mod/sodium-shadowy-path-blocks) | 27,416,965 | fabric | partial | 0 |
| [Controlify (Controller support)](https://modrinth.com/mod/controlify) | 26,943,998 | fabric | hard | 39 |
| [Better Mount HUD](https://modrinth.com/mod/better-mount-hud) | 26,890,583 | fabric | easy | 0 |
| [Let Me Despawn](https://modrinth.com/mod/lmd) | 26,857,567 | fabric | partial | 2 |
| [GlitchCore](https://modrinth.com/mod/glitchcore) | 26,786,985 |  | can't port (license) | 0 |
| [FastQuit](https://modrinth.com/mod/fastquit) | 26,504,227 | fabric | partial | 12 |
| [CustomSkinLoader](https://modrinth.com/mod/customskinloader) | 26,142,791 | fabric | hard | 5 |
| [Athena](https://modrinth.com/mod/athena-ctm) | 26,012,824 | fabric | easy | 3 |
| [spark](https://modrinth.com/mod/spark) | 25,909,739 | fabric | hard | 4 |
| [Chat Animation [Smooth Chat]](https://modrinth.com/mod/chatanimation) | 25,904,127 | fabric | partial | 0 |
| [Capes](https://modrinth.com/mod/capes) | 25,714,116 | fabric | hard | 5 |
| [Your Options Shall Be Respected (YOSBR)](https://modrinth.com/mod/yosbr) | 25,546,160 | fabric | hard | 0 |
| [Comforts](https://modrinth.com/mod/comforts) | 25,508,022 | fabric | partial | 22 |
| [Lootr](https://modrinth.com/mod/lootr) | 25,484,667 |  | can't port (license) | 0 |
| [Physics Mod](https://modrinth.com/mod/physicsmod) | 25,265,176 |  | can't port (license) | 0 |
| [Open Parties and Claims](https://modrinth.com/mod/open-parties-and-claims) | 25,026,776 | fabric | hard | 23 |
| [Rhino](https://modrinth.com/mod/rhino) | 24,776,817 | fabric | hard | 0 |
| [Freecam](https://modrinth.com/mod/freecam) | 24,675,151 | fabric | easy | 5 |
| [Drippy Loading Screen](https://modrinth.com/mod/drippy-loading-screen) | 24,619,837 |  | can't port (license) | 0 |
| [Particle Rain](https://modrinth.com/mod/particle-rain) | 24,489,304 | fabric | partial | 15 |
| [AttributeFix](https://modrinth.com/mod/attributefix) | 24,361,601 | fabric | partial | 0 |
| [Kiwi 🥝](https://modrinth.com/mod/kiwi) | 24,209,126 | fabric | hard | 36 |
| [Almanac](https://modrinth.com/mod/almanac) | 24,140,623 | fabric | partial | 0 |
| [KubeJS](https://modrinth.com/mod/kubejs) | 23,955,752 | neoforge | partial | 141 |
| [Modern UI](https://modrinth.com/mod/modern-ui) | 23,685,957 | fabric | hard | 36 |
| [Crash Assistant](https://modrinth.com/mod/crash-assistant) | 23,550,720 |  | can't port (license) | 0 |
| [MRU](https://modrinth.com/mod/mru) | 23,096,303 |  | can't port (license) | 0 |
| [Dynamic Crosshair](https://modrinth.com/mod/dynamiccrosshair) | 23,076,617 | fabric | hard | 48 |
| [Dungeons and Taverns](https://modrinth.com/mod/dungeons-and-taverns) | 22,913,474 |  | can't port (license) | 0 |
| [Traveler's Backpack](https://modrinth.com/mod/travelersbackpack) | 22,889,286 | fabric | partial | 25 |
| [Bobby](https://modrinth.com/mod/bobby) | 22,825,880 | fabric | hard | 7 |
| [Sophisticated Backpacks](https://modrinth.com/mod/sophisticated-backpacks) | 22,412,093 |  | can't port (license) | 0 |
| [Sodium Options API](https://modrinth.com/mod/sodium-options-api) | 22,333,755 | fabric | partial | 0 |
| [Tom's Simple Storage Mod](https://modrinth.com/mod/toms-storage) | 22,220,239 | fabric | partial | 6 |
| [Sophisticated Core](https://modrinth.com/mod/sophisticated-core) | 21,961,103 |  | can't port (license) | 0 |
| [Chunky](https://modrinth.com/mod/chunky) | 21,843,098 | fabric | hard | 17 |
| [Better Statistics Screen](https://modrinth.com/mod/better-stats) | 21,641,553 |  | can't port (license) | 0 |
| [Amendments](https://modrinth.com/mod/amendments) | 21,327,324 |  | can't port (license) | 0 |
| [Sodium Dynamic Lights](https://modrinth.com/mod/sodium-dynamic-lights) | 21,292,374 | fabric | hard | 1 |
| [Yeetus Experimentus](https://modrinth.com/mod/yeetus-experimentus) | 21,155,236 |  | can't port (license) | 0 |
| [Polytone](https://modrinth.com/mod/polytone) | 21,061,367 | fabric | hard | 91 |
| [EnhancedVisuals](https://modrinth.com/mod/enhancedvisuals) | 20,943,719 | fabric | partial | 4 |
| [Sounds](https://modrinth.com/mod/sound) | 20,890,988 |  | can't port (license) | 0 |
| [Particle Core](https://modrinth.com/mod/particle-core) | 20,837,118 | fabric | partial | 2 |
| [Ixeris](https://modrinth.com/mod/ixeris) | 20,748,248 | fabric | hard | 1 |
| [SuperMartijn642's Core Lib](https://modrinth.com/mod/supermartijn642s-core-lib) | 20,525,640 |  | can't port (license) | 0 |
| [Fabrishot](https://modrinth.com/mod/fabrishot) | 20,474,121 | fabric | partial | 0 |
| [Cristel Lib](https://modrinth.com/mod/cristel-lib) | 20,369,022 |  | can't port (license) | 0 |
| [Wavey Capes](https://modrinth.com/mod/wavey-capes) | 20,262,507 |  | can't port (license) | 0 |
| [(Sodium) Chloride](https://modrinth.com/mod/chloride) | 20,257,718 |  | can't port (license) | 0 |
| [Default Options](https://modrinth.com/mod/default-options) | 20,239,814 |  | can't port (license) | 0 |
| [Cut Through](https://modrinth.com/mod/cut-through) | 20,021,763 | fabric | partial | 0 |
| [ReplayMod](https://modrinth.com/mod/replaymod) | 20,017,552 | fabric | hard | 42 |
| [BetterGrassify](https://modrinth.com/mod/bettergrassify) | 19,990,957 | fabric | partial | 0 |
| [Paginated Advancements & Custom Frames](https://modrinth.com/mod/paginatedadvancements) | 19,826,547 | fabric | easy | 7 |
| [Towns and Towers](https://modrinth.com/mod/towns-and-towers) | 19,637,935 |  | can't port (license) | 0 |
| [Prism](https://modrinth.com/mod/prism-lib) | 19,637,241 |  | can't port (license) | 0 |
| [Very Many Players (Fabric)](https://modrinth.com/mod/vmp-fabric) | 19,591,836 | fabric | hard | 22 |
| [Main Menu Credits](https://modrinth.com/mod/main-menu-credits) | 19,361,223 | fabric | easy | 1 |
| [Advancement Plaques](https://modrinth.com/mod/advancement-plaques) | 19,264,033 |  | can't port (license) | 0 |
| [TCDCommons API](https://modrinth.com/mod/tcdcommons) | 18,852,517 |  | can't port (license) | 0 |
| [I18nUpdateMod](https://modrinth.com/mod/i18nupdatemod) | 18,792,784 | fabric | partial | 1 |
| [Tectonic](https://modrinth.com/mod/tectonic) | 18,642,572 | fabric | hard | 6 |
| [ShatterLib | OctoLib](https://modrinth.com/mod/shatterbyte-lib) | 18,604,895 |  | can't port (license) | 0 |
| [Item Highlighter](https://modrinth.com/mod/item-highlighter) | 18,546,021 |  | can't port (license) | 0 |
| [Easy Anvils](https://modrinth.com/mod/easy-anvils) | 18,464,385 | fabric | partial | 8 |
| [LibJF](https://modrinth.com/mod/libjf) | 18,449,964 | fabric | hard | 0 |
| [InvMove](https://modrinth.com/mod/invmove) | 18,391,816 | fabric | easy | 4 |
| [ScalableLux](https://modrinth.com/mod/scalablelux) | 18,354,780 | fabric | hard | 6 |
| [Better Combat](https://modrinth.com/mod/better-combat) | 18,228,353 |  | can't port (license) | 0 |
| [Farmer's Delight Refabricated](https://modrinth.com/mod/farmers-delight-refabricated) | 17,814,885 | fabric | partial | 29 |
| [Not Enough Crashes](https://modrinth.com/mod/notenoughcrashes) | 17,611,107 | fabric | hard | 11 |
| [Fusion (Connected Textures)](https://modrinth.com/mod/fusion-connected-textures) | 17,425,860 |  | can't port (license) | 0 |
| [Pick Up Notifier](https://modrinth.com/mod/pick-up-notifier) | 17,360,275 | fabric | partial | 1 |
| [Yes Steve Model](https://modrinth.com/mod/yes-steve-model) | 17,354,069 |  | can't port (license) | 0 |
| [CICADA](https://modrinth.com/mod/cicada) | 17,288,827 | fabric | partial | 0 |
| [Skyboxify](https://modrinth.com/mod/skyboxify) | 17,281,466 | fabric | easy | 2 |
| [Global Packs](https://modrinth.com/mod/globalpacks) | 17,126,471 |  | can't port (license) | 0 |
| [JustEnoughCharacters](https://modrinth.com/mod/justenoughcharacters) | 16,974,656 | fabric | partial | 0 |
| [What Are They Up To (Watut)](https://modrinth.com/mod/what-are-they-up-to) | 16,679,170 |  | can't port (license) | 0 |
| [Cardinal Components API](https://modrinth.com/mod/cardinal-components-api) | 16,545,006 | fabric | partial | 35 |
| [JamLib](https://modrinth.com/mod/jamlib) | 16,544,493 | fabric | easy | 2 |
| [BetterEnd](https://modrinth.com/mod/betterend) | 16,437,847 | fabric | hard | 39 |
| [ukulib](https://modrinth.com/mod/ukulib) | 16,436,810 | fabric | partial | 2 |
| [BisectHosting Server Integration Menu](https://modrinth.com/mod/bisect-mod) | 16,398,945 |  | can't port (license) | 0 |
| [JourneyMap](https://modrinth.com/mod/journeymap) | 16,207,589 |  | can't port (license) | 0 |
| [Immersive Aircraft](https://modrinth.com/mod/immersive-aircraft) | 16,094,888 | fabric | hard | 3 |
| [Durability Tooltip](https://modrinth.com/mod/durability-tooltip) | 15,950,715 |  | can't port (license) | 0 |
| [TxniLib](https://modrinth.com/mod/txnilib) | 15,852,561 | fabric | easy | 1 |
| [Gamma Utils (Fullbright)](https://modrinth.com/mod/gamma-utils) | 15,624,460 | fabric | easy | 3 |
| [IMBlocker](https://modrinth.com/mod/imblocker-original) | 15,560,503 | fabric | partial | 9 |
| [First-person Model](https://modrinth.com/mod/first-person-model) | 15,559,988 | fabric | partial | 2 |
| [Ping Wheel](https://modrinth.com/mod/ping-wheel) | 15,494,384 | fabric | partial | 3 |
| [Nuit](https://modrinth.com/mod/nuit) | 15,346,276 | fabric | hard | 3 |
| [Prickle](https://modrinth.com/mod/prickle) | 15,288,024 | fabric | easy | 0 |
| [Easy Magic](https://modrinth.com/mod/easy-magic) | 15,120,522 | fabric | partial | 9 |
| [Axiom](https://modrinth.com/mod/axiom) | 15,086,368 |  | can't port (license) | 0 |
| [Artifacts](https://modrinth.com/mod/artifacts) | 15,070,136 | fabric | partial | 18 |
| [ModernFix-mVUS](https://modrinth.com/mod/modernfix-mvus) | 15,049,431 | fabric | hard | 39 |
| [Resourcify](https://modrinth.com/mod/resourcify) | 14,969,990 | fabric | hard | 7 |
| [Boat Item View](https://modrinth.com/mod/boat-item-view) | 14,963,011 | fabric | easy | 1 |
| [Bad Wither No Cookie - Reloaded](https://modrinth.com/mod/bad-wither-no-cookie) | 14,684,634 | neoforge | easy | 1 |
| [Guard Villagers](https://modrinth.com/mod/guard-villagers) | 14,441,243 |  | can't port (license) | 0 |
| [CraftPresence](https://modrinth.com/mod/craftpresence) | 14,437,930 | fabric | hard | 5 |
| [Make Bubbles Pop](https://modrinth.com/mod/make_bubbles_pop) | 14,379,910 |  | can't port (license) | 0 |
| [Dynamic Trees](https://modrinth.com/mod/dynamictrees) | 14,348,457 | neoforge | partial | 46 |
| [Smooth Scrolling](https://modrinth.com/mod/smooth-scroll) | 14,222,332 | fabric | hard | 3 |
| [MmmMmmMmmMmm](https://modrinth.com/mod/mmmmmmmmmmmm) | 14,140,908 | fabric | partial | 13 |
| [BetterNether](https://modrinth.com/mod/betternether) | 14,124,832 | fabric | partial | 48 |
| [Leaves Be Gone](https://modrinth.com/mod/leaves-be-gone) | 14,097,742 | fabric | hard | 2 |
| [Flashback](https://modrinth.com/mod/flashback) | 14,049,854 |  | can't port (license) | 0 |
| [RightClickHarvest](https://modrinth.com/mod/rightclickharvest) | 14,021,260 | fabric | partial | 1 |
| [Subtle Effects](https://modrinth.com/mod/subtle-effects) | 13,941,608 |  | can't port (license) | 0 |
| [FallingTree](https://modrinth.com/mod/fallingtree) | 13,755,576 | fabric | easy | 0 |
| [Shoulder Surfing Reloaded](https://modrinth.com/mod/shoulder-surfing-reloaded) | 13,580,555 | fabric | hard | 11 |
| [Sodium Extras](https://modrinth.com/mod/sodium-extras) | 13,521,060 | fabric | partial | 1 |
| [Better Block Entities](https://modrinth.com/mod/better-block-entities) | 13,457,977 | fabric | partial | 2 |
| [BCLib](https://modrinth.com/mod/bclib) | 13,453,723 | fabric | hard | 26 |
| [Resource Pack Overrides](https://modrinth.com/mod/resource-pack-overrides) | 13,384,725 | fabric | hard | 4 |
| [Connector Extras](https://modrinth.com/mod/connector-extras) | 13,347,191 | neoforge | partial | 1 |
| [Explorer's Compass](https://modrinth.com/mod/explorers-compass) | 13,297,261 |  | can't port (license) | 0 |
| [GraveStone Mod](https://modrinth.com/mod/gravestone-mod) | 13,274,959 |  | can't port (license) | 0 |
| [Villager Names](https://modrinth.com/mod/villager-names-serilum) | 13,223,117 |  | can't port (license) | 0 |
| [Respackopts](https://modrinth.com/mod/respackopts) | 12,868,453 | fabric | hard | 8 |
| [Rebind Narrator](https://modrinth.com/mod/rebind-narrator) | 12,795,156 | fabric | partial | 0 |
| [AzureLib](https://modrinth.com/mod/azurelib) | 12,766,890 | fabric | partial | 7 |
| [XaeroPlus](https://modrinth.com/mod/xaeroplus) | 12,745,874 | fabric | partial | 9 |
| [Friends&Foes (Fabric/Quilt)](https://modrinth.com/mod/friends-and-foes) | 12,744,060 |  | can't port (license) | 0 |
| [LootJS: KubeJS Addon](https://modrinth.com/mod/lootjs) | 12,666,773 | neoforge | partial | 16 |
| [Carpet](https://modrinth.com/mod/carpet) | 12,421,249 | fabric | hard | 181 |
| [Diagonal Fences](https://modrinth.com/mod/diagonal-fences) | 12,298,253 | fabric | partial | 0 |
| [Macaw's Windows](https://modrinth.com/mod/macaws-windows) | 12,278,654 |  | can't port (license) | 0 |
| [Naturalist](https://modrinth.com/mod/naturalist) | 12,215,883 |  | can't port (license) | 0 |
| [Advanced Netherite](https://modrinth.com/mod/advanced-netherite) | 12,196,662 |  | can't port (license) | 0 |
| [Do a Barrel Roll](https://modrinth.com/mod/do-a-barrel-roll) | 12,154,730 | fabric | partial | 1 |
| [Blur+](https://modrinth.com/mod/blur-plus) | 12,138,467 | fabric | easy | 4 |
| [InventoryHUD+](https://modrinth.com/mod/inventoryhudplus) | 12,126,004 |  | can't port (license) | 0 |
| [Macaw's Fences and Walls](https://modrinth.com/mod/macaws-fences-and-walls) | 12,058,003 | fabric | easy | 0 |
| [Paxi](https://modrinth.com/mod/paxi) | 11,976,131 | fabric | hard | 4 |
| [UniLib](https://modrinth.com/mod/unilib) | 11,722,625 | fabric | easy | 3 |
| [Highlight](https://modrinth.com/mod/highlight) | 11,654,296 | fabric | partial | 4 |
| [Cull Leaves](https://modrinth.com/mod/cull-leaves) | 11,581,939 | fabric | partial | 0 |
| [Legendary Tooltips](https://modrinth.com/mod/legendary-tooltips) | 11,451,994 |  | can't port (license) | 0 |
| [Neruina - Ticking Entity Fixer](https://modrinth.com/mod/neruina) | 11,433,599 | fabric | partial | 4 |
| [uku's Armor HUD](https://modrinth.com/mod/ukus-armor-hud) | 11,432,555 | fabric | partial | 2 |
| [Fast Noise](https://modrinth.com/mod/zfastnoise) | 11,422,963 | fabric | hard | 2 |
| [Beautify: Refabricated](https://modrinth.com/mod/beautify-refabricated) | 11,327,438 | fabric | easy | 0 |
| [Just Zoom](https://modrinth.com/mod/just-zoom) | 11,224,534 |  | can't port (license) | 0 |
| [Neat](https://modrinth.com/mod/neat) | 11,185,686 |  | can't port (license) | 0 |
| [Nature's Spirit](https://modrinth.com/mod/natures-spirit) | 11,136,911 |  | can't port (license) | 0 |
| [Crafting Tweaks](https://modrinth.com/mod/crafting-tweaks) | 11,131,076 |  | can't port (license) | 0 |
| [Starter Kit](https://modrinth.com/mod/starter-kit) | 11,119,136 |  | can't port (license) | 0 |
| [Overflowing Bars](https://modrinth.com/mod/overflowing-bars) | 11,094,648 | fabric | partial | 3 |
| [Client Tweaks](https://modrinth.com/mod/client-tweaks) | 11,074,945 |  | can't port (license) | 0 |
| [Nuit Interop](https://modrinth.com/mod/nuit-interop) | 10,957,884 | fabric | partial | 2 |
| [Better Mods Button](https://modrinth.com/mod/better-mods-button) | 10,918,126 | neoforge | partial | 8 |
| [Fast Paintings](https://modrinth.com/mod/fast-paintings) | 10,867,966 |  | can't port (license) | 0 |
| [Stoneworks](https://modrinth.com/mod/stoneworks) | 10,849,399 | fabric | partial | 0 |
| [Iron Furnaces](https://modrinth.com/mod/iron-furnaces) | 10,676,910 | neoforge | easy | 2 |
| [Hardcore Revival](https://modrinth.com/mod/hardcore-revival) | 10,502,162 |  | can't port (license) | 0 |
| [Regions Unexplored](https://modrinth.com/mod/regions-unexplored) | 10,480,766 | fabric | hard | 35 |
| [AsyncParticles](https://modrinth.com/mod/asyncparticles) | 10,438,904 | fabric | hard | 49 |
| [Ambient Environment](https://modrinth.com/mod/ambient-environment) | 10,334,279 | fabric | easy | 0 |
| [Macaw's Bridges](https://modrinth.com/mod/macaws-bridges) | 10,280,904 |  | can't port (license) | 0 |
| [No Resource Pack Warnings](https://modrinth.com/mod/no-resource-pack-warnings) | 10,171,502 | fabric | hard | 2 |
| [The Bumblezone - Fabric](https://modrinth.com/mod/the-bumblezone-fabric) | 10,073,940 |  | can't port (license) | 0 |
| [Just Enough Effect Descriptions (JEED)](https://modrinth.com/mod/just-enough-effect-descriptions-jeed) | 10,005,731 |  | can't port (license) | 0 |
| [Trading Post](https://modrinth.com/mod/trading-post) | 9,993,318 | fabric | partial | 5 |
| [bad packets](https://modrinth.com/mod/badpackets) | 9,951,262 | fabric | partial | 9 |
| [Chef's Delight - Farmer's Delight Villagers](https://modrinth.com/mod/chefs-delight) | 9,898,144 | fabric | partial | 0 |
| [Traveler's Titles](https://modrinth.com/mod/travelers-titles) | 9,820,915 | fabric | partial | 0 |
| [Immersive Melodies](https://modrinth.com/mod/immersive-melodies) | 9,771,592 | fabric | easy | 3 |
| [Xaero Zoomout](https://modrinth.com/mod/xaero-zoomout) | 9,704,688 | fabric | hard | 0 |
| [Rechiseled](https://modrinth.com/mod/rechiseled) | 9,687,798 |  | can't port (license) | 0 |
| [Stendhal](https://modrinth.com/mod/stendhal) | 9,605,096 |  | can't port (license) | 0 |
| [Villages&Pillages](https://modrinth.com/mod/villages-and-pillages) | 9,572,196 |  | can't port (license) | 0 |
| [VillagersPlus](https://modrinth.com/mod/villagersplus) | 9,566,862 | fabric | hard | 8 |
| [Item Borders](https://modrinth.com/mod/item-borders) | 9,469,313 |  | can't port (license) | 0 |
| [Smooth Swapping](https://modrinth.com/mod/smooth-swapping) | 9,409,349 | fabric | easy | 2 |
| [Particle Effects](https://modrinth.com/mod/particle-effects) | 9,266,463 |  | can't port (license) | 0 |
| [Not Enough Recipe Book [NERB]](https://modrinth.com/mod/notenoughrecipebook) | 9,228,514 |  | can't port (license) | 0 |
| [Enchanting Infuser](https://modrinth.com/mod/enchanting-infuser) | 9,075,159 | fabric | partial | 5 |
| [Noxesium](https://modrinth.com/mod/noxesium) | 9,042,829 | fabric | hard | 54 |
| [Animal Feeding Trough](https://modrinth.com/mod/animal_feeding_trough) | 8,994,750 | fabric | easy | 8 |
| [Magnum Torch](https://modrinth.com/mod/magnum-torch) | 8,958,582 | fabric | partial | 3 |
| [GPUBooster](https://modrinth.com/mod/gputape) | 8,892,297 | fabric | hard | 5 |
| [Config Manager](https://modrinth.com/mod/configmanager) | 8,874,211 | fabric | easy | 0 |
| [Macaw's Doors](https://modrinth.com/mod/macaws-doors) | 8,846,664 | fabric | easy | 0 |
| [AdoraBuild: Structures](https://modrinth.com/mod/adorabuild-structures) | 8,825,337 |  | can't port (license) | 0 |
| [Just Enough Breeding (JEBr)](https://modrinth.com/mod/justenoughbreeding) | 8,811,222 | fabric | partial | 2 |
| [ViaFabricPlus](https://modrinth.com/mod/viafabricplus) | 8,803,667 | fabric | hard | 178 |
| [Ageing Spawners](https://modrinth.com/mod/ageing-spawners) | 8,734,714 | neoforge | easy | 0 |
| [Cool Rain](https://modrinth.com/mod/coolrain) | 8,716,567 |  | can't port (license) | 0 |
| [Macaw's Roofs](https://modrinth.com/mod/macaws-roofs) | 8,700,866 |  | can't port (license) | 0 |
| [kennytvs-epic-force-close-loading-screen-mod-for-fabric](https://modrinth.com/mod/forcecloseworldloadingscreen) | 8,679,737 | fabric | hard | 1 |
| [Illager Invasion](https://modrinth.com/mod/illager-invasion) | 8,669,827 | fabric | hard | 27 |
| [Status Effect Bars](https://modrinth.com/mod/status-effect-bars) | 8,661,238 | fabric | easy | 1 |
| [Advanced Loot Info (ALI)](https://modrinth.com/mod/advanced-loot-info) | 8,650,686 | fabric | partial | 16 |
| [TslatEntityStatus](https://modrinth.com/mod/tslatentitystatus) | 8,625,413 | fabric | hard | 2 |
| [voxy](https://modrinth.com/mod/voxy) | 8,624,193 |  | can't port (license) | 0 |
| [Snow! Real Magic! ⛄](https://modrinth.com/mod/snow-real-magic) | 8,604,427 | fabric | partial | 22 |
| [CobbleFurnies](https://modrinth.com/mod/cobblefurnies) | 8,581,251 | fabric | partial | 0 |
| [Custom Villager Trades](https://modrinth.com/mod/custom-villager-trades) | 8,553,019 |  | can't port (license) | 0 |
| [Tweakeroo](https://modrinth.com/mod/tweakeroo) | 8,465,918 | fabric | hard | 49 |
| [Emotecraft](https://modrinth.com/mod/emotecraft) | 8,416,215 | fabric | hard | 39 |
| [FPS Reducer](https://modrinth.com/mod/fps-reducer) | 8,349,698 |  | can't port (license) | 0 |
| [Punchy!](https://modrinth.com/mod/punchy-fpa) | 8,327,310 |  | can't port (license) | 0 |
| [Serene Seasons](https://modrinth.com/mod/serene-seasons) | 8,256,052 |  | can't port (license) | 0 |
| [Kambrik](https://modrinth.com/mod/kambrik) | 8,222,020 |  | error: This jar is for Minecraft 1.21.11 or older: its code uses names that newer versions no longer have (class_1041). Check the mod's file for Minecraft 26.1 or later. | 0 |
| [Crawl](https://modrinth.com/mod/crawl) | 8,202,909 | fabric | easy | 3 |
| [Nyf's Spiders](https://modrinth.com/mod/nyfs-spiders) | 8,133,459 | fabric | partial | 4 |
| [Macaw's Stairs](https://modrinth.com/mod/macaws-stairs) | 8,026,837 |  | can't port (license) | 0 |
| [Drip Sounds](https://modrinth.com/mod/dripsounds) | 8,012,036 | fabric | easy | 2 |
| [Library Ferret](https://modrinth.com/mod/library-ferret) | 7,994,791 |  | can't port (license) | 0 |
| [Full Brightness Toggle](https://modrinth.com/mod/full-brightness-toggle) | 7,974,508 |  | can't port (license) | 0 |
| [Simple Rich Discord Presence](https://modrinth.com/mod/srdp) | 7,967,326 |  | can't port (license) | 0 |
| [Immersive Armors](https://modrinth.com/mod/immersive-armors) | 7,921,686 | fabric | hard | 0 |
| [WalksyLib](https://modrinth.com/mod/walksylib) | 7,906,299 | fabric | hard | 12 |
| [Macaw's Furniture](https://modrinth.com/mod/macaws-furniture) | 7,894,132 |  | can't port (license) | 0 |
| [Better Selection](https://modrinth.com/mod/better-selection) | 7,852,763 | fabric | easy | 0 |
| [Better Archeology](https://modrinth.com/mod/better-archeology) | 7,842,013 | fabric | partial | 14 |
| [Bartering Station](https://modrinth.com/mod/bartering-station) | 7,805,470 | fabric | partial | 1 |
| [Cave Dust](https://modrinth.com/mod/cave-dust) | 7,797,653 | fabric | partial | 0 |
| [Nvidium](https://modrinth.com/mod/nvidium) | 7,772,628 | fabric | hard | 0 |
| [Auth Me](https://modrinth.com/mod/auth-me) | 7,748,708 | fabric | hard | 10 |
| [LAN World Plug-n-Play (mcwifipnp)](https://modrinth.com/mod/mcwifipnp) | 7,736,351 | fabric | hard | 22 |
| [Wakes](https://modrinth.com/mod/wakes) | 7,729,377 | fabric | hard | 0 |
| [Better Compatibility Checker](https://modrinth.com/mod/better-compatibility-checker) | 7,698,139 |  | can't port (license) | 0 |
| [AdventureZ](https://modrinth.com/mod/adventurez) | 7,690,250 | fabric | hard | 33 |
| [Chat Patches](https://modrinth.com/mod/chatpatches) | 7,521,509 | fabric | easy | 8 |
| [Just Enough Resources (JER)](https://modrinth.com/mod/just-enough-resources-jer) | 7,484,821 |  | can't port (license) | 0 |
| [Every Compat (Wood Good)](https://modrinth.com/mod/every-compat) | 7,448,703 |  | can't port (license) | 0 |
| [Trade Cycling](https://modrinth.com/mod/trade-cycling) | 7,436,499 |  | can't port (license) | 0 |
| [Explosive Enhancement](https://modrinth.com/mod/explosive-enhancement) | 7,407,253 | fabric | easy | 2 |
| [Difficulty Lock](https://modrinth.com/mod/difficulty-lock) | 7,399,640 |  | can't port (license) | 0 |
| [Show Me Your Skin!](https://modrinth.com/mod/show-me-your-skin) | 7,355,044 | fabric | partial | 3 |
| [Dynamic Surroundings](https://modrinth.com/mod/dynamicsurroundingsfabric) | 7,348,905 | fabric | hard | 45 |
| [SmartBrainLib](https://modrinth.com/mod/smartbrainlib) | 7,346,841 | fabric | easy | 14 |
| [Bridging Mod](https://modrinth.com/mod/bridging-mod) | 7,345,566 | fabric | partial | 0 |
| [MiniHUD](https://modrinth.com/mod/minihud) | 7,319,238 | fabric | hard | 37 |
| [Nether Chested](https://modrinth.com/mod/nether-chested) | 7,303,643 | fabric | partial | 3 |
| [Sit](https://modrinth.com/mod/bl4cks-sit) | 7,298,008 | fabric | easy | 0 |
| [Configured Defaults](https://modrinth.com/mod/configured-defaults) | 7,284,014 | fabric | hard | 0 |
| [YDM's Weapon Master](https://modrinth.com/mod/weaponmaster) | 7,283,569 | fabric | easy | 4 |
| [Jump Over Fences](https://modrinth.com/mod/jump-over-fences) | 7,238,894 | fabric | easy | 1 |
| [TrashSlot](https://modrinth.com/mod/trashslot) | 7,215,644 |  | can't port (license) | 0 |
| [Combat Roll](https://modrinth.com/mod/combat-roll) | 7,180,301 | fabric | partial | 3 |
| [Camera Overhaul](https://modrinth.com/mod/cameraoverhaul) | 7,159,084 | fabric | easy | 0 |
| [Cape Provider](https://modrinth.com/mod/cape-provider) | 7,133,451 | fabric | hard | 5 |
| [KleeSlabs](https://modrinth.com/mod/kleeslabs) | 7,091,966 |  | can't port (license) | 0 |
| [Immersive UI](https://modrinth.com/mod/immersive-ui) | 7,050,212 |  | can't port (license) | 0 |
| [Client Sort](https://modrinth.com/mod/clientsort) | 7,008,428 | fabric | easy | 5 |
| [Fast Scrolling](https://modrinth.com/mod/fast-scrolling) | 7,000,260 | fabric | hard | 0 |
| [Animatica Refabricated](https://modrinth.com/mod/animaticarefabricated) | 6,994,832 | fabric | partial | 0 |
| [Gnetum](https://modrinth.com/mod/gnetum) | 6,950,753 | fabric | hard | 8 |
| [Sodium Options Mod Compat](https://modrinth.com/mod/sodium-options-mod-compat) | 6,935,718 |  | can't port (license) | 0 |
| [Sawmill](https://modrinth.com/mod/universal-sawmill) | 6,925,604 |  | can't port (license) | 0 |
| [Explorations](https://modrinth.com/mod/explorations) | 6,878,407 |  | can't port (license) | 0 |
| [YUNG's Menu Tweaks](https://modrinth.com/mod/yungs-menu-tweaks) | 6,867,808 | fabric | partial | 2 |
| [Tool Stats](https://modrinth.com/mod/tool-stats) | 6,819,421 | fabric | partial | 0 |
| [Roughly Enough Professions (REP)](https://modrinth.com/mod/roughly-enough-professions-rep) | 6,808,765 | fabric | partial | 0 |
| [True Ending - Ender Dragon Overhaul](https://modrinth.com/mod/true-ending) | 6,802,424 |  | can't port (license) | 0 |
| [Create: Enchantment Industry](https://modrinth.com/mod/create-enchantment-industry) | 6,737,097 | fabric | partial | 6 |
| [Sodium Leaf Culling](https://modrinth.com/mod/sodiumleafculling) | 6,698,966 | fabric | partial | 0 |
| [Applied Energistics 2](https://modrinth.com/mod/ae2) | 6,681,533 |  | can't port (license) | 0 |
| [Spell Engine](https://modrinth.com/mod/spell-engine) | 6,660,525 | fabric | hard | 24 |
| [End Remastered](https://modrinth.com/mod/endrem) | 6,619,784 | fabric | hard | 2 |
| [Krypton Reno](https://modrinth.com/mod/krypton-fnp) | 6,588,296 | neoforge | hard | 9 |
| [Exordium](https://modrinth.com/mod/exordium) | 6,557,327 | fabric | hard | 0 |
| [Held Item Info](https://modrinth.com/mod/held-item-info) | 6,493,179 | fabric | easy | 8 |
| [Cobweb](https://modrinth.com/mod/cobweb) | 6,465,603 |  | can't port (license) | 0 |
| [Falling Leaves (NeoForge/Forge)](https://modrinth.com/mod/fallingleavesforge) | 6,387,680 | neoforge | easy | 5 |
| [Hold My Items](https://modrinth.com/mod/hold-my-items) | 6,382,510 |  | can't port (license) | 0 |
| [Spell Power Attributes](https://modrinth.com/mod/spell-power) | 6,381,942 | fabric | partial | 2 |
| [Jade Addons (Neo/Forge)](https://modrinth.com/mod/jade-addons-forge) | 6,374,389 |  | can't port (license) | 0 |
| [Particular ✨ Reforged](https://modrinth.com/mod/particular-reforged) | 6,350,212 | fabric | partial | 23 |
| [Simple Hats](https://modrinth.com/mod/simple-hats) | 6,330,754 |  | can't port (license) | 0 |
| [Fadeless](https://modrinth.com/mod/fadeless) | 6,306,947 | fabric | easy | 2 |
| [SecurityCraft](https://modrinth.com/mod/security-craft) | 6,260,396 | neoforge | hard | 83 |
| [Camera Utils](https://modrinth.com/mod/camera-utils) | 6,254,269 |  | can't port (license) | 0 |
| [Music Notification](https://modrinth.com/mod/music-notification) | 6,250,405 | fabric | easy | 10 |
| [From The Fog](https://modrinth.com/mod/from-the-fog) | 6,248,669 |  | can't port (license) | 0 |
| [Sophisticated Storage](https://modrinth.com/mod/sophisticated-storage) | 6,247,743 |  | can't port (license) | 0 |
| [Ecologics](https://modrinth.com/mod/ecologics) | 6,209,166 |  | can't port (license) | 0 |
| [In-Game Account Switcher](https://modrinth.com/mod/in-game-account-switcher) | 6,176,741 | fabric | hard | 9 |
| [Redirected](https://modrinth.com/mod/redirected) | 6,162,126 | fabric | hard | 23 |
| [Easy Shulker Boxes](https://modrinth.com/mod/easy-shulker-boxes) | 6,094,938 | fabric | partial | 0 |
| [Snowy Spirit](https://modrinth.com/mod/snowy-spirit) | 6,086,803 |  | can't port (license) | 0 |
| [Macaw's Paths and Pavings](https://modrinth.com/mod/macaws-paths-and-pavings) | 6,065,774 | fabric | easy | 0 |
| [Visuality: Reforged](https://modrinth.com/mod/visuality-forge) | 6,052,826 | neoforge | easy | 2 |
| [Better Days](https://modrinth.com/mod/betterdays) | 6,030,298 | fabric | partial | 4 |
| [Better F1 Reborn](https://modrinth.com/mod/better-f1-reborn) | 6,026,210 | fabric | easy | 0 |
| [Better Clouds](https://modrinth.com/mod/better-clouds) | 5,954,874 | fabric | hard | 17 |
| [MezzConfig](https://modrinth.com/mod/mezzconfig) | 5,886,037 | fabric | easy | 0 |
| [Just Enough Professions (JEP)](https://modrinth.com/mod/just-enough-professions-jep) | 5,882,603 | fabric | partial | 0 |
| [Promenade](https://modrinth.com/mod/promenade) | 5,878,614 |  | can't port (license) | 0 |
| [Search on MCMOD](https://modrinth.com/mod/search-on-mcmod) | 5,867,593 | fabric | easy | 0 |
| [Wizards (RPG Series)](https://modrinth.com/mod/wizards) | 5,848,744 |  | can't port (license) | 0 |
| [Modpack Update Checker](https://modrinth.com/mod/modpack-update-checker) | 5,800,862 |  | can't port (license) | 0 |
| [The Graveyard (Fabric/Neoforge)](https://modrinth.com/mod/the-graveyard-fabric) | 5,794,704 | fabric | hard | 35 |
| [MaFgLib](https://modrinth.com/mod/mafglib) | 5,774,616 | neoforge | hard | 36 |
| [Kaleidoscope World Liquor](https://modrinth.com/mod/kaleidoscope-world-liquor) | 5,765,337 |  | can't port (license) | 0 |
| [Guard Villagers (Fabric/Quilt)](https://modrinth.com/mod/guard-villagers-fabricquilt) | 5,754,465 | fabric | hard | 8 |
| [Immersive Paintings](https://modrinth.com/mod/immersive-paintings) | 5,734,631 | fabric | partial | 4 |
| [Silk](https://modrinth.com/mod/silk) | 5,725,118 | fabric | easy | 15 |
| [Mindful Darkness](https://modrinth.com/mod/mindful-darkness) | 5,723,487 | fabric | partial | 1 |
| [Marlow's Crystal Optimizer](https://modrinth.com/mod/marlow-crystal-optimizer) | 5,718,490 | fabric | easy | 4 |
| [DragonLoot](https://modrinth.com/mod/dragonloot) | 5,702,174 | fabric | easy | 5 |
| [Structure Gel API](https://modrinth.com/mod/structure-gel-api) | 5,695,186 |  | can't port (license) | 0 |
| [Wraith Waystones](https://modrinth.com/mod/fwaystones) | 5,692,913 | fabric | hard | 5 |
| [Elytra Trims](https://modrinth.com/mod/elytra-trims) | 5,649,080 | fabric | easy | 9 |
| [VulkanMod](https://modrinth.com/mod/vulkanmod) | 5,610,341 | fabric | hard | 74 |
| [Chat Tools](https://modrinth.com/mod/chat-tools) | 5,595,002 | fabric | hard | 10 |
| [CC: Tweaked](https://modrinth.com/mod/cc-tweaked) | 5,593,938 |  | can't port (license) | 0 |
| [Macaw's Paintings](https://modrinth.com/mod/macaws-paintings) | 5,588,148 |  | can't port (license) | 0 |
| [Runes](https://modrinth.com/mod/runes) | 5,557,524 |  | can't port (license) | 0 |
| [Extreme sound muffler](https://modrinth.com/mod/extreme_sound_muffler) | 5,512,669 | fabric | partial | 3 |
| [Mutant Monsters](https://modrinth.com/mod/mutant-monsters) | 5,494,270 | fabric | partial | 24 |
| [Ranged Weapon API](https://modrinth.com/mod/ranged-weapon-api) | 5,492,889 | fabric | easy | 8 |
| [Skyblocker • Hypixel Skyblock](https://modrinth.com/mod/skyblocker-liap) | 5,480,081 | fabric | hard | 52 |
| [Reacharound](https://modrinth.com/mod/reacharound) | 5,455,546 |  | can't port (license) | 0 |
| [More Delight (for Farmer's Delight)](https://modrinth.com/mod/more-delight) | 5,435,064 | fabric | partial | 0 |
| [lazy-language-loader](https://modrinth.com/mod/lazy-language-loader) | 5,417,750 | fabric | easy | 0 |
| [TotemCounter](https://modrinth.com/mod/totemcounter) | 5,400,885 | fabric | partial | 3 |
| [Friends&Foes (Forge/NeoForge)](https://modrinth.com/mod/friends-and-foes-forge) | 5,391,779 |  | can't port (license) | 0 |
| [SkyHanni for Hypixel SkyBlock](https://modrinth.com/mod/skyhanni) | 5,371,945 | fabric | hard | 17 |
| [Ok Zoomer - It's Zoom!](https://modrinth.com/mod/ok-zoomer) | 5,367,373 |  | can't port (license) | 0 |
| [Macaw's Trapdoors](https://modrinth.com/mod/macaws-trapdoors) | 5,338,082 | fabric | easy | 0 |
| [Towers of the Wild Modded](https://modrinth.com/mod/totw-modded) | 5,336,264 |  | can't port (license) | 0 |
| [FPS - Display](https://modrinth.com/mod/fpsdisplay) | 5,330,376 | fabric | easy | 0 |
| [BedrockIfy](https://modrinth.com/mod/bedrockify) | 5,303,700 |  | can't port (license) | 0 |
| [No Chat Restrictions](https://modrinth.com/mod/no-chat-restrictions) | 5,301,068 | fabric | hard | 0 |
| [Structure Pool API](https://modrinth.com/mod/structure-pool-api) | 5,270,366 | fabric | hard | 0 |
| [Entity View Distance](https://modrinth.com/mod/entity-view-distance) | 5,188,822 | fabric | easy | 2 |
| [Shield Statuses](https://modrinth.com/mod/shield-statuses) | 5,179,962 | fabric | partial | 1 |
| [Huge Structure Blocks](https://modrinth.com/mod/huge-structure-blocks) | 5,162,434 | fabric | hard | 7 |
| [Detail Armor Bar Reconstructed](https://modrinth.com/mod/detail-armor-bar-reconstructed) | 5,102,998 | fabric | partial | 1 |
| [Net Music](https://modrinth.com/mod/net-music) | 5,078,514 |  | can't port (license) | 0 |
| [Yuushya Townscape](https://modrinth.com/mod/yuushya-townscape) | 5,074,825 |  | can't port (license) | 0 |
| [Corpse](https://modrinth.com/mod/corpse) | 5,058,024 |  | can't port (license) | 0 |
| [Jade Addons (Fabric)](https://modrinth.com/mod/jade-addons-fabric) | 5,056,917 |  | can't port (license) | 0 |
| [VoidZ](https://modrinth.com/mod/voidz) | 5,050,574 | fabric | partial | 5 |
| [Pufferfish's Skills](https://modrinth.com/mod/skills) | 5,015,913 |  | can't port (license) | 0 |
| [Fragmentum](https://modrinth.com/mod/fragmentum) | 5,002,243 |  | can't port (license) | 0 |
| [Man of Many Planes](https://modrinth.com/mod/man-of-many-planes) | 5,000,855 |  | can't port (license) | 0 |
| [Better Tridents](https://modrinth.com/mod/better-tridents) | 4,997,152 | fabric | partial | 2 |
| [Toni's Immersive Lanterns](https://modrinth.com/mod/immersive-lanterns) | 4,996,779 |  | can't port (license) | 0 |
| [Jewelry (RPG Series)](https://modrinth.com/mod/jewelry) | 4,969,508 |  | can't port (license) | 0 |
| [Thermoo](https://modrinth.com/mod/thermoo) | 4,967,926 | fabric | partial | 23 |
| [Macaw's Holidays](https://modrinth.com/mod/macaws-holidays) | 4,961,631 |  | can't port (license) | 0 |
| [Dark Loading Screen](https://modrinth.com/mod/dark-loading-screen) | 4,947,309 | fabric | partial | 4 |
| [PlayerRevive](https://modrinth.com/mod/playerrevive) | 4,932,112 | neoforge | hard | 6 |
| [Colorful Hearts](https://modrinth.com/mod/colorful-hearts) | 4,918,245 | fabric | partial | 6 |
| [Prefab](https://modrinth.com/mod/prefab) | 4,914,051 | fabric | easy | 1 |
| [YUNG's Cave Biomes](https://modrinth.com/mod/yungs-cave-biomes) | 4,913,615 |  | can't port (license) | 0 |
| [Move Subtitles](https://modrinth.com/mod/move-subtitles) | 4,911,449 | fabric | easy | 0 |
| [Common Network](https://modrinth.com/mod/common-network) | 4,904,430 | fabric | easy | 0 |
| [Sounds Be Gone!](https://modrinth.com/mod/soundsbegone) | 4,895,928 | fabric | partial | 2 |
| [Snow](https://modrinth.com/mod/snow) | 4,889,346 |  | can't port (license) | 0 |
| [Nicer Skies](https://modrinth.com/mod/nicer-skies) | 4,887,414 | fabric | easy | 1 |
| [Polymer](https://modrinth.com/mod/polymer) | 4,886,777 | fabric | hard | 140 |
| [Carved Wood](https://modrinth.com/mod/carved-wood) | 4,869,667 |  | can't port (license) | 0 |
| [Frostiful](https://modrinth.com/mod/frostiful) | 4,833,587 | fabric | partial | 47 |
| [L2 Library](https://modrinth.com/mod/l2library) | 4,823,581 | neoforge | partial | 0 |
| [Dungeons and Taverns Ancient City Overhaul](https://modrinth.com/mod/dungeons-and-taverns-ancient-city-overhaul) | 4,805,612 |  | can't port (license) | 0 |
| [Better Than Mending](https://modrinth.com/mod/better-than-mending) | 4,754,458 | fabric | easy | 0 |
| [ToadLib](https://modrinth.com/mod/toadlib) | 4,753,264 | fabric | hard | 3 |
| [Status Effect Timer](https://modrinth.com/mod/statuseffecttimer) | 4,699,232 | fabric | easy | 0 |
| [Distraction Free Recipes (EMI / REI / JEI)](https://modrinth.com/mod/distraction-free-recipes) | 4,671,602 |  | can't port (license) | 0 |
| [Accurate Block Placement Reborn](https://modrinth.com/mod/accurate-block-placement-reborn) | 4,669,317 | fabric | easy | 4 |
| [Longer Chat History](https://modrinth.com/mod/longer-chat-history) | 4,662,365 |  | can't port (license) | 0 |
| [Moar Concrete](https://modrinth.com/mod/moar-concrete) | 4,645,562 | fabric | easy | 0 |
| [Shield Fixes](https://modrinth.com/mod/complete-shield-fixes) | 4,638,235 | fabric | partial | 0 |
| [Diagonal Walls](https://modrinth.com/mod/diagonal-walls) | 4,636,077 | fabric | partial | 0 |
| [MacOS Input Fixes](https://modrinth.com/mod/macos-input-fixes) | 4,608,472 | fabric | hard | 1 |
| [Storage Drawers](https://modrinth.com/mod/storagedrawers) | 4,594,629 | fabric | easy | 3 |
| [Diagonal Windows](https://modrinth.com/mod/diagonal-windows) | 4,582,964 | fabric | partial | 0 |
| [Server Pinger Fixer](https://modrinth.com/mod/serverpingerfixer) | 4,579,210 | fabric | hard | 1 |
| [Universal Bone Meal](https://modrinth.com/mod/universal-bone-meal) | 4,546,192 | fabric | partial | 2 |
| [Macaw's Lights and Lamps](https://modrinth.com/mod/macaws-lights-and-lamps) | 4,537,677 |  | can't port (license) | 0 |
| [WTHIT](https://modrinth.com/mod/wthit) | 4,525,894 |  | can't port (license) | 0 |
| [LibZ](https://modrinth.com/mod/libz) | 4,467,785 | fabric | partial | 3 |
| [No Telemetry](https://modrinth.com/mod/no-telemetry) | 4,462,782 | fabric | hard | 1 |
| [BetterHurtCam](https://modrinth.com/mod/betterhurtcam) | 4,398,683 | fabric | partial | 0 |
| [Medieval Buildings](https://modrinth.com/mod/medieval-buildings) | 4,394,915 |  | can't port (license) | 0 |
| [The Bumblezone - NeoForge/Forge](https://modrinth.com/mod/the-bumblezone) | 4,389,709 |  | can't port (license) | 0 |
| [MCA Reborn](https://modrinth.com/mod/minecraft-comes-alive-reborn) | 4,376,480 | fabric | hard | 52 |
| [Plasmo Voice](https://modrinth.com/mod/plasmo-voice) | 4,346,613 | fabric | partial | 27 |
| [Grind enchantments](https://modrinth.com/mod/grind-enchantments) | 4,332,379 | fabric | partial | 5 |
| [Fast Item Frames](https://modrinth.com/mod/fast-item-frames) | 4,324,719 | fabric | hard | 4 |
| [CraterLib](https://modrinth.com/mod/craterlib) | 4,311,482 | fabric | hard | 7 |
| [Armor Statues](https://modrinth.com/mod/armor-statues) | 4,288,500 | fabric | partial | 0 |
| [Joy of Painting](https://modrinth.com/mod/joy-of-painting) | 4,285,112 | fabric | partial | 5 |
| [Faux Custom Entity Data](https://modrinth.com/mod/faux-custom-entity-data) | 4,252,815 | fabric | easy | 0 |
| [Female Gender Mod](https://modrinth.com/mod/female-gender) | 4,235,806 | fabric | hard | 12 |
| [Better ModList](https://modrinth.com/mod/better-modlist) | 4,224,874 | neoforge | partial | 12 |
| [Autochef's Delight](https://modrinth.com/mod/autochefs-delight) | 4,203,240 |  | can't port (license) | 0 |
