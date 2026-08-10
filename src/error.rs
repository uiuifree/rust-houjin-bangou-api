//! 法人番号システム Web-API のエラー型定義。

use std::fmt::{Display, Formatter};

/// 法人番号システム Web-API の呼び出しで発生するエラー。
///
/// リクエストに誤りがある場合、API は HTTP 400 とともに
/// `エラーコード,エラーメッセージ` 形式の CSV をボディに返す。
/// エラーコードは [`error_code`](HoujinBangouError::error_code) で取り出せる。
///
/// ```no_run
/// # use houjin_bangou_api::{HoujinBangouClient, HoujinBangouError, NumQuery};
/// # async fn example(client: HoujinBangouClient) {
/// match client.num(&NumQuery::new(["8040001999013"])).await {
///     Ok(res) => { /* ... */ }
///     Err(err) if err.status_code() == Some(403) => eprintln!("アクセス制限中"),
///     Err(err) if err.status_code() == Some(404) => eprintln!("アプリケーションIDが無効"),
///     Err(HoujinBangouError::Status { status, body }) => {
///         eprintln!("API エラー {status}: {body}")
///     }
///     Err(err) => eprintln!("通信エラー等: {err}"),
/// }
/// # }
/// ```
#[derive(Debug)]
pub enum HoujinBangouError {
    /// HTTP 通信自体に失敗した(接続不可・タイムアウト等)。
    Request(reqwest::Error),
    /// API がエラーステータスを返した。
    ///
    /// - 400: リクエスト誤り。ボディは `エラーコード,エラーメッセージ` の CSV
    /// - 403: 同一アプリケーションIDでの過度なアクセスによる制限
    /// - 404: アプリケーションIDが未登録または無効
    /// - 500: 法人番号公表機能の障害等
    Status {
        /// HTTP ステータスコード
        status: u16,
        /// レスポンスボディ
        body: String,
    },
    /// レスポンスボディの XML デコードに失敗した。
    Decode {
        /// デコードエラーの詳細
        error: quick_xml::DeError,
        /// レスポンスボディ
        body: String,
    },
}

impl HoujinBangouError {
    /// API がエラーステータスを返した場合の HTTP ステータスコード。
    /// 通信エラー・デコードエラーの場合は `None`。
    pub fn status_code(&self) -> Option<u16> {
        match self {
            HoujinBangouError::Status { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// HTTP 400 のボディに含まれる Web-API のエラーコード(3桁)。
    ///
    /// 例: `013`(取得期間開始日が 2015-12-01 より前)、`041`(法人番号が10件超)、
    /// `043`(法人番号が13桁でない)。一覧は仕様書「HTTP ステータスコード、
    /// エラーコード及びエラーメッセージ一覧」を参照。
    pub fn error_code(&self) -> Option<&str> {
        let HoujinBangouError::Status { body, .. } = self else {
            return None;
        };
        let code = body.split(',').next()?;
        if code.len() == 3 && code.bytes().all(|b| b.is_ascii_digit()) {
            Some(code)
        } else {
            None
        }
    }
}

impl Display for HoujinBangouError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            HoujinBangouError::Request(e) => write!(f, "リクエストに失敗しました: {e}"),
            HoujinBangouError::Status { status, body } => {
                write!(f, "API がエラーステータス {status} を返しました: {body}")
            }
            HoujinBangouError::Decode { error, body } => {
                write!(f, "レスポンスのデコードに失敗しました: {error}: {body}")
            }
        }
    }
}

impl std::error::Error for HoujinBangouError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            HoujinBangouError::Request(e) => Some(e),
            HoujinBangouError::Decode { error, .. } => Some(error),
            HoujinBangouError::Status { .. } => None,
        }
    }
}

impl From<reqwest::Error> for HoujinBangouError {
    fn from(e: reqwest::Error) -> Self {
        HoujinBangouError::Request(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_code_by_variant() {
        let err = HoujinBangouError::Status {
            status: 403,
            body: String::new(),
        };
        assert_eq!(err.status_code(), Some(403));

        let err = decode_error();
        assert_eq!(err.status_code(), None);
    }

    #[test]
    fn error_code_from_csv_body() {
        let err = HoujinBangouError::Status {
            status: 400,
            body: "013,取得期間開始日は2015-12-01以降を指定してください。".to_string(),
        };
        assert_eq!(err.error_code(), Some("013"));
    }

    #[test]
    fn error_code_none_when_body_is_not_csv() {
        let err = HoujinBangouError::Status {
            status: 500,
            body: "Internal Server Error".to_string(),
        };
        assert_eq!(err.error_code(), None);

        let err = HoujinBangouError::Status {
            status: 403,
            body: String::new(),
        };
        assert_eq!(err.error_code(), None);

        assert_eq!(decode_error().error_code(), None);
    }

    #[test]
    fn display_contains_context() {
        let err = HoujinBangouError::Status {
            status: 404,
            body: "not found".to_string(),
        };
        let msg = err.to_string();
        assert!(msg.contains("404"));
        assert!(msg.contains("not found"));

        let msg = decode_error().to_string();
        assert!(msg.contains("デコード"));
        assert!(msg.contains("x"));
    }

    #[test]
    fn source_by_variant() {
        use std::error::Error;
        assert!(decode_error().source().is_some());
        let err = HoujinBangouError::Status {
            status: 400,
            body: String::new(),
        };
        assert!(err.source().is_none());
    }

    fn decode_error() -> HoujinBangouError {
        let error = quick_xml::de::from_str::<crate::CorporationsResponse>("x").unwrap_err();
        HoujinBangouError::Decode {
            error,
            body: "x".to_string(),
        }
    }
}
