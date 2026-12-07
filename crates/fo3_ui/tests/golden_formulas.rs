//! Phase 11c ゴールデン差分: golden_gen.py (原典リスティングからの
//! 独立再導出) が生成した golden_formulas.tsv と fo3_ui の実装を
//! パラメータグリッド全体で突き合わせる。
//!
//! TSV が無い環境ではテストは失敗ではなくスキップ扱いにする
//! (生成は実ゲームのインストールがある PC で行う)。

use std::collections::HashMap;
use std::path::PathBuf;

use fo3_esm::GmstValue;
use fo3_ui::barter::{
    barter_price, condition_adjusted_value, enchanted_value, merchant_buy_factor,
    merchant_sell_factor, round_price, skill_factors, PriceBranch, PriceInput,
};
use fo3_ui::hacking::{difficulty_tier, likeness, word_count, word_length};
use fo3_ui::lockpick::{band_max_level, force_lock_chance, lock_band, menu_band};
use fo3_ui::UiSettings;

fn live_settings() -> UiSettings {
    let mut map: HashMap<String, GmstValue> = HashMap::new();
    map.insert("fBarterBuyBase".into(), GmstValue::Float(1.55));
    map.insert("fBarterSellBase".into(), GmstValue::Float(0.45));
    map.insert("fBarterBuyMult".into(), GmstValue::Float(-0.45));
    map.insert("fBarterSellMult".into(), GmstValue::Float(0.45));
    map.insert(
        "fItemConditionValueBase".into(),
        GmstValue::Float(0.0),
    );
    UiSettings::from_gmst_map(&map)
}

fn load_tsv() -> Option<Vec<Vec<String>>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden_formulas.tsv");
    let text = std::fs::read_to_string(path).ok()?;
    Some(
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| l.split('\t').map(|s| s.to_string()).collect())
            .collect(),
    )
}

fn close(a: f32, b: f64) -> bool {
    let b = b as f32;
    (a - b).abs() <= 1e-4 * b.abs().max(1.0)
}

#[test]
fn golden_formulas_differential() {
    let rows = match load_tsv() {
        Some(r) => r,
        None => {
            eprintln!("golden_formulas.tsv not generated; skipping differential");
            return;
        }
    };
    let s = live_settings();
    let mut checked = 0usize;
    for row in &rows {
        let kind = row[0].as_str();
        match kind {
            "lock_band" => {
                let level: i32 = row[1].parse().unwrap();
                let want: u8 = row[2].parse().unwrap();
                assert_eq!(lock_band(level, &s), want, "lock_band({level})");
            }
            "band_max" => {
                let band: u8 = row[1].parse().unwrap();
                let want: i32 = row[2].parse().unwrap();
                assert_eq!(band_max_level(band, &s), want, "band_max({band})");
            }
            "menu_band" => {
                let band: u8 = row[1].parse().unwrap();
                let want: u8 = row[2].parse().unwrap();
                assert_eq!(menu_band(band), want, "menu_band({band})");
            }
            "force_lock" => {
                let skill: i32 = row[1].parse().unwrap();
                let req: i32 = row[2].parse().unwrap();
                let want: i32 = row[3].parse().unwrap();
                assert_eq!(
                    force_lock_chance(skill, req, &s),
                    want,
                    "force_lock({skill},{req})"
                );
            }
            "word_len" => {
                let tier: u8 = row[1].parse().unwrap();
                let flag = row[2] == "1";
                let want: u32 = row[3].parse().unwrap();
                assert_eq!(word_length(tier, flag), want, "word_len({tier},{flag})");
            }
            "tier" | "tier_nl" => {
                let tier: i8 = row[1].parse().unwrap();
                let rand: u32 = row[2].parse().unwrap();
                let want: u32 = row[3].parse().unwrap();
                let got = difficulty_tier(Some(tier), 0, kind == "tier", rand, rand);
                assert_eq!(got, want, "{kind}({tier},{rand})");
            }
            "word_count" => {
                let sci: f32 = row[1].parse().unwrap();
                let a: f32 = row[2].parse().unwrap();
                let want: u32 = row[3].parse().unwrap();
                assert_eq!(word_count(sci, a, &s), want, "word_count({sci},{a})");
            }
            "likeness" => {
                let want: u32 = row[3].parse().unwrap();
                assert_eq!(likeness(&row[1], &row[2]), want, "likeness({},{})", row[1], row[2]);
            }
            "skill_factors" => {
                let skill: i32 = row[1].parse().unwrap();
                let (buy, sell) = skill_factors(skill, &s);
                assert!(close(buy, row[2].parse().unwrap()), "buy({skill})");
                assert!(close(sell, row[3].parse().unwrap()), "sell({skill})");
            }
            "merchant_buy" => {
                let skill: i32 = row[1].parse().unwrap();
                let disp: i32 = row[2].parse().unwrap();
                let got = merchant_buy_factor(skill, disp, &s);
                assert!(close(got, row[3].parse().unwrap()), "merchant_buy({skill},{disp}) = {got}");
            }
            "merchant_sell" => {
                let skill: i32 = row[1].parse().unwrap();
                let disp: i32 = row[2].parse().unwrap();
                let got = merchant_sell_factor(skill, disp, &s);
                assert!(close(got, row[3].parse().unwrap()), "merchant_sell({skill},{disp}) = {got}");
            }
            "cond_value" => {
                let value: f32 = row[1].parse().unwrap();
                let cond: f32 = row[2].parse().unwrap();
                let got = condition_adjusted_value(value, cond, &s);
                assert!(close(got, row[3].parse().unwrap()), "cond_value({value},{cond}) = {got}");
            }
            "ench_value" => {
                let base: f32 = row[1].parse().unwrap();
                let pts: f32 = row[2].parse().unwrap();
                let eff: f32 = row[3].parse().unwrap();
                let got = enchanted_value(base, pts, eff, &s);
                assert!(close(got, row[4].parse().unwrap()), "ench_value({base},{pts},{eff}) = {got}");
            }
            "round_price" => {
                let x: f32 = row[1].parse().unwrap();
                let got = round_price(x);
                assert!(close(got, row[2].parse().unwrap()), "round_price({x}) = {got}");
            }
            "price" => {
                let value: f32 = row[1].parse().unwrap();
                let mode: u8 = row[2].parse().unwrap();
                let skill: i32 = row[3].parse().unwrap();
                let disp: i32 = row[4].parse().unwrap();
                let gold: i32 = row[5].parse().unwrap();
                let want: f64 = row[6].parse().unwrap();
                let input = PriceInput {
                    value,
                    cond_raw: 100.0,
                    factor_skill: skill,
                    disposition: disp,
                    merchant_gold: gold,
                };
                let got = match mode {
                    0 => fo3_ui::barter::appraised_value(value, 100.0, &s),
                    1 => barter_price(&input, PriceBranch::A, &s),
                    _ => barter_price(&input, PriceBranch::B, &s),
                };
                assert!(close(got, want), "price({value},mode{mode},{skill},{disp},{gold}) = {got}, want {want}");
            }
            other => panic!("unknown golden row kind: {other}"),
        }
        checked += 1;
    }
    assert!(checked > 500, "golden rows checked: {checked}");
    eprintln!("golden differential: {checked} rows PASS");
}
