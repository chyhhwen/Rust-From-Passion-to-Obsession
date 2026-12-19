//! Day 23 題 2 參考解答
//!
//! 執行：cargo run --example q2

use serde_json::{Value, json};
use std::sync::mpsc::{Receiver, Sender, channel};

/// 房主的連線版本
const VER: i64 = 12;
/// 一則改方塊的訊息最多幾格（太大的訊息送不出去：WebRTC 一則最多 64 KB）
const ED_MAX: usize = 1500;
/// 一則訊息最多多大
const MAX_MSG: usize = 64 * 1024;

fn int(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_f64().map(|f| f as i64))
        .unwrap_or(0)
}

/// 一條「網路」：送字串、收字串
struct Line {
    tx: Sender<String>,
    rx: Receiver<String>,
}

fn pair() -> (Line, Line) {
    let (a_tx, b_rx) = channel();
    let (b_tx, a_rx) = channel();
    (Line { tx: a_tx, rx: a_rx }, Line { tx: b_tx, rx: b_rx })
}

/// 房主收到招呼：版本不一樣就請他走；名字最多 10 個字
fn host_hello(line: &Line, next_id: &mut u32) -> String {
    let Ok(text) = line.rx.recv() else {
        return "斷線了".into();
    };
    let Ok(m) = serde_json::from_str::<Value>(&text) else {
        return "看不懂，不理".into();
    };
    if m["t"] != "hi" {
        return "第一句不是招呼，不理".into();
    }
    let name: String = m["n"].as_str().unwrap_or("").chars().take(10).collect();
    if int(&m["v"]) != VER {
        line.tx
            .send(json!({"t": "bye", "why": "ver"}).to_string())
            .unwrap();
        return format!("{name} 的版本是 {}，請他離開", int(&m["v"]));
    }
    *next_id += 1;
    line.tx
        .send(json!({"t": "wel", "id": *next_id, "name": name}).to_string())
        .unwrap();
    format!("歡迎 {name}，給他編號 {next_id}")
}

/// 客人：打招呼，看房主怎麼回
fn guest_hello(line: &Line, name: &str, ver: i64) -> String {
    line.tx
        .send(json!({"t": "hi", "n": name, "v": ver}).to_string())
        .unwrap();
    let m: Value = serde_json::from_str(&line.rx.recv().unwrap()).unwrap();
    match m["t"].as_str() {
        Some("wel") => format!(
            "進來了，我是 {} 號「{}」",
            int(&m["id"]),
            m["name"].as_str().unwrap_or("")
        ),
        Some("bye") if m["why"] == "ver" => "連不起來：遊戲版本不同".into(),
        _ => "連不起來".into(),
    }
}

/// 一大堆改動拆成好幾則：每則最多 ED_MAX 格（每格 4 個數字）
fn edit_msgs(e: &[i32]) -> Vec<String> {
    e.chunks(ED_MAX * 4)
        .map(|part| json!({"t": "ed", "e": part}).to_string())
        .collect()
}

fn main() {
    let mut next_id = 1;
    for (name, ver) in [
        ("小明", 12),
        ("小華", 11),
        ("一個名字非常非常非常長的人", 12),
    ] {
        let (host, guest) = pair();
        let n = name.to_string();
        let g = std::thread::spawn(move || guest_hello(&guest, &n, ver));
        let h = host_hello(&host, &mut next_id);
        println!("房主：{h}");
        println!("客人：{}", g.join().unwrap());
    }

    // 一次炸掉 8000 格
    let e: Vec<i32> = (0..8000).flat_map(|i| [i % 100, 30, i / 100, 0]).collect();
    let all = json!({"t": "ed", "e": e}).to_string();
    println!(
        "8000 格放一則：{} bytes，太大了：{}",
        all.len(),
        all.len() > MAX_MSG
    );
    let msgs = edit_msgs(&e);
    let sizes: Vec<usize> = msgs.iter().map(String::len).collect();
    println!("拆成 {} 則：{sizes:?}", msgs.len());
    let back: usize = msgs
        .iter()
        .map(|s| {
            let m: Value = serde_json::from_str(s).unwrap();
            m["e"].as_array().unwrap().len() / 4
        })
        .sum();
    println!("收的那邊加起來 {back} 格");
}
