# 紅花: benibana
見えない文字を使った隠し指示や表示の偽装を減らすためのUnicode対応テキストサニタイズライブラリです。
不要な文字は取り除き、異常な文字の並びにはエラーを出します。

※ 現在開発中のためライセンスを付与していません。

## 概要
テキスト＆文字数制限(usize)を使用し、Unicodeの構造を考慮したサニタイズを行う。

書記素クラスタ ・ Unicodeスカラー値を利用し、特殊な文字などを検証。

nfkc正規化と、カタカナを平仮名に変換することが可能。

[char_rules.rs](src/char_rules.rs) についてはUnicode 18.0.0を参照、依存クレートについてはUnicode 17.0.0をサポート。（char_rules.rsが使用している範囲では `U+2B81E` を除き、17.0.0と18.0.0で変更がないことを確認済みです。）

## 関数
```rust
// 改行も削除する
pub fn sanitize_line(text: String, max_chars: usize) -> Result<String, BenibanaError>

pub fn sanitize_nfkc_line(text: String, max_chars: usize) -> Result<String, BenibanaError>

pub fn sanitize_nfkc_jp_line(text: String, max_chars: usize) -> Result<String, BenibanaError>

// 改行を残す
pub fn sanitize_text(text: String, max_chars: usize) -> Result<String, BenibanaError>

pub fn sanitize_nfkc_text(text: String, max_chars: usize) -> Result<String, BenibanaError>

pub fn sanitize_nfkc_jp_text(text: String, max_chars: usize) -> Result<String, BenibanaError>

```

| 関数 | 改行の扱い | nfkc変換 | ひらがなに変換 |
| --- | --- | --- | --- |
| `sanitize_line` | 削除する | しない | しない |
| `sanitize_nfkc_line` | 削除する | する | しない |
| `sanitize_nfkc_jp_line` | 削除する | する | する |
| `sanitize_text` | 残す。改行文字は `\n` にそろえる | しない | しない |
| `sanitize_nfkc_text` | 残す。改行文字は `\n` にそろえる | する | しない |
| `sanitize_nfkc_jp_text` | 残す。改行文字は `\n` にそろえる | する | する |

## エラー
- `Empty` : テキストがありません
- `TooLong` : 上限を超えています
- `InvalidCharacter` : 使えない文字が含まれています

##  処理について
**処理されること** :
1. 文字数制限を使用してバイト数の上限を計算し、長すぎるものを弾く。
2. 制御文字・見えない文字 ・ 向きなどを変える文字を取り除く
3. 前後の空白を取り除く
4. (nfkc_のみ) nfkc正規化を行う
5. (jp_のみ) カタカナから0x60を引き、ひらがなにする
6. (nfkc_のみ)前後の空白を取り除く
7. 書記素での上限確認
8. 異常な文字の検出
   - スカラー値13個以上でできた1文字(長すぎる絵文字の連結など)
   - イングランド ・ スコットランド ・ ウェールズの旗以外のタグ文字
   - ivsが漢字の後ろ以外に配置されているか
   - 異体字セレクタの連続
   - ZWJ ・ ZWNJの直後に異体字セレクタがある場合
   - ZWJ ・ ZWNJが隣り合う、または1つが連続している場合

**処理の限界** :
1. ZWJ, ZWNJ, および異体字セレクタについては正しい文章の表示のために残しています。それにより、少量のデータを隠せてしまいます。
3. `\r` だけの改行と、タブは削除されます。
4. 文字の向きの制御を取り除くため、アラビア語 ・ ヘブライ語に英数字や括弧が混ざる文章では、括弧や数字の位置が変わることがあります。（文字自体は崩れません）
5. 右から左に記述する言語(例: アラビア語)、およびモンゴル語は非対応です。
6. 入力に紛れ込んだ識別子を削除することできません。

## 依存
- memchr ・ unicode-segmentation ・ unicode-normalization　・ tinyvec(unicode-normalizationの依存) の全部で4つ
- `Cargo.lock` をコミットして、依存のバージョンを固定し、`cargo deny` ・ `cargo audit` ・ `cargo vet` で確認しています。

## テスト
変更のたびに、蓄積したコーパスを引き継いで fuzzing を実行しています。

- v0.11.0での実行: 約4.1億回、クラッシュは0
- 検査項目: panicしないか、取り除いた文字が残らないか、前後に空白が残っていないか、2回実行しても同じ結果になるか(Displayを除く)
- テストについて: これらの結果は、試した範囲で問題が見つからなかったことを示すものです。すべての入力に対して正しく動くことや、安全であることを保証するものではありません。

## ライセンス
- 本リポジトリはロジックの透明性のために公開されています。
- このライブラリは現在開発中のため、ライセンスを付与しておらず、GitHubの規約で認められている範囲を除き、利用・改変・再配布は許可していません。

## benibanaという名前について
- 花言葉である「包容力 ・ 化粧」という言葉をもとに、制御文字や、悪意ある文字を受け止めるクッション(包容力)として、また、きれいな文字に化粧するという思いが込められています。

## コピーライト
Copyright © 2026 Kinushift. All rights reserved.
