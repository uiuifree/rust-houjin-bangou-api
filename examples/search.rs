//! 法人名で検索し、ヒットした法人の変更履歴を取得する例。
//!
//! ```sh
//! HOUJIN_BANGOU_APP_ID=xxxx cargo run --example search -- トヨタ自動車
//! ```

use houjin_bangou_api::{HoujinBangouClient, NameQuery, NumQuery};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app_id = std::env::var("HOUJIN_BANGOU_APP_ID")
        .expect("環境変数 HOUJIN_BANGOU_APP_ID を設定してください");
    let name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "トヨタ自動車".to_string());

    let client = HoujinBangouClient::new(app_id);

    // 法人名で前方一致検索
    let res = client.name(&NameQuery::new(&name)).await?;
    println!("「{name}」の検索結果: {} 件", res.count);
    for corp in res.corporations.iter().take(10) {
        println!(
            "  {} {} ({}{})",
            corp.corporate_number,
            corp.name,
            corp.prefecture_name.as_deref().unwrap_or(""),
            corp.city_name.as_deref().unwrap_or(""),
        );
    }

    // 先頭の法人の変更履歴を取得
    let Some(first) = res.corporations.first() else {
        return Ok(());
    };
    let res = client
        .num(&NumQuery::new([first.corporate_number.as_str()]).history(true))
        .await?;
    println!("\n{} の変更履歴:", first.name);
    for corp in &res.corporations {
        println!(
            "  {} [{}] {}{}",
            corp.change_date.as_deref().unwrap_or("----------"),
            corp.process,
            corp.name,
            if corp.is_latest() { " (最新)" } else { "" },
        );
    }
    Ok(())
}
