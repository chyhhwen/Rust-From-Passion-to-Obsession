//! Day 20 題 2 參考解答
//!
//! 執行：cargo run --example q2

use day20::block::{AIR, WATER};
use day20::terrain::generate;
use day20::world::{CHUNK_LEN, Chunk};
use std::collections::BTreeMap;

/// 一個區塊要存的東西：方塊、水離源頭幾步（第 19 天）、作物長到哪裡（0..1）
#[derive(Debug, PartialEq)]
struct Save {
    blocks: Vec<u8>,
    flow: Vec<u8>,
    crops: BTreeMap<u16, f32>,
}

/// 每一版的開頭。新的一版只能在後面加東西，舊的照樣讀得進來
const MAGIC1: &[u8; 4] = b"MIN1";
const MAGIC2: &[u8; 4] = b"MIN2";
const MAGIC3: &[u8; 4] = b"MIN3";

/// 「值、連續幾格」兩個位元組一組。一組最多 255 格
fn rle(out: &mut Vec<u8>, v: &[u8]) {
    let mut i = 0;
    while i < v.len() {
        let id = v[i];
        let mut run = 1;
        while run < 255 && i + run < v.len() && v[i + run] == id {
            run += 1;
        }
        out.push(id);
        out.push(run as u8);
        i += run;
    }
}

/// 解一段 RLE，剛好 CHUNK_LEN 格就停；回傳內容和用掉幾個位元組。壞掉的回傳 None
fn unrle(body: &[u8]) -> Option<(Vec<u8>, usize)> {
    let mut v = Vec::with_capacity(CHUNK_LEN);
    let mut used = 0;
    while v.len() < CHUNK_LEN {
        let pair = body.get(used..used + 2)?;
        let (id, run) = (pair[0], pair[1] as usize);
        if run == 0 || v.len() + run > CHUNK_LEN {
            return None;
        }
        v.extend(std::iter::repeat_n(id, run));
        used += 2;
    }
    Some((v, used))
}

/// 第一版：只有方塊
fn encode_v1(s: &Save) -> Vec<u8> {
    let mut out = MAGIC1.to_vec();
    rle(&mut out, &s.blocks);
    out
}

/// 第二版：方塊、水
fn encode_v2(s: &Save) -> Vec<u8> {
    let mut out = MAGIC2.to_vec();
    rle(&mut out, &s.blocks);
    rle(&mut out, &s.flow);
    out
}

/// 第三版（現在的）：方塊、水，再接作物：筆數 u16，每筆是格子編號 u16 + 長到哪裡 f32，小端序
fn encode(s: &Save) -> Vec<u8> {
    let mut out = MAGIC3.to_vec();
    rle(&mut out, &s.blocks);
    rle(&mut out, &s.flow);
    out.extend_from_slice(&(s.crops.len() as u16).to_le_bytes());
    for (&k, &v) in &s.crops {
        out.extend_from_slice(&k.to_le_bytes());
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// 讀檔：看開頭是第幾版，沒有的部分用預設值；有一點不對就整個不要（回傳 None）
fn decode(bytes: &[u8]) -> Option<Save> {
    let (body, ver) = if let Some(b) = bytes.strip_prefix(MAGIC3) {
        (b, 3)
    } else if let Some(b) = bytes.strip_prefix(MAGIC2) {
        (b, 2)
    } else {
        (bytes.strip_prefix(MAGIC1)?, 1)
    };
    let (blocks, n) = unrle(body)?;
    let mut rest = &body[n..];
    let mut flow = vec![0; CHUNK_LEN];
    if ver >= 2 {
        let (f, m) = unrle(rest)?;
        flow = f;
        rest = &rest[m..];
    }
    let mut crops = BTreeMap::new();
    if ver >= 3 {
        let (count, r) = rest.split_first_chunk::<2>()?;
        rest = r;
        for _ in 0..u16::from_le_bytes(*count) {
            let (k, r) = rest.split_first_chunk::<2>()?;
            let (v, r) = r.split_first_chunk::<4>()?;
            rest = r;
            let (k, v) = (u16::from_le_bytes(*k), f32::from_le_bytes(*v));
            // 被改壞的檔：格子超出範圍、不是數字的，跳過這一筆
            if (k as usize) < CHUNK_LEN && v.is_finite() {
                crops.insert(k, v.clamp(0.0, 1.0));
            }
        }
    }
    // 讀完要剛好用完：多出來的表示格式不對
    rest.is_empty().then_some(Save {
        blocks,
        flow,
        crops,
    })
}

fn sample() -> Save {
    let c: Chunk = generate((0, 0), 1);
    let mut s = Save {
        blocks: c.blocks,
        flow: vec![0; CHUNK_LEN],
        crops: BTreeMap::new(),
    };
    // 地面上放一小灘水，種三格作物
    for (i, f) in [(Chunk::idx(3, 40, 3), 0u8), (Chunk::idx(4, 40, 3), 1)] {
        s.blocks[i] = WATER;
        s.flow[i] = f;
    }
    for (x, g) in [(5, 0.25f32), (6, 0.5), (7, 1.0)] {
        let i = Chunk::idx(x, 41, 3);
        s.blocks[i] = AIR;
        s.crops.insert(i as u16, g);
    }
    s
}

fn main() {
    let s = sample();
    let now = encode(&s);
    println!(
        "第三版：{} bytes，讀回來一樣：{}",
        now.len(),
        decode(&now).as_ref() == Some(&s)
    );
    for (v, bytes) in [(1, encode_v1(&s)), (2, encode_v2(&s))] {
        let old = decode(&bytes).unwrap();
        println!(
            "第 {v} 版的舊檔：{} bytes，讀得進來；方塊一樣 {}，水 {} 格，作物 {} 格",
            bytes.len(),
            old.blocks == s.blocks,
            old.flow.iter().filter(|&&f| f > 0).count(),
            old.crops.len()
        );
    }
    println!("開頭不認得：{:?}", decode(b"VXC9hello").map(|_| ()));
    println!(
        "少了最後一個 byte：{:?}",
        decode(&now[..now.len() - 1]).map(|_| ())
    );
    let mut more = now.clone();
    more.push(0);
    println!("後面多一個 byte：{:?}", decode(&more).map(|_| ()));
    let mut nan = now.clone();
    let n = nan.len();
    nan[n - 4..].copy_from_slice(&f32::NAN.to_le_bytes());
    println!(
        "最後一格作物被改成 NaN：讀得進來，作物剩 {} 格",
        decode(&nan).map_or(0, |s| s.crops.len())
    );
}
