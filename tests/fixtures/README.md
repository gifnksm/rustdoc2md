# Rustdoc JSON Fixtures

`src/` contains the Rust source files. Each `v<format-version>/` directory
contains the rustdoc JSON generated from those sources for that format version.
The fixtures retain paths for indexed items and crate-root link targets, along
with their external crate entries. The generator clears target features.

## Regenerate the Fixtures

Regeneration requires Bash, `jq`, and the rustup toolchains listed in
[`generate-rustdoc-fixture`](../../scripts/generate-rustdoc-fixture).
From the repository root, generate fixtures for all configured versions and
sources with this command.

```sh
scripts/generate-rustdoc-fixture
```

Pass a format version to regenerate only that version's fixtures.

```sh
scripts/generate-rustdoc-fixture 61
```

Regeneration replaces each selected version directory with the generated files
after all generation and format checks succeed. Keep fixture sources in `src/`
and reserve the version directories for generated files.

The tests read the JSON fixtures from the repository without running rustdoc.
