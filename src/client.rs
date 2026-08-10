//! 法人番号システム Web-API のクライアント実装。
//!
//! 通常は [`HoujinBangouClient::new`] で作成し、タイムアウト等を調整したい場合のみ
//! [`HoujinBangouClient::builder`] を使う。

use crate::error::HoujinBangouError;
use crate::query::{DiffQuery, NameQuery, NumQuery};
use crate::types::CorporationsResponse;

/// 法人番号システム Web-API (Ver.4) のデフォルトのベース URL。
pub const DEFAULT_BASE_URL: &str = "https://api.houjin-bangou.nta.go.jp/4";

/// 応答形式は XML(Unicode)固定。
const RESPONSE_TYPE_XML: &str = "12";

/// 法人番号システム Web-API (Ver.4) クライアント。
///
/// アプリケーションID は
/// [アプリケーションID発行届出](https://www.houjin-bangou.nta.go.jp/webapi/)を
/// 提出すると国税庁からメールで通知される(発行まで日数がかかる)。
///
/// クライアントは内部で [`reqwest::Client`] を保持しており、[`Clone`] してもコネクションプールは
/// 共有される。複数のリクエストで同じインスタンス(またはそのクローン)を使い回すこと。
///
/// ```no_run
/// use houjin_bangou_api::{HoujinBangouClient, NumQuery};
///
/// # async fn example() -> Result<(), houjin_bangou_api::HoujinBangouError> {
/// let client = HoujinBangouClient::new("YOUR_APPLICATION_ID");
/// let res = client
///     .num(&NumQuery::new(["8040001999013"]).history(true))
///     .await?;
/// for corp in &res.corporations {
///     println!("{} {} (最新: {})", corp.corporate_number, corp.name, corp.is_latest());
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct HoujinBangouClient {
    http: reqwest::Client,
    base_url: String,
    application_id: String,
}

impl HoujinBangouClient {
    /// アプリケーションID を指定してクライアントを作成する。
    pub fn new(application_id: impl Into<String>) -> Self {
        Self::builder(application_id).build()
    }

    /// カスタム設定用のビルダーを作成する。
    pub fn builder(application_id: impl Into<String>) -> HoujinBangouClientBuilder {
        HoujinBangouClientBuilder {
            application_id: application_id.into(),
            base_url: None,
            http: None,
        }
    }

    /// 法人番号を指定して情報を取得する。
    ///
    /// `GET /4/num`
    ///
    /// 法人番号は最大10件まとめて指定できる。[`NumQuery::history`] で
    /// 商号変更・所在地変更等の変更履歴も取得できる。
    ///
    /// # Errors
    ///
    /// 通信の失敗、API のエラーステータス(リクエスト誤りの HTTP 400 等)、
    /// 応答 XML のデコード失敗のとき [`HoujinBangouError`] を返す。
    pub async fn num(&self, query: &NumQuery) -> Result<CorporationsResponse, HoujinBangouError> {
        self.get("/num", query.params()).await
    }

    /// 取得期間を指定して情報を取得する。
    ///
    /// `GET /4/diff`
    ///
    /// 期間は最大50日。応答が2,000件を超えると分割されるので、
    /// [`CorporationsResponse::has_more`] が `true` の間は
    /// [`DiffQuery::divide`] を増やして続きを取得する。
    ///
    /// # Errors
    ///
    /// 通信の失敗、API のエラーステータス(リクエスト誤りの HTTP 400 等)、
    /// 応答 XML のデコード失敗のとき [`HoujinBangouError`] を返す。
    pub async fn diff(&self, query: &DiffQuery) -> Result<CorporationsResponse, HoujinBangouError> {
        self.get("/diff", query.params()).await
    }

    /// 法人名を指定して情報を取得する。
    ///
    /// `GET /4/name`
    ///
    /// [`NameQuery::change`] を有効にすると旧商号でも検索できる。
    ///
    /// # Errors
    ///
    /// 通信の失敗、API のエラーステータス(リクエスト誤りの HTTP 400 等)、
    /// 応答 XML のデコード失敗のとき [`HoujinBangouError`] を返す。
    pub async fn name(&self, query: &NameQuery) -> Result<CorporationsResponse, HoujinBangouError> {
        self.get("/name", query.params()).await
    }

    async fn get(
        &self,
        path: &str,
        params: Vec<(&'static str, String)>,
    ) -> Result<CorporationsResponse, HoujinBangouError> {
        let mut query: Vec<(&'static str, String)> = vec![
            ("id", self.application_id.clone()),
            ("type", RESPONSE_TYPE_XML.to_string()),
        ];
        query.extend(params);
        let response = self
            .http
            .get(format!("{}{}", self.base_url, path))
            .query(&query)
            .send()
            .await?;
        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            return Err(HoujinBangouError::Status {
                status: status.as_u16(),
                body,
            });
        }
        quick_xml::de::from_str(&body).map_err(|error| HoujinBangouError::Decode { error, body })
    }
}

/// [`HoujinBangouClient`] のビルダー。[`HoujinBangouClient::builder`] で作成する。
///
/// タイムアウトを設定した [`reqwest::Client`] を差し替える例:
///
/// ```no_run
/// use std::time::Duration;
/// use houjin_bangou_api::HoujinBangouClient;
///
/// # fn example() -> Result<(), reqwest::Error> {
/// let http = reqwest::Client::builder()
///     .timeout(Duration::from_secs(10))
///     .build()?;
/// let client = HoujinBangouClient::builder("YOUR_APPLICATION_ID")
///     .http_client(http)
///     .build();
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct HoujinBangouClientBuilder {
    application_id: String,
    base_url: Option<String>,
    http: Option<reqwest::Client>,
}

impl HoujinBangouClientBuilder {
    /// ベース URL を差し替える(既定値は [`DEFAULT_BASE_URL`])。
    /// テスト用のモックサーバや別バージョンの API を向けるときに使う。
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// タイムアウト等を設定済みの [`reqwest::Client`] を差し替える。
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = Some(http);
        self
    }

    /// クライアントを作成する。
    pub fn build(self) -> HoujinBangouClient {
        HoujinBangouClient {
            http: self.http.unwrap_or_default(),
            base_url: self
                .base_url
                .unwrap_or_else(|| DEFAULT_BASE_URL.to_string()),
            application_id: self.application_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_defaults() {
        let client = HoujinBangouClient::new("APP_ID");
        assert_eq!(client.base_url, DEFAULT_BASE_URL);
        assert_eq!(client.application_id, "APP_ID");
    }

    #[test]
    fn builder_overrides() {
        let client = HoujinBangouClient::builder("APP_ID")
            .base_url("http://localhost:8080/4")
            .http_client(reqwest::Client::new())
            .build();
        assert_eq!(client.base_url, "http://localhost:8080/4");
    }
}
