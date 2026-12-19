//! Day 27 題 1 參考解答
//!
//! 執行：cargo run --example q1
//!
//! 兩段 10 秒的錄影，每一幀花了幾毫秒。平均幀數差不多，玩起來卻差很多：
//! 算出平均、最慢一幀、超過 33 毫秒的幀數，和「最慢的 1% 平均」。

/// 一段時間的幀數統計
#[derive(Debug, PartialEq)]
struct Stats {
    /// 每秒幾幀（用總時間算，不是每幀的 fps 平均）
    fps: f32,
    avg_ms: f32,
    worst_ms: f32,
    /// 超過 33.3 毫秒（低於 30 幀）的幀數
    slow: usize,
    /// 最慢的 1% 幀，平均幾毫秒
    low1_ms: f32,
}

fn summary(ms: &[f32]) -> Stats {
    let total: f32 = ms.iter().sum();
    let n = ms.len() as f32;
    let mut sorted = ms.to_vec();
    sorted.sort_by(|a, b| b.total_cmp(a));
    let k = (ms.len() / 100).max(1);
    Stats {
        fps: n / (total / 1000.0),
        avg_ms: total / n,
        worst_ms: sorted[0],
        slow: ms.iter().filter(|&&t| t > 33.3).count(),
        low1_ms: sorted[..k].iter().sum::<f32>() / k as f32,
    }
}

fn show(name: &str, ms: &[f32]) {
    let s = summary(ms);
    println!(
        "{name}：{:.0} 幀/秒 平均 {:.1} ms 最慢 {:.1} ms 超過 33 ms 的 {} 幀，最慢 1% 平均 {:.1} ms",
        s.fps, s.avg_ms, s.worst_ms, s.slow, s.low1_ms
    );
}

fn main() {
    // A：每一幀都差不多 17 毫秒
    let a: Vec<f32> = (0..600).map(|i| 16.0 + (i % 5) as f32 * 0.4).collect();
    // B：平常 15 毫秒，每 50 幀有一幀卡 120 毫秒（例如一次畫好很多區塊）
    let b: Vec<f32> = (0..600)
        .map(|i| if i % 50 == 49 { 120.0 } else { 15.0 })
        .collect();
    // C：一直都慢，每一幀 40 毫秒
    let c: Vec<f32> = vec![40.0; 250];
    show("A 一直很順", &a);
    show("B 偶爾一頓", &b);
    show("C 一直很慢", &c);

    // 每一幀的 fps 平均起來：B 的那一頓只佔 1/50，平均完幾乎看不到
    let per_frame: f32 = b.iter().map(|t| 1000.0 / t).sum::<f32>() / b.len() as f32;
    println!("B 把每一幀的 fps 平均起來：{per_frame:.0} 幀/秒（比真的還高）");
}
