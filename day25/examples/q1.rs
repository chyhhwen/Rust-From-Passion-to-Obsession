//! Day 25 題 1 參考解答
//!
//! 執行：cargo run --example q1
//!
//! 房主有 200 隻怪物在走，客人站在原點。比較三種送法 10 秒用掉多少 bytes：
//! 每一幀送全部、0.1 秒送一次全部、0.1 秒只送 64 格內的。客人照收到的清單增加、移動、刪掉怪物。

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// 看得到的範圍：64 格（只算水平距離，比平方，不用開根號）
const NEAR2: f32 = 64.0 * 64.0;

#[derive(Clone, Debug)]
struct Mob {
    id: u32,
    p: [f32; 3],
    hp: i32,
}

fn r2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}

fn int(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_f64().map(|f| f as i64))
        .unwrap_or(0)
}

fn num(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn d2(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)
}

/// 一個客人看到的怪物：`at` 64 格內的，一隻一列 [編號, x, y, z, 血]
fn snapshot(mobs: &[Mob], at: [f32; 3]) -> Value {
    let m: Vec<Value> = mobs
        .iter()
        .filter(|o| d2(o.p, at) < NEAR2)
        .map(|o| json!([o.id, r2(o.p[0]), r2(o.p[1]), r2(o.p[2]), o.hp]))
        .collect();
    json!({"t": "ent", "m": m})
}

/// 客人收到一份清單：有的就移過去、沒有的就新增；清單裡沒有的，從畫面上拿掉。
/// 回傳這次拿掉幾隻。
fn apply(view: &mut BTreeMap<u32, Mob>, m: &Value) -> usize {
    let rows = m["m"].as_array().map(|v| &v[..]).unwrap_or(&[]);
    let mut seen = Vec::new();
    for r in rows {
        let Some(r) = r.as_array().filter(|r| r.len() >= 5) else {
            continue;
        };
        let id = int(&r[0]) as u32;
        let p = [num(&r[1]), num(&r[2]), num(&r[3])];
        let hp = int(&r[4]) as i32;
        view.insert(id, Mob { id, p, hp });
        seen.push(id);
    }
    let before = view.len();
    view.retain(|id, _| seen.contains(id));
    before - view.len()
}

/// 每一隻怪物繞著自己的中心走圈：200 隻散在 300 × 300 格裡
fn world(t: f32) -> Vec<Mob> {
    (0..200)
        .map(|i| {
            let (cx, cz) = ((i * 37 % 300) as f32 - 150.0, (i * 91 % 300) as f32 - 150.0);
            let r = 5.0 + (i % 7) as f32 * 3.0;
            let a = t * 4.0 / r + i as f32;
            Mob {
                id: i,
                p: [cx + r * a.cos(), 20.0, cz + r * a.sin()],
                hp: 20,
            }
        })
        .collect()
}

fn main() {
    let me = [0.0, 20.0, 0.0];
    let (fps, secs) = (60, 10);
    let dt = 1.0 / fps as f32;
    let all = |mobs: &[Mob]| {
        let m: Vec<Value> = mobs
            .iter()
            .map(|o| json!([o.id, r2(o.p[0]), r2(o.p[1]), r2(o.p[2]), o.hp]))
            .collect();
        json!({"t": "ent", "m": m})
    };

    let (mut every, mut tenth, mut near, mut msgs) = (0usize, 0usize, 0usize, 0);
    let mut view = BTreeMap::new();
    let (mut removed, mut most, mut host_near) = (0, 0, 0);
    let mut tick = 0.0;
    for f in 0..fps * secs {
        let mobs = world(f as f32 * dt);
        every += all(&mobs).to_string().len();
        tick += dt;
        if tick >= 0.1 {
            tick = 0.0;
            msgs += 1;
            tenth += all(&mobs).to_string().len();
            let m = snapshot(&mobs, me);
            near += m.to_string().len();
            // 走網路：變成文字、再讀回來
            let back: Value = serde_json::from_str(&m.to_string()).unwrap();
            removed += apply(&mut view, &back);
            most = most.max(view.len());
            host_near = mobs.iter().filter(|o| d2(o.p, me) < NEAR2).count();
        }
    }
    let kb = |b: usize| b as f32 / secs as f32 / 1024.0;
    println!("每一幀送全部 200 隻：每秒 {:.1} KB", kb(every));
    println!(
        "0.1 秒送一次全部：每秒 {:.1} KB（{secs} 秒送了 {msgs} 次）",
        kb(tenth)
    );
    println!("0.1 秒只送 64 格內：每秒 {:.1} KB", kb(near));

    println!(
        "最後一次送的時候：房主那邊 64 格內有 {host_near} 隻，客人畫面上有 {} 隻",
        view.len()
    );
    println!("客人畫面上最多同時 {most} 隻；走出 64 格被拿掉 {removed} 次");

    // 收到壞掉的列：跳過，不 panic
    let bad = json!({"t": "ent", "m": [[1, 2.0], "x", [7, 1.5, 20, -3.25, 20]]});
    let n = apply(&mut view, &bad);
    println!(
        "收到兩列壞的、一列好的：畫面上剩 {} 隻（拿掉 {n} 隻）",
        view.len()
    );
}
