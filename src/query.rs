//! 法人番号システム Web-API のリクエストクエリ定義。

/// 法人種別(`kind`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorporationKind {
    /// `01` 国の機関
    NationalAgency,
    /// `02` 地方公共団体
    LocalGovernment,
    /// `03` 設立登記法人(株式会社・合同会社等)
    RegisteredCorporation,
    /// `04` 外国会社等・その他
    ForeignOrOther,
}

impl CorporationKind {
    /// リクエストにセットするコード値。
    pub fn code(self) -> &'static str {
        match self {
            CorporationKind::NationalAgency => "01",
            CorporationKind::LocalGovernment => "02",
            CorporationKind::RegisteredCorporation => "03",
            CorporationKind::ForeignOrOther => "04",
        }
    }
}

/// 商号又は名称の検索方式(`mode`)。指定しない場合は前方一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    /// `1` 前方一致検索
    Prefix,
    /// `2` 部分一致検索
    Partial,
}

impl SearchMode {
    /// リクエストにセットするコード値。
    pub fn code(self) -> &'static str {
        match self {
            SearchMode::Prefix => "1",
            SearchMode::Partial => "2",
        }
    }
}

/// 商号又は名称の検索対象(`target`)。指定しない場合はあいまい検索。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchTarget {
    /// `1` JIS 第一・第二水準(あいまい検索)
    Fuzzy,
    /// `2` JIS 第一〜第四水準(完全一致検索)
    Exact,
    /// `3` 英語表記(英語表記登録情報検索)
    English,
}

impl SearchTarget {
    /// リクエストにセットするコード値。
    pub fn code(self) -> &'static str {
        match self {
            SearchTarget::Fuzzy => "1",
            SearchTarget::Exact => "2",
            SearchTarget::English => "3",
        }
    }
}

/// 法人番号を指定して情報を取得する(`GET /4/num`)ときの条件。
///
/// ```
/// use houjin_bangou_api::NumQuery;
///
/// // 変更履歴つきで1件取得
/// let query = NumQuery::new(["8040001999013"]).history(true);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NumQuery {
    /// 法人番号(13桁)。最大10件
    pub numbers: Vec<String>,
    /// 変更履歴(商号変更・所在地変更等の過去の情報)を含めるか。未指定は含めない
    pub history: Option<bool>,
}

impl NumQuery {
    /// 取得する法人番号を指定してクエリを作成する。
    pub fn new<I, S>(numbers: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        NumQuery {
            numbers: numbers.into_iter().map(Into::into).collect(),
            history: None,
        }
    }

    /// 変更履歴を含めるかを指定する。
    pub fn history(mut self, history: bool) -> Self {
        self.history = Some(history);
        self
    }

    pub(crate) fn params(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("number", self.numbers.join(","))];
        if let Some(history) = self.history {
            params.push(("history", flag(history)));
        }
        params
    }
}

/// 取得期間を指定して情報を取得する(`GET /4/diff`)ときの条件。
///
/// 前日までの更新分を毎日取り込むような差分同期に使う。期間は最大50日。
///
/// ```
/// use houjin_bangou_api::{CorporationKind, DiffQuery};
///
/// // 東京都の設立登記法人の更新分
/// let query = DiffQuery::new("2026-08-01", "2026-08-09")
///     .address("13")
///     .kind(CorporationKind::RegisteredCorporation);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiffQuery {
    /// 取得期間開始日(`YYYY-MM-DD`)。2015-12-01 以降
    pub from: String,
    /// 取得期間終了日(`YYYY-MM-DD`)。開始日から50日以内
    pub to: String,
    /// 所在地。都道府県コード2桁(国外は `99`)、又は都道府県+市区町村コード5桁
    pub address: Option<String>,
    /// 法人種別。最大4件
    pub kind: Vec<CorporationKind>,
    /// 分割番号(1〜99999)。応答の `divide_size` まで増やして続きを取得する
    pub divide: Option<u32>,
}

