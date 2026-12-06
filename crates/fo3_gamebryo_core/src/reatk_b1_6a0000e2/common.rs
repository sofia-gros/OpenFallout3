//! 書式ヘルパ: f32 は Rust の Display（最短表現）で出す。原典の数値そのものではなく
//! seam イベント列の表記規則であり、計算トレースには影響しない。

pub fn f(v: f32) -> String {
    format!("{v}")
}

pub fn v3(p: [f32; 3]) -> String {
    format!("{},{},{}", f(p[0]), f(p[1]), f(p[2]))
}

pub fn id(v: Option<i32>) -> String {
    match v {
        Some(n) => n.to_string(),
        None => "null".to_string(),
    }
}
