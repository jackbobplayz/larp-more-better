# Changelog

## Unreleased

- **Windows test build and VRAM test tool.** Files: `.github/workflows/windows-test-build.yml`, `tools/vram-test/`.
  Behaviour: builds the baseline and a candidate `larp.exe` on Windows and packs them with a tool that records video
  memory once a second and every frame time. No engine or launcher change. Default: not part of a release; the
  tool's `use` command turns on `LARP_QA_REMOTE` in the tester's `lmb.toml` and `restore` undoes it. Untested: with
  the real game or on the RTX 5060 Ti 8 GB; checked on a Windows runner against simulated data.
