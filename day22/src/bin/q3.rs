//! Day 22 題 3（挑戰）：客人進來
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day22::block::{AIR, solid};
use day22::save::{Save, decode, encode};
use day22::terrain::generate;
use day22::world::{CH, CHUNK_LEN, Chunk, ChunkPos, World};
use std::collections::{BTreeMap, BTreeSet};

/// 房主送區塊的兩種方式
enum Piece {
    /// 沒改過：你照種子自己生
    Gen(ChunkPos),
    /// 改過：整塊送過去（第 20 天的存檔格式）
    Full(ChunkPos, Vec<u8>),
}

impl Piece {
    /// 大約佔幾個 bytes：Gen 是一個字加兩個座標，Full 是整塊壓過的資料
    fn size(&self) -> usize {
        match self {
            Piece::Gen(_) => 1 + 4 + 4,
            Piece::Full(_, b) => 1 + 4 + 4 + b.len(),
        }
    }
}

/// 地形產生器的指紋：拿幾塊生出來算一個雜湊，種子或產生地形的程式不一樣，指紋就不一樣
fn gen_hash(seed: i32) -> u32 {
    let mut h = 2_166_136_261u32;
    for cp in [(0, 0), (5, -3), (-7, 2)] {
        for &b in &generate(cp, seed).blocks {
            h = (h ^ b as u32).wrapping_mul(16_777_619);
        }
    }
    h
}

/// 你身邊 2 塊以內看得到的區塊
fn view(c: ChunkPos) -> Vec<ChunkPos> {
    let mut v = Vec::new();
    for dz in -2..=2 {
        for dx in -2..=2 {
            if dx * dx + dz * dz <= 4 {
                v.push((c.0 + dx, c.1 + dz));
            }
        }
    }
    v
}

/// 房主：決定每一塊怎麼送
fn pieces(w: &World, dirty: &BTreeSet<ChunkPos>, want: &[ChunkPos]) -> Vec<Piece> {
    todo!("改過的整塊 encode 送，沒改過的只送 Gen")
}

/// 客人：收到的區塊放進自己的世界
fn receive(seed: i32, list: &[Piece]) -> World {
    todo!("Gen 的照種子 generate，Full 的 decode")
}

/// 兩邊的世界，看得到的區塊有幾塊不一樣
fn differ(a: &World, b: &World, want: &[ChunkPos]) -> usize {
    want.iter()
        .filter(|cp| a.chunks[cp].blocks != b.chunks[cp].blocks)
        .count()
}

fn main() {
    // 房主的世界（種子 1），挖過兩個地方
    let mut host = World::default();
    for cz in -3..=3 {
        for cx in -3..=3 {
            host.chunks.insert((cx, cz), generate((cx, cz), 1));
        }
    }
    let mut dirty = BTreeSet::new();
    for (x, z) in [(5, 5), (-20, 9)] {
        let y = (0..CH).rev().find(|&y| solid(host.get(x, y, z))).unwrap();
        host.set(x, y, z, AIR);
        dirty.insert(day22::world::split(x, z).0);
    }
    let want = view((0, 0));
    let list = pieces(&host, &dirty, &want);
    let full = list.iter().filter(|p| matches!(p, Piece::Full(..))).count();
    let size: usize = list.iter().map(Piece::size).sum();
    let all_full: usize = pieces(&host, &want.iter().copied().collect(), &want)
        .iter()
        .map(Piece::size)
        .sum();
    println!(
        "客人看得到 {} 塊：{full} 塊整塊送、{} 塊叫他自己生，一共 {size} bytes（全部整塊送要 {all_full} bytes）",
        want.len(),
        want.len() - full
    );
    let guest = receive(1, &list);
    println!(
        "同一個種子的客人：{} 塊不一樣",
        differ(&host, &guest, &want)
    );
    let guest = receive(2, &list);
    println!(
        "種子不一樣的客人：{} 塊不一樣",
        differ(&host, &guest, &want)
    );
    println!(
        "先比指紋：房主 {:08x}，種子 1 的客人 {:08x}，種子 2 的客人 {:08x}",
        gen_hash(1),
        gen_hash(1),
        gen_hash(2)
    );
}
