# Horizon PE iOS 1.1.1 compatibility port

## Exact target

- Horizon PE release: `v1.1.1`
- Source repository: https://github.com/shopifygav222/horizon-pocket-edition-ios
- Source commit: `8973ff002e2cb188572114cfef0a724ea9c02244`
- Horizon base recorded by the iOS sync ledger: `c98a51a664`
- Native mixins revision: `5a64af938ec86b00d53d16a408aabc0038fb3e57`
- Rust toolchain recorded by the target source: `1.99.1`

The build uses the iOS repository's own `packaging/ios/native_stage.sh`, which in turn uses its pinned `packaging/android/native_build.sh` mixins revision and the repository's `native_mod_adapt.py` / `native_stage_cfg.py` transformations.

## 1.1.1 hook changes

The older bundle targeted `horizon_client::game::Game<'_>::break_block`. That method is absent in the 1.1.1 source. The actual player-mining method is:

```rust
fn break_block_as_player(&mut self, pos: [i32; 3]) -> Result<bool>
```

Veinminer now hooks `horizon_client::game::Game<'_>::break_block_as_player`. The cancellable helper returns `ControlFlow<Result<bool>>` to match the method's return type.

Veinminer calls `break_block_as_player` for the original block and every additional block. That means the hook needs a re-entry guard: the outer call starts the connected-mining operation, while nested calls made by the adapter continue into Horizon's unmodified function body. The guard is thread-local and depth-counted so it is reset even when the mining path returns an error.

The adapter now preserves the method's boolean result. The engine report carries `origin_broken`, and the cancellable injection returns that value for the original click.

## Commands

The command handler moved from the former `game::commands` module to:

```
horizon_client::game::administration::commands::Game<'_>::run_command
```

The hook is retargeted there. The former guest-command injection was removed because the 1.1.1 guest packet method now has a different signature and queues commands for later execution. Guest commands run through `run_command` once the guest's player context is active, so the same command hook handles local and guest command execution.

## Native iOS build

The build workflow performs the same older-format native-mod route documented by Horizon PE:

1. Put the mod files under the target source's `native-mods/veinminer/mixins/veinminer`.
2. Use `tools/ios_native_mods.py` to validate and fetch the source bundle.
3. Run `packaging/ios/native_stage.sh` against the exact target checkout. This applies the native mixins and the target repository's compatibility transforms.
4. Run `cargo build --release --keep-going --target aarch64-apple-ios -p horizon-ios-game`.
5. Package the unsigned Horizon PE application and include `native-mods.json` so the Mods page can identify the built-in mod.

The source-only `.hnmod` artifact is not the compiled app. The `.ipa` artifact is the full app with Veinminer compiled into its game binary.

## Verification status

The source and hook targets have been adapted to the exact 1.1.1 commit. Final compatibility is only confirmed when the GitHub Actions run completes successfully. In-game behavior still needs to be tested in Horizon PE.
