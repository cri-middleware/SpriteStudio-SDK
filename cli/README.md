[**日本語**](./README.ja.md) | [**English**](./README.md)

# ssconverter-cli

The build-time tool of the [SpriteStudio-SDK](https://github.com/cri-middleware/SpriteStudio-SDK/blob/HEAD/README.md) workflow: parses SpriteStudio project files (`.sspj` and the referenced `.ssae` / `.ssee` / `.ssqe` / `.ssce`) and emits the runtime binaries the SDK plays back — `.ssab` (animation) and `.ssqb` (sequence pack).

This CLI wraps [libssconverter](https://github.com/cri-middleware/SpriteStudio-SDK/tree/HEAD/libs/ssconverter) — the same converter the Players' built-in importers run. The runtime side lives in [libssruntime](https://github.com/cri-middleware/SpriteStudio-SDK/tree/HEAD/libs/ssruntime).

# Installation

## Prebuilt binaries (recommended)

Download the zip for your platform. No build environment required.

Each release carries one zip per platform under a fixed name, so these links always give the latest. Every version is on [GitHub Releases](https://github.com/cri-middleware/SpriteStudio-SDK/releases).

| Platform | Archive |
|---|---|
| macOS (Apple silicon and Intel) | [`ssconverter-cli-macos.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-macos.zip) |
| Windows x64 | [`ssconverter-cli-windows.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-windows.zip) |
| Windows ARM64 | [`ssconverter-cli-windows-arm64.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-windows-arm64.zip) |
| Linux x64 | [`ssconverter-cli-linux.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-linux.zip) |
| Linux ARM64 | [`ssconverter-cli-linux-aarch64.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-linux-aarch64.zip) |

```bash
$ curl -fsSLO https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-macos.zip
$ unzip ssconverter-cli-macos.zip -d ssconverter-cli
$ ./ssconverter-cli/ssconverter-cli --version
```

To pin a version, replace `latest/download` with `download/<tag>`. `SHA256SUMS` in the same release verifies the zip.

## Build from source

Requires a Rust toolchain ([rustup](https://rustup.rs/)), version **1.100 or newer**. From the repository root:

```bash
$ cargo install --path cli
```

# Usage

`ssconverter-cli` collects all `.sspj` files from the paths you pass (walking directories recursively) and runs in **Single Mode** when that resolves to 1 project, or **Batch Mode** in parallel when it resolves to 2 or more projects.

## Single Mode

Converts a single `.sspj` project file.
In this mode, you can specify an output directory.

```bash
# Convert a single project
$ ssconverter-cli project.sspj

# Convert and specify output directory
$ ssconverter-cli project.sspj -o ./output_folder
```

### Options (Single Mode)
- `-e`, `--embedded`: Embed referenced assets (images, etc.) directly into the generated `.ssab` file.
- `-o`, `--out-dir <directory>`: Specify the output directory for generated files.
- `--json`: Print one JSON object on stdout in place of the progress log ([JSON report](#json-report)).
- `-h`, `--help`: Print help information.
- `-V`, `--version`: Print version information.

## Batch Mode

Converts multiple `.sspj` projects at once.
You can pass multiple file paths or directories containing `.sspj` files.
In this mode, the `--out-dir` option is ignored; each output is written next to its source `.sspj`, as [Output](#output) describes.

```bash
# Convert multiple specific files
$ ssconverter-cli project1.sspj project2.sspj

# Convert all sspj files found in directories (recursive)
$ ssconverter-cli ./assets/projects ./extra_assets
```

### Options (Batch Mode)
- `-e`, `--embedded`: Embed referenced assets directly into the generated `.ssab` files.
- `--json`: Print one JSON object on stdout in place of the progress log ([JSON report](#json-report)).
- `-h`, `--help`: Print help information.
- `-V`, `--version`: Print version information.

_Note: The `--out-dir` option is not available in batch mode._

## Exit status

In either mode, the run exits with a non-zero status when a path given does not exist, when no `.sspj` is found at the paths, or when a project fails to convert. Every such path and project is named on stderr, and the projects that can be converted still are.

# Examples

**1. Basic Conversion**

Generates `project/` folder next to `project.sspj`.

```bash
$ ssconverter-cli my_game/project.sspj
```

**2. Embedded Assets**

Creates a single binary containing all textures, useful for simple distribution.

```bash
$ ssconverter-cli my_game/project.sspj --embedded
```

# Output

For each `.sspj` converted, a directory is produced next to the source file (unless `--out-dir` is set in single mode):

| Mode | Output directory | Contents |
|---|---|---|
| Default | `<name>/` | `.ssab` (one per animation pack, `.ssae`), `.ssqb` (per sequence pack, if `.ssqe` is referenced), and copies of referenced textures |
| `--embedded` | `<name>_emb/` | Same as above, but referenced assets are inlined into each `.ssab` (no separate texture copies) |

The run prints a line for each binary it wrote, `Wrote <path> (animations: …)` or, for an `.ssqb`, `(sequences: …)`: the names a player can be asked to play.

## JSON report

With `--json`, the run prints one JSON object on stdout in place of the progress log, and nothing on stderr. A script or a coding assistant reads what each project wrote, or why it failed, from there instead of from the log. The exit status does not change.

Converting `Ringo.sspj` with `-o out` prints this, with the name lists shortened:

```json
{
  "ok": true,
  "converter": "7.0.0-beta.1+74d9805",
  "ssab_schema": 1,
  "ssqb_schema": 1,
  "projects": [
    {
      "path": "/work/Ringo.sspj",
      "ok": true,
      "output_dir": "out",
      "binaries": [
        { "path": "out/Ringo.ssab", "animations": ["attack1", "attack2"] },
        { "path": "out/Ringo.ssqb", "sequences": ["attack", "dead"] },
        { "path": "out/Ringo_tyu.ssab", "animations": ["anime_1"] }
      ],
      "assets": ["out/Ringo.png"]
    }
  ],
  "missing": []
}
```

- `ok` is `false` when a project fails, a path given does not exist, or no `.sspj` is found at the paths. The last also sets a top-level `error.message`.
- A project that fails has `"ok": false` and an `error.message`, the text the log prints, in place of `output_dir`, `binaries` and `assets`.
- An `.ssab` lists its `animations` and an `.ssqb` its `sequences`: the names a player can be asked to play. `assets` are the files the `.ssab` files load, and stay empty with `--embedded`. Both are joined onto `output_dir`, so they open from where the run started.
- `missing` lists the paths given that do not exist.
- Later releases may add keys. The ones here keep their meaning.

# Next Steps

Once `.ssab` files are generated, hand them to your Player; its documentation says where they go. To bring them into an engine yourself, load them through [libssruntime](https://github.com/cri-middleware/SpriteStudio-SDK/tree/HEAD/libs/ssruntime), with the [Player Porting Guide](https://github.com/cri-middleware/SpriteStudio-SDK/blob/HEAD/libs/ssruntime/docs/README.md) as the integration guidance.

# For Developers

For build, test, and contribution instructions, see [CONTRIBUTING.md](../CONTRIBUTING.md#development-environment). To run only this crate's integration tests (`cli/tests/`):

```bash
$ cargo test -p ssconverter-cli
```
