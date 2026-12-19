//! Day 23 題 1 參考解答
//!
//! 執行：cargo run --example q1

use serde_json::{Value, json};

/// 連線的版本：不一樣就不讓連
const VER: i64 = 12;

/// 數字：不是數字（或沒有這個欄位）當成 0
fn int(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_f64().map(|f| f as i64))
        .unwrap_or(0)
}

/// 文字：不是文字當成空的
fn txt(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

/// 小數只留兩位：位置不需要那麼準，字少一點
fn r2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}

/// 收到一則訊息：照 "t" 決定是什麼，不認得的不理
fn handle(text: &str) -> String {
    let Ok(m) = serde_json::from_str::<Value>(text) else {
        return "看不懂（不是 JSON），不理".into();
    };
    match m["t"].as_str().unwrap_or("") {
        "hi" => format!("有人要加入：{}，版本 {}", txt(&m["n"]), int(&m["v"])),
        "me" => format!(
            "某人在 ({}, {}, {})",
            m["x"].as_f64().unwrap_or(0.0),
            m["y"].as_f64().unwrap_or(0.0),
            m["z"].as_f64().unwrap_or(0.0)
        ),
        "ed" => {
            let n = m["e"].as_array().map_or(0, |e| e.len() / 4);
            format!("改了 {n} 格")
        }
        t => format!("不認得的訊息「{t}」，不理"),
    }
}

fn main() {
    let msgs = [
        json!({"t": "hi", "n": "小明", "v": VER}),
        json!({"t": "me", "x": r2(12.345678), "y": r2(20.0), "z": r2(-3.56789)}),
        json!({"t": "ed", "e": [4, 21, 4, 7, 5, 20, 5, 0]}),
        json!({"t": "boom", "x": 1}),
    ];
    for m in &msgs {
        let s = m.to_string();
        println!("{s}（{} bytes）", s.len());
        println!("  → {}", handle(&s));
    }
    // 少了欄位、型別不對：不會 panic，當成 0 或空的
    for s in [
        r#"{"t": "hi"}"#,
        r#"{"t": "hi", "n": 5, "v": "十二"}"#,
        "hello",
        "",
    ] {
        println!("{s:?} → {}", handle(s));
    }
    // 一樣的四格改動，用 JSON 和用 i32 各多大
    let e: Vec<i32> = (0..100).flat_map(|i| [i, 30, -i, 7]).collect();
    let as_json = json!({"t": "ed", "e": e}).to_string();
    println!(
        "改 100 格：JSON {} bytes，每格 4 個 i32 的二進位 {} bytes",
        as_json.len(),
        e.len() * 4
    );
}
