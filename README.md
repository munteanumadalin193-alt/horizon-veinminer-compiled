# Veinminer for Horizon PE iOS

An unofficial Rust Veinminer port for **Horizon Pocket Edition iOS 1.1.1**, Minecraft Java 26.3.

- Veinminer version: **0.3.3**
- Horizon PE source: `shopifygav222/horizon-pocket-edition-ios` at `8973ff002e2cb188572114cfef0a724ea9c02244`
- Native mixin tool revision: `5a64af938ec86b00d53d16a408aabc0038fb3e57`

The compatibility work is on the `compat/horizon-pe-1.1.1` branch. It targets the actual 1.1.1 player-mining entry point, `Game::break_block_as_player`, and uses a re-entry guard so connected blocks are broken through Horizon's normal player-mining path.

## What it does

Breaking a configured block mines its connected vein, including diagonal neighbours. Each extra block is passed through Horizon's existing player-mining code, preserving the game's ordinary block removal, drops, experience, tool wear, statistics and updates.

Creative, adventure and spectator modes do not trigger extra mining. The defaults group matching ore variants and wood species, with a maximum chain of 100 blocks and a 20-tick cooldown.

The engine supports block/tool groups, per-group overrides, per-player toggles, sneak/tool/permission checks, search radius, durability protection and extra hunger cost. It searches loaded chunks only, rechecks blocks before mining and stops when an extra break fails or the tool is exhausted. See [configuration](docs/configuration.md).

## Build for Horizon PE 1.1.1

You do not need to install Rust or Xcode locally.

The GitHub Actions workflow **Build Veinminer for Horizon PE iOS 1.1.1** checks out the pinned Horizon PE source, puts this mod into its older-format native-mod staging folder, runs Horizon's own `native_stage.sh`, compiles the iOS game and packages an unsigned IPA.

To make the source bundle locally:

```sh
python3 tools/package.py
```

This creates `target/veinminer-0.3.3.hnmod`. It is a source bundle, not a Minecraft resource pack and not the compiled iOS app.

When the GitHub Actions run succeeds, download the artifact named `horizon-pe-1.1.1-veinminer-ipa`. The IPA is unsigned; install it with your usual iOS sideloading app. The app is built from the Horizon PE 1.1.1 source and has Veinminer compiled into its game binary. The separate `veinminer-0.3.3-hnmod` artifact is the source bundle.

## Commands

- `/veinminer` or `/veinminer status`: show your session toggle.
- `/veinminer toggle`, `/veinminer on`, `/veinminer off`: change your toggle.
- `/veinminer reload`: reload the JSON configuration; permission level 2 required.

Toggles are keyed by the acting player's UUID within each world on the hosting thread and last for that thread's session. Commands have no custom client autocomplete and cannot be nested under `/execute`.

Without `HORIZON_VEINMINER_CONFIG`, the built-in defaults apply. A malformed startup config disables extra mining and prints its error; a failed reload keeps the previously loaded configuration.

## Compatibility

This branch is intended for the exact Horizon PE iOS 1.1.1 source commit above. The GitHub Actions build is the compatibility check: the native stage must apply cleanly and the iOS game must compile. A successful compile does not replace in-game testing.

The ordinary `main` branch and its earlier Horizon pin are unchanged.
