//! [法人番号システム Web-API (Ver.4)](https://www.houjin-bangou.nta.go.jp/webapi/) の
//! Rust クライアント。
//! Rust client for the Japan National Tax Agency (NTA) Corporate Number
//! (Houjin Bangou) System Web-API.
//!
//! 法人番号システムは国税庁が運営する法人番号の公表サイトで、Web-API を使うと
//! 法人番号・商号・所在地の基本3情報に加えて、商号変更・所在地変更・登記記録の
//! 閉鎖等の**変更履歴**、閉鎖事由、承継先法人番号、英語表記、フリガナが取得できる。
//!
//! 応答は XML 形式(`type=12`)で受け取り、型付きの [`CorporationsResponse`] に
//! デシリアライズする。CSV 形式には対応しない。
//!
//! # セットアップ
//!
//! [アプリケーションID発行届出](https://www.houjin-bangou.nta.go.jp/webapi/)を提出し、
//! メールで通知されるアプリケーションID(13桁)を [`HoujinBangouClient::new`] に渡す。
//!
//! # 使い方
//!
//! ```no_run
//! use houjin_bangou_api::{HoujinBangouClient, NameQuery, NumQuery, SearchMode};
//!
//! # async fn example() -> Result<(), houjin_bangou_api::HoujinBangouError> {
//! let client = HoujinBangouClient::new("YOUR_APPLICATION_ID");
//!
//! // 法人番号を指定して、商号変更などの履歴つきで取得
//! let res = client
//!     .num(&NumQuery::new(["8040001999013"]).history(true))
//!     .await?;
//! for corp in &res.corporations {
//!     println!(
//!         "{} {} (変更日: {}, 最新: {})",
//!         corp.corporate_number,
//!         corp.name,
//!         corp.change_date.as_deref().unwrap_or("-"),
//!         corp.is_latest(),
//!     );
//! }
//!
//! // 法人名で検索(旧商号も対象に含める)
//! let res = client
//!     .name(&NameQuery::new("国税商事").mode(SearchMode::Partial).change(true))
//!     .await?;
//! println!("該当 {} 件", res.count);
//! # Ok(())
//! # }
//! ```
//!
//! # エラーハンドリング
//!
//! すべての API 呼び出しは [`Result<_, HoujinBangouError>`](HoujinBangouError) を返す。
//! リクエスト誤り(HTTP 400)のときは [`error_code`](HoujinBangouError::error_code) で
//! Web-API のエラーコードを取り出せる。
//!
//! # 対応エンドポイント
//!
//! | [`HoujinBangouClient`] のメソッド | エンドポイント | 機能 |
//! | --- | --- | --- |
//! | [`num`](HoujinBangouClient::num) | `GET /4/num` | 法人番号を指定して情報を取得(最大10件・変更履歴つき可) |
//! | [`diff`](HoujinBangouClient::diff) | `GET /4/diff` | 取得期間を指定して情報を取得(最大50日・差分同期向け) |
//! | [`name`](HoujinBangouClient::name) | `GET /4/name` | 法人名を指定して情報を取得(前方一致/部分一致・旧商号検索可) |
//!
//! # 利用上の注意
//!
//! 同一アプリケーションIDで一定期間内に多数のアクセスをするとアクセス制限
//! (HTTP 403)を受ける。大量取得は [`diff`](HoujinBangouClient::diff) の分割応答
//! ([`CorporationsResponse::has_more`])を使い、リクエスト間隔を空けること。

#![warn(missing_docs)]
#![warn(rustdoc::broken_intra_doc_links)]

mod client;
mod error;
mod query;
mod types;

pub use client::{DEFAULT_BASE_URL, HoujinBangouClient, HoujinBangouClientBuilder};
pub use error::HoujinBangouError;
pub use query::{CorporationKind, DiffQuery, NameQuery, NumQuery, SearchMode, SearchTarget};
pub use types::{Corporation, CorporationsResponse};
