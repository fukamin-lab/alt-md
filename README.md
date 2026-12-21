# Alt-md

Alt-md is an ultra-light Markdown editor written in pure Rust (egui), with a built-in MCP server so AI tools can read and edit the same file.

Markdown ファイルをリッチに開いて編集できるだけの、超軽量ツールです。純 Rust（egui）で作り、MCP サーバーを内蔵しているので、AI からも同じファイルを読み書きできます。

## 考え方

- **ソースが正本**：Markdown のソース文字列が唯一の正本です。表示はブロック単位の Live Preview（見出し・段落・リスト・表などをリッチに描画し、クリックしたブロックだけがその場でソース編集に切り替わる方式）で、触っていないブロックのバイト列は再生成しません。開いて保存しても、編集していない部分が勝手に書き換わることはありません。
- **全文ソースモード**：ブロックをまたぐ編集や検索置換は、全文をそのまま編集するモードで担保します。
- **単一バイナリ二役**：通常起動は GUI エディタ、`--mcp` 起動は MCP サーバー。常駐プロセスは持ちません。
- **軽さ優先**：重量級のフレームワークや WebView を使わず、起動の速さとメモリの小ささを優先します。

## 状態（正直な表記）

**開発初期のスパイク統合段階です。** 現時点で入っているのは、技術検証スパイクで実証した中核部分だけです：

- ブロック索引（pulldown-cmark のオフセットによるブロック単位の再構成。バイト同一性を自動テストで固定）
- 最小 GUI（ブロック描画、クリックでブロック編集、全文ソースモード、日本語フォント読み込み）
- MCP サーバー（下記のツール8件、原子的保存、外部変更の競合検知、CRLF/BOM 保持）

まだ入っていないもの（今後の作業）：日本語 IME の Windows 実機検証、表のセル編集、単一プロセス化（複数ファイル起動の転送）、`.md` への関連付け登録、検索 UI、バイナリサイズの圧縮など。日常利用できる完成品ではありません。

## ビルド

```sh
cargo build --release
cargo test
```

## 使い方

```sh
# GUI エディタとして開く
alt-md [file.md]

# ヘッドレスでブロック索引と往復一致を確認する
alt-md --blocks [file.md]

# MCP サーバーとして起動する（対象は引数の1ファイルだけ）
alt-md --mcp <file.md>
```

### MCP ツール

| ツール | 内容 |
|---|---|
| `get_text` | 全文、またはバイト範囲の取得 |
| `get_outline` | 見出し一覧（レベル・テキスト・バイトオフセット） |
| `get_section` | 見出し指定で節を抽出 |
| `render_html` | 全文を HTML にレンダリング（GFM） |
| `replace_range` | バイト範囲の置換 |
| `replace_section` | 見出しの節を置換 |
| `insert` | バイトオフセットへ挿入 |
| `search_replace` | 完全一致置換（一致が1件のときだけ実行） |

書き込みはすべて一時ファイル経由の原子的保存で、読み込み後に外部で変更されていた場合は競合エラーで止まります。改行コード（CRLF/LF）と BOM は保持します。

## ライセンス

自前コードは Apache License 2.0（[LICENSE](LICENSE)）。依存クレートのライセンスと帰属は [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) に記載しています。依存のライセンスは cargo-deny（[deny.toml](deny.toml)）で機械検査します。原則は MIT 系のみで、唯一の明示例外は MCP 公式 Rust SDK の rmcp（Apache-2.0）です。