impl DiffQuery {
    /// 取得期間を指定してクエリを作成する。
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        DiffQuery {
            from: from.into(),
            to: to.into(),
            ..DiffQuery::default()
        }
    }

    /// 所在地(都道府県コード又は都道府県+市区町村コード)で絞り込む。
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// 法人種別で絞り込む。複数回呼ぶと追加される(最大4件)。
    pub fn kind(mut self, kind: CorporationKind) -> Self {
        self.kind.push(kind);
        self
    }

    /// 分割番号を指定する。
    pub fn divide(mut self, divide: u32) -> Self {
        self.divide = Some(divide);
        self
    }

    pub(crate) fn params(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("from", self.from.clone()), ("to", self.to.clone())];
        if let Some(address) = &self.address {
            params.push(("address", address.clone()));
        }
        if let Some(kind) = join_kinds(&self.kind) {
            params.push(("kind", kind));
        }
        if let Some(divide) = self.divide {
            params.push(("divide", divide.to_string()));
        }
        params
    }
}

/// 法人名を指定して情報を取得する(`GET /4/name`)ときの条件。
///
/// ```
/// use houjin_bangou_api::{NameQuery, SearchMode};
///
/// // 旧商号も含めて部分一致で検索
/// let query = NameQuery::new("国税商事")
///     .mode(SearchMode::Partial)
///     .change(true);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NameQuery {
    /// 商号又は名称。URL エンコードはクライアントが行うので生の文字列を渡す
    pub name: String,
    /// 検索方式。未指定は前方一致
    pub mode: Option<SearchMode>,
    /// 検索対象。未指定はあいまい検索
    pub target: Option<SearchTarget>,
    /// 所在地。都道府県コード2桁(国外は `99`)、又は都道府県+市区町村コード5桁
    pub address: Option<String>,
    /// 法人種別。最大4件
    pub kind: Vec<CorporationKind>,
    /// 変更履歴(旧商号・旧所在地)も検索対象に含めるか。未指定は含めない。
    /// 含めた場合、ヒットした法人の最新情報は別途 `/num` で取得する
    pub change: Option<bool>,
    /// 登記記録の閉鎖等があった法人を含めるか。未指定は含める
    pub close: Option<bool>,
    /// 法人番号指定年月日の開始日(`YYYY-MM-DD`)。2015-10-05 以降
    pub from: Option<String>,
    /// 法人番号指定年月日の終了日(`YYYY-MM-DD`)
    pub to: Option<String>,
    /// 分割番号(1〜99999)
    pub divide: Option<u32>,
}

impl NameQuery {
    /// 検索する商号又は名称を指定してクエリを作成する。
    ///
    /// 前方一致検索([`SearchMode::Prefix`]・既定値)では法人種別
    /// (「株式会社」等)を除いた名称を指定する。
    pub fn new(name: impl Into<String>) -> Self {
        NameQuery {
            name: name.into(),
            ..NameQuery::default()
        }
    }

    /// 検索方式を指定する。
    pub fn mode(mut self, mode: SearchMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// 検索対象を指定する。
    pub fn target(mut self, target: SearchTarget) -> Self {
        self.target = Some(target);
        self
    }

    /// 所在地(都道府県コード又は都道府県+市区町村コード)で絞り込む。
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// 法人種別で絞り込む。複数回呼ぶと追加される(最大4件)。
    pub fn kind(mut self, kind: CorporationKind) -> Self {
        self.kind.push(kind);
        self
    }

    /// 変更履歴も検索対象に含めるかを指定する。
    pub fn change(mut self, change: bool) -> Self {
        self.change = Some(change);
        self
    }

    /// 登記記録の閉鎖等があった法人を含めるかを指定する。
    pub fn close(mut self, close: bool) -> Self {
        self.close = Some(close);
        self
    }

    /// 法人番号指定年月日の範囲で絞り込む。
    pub fn assignment_period(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self.to = Some(to.into());
        self
    }

    /// 分割番号を指定する。
    pub fn divide(mut self, divide: u32) -> Self {
        self.divide = Some(divide);
        self
    }

    pub(crate) fn params(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("name", self.name.clone())];
        if let Some(mode) = self.mode {
            params.push(("mode", mode.code().to_string()));
        }
        if let Some(target) = self.target {
            params.push(("target", target.code().to_string()));
        }
        if let Some(address) = &self.address {
            params.push(("address", address.clone()));
        }
        if let Some(kind) = join_kinds(&self.kind) {
            params.push(("kind", kind));
        }
        if let Some(change) = self.change {
            params.push(("change", flag(change)));
        }
        if let Some(close) = self.close {
            params.push(("close", flag(close)));
        }
        if let Some(from) = &self.from {
            params.push(("from", from.clone()));
        }
        if let Some(to) = &self.to {
            params.push(("to", to.clone()));
        }
        if let Some(divide) = self.divide {
            params.push(("divide", divide.to_string()));
        }
        params
    }
}

