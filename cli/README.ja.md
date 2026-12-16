[**English**](./README.md) | [**日本語**](./README.ja.md)

# ssconverter-cli

[SpriteStudio-SDK](https://github.com/cri-middleware/SpriteStudio-SDK/blob/HEAD/README.ja.md) のワークフローにおけるビルド時のツールです。SpriteStudio のプロジェクトファイル (`.sspj` と、そこから参照される `.ssae` / `.ssee` / `.ssqe` / `.ssce`) を解析し、SDK が再生するランタイムバイナリ — `.ssab`（アニメーション）と `.ssqb`（シーケンスパック） — を生成します。

本 CLI は [libssconverter](https://github.com/cri-middleware/SpriteStudio-SDK/tree/HEAD/libs/ssconverter) のラッパーで、各 Player に組み込まれたインポーターと同じ変換を行います。ランタイム側は [libssruntime](https://github.com/cri-middleware/SpriteStudio-SDK/tree/HEAD/libs/ssruntime) を参照してください。

# インストール

## ビルド済みバイナリ（推奨）

お使いのプラットフォームの zip をダウンロードしてください。ビルド環境は不要です。

各リリースにはプラットフォームごとの zip が固定の名前で入っているため、次のリンクは常に最新版を指します。すべての版は [GitHub Releases](https://github.com/cri-middleware/SpriteStudio-SDK/releases) にあります。

| プラットフォーム | アーカイブ |
|---|---|
| macOS（Apple silicon・Intel） | [`ssconverter-cli-macos.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-macos.zip) |
| Windows x64 | [`ssconverter-cli-windows.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-windows.zip) |
| Windows ARM64 | [`ssconverter-cli-windows-arm64.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-windows-arm64.zip) |
| Linux x64 | [`ssconverter-cli-linux.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-linux.zip) |
| Linux ARM64 | [`ssconverter-cli-linux-aarch64.zip`](https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-linux-aarch64.zip) |

```bash
$ curl -fsSLO https://github.com/cri-middleware/SpriteStudio-SDK/releases/latest/download/ssconverter-cli-macos.zip
$ unzip ssconverter-cli-macos.zip -d ssconverter-cli
$ ./ssconverter-cli/ssconverter-cli --version
```

版を固定するには `latest/download` を `download/<tag>` に置き換えてください。同じリリースの `SHA256SUMS` で zip を検証できます。

## ソースからビルド

Rust ツールチェイン（[rustup](https://rustup.rs/)）の **1.100 以降** が必要です。リポジトリのルートから:

```bash
$ cargo install --path cli
```

# 使い方

`ssconverter-cli` は、渡されたパスから `.sspj` ファイルを収集し（ディレクトリは再帰的に探索）、対象が 1 プロジェクトなら**シングルモード**、2 プロジェクト以上なら並列の**バッチモード**で動作します。

## シングルモード (Single Mode)

単一の `.sspj` プロジェクトファイルを変換します。このモードでは、出力ディレクトリの指定が可能です。

```bash
# 単一のプロジェクトを変換
$ ssconverter-cli project.sspj

# 出力ディレクトリを指定して変換
$ ssconverter-cli project.sspj -o ./output_folder
```

### オプション (シングルモード)
- `-e`, `--embedded`: 参照されているアセット（画像など）を生成される `.ssab` ファイル内に直接埋め込みます。
- `-o`, `--out-dir <directory>`: 生成ファイルの出力先ディレクトリを指定します。
- `--json`: 進捗のログの代わりに、標準出力に JSON のオブジェクトを 1 つ出します（[JSON の報告](#json-の報告)）。
- `-h`, `--help`: ヘルプを表示します。
- `-V`, `--version`: バージョン情報を表示します。

## バッチモード (Batch Mode)

複数の `.sspj` プロジェクトをまとめて変換します。複数のファイルパス、またはディレクトリを指定することができます（ディレクトリ内の `.sspj` は再帰的に検索されます）。このモードでは `--out-dir` オプションは無視され、出力は各 `.sspj` の隣に生成されます（[出力](#出力) を参照）。

```bash
# 特定の複数ファイルを変換
$ ssconverter-cli project1.sspj project2.sspj

# 指定ディレクトリ以下のすべての sspj を変換
$ ssconverter-cli ./assets/projects ./extra_assets
```

### オプション (バッチモード)
- `-e`, `--embedded`: アセットを `.ssab` ファイル内に埋め込みます。
- `--json`: 進捗のログの代わりに、標準出力に JSON のオブジェクトを 1 つ出します（[JSON の報告](#json-の報告)）。
- `-h`, `--help`: ヘルプを表示します。
- `-V`, `--version`: バージョン情報を表示します。

_注意: バッチモードでは `--out-dir` オプションは利用できません。_

## 終了ステータス

どちらのモードでも、指定したパスが存在しないとき、指定したパスに `.sspj` が見つからないとき、プロジェクトの変換に失敗したときは、0 以外の終了ステータスで終わります。該当するパスとプロジェクトはすべて標準エラーに出力され、変換できるプロジェクトはそのまま変換されます。

# 使用例

**1. 基本的な変換**

`project.sspj` と同じ階層に `project/` フォルダが生成されます。

```bash
$ ssconverter-cli my_game/project.sspj
```

**2. アセット埋め込み**

テクスチャなどの依存ファイルをすべて含んだ単一のバイナリを生成します。配布や管理を単純化したい場合に便利です。

```bash
$ ssconverter-cli my_game/project.sspj --embedded
```

# 出力

`.sspj` を変換するたびに、ソースファイルの隣にディレクトリが生成されます（シングルモードで `--out-dir` を指定した場合を除く）:

| モード | 出力ディレクトリ | 中身 |
|---|---|---|
| デフォルト | `<name>/` | `.ssab`（アニメパック `.ssae` ごとに 1 つ）、`.ssqb`（`.ssqe` が参照されている場合のシーケンスパック）、参照されているテクスチャのコピー |
| `--embedded` | `<name>_emb/` | 同上ですが、参照アセットは各 `.ssab` 内に埋め込まれます（テクスチャの別ファイルは生成されません） |

実行すると、書き出したバイナリごとに `Wrote <path> (animations: …)`（`.ssqb` なら `(sequences: …)`）の行が出ます。Player に渡せる名前はここで分かります。

## JSON の報告

`--json` を付けると、進捗のログの代わりに、標準出力に JSON のオブジェクトを 1 つ出し、標準エラーには何も出しません。スクリプトやコーディングアシスタントは、各プロジェクトが何を書いたか、なぜ失敗したかを、ログでなくここから読めます。終了ステータスは変わりません。

`Ringo.sspj` を `-o out` で変換すると、次のように出ます（名前の一覧は短くしています）:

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

- `ok` は、変換に失敗したプロジェクトがあるとき、指定したパスが存在しないとき、指定したパスに `.sspj` が見つからないときに `false` です。最後の場合は、一番上に `error.message` も付きます。
- 失敗したプロジェクトは、`output_dir`・`binaries`・`assets` の代わりに `"ok": false` と `error.message`（ログに出るのと同じ文）を持ちます。
- `.ssab` は `animations` を、`.ssqb` は `sequences` を持ちます。Player に渡せる名前です。`assets` は `.ssab` が読み込むファイルで、`--embedded` のときは空です。どちらも `output_dir` に繋げたパスなので、実行した場所から開けます。
- `missing` は、指定したパスのうち存在しないものです。
- 今後のリリースでキーが増えることがあります。ここにあるキーの意味は変えません。

# 次のステップ

`.ssab` ファイルが生成できたら、お使いの Player に渡します。置き場所はその Player のドキュメントにあります。ゲームエンジンに自分で組み込む場合は [libssruntime](https://github.com/cri-middleware/SpriteStudio-SDK/tree/HEAD/libs/ssruntime) を通じて読み込みます。実装手順は [Player 移植ガイド](https://github.com/cri-middleware/SpriteStudio-SDK/blob/HEAD/libs/ssruntime/docs/README.ja.md) を参照してください。

# 開発者向け

ビルド・テスト・コントリビュートの手順は [CONTRIBUTING.md](../CONTRIBUTING.md#開発環境のセットアップ) を参照してください。このクレートの統合テスト（`cli/tests/`）だけを実行するには、リポジトリのルートで次を実行します。

```bash
$ cargo test -p ssconverter-cli
```
