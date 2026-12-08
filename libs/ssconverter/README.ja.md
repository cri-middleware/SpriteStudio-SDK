[**English**](./README.md) | [**日本語**](./README.ja.md)

# libssconverter

SpriteStudio のプロジェクトファイル (`.sspj`) を、ランタイムに最適化されたバイナリ形式 (`.ssab`, `.ssqb`) に変換するためのライブラリです。

`sspj` クレートを使用してプロジェクトを解析し、`ssab` クレートを使用して FlatBuffers バイナリを生成します。

# 主な機能

- **プロジェクト変換**: `.sspj` (プロジェクト) を `.ssab` (アニメーション) に、`.ssqe` (シーケンス) を `.ssqb` に変換します。
- **最適化**: FlatBuffers のシリアライズ時に、座標、色、文字列などのデータ構造を重複排除 (Deduplication) します。これにより、バイナリサイズを大幅に削減（複雑なアニメーションでは 50% 以上削減されることもあります）し、実行時のキャッシュ効率を向上させます。
- **埋め込みモード**: 参照されているアセット（画像など）をバイナリ内に直接埋め込むオプションをサポートしています。
- **C-API / FFI**: C++ など他の言語から利用するための C 互換インターフェースを提供します。

# インストール

`Cargo.toml` に以下のように記述して使用します。

```toml
[dependencies]
ssconverter = "7.0.0-beta.1"
```

# FFI (C/C++)

このライブラリは、コンバータの作成や進捗監視を行うための C API を公開しています。詳細な組み込み方法については、[libssconverter 組み込みガイド](./docs/USAGE.ja.md) を参照してください。

`ssconverter.h` は C++ からもインクルードできる C ヘッダです。`ssconverter-ffi` をビルドすると、C# バインディングの `SSConverterMethods.g.cs` とともに `libs/ssconverter-ffi/target/` に書き出されます。どちらもコミットされた写しが `libs/ssconverter-ffi/bindings/` にあるので、ビルドしなくても読めます。リリースのライブラリ zip では `include/` と `bindings/` に入っています。

## C++ API 使用例

```cpp
#include "ssconverter.h"

void convert() {
    Context* ctx = ss_converter_create();
    
    // バックグラウンドスレッドで変換を開始
    // 第4引数（embedded）はテクスチャを .ssab に内包します。従来のレイアウトの場合は false を渡します。
    // ログが不要な場合はコールバックに nullptr を渡します
    ss_converter_convert(ctx, "path/to/project.sspj", "output/dir", false, nullptr);
    
    // 完了を待機
    while (!ss_converter_is_finished(ctx)) {
        // sleep or update progress
    }
    
    // 結果の確認
    CConverterError result = ss_converter_get_result(ctx);
    if (result != CConverterError::Success) {
        const char* err_msg = nullptr;
        uintptr_t len = 0;
        ss_converter_get_error(ctx, &err_msg, &len);
        printf("Error: %.*s\n", (int)len, err_msg);
    }
    
    ss_converter_destroy(ctx);
}
```

# ビルド機能 (Features)

- **`ffi`**: C-API（`ffi` モジュールの `extern "C"` 関数）をコンパイルします。`native` を含みます。静的/動的ライブラリは、この feature を有効にする隣のクレート `ssconverter-ffi` からビルドします。
- **`native`** (default): ネイティブビルド（CLI / Tauri バックエンド）— 並列変換、ファイルシステム I/O、ディレクトリ走査。`parallel` と `scan` を含みます。
- **`parallel`**: `rayon` による並列変換。`sspj` の並列パースにも波及します。
- **`scan`**: バッチ変換用のディレクトリ走査（`walkdir`）。
- **`web`**: ブラウザ向け WASM バインディング（`wasm32-unknown-unknown`）。`rayon` がスレッドを起動できないため逐次実行です。`--no-default-features --features web` でビルドします。

# アーキテクチャ

- **`converter`**: 変換の入口（`convert_sspj_to_ssab_files` とその派生）、`ConvertConfig`、`ConverterError`。
- **`problem`**: `Problem` と `ProblemKind`。変換が止めずに知らせるもの（変換はできるが、SpriteStudio の見え方と違って再生されるもの）。
- **`model_t`**: `sspj` のデータ構造を `ssab` の Object API の構造体（`…T`）へ対応付ける処理。パーツ、アニメーションとキーフレーム、セルマップ、エフェクト、サウンド、フォント。
- **`cache`**: FlatBuffers オブジェクトのキャッシュと重複排除ロジックを実装し、ファイルサイズを削減します。
- **`scan`**: バッチ変換向けに `.sspj` を探索する上限付きディレクトリ走査（`scan` feature）。
- **`utility`**: `ssconverter-cli` が使用するパス収集ヘルパー（`scan` feature）。
- **`ffi`**: C-API のラッパー関数群（`ffi` feature）。
- **`web`**: ブラウザ内変換向けの `wasm-bindgen` エントリポイント（`web` feature）。

