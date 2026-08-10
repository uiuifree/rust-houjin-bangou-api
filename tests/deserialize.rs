//! XML 応答のデシリアライズのテスト。
//!
//! フィクスチャは仕様書「Web-API のリクエストの設定方法及び提供データの内容について
//! (概要編)」の応答サンプルに基づく。

use houjin_bangou_api::{Corporation, CorporationsResponse};

fn parse(xml: &str) -> CorporationsResponse {
    quick_xml::de::from_str(xml).expect("デシリアライズ失敗")
}

#[test]
fn num_with_history() {
    let res = parse(include_str!("fixtures/num_history.xml"));

    assert_eq!(res.last_update_date, "2017-05-10");
    assert_eq!(res.count, 2);
    assert_eq!(res.divide_number, 1);
    assert_eq!(res.divide_size, 1);
    assert!(!res.has_more());
    assert_eq!(res.corporations.len(), 2);

    let old = &res.corporations[0];
    assert_eq!(old.sequence_number, 1);
    assert_eq!(old.corporate_number, "8040001999013");
    assert_eq!(old.process, "01");
    assert_eq!(old.correct.as_deref(), Some("0"));
    assert_eq!(old.update_date, "2015-12-01");
    assert_eq!(old.change_date.as_deref(), Some("2015-10-05"));
    assert_eq!(old.name, "株式会社商号変更前");
    assert_eq!(old.kind, "301");
    assert_eq!(old.prefecture_name.as_deref(), Some("千葉県"));
    assert_eq!(old.city_name.as_deref(), Some("千葉市中央区"));
    assert_eq!(old.street_number.as_deref(), Some("蘇我５丁目９番１号"));
    assert_eq!(old.prefecture_code.as_deref(), Some("12"));
    assert_eq!(old.city_code.as_deref(), Some("101"));
    assert_eq!(old.post_code.as_deref(), Some("2600822"));
    assert_eq!(old.assignment_date, "2015-10-05");
    assert_eq!(old.hihyoji, "0");
    // 空要素は None に落ちる
    assert_eq!(old.name_image_id, None);
    assert_eq!(old.address_outside, None);
    assert_eq!(old.close_date, None);
    assert_eq!(old.close_cause, None);
    assert_eq!(old.successor_corporate_number, None);
    assert_eq!(old.change_cause, None);
    assert_eq!(old.en_name, None);
    assert_eq!(old.furigana, None);
    assert!(!old.is_latest());
    assert!(!old.is_closed());

    let latest = &res.corporations[1];
    assert_eq!(latest.sequence_number, 2);
    assert_eq!(latest.process, "11");
    assert_eq!(latest.name, "株式会社商号変更後");
    assert!(latest.is_latest());
}

#[test]
fn closed_corporation() {
    let res = parse(include_str!("fixtures/closed.xml"));

    assert_eq!(res.count, 1);
    let corp = &res.corporations[0];
    assert_eq!(corp.process, "21");
    assert_eq!(corp.close_date.as_deref(), Some("2026-08-01"));
    assert_eq!(corp.close_cause.as_deref(), Some("11"));
    assert_eq!(
        corp.successor_corporate_number.as_deref(),
        Some("8040001999013")
    );
    assert_eq!(corp.change_cause.as_deref(), Some("吸収合併により消滅"));
    assert_eq!(corp.en_name.as_deref(), Some("Gappei Shometsu Co., Ltd."));
    assert_eq!(corp.furigana.as_deref(), Some("ガッペイショウメツ"));
    assert!(corp.is_closed());
    assert!(corp.is_latest());
}

#[test]
fn empty_result() {
    let res = parse(include_str!("fixtures/empty.xml"));

    assert_eq!(res.count, 0);
    assert!(res.corporations.is_empty());
    assert!(!res.has_more());
}

#[test]
fn has_more_when_divided() {
    let res = CorporationsResponse {
        last_update_date: "2026-08-08".to_string(),
        count: 4500,
        divide_number: 1,
        divide_size: 3,
        corporations: Vec::<Corporation>::new(),
    };
    assert!(res.has_more());
}
