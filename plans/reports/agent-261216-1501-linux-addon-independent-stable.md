# Linux addon independent rebuild: stable digest across runner images

## Finding
- Local proof: the same commit built twice with `cargo build --locked --release --workspace`, from two different checkout paths and two different `CARGO_TARGET_DIR`s, gives a byte-identical `libfgos_node_addon.so`. Embedded build paths, build-id, codegen units and the static libonnxruntime link are therefore not the source of the rc.33 mismatch (CI builds at the same path every time).
- The library's ELF `.comment` section carries the build host's compiler provenance: `rustc`, `clang`, `Linker: LLD`, and one `GCC: (Ubuntu 11.4.0-1ubuntu1~22.04.N) 11.4.0` string per gcc-built input, the system crt objects included. N changes with each runner image update (20261207.385.1 vs 20261213.390.1), so identical sources digest differently. Proven: patching only that string gives a different digest, and removing `.comment` gives the same digest for both.
- Not proven: that the image update really changed the gcc patch level in rc.33; the mismatching `.so` was never saved. It is the only host-dependent byte source found by inspection.

## Change
- `scripts/lib/release-artifact.mjs`: `normalizeNativeAddon` removes `.comment` (Linux only, via `objcopy`; fails loudly when missing).
- `scripts/build-rust-distribution.mjs`: normalizes the staged addon before its digest goes in the manifest.
- `.github/workflows/release-assets.yml`: the independent rebuild normalizes before digesting; both addon files are uploaded for every target (the empty mismatch upload came from Linux jobs never uploading the files); a Linux step prints gcc/libc/binutils package versions in both jobs so the next mismatch is attributable.
- `test/scripts/release-packaging.test.mjs`: workflow wiring plus an objcopy-based test that two ELF files differing only in gcc string digest equal after normalization.
- `changelog.d/261216-1501-linux-addon-reproducible-across-runner-images.md`.
- The comparison itself is unchanged: shipped and independent digests are still compared byte for byte.

## Verification
- Local: `node --test test/scripts/release-packaging.test.mjs` 20/20 pass; the normalized addon still `dlopen`s; normalization is idempotent.
- Only on CI: that the suite's independent Linux job now matches on the newer image. If it still differs, the uploaded pair (`*-independent-addon-file-*`, `*-shipped-addon-file-*`, plus mismatch artifact) shows where; `cmp -l` and `readelf -S` first.
