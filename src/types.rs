//! 法人番号システム Web-API のレスポンス型定義。
//!
//! XML 形式(`type=12`)の応答をデシリアライズする。要素名・コード値は
//! 国税庁「リソース定義書(ダウンロードファイル、Web-API)」に基づく。

use serde::{Deserialize, Deserializer};

/// Web-API の応答全体(ルート要素 `<corporations>`)。
///
/// ヘッダー4項目と、条件に該当した法人等のデータ [`Corporation`] の繰り返しからなる。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorporationsResponse {
    /// 最終更新年月日(`YYYY-MM-DD`)。データベースの最終更新日
    pub last_update_date: String,
    /// 総件数。分割応答の場合は全分割を合わせた件数
    pub count: u32,
    /// 分割番号(このレスポンスが何番目の分割か)
    pub divide_number: u32,
    /// 分割数(全体がいくつに分割されているか)
    pub divide_size: u32,
    /// 条件に該当した法人等のデータ
    #[serde(default, rename = "corporation")]
    pub corporations: Vec<Corporation>,
}

impl CorporationsResponse {
    /// まだ取得していない分割が残っているか。
    ///
    /// 応答が2,000件を超えると分割されるため、`true` の間は
    /// `divide` に `divide_number + 1` を指定して再リクエストする。
    pub fn has_more(&self) -> bool {
        self.divide_number < self.divide_size
    }
}

/// 法人等のデータ1件(`<corporation>`)。
///
/// 変更履歴を含めて取得した場合、同じ法人番号の行が履歴の数だけ返る。
/// どの行が現在の情報かは [`is_latest`](Corporation::is_latest) で判定する。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Corporation {
    /// 一連番号。応答内での通し番号(法人番号昇順・履歴の古い順)
    pub sequence_number: u32,
    /// 法人番号(13桁)
    pub corporate_number: String,
    /// 処理区分。`01` 新規 / `11` 商号又は名称の変更 / `12` 国内所在地の変更 /
    /// `13` 国外所在地の変更 / `21` 登記記録の閉鎖等 / `22` 登記記録の復活等 /
    /// `71` 吸収合併 / `72` 吸収合併無効 / `81` 商号の登記の抹消 / `99` 削除
    pub process: String,
    /// 訂正区分。`0` 訂正以外 / `1` 訂正(処理区分 `99` の場合は空)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub correct: Option<String>,
    /// 更新年月日(`YYYY-MM-DD`)。公表サイトのデータが更新された日
    pub update_date: String,
    /// 変更年月日(`YYYY-MM-DD`)。処理区分に係る事由が生じた日
    #[serde(default, deserialize_with = "empty_to_none")]
    pub change_date: Option<String>,
    /// 商号又は名称
    pub name: String,
    /// 商号又は名称イメージID。JIS 第一〜第四水準で表せない文字を含む場合のみ
    #[serde(default, deserialize_with = "empty_to_none")]
    pub name_image_id: Option<String>,
    /// 法人種別。`101` 国の機関 / `201` 地方公共団体 / `301` 株式会社 /
    /// `302` 有限会社 / `303` 合名会社 / `304` 合資会社 / `305` 合同会社 /
    /// `399` その他の設立登記法人 / `401` 外国会社等 / `499` その他
    pub kind: String,
    /// 国内所在地(都道府県)。国外所在の法人は空
    #[serde(default, deserialize_with = "empty_to_none")]
    pub prefecture_name: Option<String>,
    /// 国内所在地(市区町村)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub city_name: Option<String>,
    /// 国内所在地(丁目番地等)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub street_number: Option<String>,
    /// 国内所在地イメージID
    #[serde(default, deserialize_with = "empty_to_none")]
    pub address_image_id: Option<String>,
    /// 都道府県コード(JIS X 0401・2桁)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub prefecture_code: Option<String>,
    /// 市区町村コード(JIS X 0402・3桁)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub city_code: Option<String>,
    /// 郵便番号(7桁)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub post_code: Option<String>,
    /// 国外所在地
    #[serde(default, deserialize_with = "empty_to_none")]
    pub address_outside: Option<String>,
    /// 国外所在地イメージID
    #[serde(default, deserialize_with = "empty_to_none")]
    pub address_outside_image_id: Option<String>,
    /// 登記記録の閉鎖等年月日(`YYYY-MM-DD`)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub close_date: Option<String>,
    /// 登記記録の閉鎖等の事由。`01` 清算の結了等 / `11` 合併による解散等 /
    /// `21` 登記官による閉鎖 / `31` その他の清算の結了等
    #[serde(default, deserialize_with = "empty_to_none")]
    pub close_cause: Option<String>,
    /// 承継先法人番号。合併等で登記記録が閉鎖された場合の存続法人の法人番号
    #[serde(default, deserialize_with = "empty_to_none")]
    pub successor_corporate_number: Option<String>,
    /// 変更事由の詳細。合併等による事業承継の内容
    #[serde(default, deserialize_with = "empty_to_none")]
    pub change_cause: Option<String>,
    /// 法人番号指定年月日(`YYYY-MM-DD`)
    pub assignment_date: String,
    /// 最新履歴。`1` 最新の情報 / `0` 過去の情報
    pub latest: String,
    /// 商号又は名称(英語表記)。英語表記の登録がある場合のみ
    #[serde(default, deserialize_with = "empty_to_none")]
    pub en_name: Option<String>,
    /// 国内所在地(都道府県)(英語表記)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub en_prefecture_name: Option<String>,
    /// 国内所在地(市区町村丁目番地等)(英語表記)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub en_city_name: Option<String>,
    /// 国外所在地(英語表記)
    #[serde(default, deserialize_with = "empty_to_none")]
    pub en_address_outside: Option<String>,
    /// 商号又は名称のフリガナ。登録がある場合のみ
    #[serde(default, deserialize_with = "empty_to_none")]
    pub furigana: Option<String>,
    /// 検索対象除外。`1` 検索対象から除外(公表サイトでの検索対象外) / `0` 対象
    pub hihyoji: String,
}

impl Corporation {
    /// この行が最新の情報か(変更履歴を含めて取得した場合の判定に使う)。
    pub fn is_latest(&self) -> bool {
        self.latest == "1"
    }

    /// 登記記録が閉鎖等されているか。
    pub fn is_closed(&self) -> bool {
        self.close_date.is_some()
    }
}

/// 空要素(`<closeDate/>` 等)を `None` に落とす。
fn empty_to_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    Ok(value.filter(|s| !s.is_empty()))
}
