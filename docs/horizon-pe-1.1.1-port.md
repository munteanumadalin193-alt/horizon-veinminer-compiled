# Horizon PE 1.1.1 compatibility work

This branch is a compatibility work-in-progress for Horizon PE iOS 1.1.1 (Starling-based).

## Verified target information
- iOS port repository: https://github.com/shopifygav222/horizon-pocket-edition-ios
- iOS sync ledger: `IOS-SYNC.md`
- The iOS port documents that its native-mixin build stages mixin bundles against the port's pinned Starling source and Mixins tool revision.
- The existing Veinminer bundle is pinned to a different Horizon revision and uses injection targets that have not yet been verified against the iOS target.

## Important
This branch is **not yet compatible or compiled**. Do not change only the revision pin to make it appear compatible. A real port must verify the block-break injection target and all adapter calls against the exact iOS target source, then pass the target's native staging/compiler.

## Port checklist
- [ ] Resolve and pin the exact Horizon PE 1.1.1 source commit.
- [ ] Resolve and pin the exact horizon-mixins revision used by the target build.
- [ ] Verify the block-break target and its argument bindings.
- [ ] Adapt the Veinminer adapter to the target's changed APIs.
- [ ] Run native staging and compile checks on the target source.
- [ ] Package the resulting bundle and test it in Horizon PE.
