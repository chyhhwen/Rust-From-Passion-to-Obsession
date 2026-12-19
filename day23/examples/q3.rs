//! Day 23 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

use day23::save::{Save, encode};
use day23::terrain::generate;
use day23::world::{CH, CHUNK_LEN, Chunk, ChunkPos, World};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// 一段最多幾個 bytes（真的連線是 60000，這裡故意小一點才看得到拆開）
const PIECE: usize = 400;

/// 一塊拆成幾段：第一段 'C' + cx + cz + 總長 + 資料，之後每段 '+' + 資料
fn pieces(cp: ChunkPos, data: &[u8]) -> Vec<Vec<u8>> {
    let mut head = vec![b'C'];
    head.extend_from_slice(&cp.0.to_le_bytes());
    head.extend_from_slice(&cp.1.to_le_bytes());
    head.extend_from_slice(&(data.len() as u32).to_le_bytes());
    let first = data.len().min(PIECE - head.len());
    head.extend_from_slice(&data[..first]);
    let mut out = vec![head];
    for c in data[first..].chunks(PIECE - 1) {
        let mut p = vec![b'+'];
        p.extend_from_slice(c);
        out.push(p);
    }
    out
}

/// 收到一半的那一塊
struct Part {
    cp: ChunkPos,
    n: usize,
    buf: Vec<u8>,
}

/// 收到一段：湊齊了就回傳那一塊；壞掉的回傳 Err
fn feed(part: &mut Option<Part>, b: &[u8]) -> Result<Option<(ChunkPos, Vec<u8>)>, &'static str> {
    match b.first() {
        Some(b'C') if b.len() >= 13 => {
            let i = |k: usize| i32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
            let n = u32::from_le_bytes([b[9], b[10], b[11], b[12]]) as usize;
            *part = Some(Part {
                cp: (i(1), i(5)),
                n,
                buf: b[13..].to_vec(),
            });
        }
        Some(b'+') => match part {
            Some(p) => p.buf.extend_from_slice(&b[1..]),
            None => return Err("區塊資料少了開頭"),
        },
        _ => return Err("看不懂的區塊資料"),
    }
    let p = part.as_ref().unwrap();
    if p.buf.len() > p.n {
        *part = None;
        return Err("區塊資料比應該的長");
    }
    if p.buf.len() == p.n {
        let p = part.take().unwrap();
        return Ok(Some((p.cp, p.buf)));
    }
    Ok(None)
}

/// 別人改的格子放進世界（[x, y, z, 方塊, …]）：不是整數、超出範圍的那一格跳過。回傳放了幾格
fn apply_edits(w: &mut World, m: &Value) -> usize {
    let Some(e) = m["e"].as_array() else {
        return 0;
    };
    let mut n = 0;
    for p in e.chunks(4) {
        if p.len() < 4 || !p.iter().all(Value::is_i64) {
            continue;
        }
        let v: Vec<i64> = p.iter().map(|v| v.as_i64().unwrap()).collect();
        let (x, y, z, id) = (v[0], v[1], v[2], v[3]);
        let ok_xz = |a: i64| (i32::MIN as i64..=i32::MAX as i64).contains(&a);
        if !(0..CH as i64).contains(&y) || !(0..256).contains(&id) || !ok_xz(x) || !ok_xz(z) {
            continue;
        }
        if w.set(x as i32, y as i32, z as i32, id as u8) {
            n += 1;
        }
    }
    n
}

fn main() {
    let s = Save {
        blocks: generate((3, -2), 1).blocks,
        flow: vec![0; CHUNK_LEN],
        crops: BTreeMap::new(),
    };
    let data = encode(&s);
    let list = pieces((3, -2), &data);
    let sizes: Vec<usize> = list.iter().map(Vec::len).collect();
    println!("{} bytes 拆成 {} 段：{sizes:?}", data.len(), list.len());
    let mut part = None;
    for (k, p) in list.iter().enumerate() {
        match feed(&mut part, p) {
            Ok(Some((cp, b))) => println!("第 {} 段湊齊了：區塊 {cp:?}，一樣 {}", k + 1, b == data),
            Ok(None) => println!("第 {} 段：還沒齊", k + 1),
            Err(e) => println!("第 {} 段：{e}", k + 1),
        }
    }
    let mut part = None;
    println!(
        "沒收到開頭就收到後面：{:?}",
        feed(&mut part, &list[1]).map(|_| ())
    );
    let mut bad = list[0].clone();
    bad[9..13].copy_from_slice(&100u32.to_le_bytes());
    println!(
        "開頭說只有 100 bytes：{:?}",
        feed(&mut part, &bad).map(|_| ())
    );
    println!(
        "第一個 byte 不認得：{:?}",
        feed(&mut part, b"Xabc").map(|_| ())
    );

    // 改方塊的訊息被亂改：隨機改掉一個字，試 2000 次，看會不會 panic
    let mut w = World::default();
    w.chunks.insert((0, 0), Chunk::empty());
    let good =
        json!({"t": "ed", "e": [1, 30, 2, 7, 3, 30, 4, 2, 5, 70, 6, 7, 8, 30, 9, 300]}).to_string();
    let m: Value = serde_json::from_str(&good).unwrap();
    println!(
        "{good}：放了 {} 格（y = 70、方塊 300 的跳過）",
        apply_edits(&mut w, &m)
    );
    let mut seed = 1u32;
    let (mut parsed, mut placed) = (0, 0);
    for _ in 0..2000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let mut b = good.clone().into_bytes();
        let i = (seed >> 8) as usize % b.len();
        b[i] = b"0123456789-.,[]{}\"ae"[(seed >> 20) as usize % 20];
        let Ok(text) = String::from_utf8(b) else {
            continue;
        };
        if let Ok(m) = serde_json::from_str::<Value>(&text) {
            parsed += 1;
            placed += apply_edits(&mut w, &m);
        }
    }
    println!("亂改 2000 次：{parsed} 次還是 JSON，一共放了 {placed} 格，沒有 panic");
}
