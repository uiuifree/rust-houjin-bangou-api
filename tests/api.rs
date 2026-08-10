//! 実 API に対する統合テスト。
//!
//! `.env` または環境変数 `HOUJIN_BANGOU_APP_ID` にアプリケーションID を設定して実行する。
//! 未設定の場合は各テストをスキップする。

use houjin_bangou_api::{DiffQuery, HoujinBangouClient, NameQuery, NumQuery, SearchMode};

/// トヨタ自動車株式会社の法人番号
const TOYOTA: &str = "1180301018771";

fn client() -> Option<HoujinBangouClient> {
    dotenvy::dotenv().ok();
    match std::env::var("HOUJIN_BANGOU_APP_ID") {
        Ok(id) if !id.is_empty() => Some(HoujinBangouClient::new(id)),
        _ => {
            eprintln!("HOUJIN_BANGOU_APP_ID が未設定のためスキップします");
            None
        }
    }
}

#[tokio::test]
async fn num_basic() {
    let Some(client) = client() else { return };
    let res = client
        .num(&NumQuery::new([TOYOTA]))
        .await
        .expect("num 失敗");
    assert_eq!(res.count, 1);
    let corp = &res.corporations[0];
    assert_eq!(corp.corporate_number, TOYOTA);
    assert_eq!(corp.name, "トヨタ自動車株式会社");
    assert!(corp.is_latest());
}

#[tokio::test]
async fn num_with_history() {
    let Some(client) = client() else { return };
    let res = client
        .num(&NumQuery::new([TOYOTA]).history(true))
        .await
        .expect("num(history) 失敗");
    assert!(res.count >= 1);
    // 履歴つきでも最新の行がちょうど1件ある
    assert_eq!(res.corporations.iter().filter(|c| c.is_latest()).count(), 1);
}

#[tokio::test]
async fn name_search() {
    let Some(client) = client() else { return };
    let res = client
        .name(&NameQuery::new("トヨタ自動車").mode(SearchMode::Prefix))
        .await
        .expect("name 失敗");
    assert!(res.count >= 1);
    assert!(
        res.corporations
            .iter()
            .any(|c| c.corporate_number == TOYOTA)
    );
}

#[tokio::test]
async fn diff_by_period() {
    let Some(client) = client() else { return };
    let res = client
        .diff(&DiffQuery::new("2018-05-09", "2018-05-09").address("13"))
        .await
        .expect("diff 失敗");
    // 取得期間・所在地で絞っても件数とヘッダーは返る
    assert_eq!(res.divide_number, 1);
    assert!(res.divide_size >= 1);
}
