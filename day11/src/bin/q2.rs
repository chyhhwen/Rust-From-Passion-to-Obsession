//! Day 11 題 2：把一個區塊變成網格
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day11::block::solid;
use day11::terrain::generate;
use day11::world::{CH, CW, ChunkPos, World};

const STEP: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
const NORMALS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

/// 一個網格要的四樣東西：每個頂點的位置、法線、顏色，和三個一組的頂點編號（三角形）
#[derive(Default)]
struct MeshData {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

/// 單位方塊的第 d 面四個角：從外面看是逆時針（跟 voxel-Bevy 的 box_face 一樣）
fn box_face(d: usize) -> [[f32; 3]; 4] {
    match d {
        0 => [[1., 0., 0.], [1., 1., 0.], [1., 1., 1.], [1., 0., 1.]],
        1 => [[0., 0., 1.], [0., 1., 1.], [0., 1., 0.], [0., 0., 0.]],
        2 => [[0., 1., 0.], [0., 1., 1.], [1., 1., 1.], [1., 1., 0.]],
        3 => [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]],
        4 => [[1., 0., 1.], [1., 1., 1.], [0., 1., 1.], [0., 0., 1.]],
        _ => [[0., 0., 0.], [0., 1., 0.], [1., 1., 0.], [1., 0., 0.]],
    }
}

/// 方塊的顏色：草綠、泥土棕、石頭灰
fn color(b: u8) -> [f32; 4] {
    match b {
        day11::block::GRASS => [0.35, 0.65, 0.3, 1.0],
        day11::block::DIRT => [0.55, 0.4, 0.25, 1.0],
        _ => [0.5, 0.5, 0.52, 1.0],
    }
}

/// 把區塊 cp 變成網格。位置用區塊裡的座標（0..16），放上畫面時再移到區塊的位置
fn build(w: &World, cp: ChunkPos) -> MeshData {
    todo!(
        "題 2：每一個看得到的面，放進四個頂點（位置、法線、顏色），再放進六個編號 base, base+1, base+2, base, base+2, base+3"
    )
}

fn main() {
    let mut w = World::default();
    for cz in -1..=1 {
        for cx in -1..=1 {
            w.chunks.insert((cx, cz), generate((cx, cz), 1));
        }
    }
    let m = build(&w, (0, 0));
    let faces = m.idx.len() / 6;
    println!(
        "面 {faces}，頂點 {}，三角形 {}",
        m.pos.len(),
        m.idx.len() / 3
    );
    println!(
        "頂點 = 面 × 4：{}；編號 = 面 × 6：{}",
        m.pos.len() == faces * 4,
        m.idx.len() == faces * 6
    );
    println!("第一個面：{:?}，法線 {:?}", &m.pos[..4], m.nrm[0]);
    let up = m.nrm.iter().filter(|n| n[1] > 0.0).count() / 4;
    println!("朝上的面 {up}（區塊是 16 × 16 = 256 欄）");
    // 每個頂點 3 + 3 + 4 個 f32、每個編號一個 u32
    let bytes = m.pos.len() * (3 + 3 + 4) * 4 + m.idx.len() * 4;
    println!("大約 {} KB", bytes / 1024);
}
