# atcoder-rust-lib

**AtCoder で使う、Rust の競技プログラミングのライブラリ。**提出へ写して使う。

🚨 **このライブラリには生成AIで作ったコードが含まれる。**AtCoder の[生成AI対策ルール（20261014版）](https://info.atcoder.jp/entry/llm-rules-ja)では、AIで作ったコードはコンテストの開始前に公開し、提出に参照URLを付けたものだけ使える。このリポジトリがその公開先になる。

## コンテストで使う

- **開始前に push してあるコードだけを使う。**開始後に足したものは、そのコンテストでは使わない
- **提出の先頭に、このリポジトリのURLを1行書く**

```rust
// ライブラリ: https://github.com/nagimakura/atcoder-rust-lib

fn main() {
    // 解答
}

mod atcoder_rust_lib {
    pub mod math {
        // src/math.rs から使う関数だけを写す
    }
}
```

呼ぶ側は `use atcoder_rust_lib::math::...` のように書く。

## 中身

| ファイル | 置くもの |
|---|---|
| `src/math.rs` | 素因数分解・約数の列挙・エラトステネスの篩・gcd / lcm |
| `src/search.rs` | lower_bound / upper_bound・答えで二分探索 |
| `src/cumsum.rs` | 累積和・いもす法（imos） |
| `src/grid.rs` | グリッドの BFS（幅優先探索）・4近傍 |
| `src/graph.rs` | ダイクストラ法・トポロジカルソート |
| `src/compress.rs` | 座標圧縮 |

**AtCoder のジャッジにある ac-library-rs（`=0.2.0`）のもの（Union-Find・セグメント木・modint など）は、ここには書かない。**

## 決まり

- **1ファイル1話題。**新しい話題はファイルを足し、`src/lib.rs` に `pub mod` を足す
- **試験は同じファイルの下の `#[cfg(test)] mod tests` に書き、`cargo test` で確かめる**
- **依存クレートは足さない**（提出へそのまま写せるように）
- edition は 2021（AtCoder の Rust 1.89.0 で動くように）

## ライセンス

[CC0 1.0](LICENSE)。提出へ写すときに著作権の表示は要らない。
