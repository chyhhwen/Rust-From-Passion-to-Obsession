//! Day 23 題 3（挑戰）：拆段和不怕亂改
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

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
    todo!(
        "C 開頭記下區塊和總長；+ 接在後面；沒開頭、超過總長、不認得的回傳 Err；剛好湊齊回傳那一塊"
    )
}

/// 別人改的格子放進世界（[x, y, z, 方塊, …]）：不是整數、超出範圍的那一格跳過。回傳放了幾格
fn apply_edits(w: &mut World, m: &Value) -> usize {
    todo!("四個一組，都要是整數、y 和方塊在範圍裡才放")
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
