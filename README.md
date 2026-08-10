# houjin-bangou-api

[![Crates.io](https://img.shields.io/crates/v/houjin-bangou-api.svg)](https://crates.io/crates/houjin-bangou-api)
[![Documentation](https://docs.rs/houjin-bangou-api/badge.svg)](https://docs.rs/houjin-bangou-api)
[![CI](https://github.com/uiuifree/rust-houjin-bangou-api/actions/workflows/ci.yml/badge.svg)](https://github.com/uiuifree/rust-houjin-bangou-api/actions/workflows/ci.yml)

[法人番号システム Web-API (Ver.4)](https://www.houjin-bangou.nta.go.jp/webapi/) を
Rust から利用するためのクライアントライブラリです。

> **English**: Rust client for the Japan National Tax Agency (NTA) **Corporate Number
> System Web-API** (法人番号 / *hōjin bangō*, Ver. 4). Look up Japanese corporations by
> 13-digit corporate number, search by company name, and fetch date-range diffs —
> including trade-name/address change history, closure records, successor corporate
> numbers, furigana readings, and registered English names. Async (tokio), typed
> responses. Requires a free application ID issued by the NTA.

法人番号システムは国税庁が運営する法人番号の公表サイトで、Web-API を使うと
法人番号・商号・所在地の基本3情報に加えて、商号変更・所在地変更・登記記録の
閉鎖等の**変更履歴**、閉鎖事由、承継先法人番号、英語表記、フリガナを取得できます。

## 主な機能

- **法人番号を指定して取得** ([`num`](https://docs.rs/houjin-bangou-api)): 最大10件まとめて指定、変更履歴つきの取得に対応
- **法人名で検索** ([`name`](https://docs.rs/houjin-bangou-api)): 前方一致・部分一致、旧商号(変更前の商号)も検索対象にできる
- **取得期間を指定して差分取得** ([`diff`](https://docs.rs/houjin-bangou-api)): 最大50日。日次同期や法人データベースの構築向け
- 閉鎖事由・承継先法人番号・フリガナ・英語表記も型付き構造体で取得
- async/await (tokio) 対応。応答は XML 形式(`type=12`)をデシリアライズ(CSV 形式は非対応)

- API 仕様: [Web-API 利用方法](https://www.houjin-bangou.nta.go.jp/webapi/)
- API ドキュメント: [docs.rs/houjin-bangou-api](https://docs.rs/houjin-bangou-api)

## アプリケーションID の取得

[アプリケーションID発行届出](https://www.houjin-bangou.nta.go.jp/webapi/)を提出すると、
国税庁からメールでアプリケーションID(13桁)が通知されます(発行まで日数がかかります)。

## 利用にあたって

このライブラリは非公式のクライアントであり、国税庁とは関係ありません。
利用の際は [Web-API機能利用規約](https://www.houjin-bangou.nta.go.jp/pc/webapi/riyokiyaku.html) に従ってください。特に:

- アプリケーションID は利用者ごとに届出して取得するもので、第三者への譲渡・貸与・開示は
  禁止されています。**ID をソースコードや配布物に埋め込まないでください**
- Web-API で取得した情報を使ったサービスを提供する場合は、「国税庁 法人番号システム
  Web-API 機能を利用して取得した情報をもとに作成しているが、サービスの内容は国税庁に
  よって保証されたものではない」旨の表示が必要です
- 短時間の大量アクセスなど、運用に支障を与える利用は禁止されています

## インストール

```toml
[dependencies]
houjin-bangou-api = "0.1"
```

ビルドには cmake が必要です(Windows は NASM も)。TLS ライブラリ(rustls / AWS-LC)を
ビルド時にコンパイルするためのもので、実行環境には何も必要ありません。

## 使い方

### 法人番号を指定した取得(変更履歴つき)

```rust,no_run
use houjin_bangou_api::{HoujinBangouClient, NumQuery};

#[tokio::main]
async fn main() -> Result<(), houjin_bangou_api::HoujinBangouError> {
    let client = HoujinBangouClient::new(std::env::var("HOUJIN_BANGOU_APP_ID").unwrap());

    // 最大10件までまとめて指定できる
    let res = client
        .num(&NumQuery::new(["8040001999013"]).history(true))
        .await?;
    for corp in &res.corporations {
        println!(
            "{} {} (変更日: {}, 最新: {})",
            corp.corporate_number,
            corp.name,
            corp.change_date.as_deref().unwrap_or("-"),
            corp.is_latest(),
        );
    }
    Ok(())
}
```

### 法人名で検索

```rust,no_run
# use houjin_bangou_api::HoujinBangouClient;
# async fn example(client: HoujinBangouClient) -> Result<(), houjin_bangou_api::HoujinBangouError> {
use houjin_bangou_api::{CorporationKind, NameQuery, SearchMode};

let res = client
    .name(
        &NameQuery::new("国税商事")
            .mode(SearchMode::Partial)                    // 部分一致
            .kind(CorporationKind::RegisteredCorporation) // 設立登記法人のみ
            .change(true),                                // 旧商号も検索対象に含める
    )
    .await?;
println!("該当 {} 件", res.count);
# Ok(())
# }
```

### 取得期間を指定した差分取得

```rust,no_run
# use houjin_bangou_api::HoujinBangouClient;
# async fn example(client: HoujinBangouClient) -> Result<(), houjin_bangou_api::HoujinBangouError> {
use houjin_bangou_api::DiffQuery;

// 期間は最大50日。応答が2,000件を超えると分割される
let mut divide = 1;
loop {
    let res = client
        .diff(&DiffQuery::new("2026-08-01", "2026-08-09").divide(divide))
        .await?;
    for corp in &res.corporations {
        println!("{} {}", corp.corporate_number, corp.name);
    }
    if !res.has_more() {
        break;
    }
    divide = res.divide_number + 1;
}
# Ok(())
# }
```

### エラーハンドリング

```rust,no_run
# use houjin_bangou_api::{HoujinBangouClient, HoujinBangouError, NumQuery};
# async fn example(client: HoujinBangouClient) {
match client.num(&NumQuery::new(["8040001999013"])).await {
    Ok(res) => { /* ... */ }
    // HTTP 400 のボディに含まれる Web-API のエラーコード(3桁)を取り出せる
    Err(err) if err.error_code() == Some("043") => eprintln!("法人番号は13桁で指定"),
    Err(err) if err.status_code() == Some(403) => eprintln!("アクセス制限中"),
    Err(HoujinBangouError::Status { status, body }) => eprintln!("API エラー {status}: {body}"),
    Err(err) => eprintln!("通信エラー等: {err}"),
}
# }
```

## テスト

単体テスト(ネットワーク不要):

```sh
cargo test --lib --test deserialize
```

統合テスト(実 API を呼ぶため、`.env` または環境変数 `HOUJIN_BANGOU_APP_ID` が必要):

```sh
HOUJIN_BANGOU_APP_ID=xxxx cargo test --test api
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
