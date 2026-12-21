# Changelog

Each entry lists the files changed, the behaviour change, the default and what is still untested. The commit is the one that adds the entry.

## Unreleased

### Slim VRAM margin switch

- **Files:** `crates/larp-gpu/src/cardmem.rs`, `crates/larp-gpu/src/cardmem/trim/rules.rs`, `docs/environment-variables.md`.
- **Behaviour:** `LARP_VRAM_SLIM_MARGIN=1` keeps 1/32 of the VRAM budget free (at least 160 MiB) instead of 1/16 (at least 256 MiB). On a 7.1 GiB budget the heap growth target rises from about 6816 to 7043 MiB. This raises the ceiling on VRAM use; it does not lower use. The background trimmer now takes its target from the same function as the heaps.
- **Default:** off. With it off, the target is unchanged.
- **Untested:** in-game, on any GPU. No VRAM or frametime measurement exists. Unit tests ran under Wine without D3D12, and the MSVC build was not run.