fn flag(value: bool) -> String {
    if value { "1" } else { "0" }.to_string()
}

fn join_kinds(kinds: &[CorporationKind]) -> Option<String> {
    if kinds.is_empty() {
        return None;
    }
    Some(kinds.iter().map(|k| k.code()).collect::<Vec<_>>().join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn as_pairs(params: Vec<(&'static str, String)>) -> Vec<(String, String)> {
        params
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    }

    #[test]
    fn num_query_minimal() {
        let params = as_pairs(NumQuery::new(["8040001999013"]).params());
        assert_eq!(params, vec![("number".into(), "8040001999013".into())]);
    }

    #[test]
    fn num_query_multiple_numbers_and_history() {
        let params = as_pairs(
            NumQuery::new(["8040001999013", "1000012010023"])
                .history(true)
                .params(),
        );
        assert_eq!(
            params,
            vec![
                ("number".into(), "8040001999013,1000012010023".into()),
                ("history".into(), "1".into()),
            ]
        );
    }

    #[test]
    fn diff_query_full() {
        let params = as_pairs(
            DiffQuery::new("2026-08-01", "2026-08-09")
                .address("13101")
                .kind(CorporationKind::RegisteredCorporation)
                .kind(CorporationKind::ForeignOrOther)
                .divide(2)
                .params(),
        );
        assert_eq!(
            params,
            vec![
                ("from".into(), "2026-08-01".into()),
                ("to".into(), "2026-08-09".into()),
                ("address".into(), "13101".into()),
                ("kind".into(), "03,04".into()),
                ("divide".into(), "2".into()),
            ]
        );
    }

    #[test]
    fn diff_query_minimal() {
        let params = as_pairs(DiffQuery::new("2026-08-01", "2026-08-09").params());
        assert_eq!(
            params,
            vec![
                ("from".into(), "2026-08-01".into()),
                ("to".into(), "2026-08-09".into()),
            ]
        );
    }

    #[test]
    fn name_query_minimal() {
        let params = as_pairs(NameQuery::new("国税商事").params());
        assert_eq!(params, vec![("name".into(), "国税商事".into())]);
    }

    #[test]
    fn name_query_full() {
        let params = as_pairs(
            NameQuery::new("国税商事")
                .mode(SearchMode::Partial)
                .target(SearchTarget::Exact)
                .address("12")
                .kind(CorporationKind::NationalAgency)
                .kind(CorporationKind::LocalGovernment)
                .change(true)
                .close(false)
                .assignment_period("2015-10-05", "2026-08-09")
                .divide(3)
                .params(),
        );
        assert_eq!(
            params,
            vec![
                ("name".into(), "国税商事".into()),
                ("mode".into(), "2".into()),
                ("target".into(), "2".into()),
                ("address".into(), "12".into()),
                ("kind".into(), "01,02".into()),
                ("change".into(), "1".into()),
                ("close".into(), "0".into()),
                ("from".into(), "2015-10-05".into()),
                ("to".into(), "2026-08-09".into()),
                ("divide".into(), "3".into()),
            ]
        );
    }

    #[test]
    fn search_mode_and_target_codes() {
        assert_eq!(SearchMode::Prefix.code(), "1");
        assert_eq!(SearchMode::Partial.code(), "2");
        assert_eq!(SearchTarget::Fuzzy.code(), "1");
        assert_eq!(SearchTarget::Exact.code(), "2");
        assert_eq!(SearchTarget::English.code(), "3");
    }
}
