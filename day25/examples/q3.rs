//! Day 25 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//!
//! 客人叫出來的動物要讓房主看到。客人每 0.1 秒把自己的動物清單送給房主，
//! 房主照最新的清單畫。兩個 channel 模擬網路：'r' 一定到，'u' 有 20% 會掉。
//! 比較四種送法：動物都走了之後，房主那邊會不會還留著「鬼」？

use std::sync::mpsc;

use serde_json::{Value, json};

/// 一隻叫出來的動物：編號、位置
#[derive(Clone, Debug, PartialEq)]
struct Ally {
    id: u32,
    x: f32,
}

/// 兩條通道：'r' 一定到，'u' 照 `loss` 的機率掉（用固定的亂數，每次跑都一樣）
struct Wire {
    r: mpsc::Sender<String>,
    u: mpsc::Sender<String>,
    seed: u64,
    loss: f64,
    sent: usize,
    bytes: usize,
}

impl Wire {
    fn send(&mut self, m: &Value, fast: bool) {
        let s = m.to_string();
        self.sent += 1;
        self.bytes += s.len();
        if fast {
            self.seed = self
                .seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            if ((self.seed >> 33) as f64 / (1u64 << 31) as f64) < self.loss {
                return; // 掉了
            }
            let _ = self.u.send(s);
        } else {
            let _ = self.r.send(s);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    /// 清單不是空的才送，都走 'u'
    OnlyNonEmpty,
    /// 每 0.1 秒都送，空的也送，都走 'u'
    Always,
    /// 不是空的走 'u'；變空了送一次，走 'r'（voxel-Bevy 的寫法）
    EmptyOnceR,
    /// 跟上一個一樣，可是變空的那次也走 'u'
    EmptyOnceU,
}

/// 客人每 0.1 秒：決定要不要送、走哪一條。`sent_any`：上次送出去的清單不是空的。
fn guest_tick(how: How, al: &[Ally], sent_any: &mut bool, wire: &mut Wire) {
    let rows: Vec<Value> = al
        .iter()
        .map(|a| json!([a.id, (a.x * 100.0).round() / 100.0]))
        .collect();
    let m = json!({"t": "al", "l": rows});
    match how {
        How::OnlyNonEmpty => {
            if !al.is_empty() {
                wire.send(&m, true);
            }
        }
        How::Always => wire.send(&m, true),
        How::EmptyOnceR | How::EmptyOnceU => {
            if !al.is_empty() || *sent_any {
                let gone = al.is_empty();
                let fast = !gone || how == How::EmptyOnceU;
                wire.send(&m, fast);
                *sent_any = !gone;
            }
        }
    }
}

/// 房主：每一則 "al" 都是完整的清單，照它換掉
fn host_recv(view: &mut Vec<u32>, text: &str) {
    let Ok(m) = serde_json::from_str::<Value>(text) else {
        return;
    };
    if m["t"] != "al" {
        return;
    }
    let rows = m["l"].as_array().map(|v| &v[..]).unwrap_or(&[]);
    *view = rows
        .iter()
        .filter_map(|r| r.get(0)?.as_u64())
        .map(|id| id as u32)
        .collect();
}

/// 第 t 次（0.1 秒一次）客人身邊有哪些動物
fn allies_at(t: u32) -> Vec<Ally> {
    let mut v = Vec::new();
    if (20..100).contains(&t) {
        v.push(Ally {
            id: 1,
            x: t as f32 * 0.3,
        });
    }
    if (20..150).contains(&t) {
        v.push(Ally {
            id: 2,
            x: t as f32 * 0.2,
        });
    }
    if (200..250).contains(&t) {
        v.push(Ally {
            id: 3,
            x: t as f32 * 0.1,
        });
    }
    v
}

/// 跑 30 秒（300 次）：回傳（畫面跟客人不一樣的次數、最後房主看到的、送了幾則、幾 bytes）
fn play(how: How, seed: u64, ticks: u32) -> (u32, Vec<u32>, usize, usize) {
    let (rt, rr) = mpsc::channel();
    let (ut, ur) = mpsc::channel();
    let mut wire = Wire {
        r: rt,
        u: ut,
        seed,
        loss: 0.2,
        sent: 0,
        bytes: 0,
    };
    let (mut view, mut sent_any, mut wrong) = (Vec::new(), false, 0);
    for t in 0..ticks {
        let al = allies_at(t);
        guest_tick(how, &al, &mut sent_any, &mut wire);
        for s in rr.try_iter().chain(ur.try_iter()) {
            host_recv(&mut view, &s);
        }
        let truth: Vec<u32> = al.iter().map(|a| a.id).collect();
        if view != truth {
            wrong += 1;
        }
    }
    (wrong, view, wire.sent, wire.bytes)
}

fn main() {
    for (how, name) in [
        (How::OnlyNonEmpty, "有動物才送"),
        (How::Always, "每次都送"),
        (How::EmptyOnceR, "變空了走 r 送一次"),
        (How::EmptyOnceU, "變空了走 u 送一次"),
    ] {
        let (wrong, view, sent, bytes) = play(how, 7, 300);
        println!(
            "{name}：送了 {sent} 則（{bytes} bytes），畫面不對 {wrong} 次，最後房主看到 {view:?}"
        );
    }
    // 變空的那一則如果走 'u'：換 1000 種亂數，最後留下鬼的有幾次
    for (how, name) in [
        (How::EmptyOnceU, "變空了走 u"),
        (How::EmptyOnceR, "變空了走 r"),
    ] {
        let ghosts = (0..1000)
            .filter(|&s| !play(how, s, 300).1.is_empty())
            .count();
        println!("{name}：1000 次裡，最後留下鬼的有 {ghosts} 次");
    }
}
