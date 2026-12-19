//! Day 11 題 2 參考解答
//!
//! 執行：cargo run --example q2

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
    let mut m = MeshData::default();
    for y in 0..CH {
        for z in 0..CW {
            for x in 0..CW {
                let (wx, wz) = (cp.0 * CW + x, cp.1 * CW + z);
                let b = w.get(wx, y, wz);
                if !solid(b) {
                    continue;
                }
                for d in 0..6 {
                    let s = STEP[d];
                    if solid(w.get(wx + s[0], y + s[1], wz + s[2])) {
                        continue;
                    }
                    // 這一面的四個頂點從第幾個開始編號
                    let base = m.pos.len() as u32;
                    for c in box_face(d) {
                        m.pos
                            .push([x as f32 + c[0], y as f32 + c[1], z as f32 + c[2]]);
                        m.nrm.push(NORMALS[d]);
                        m.col.push(color(b));
                    }
                    // 一個四邊形切成兩個三角形：0-1-2 和 0-2-3，順序跟頂點一樣是逆時針
                    m.idx
                        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
    }
    m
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
