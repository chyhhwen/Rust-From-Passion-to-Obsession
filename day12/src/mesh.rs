//! 方塊網格：第 11 天題 3 做好的，搬進來共用。

use crate::block::solid;
use crate::world::{CH, CW, ChunkPos, World};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub const STEP: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
pub const NORMALS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

/// 一個網格要的四樣東西：每個頂點的位置、法線、顏色，和三個一組的頂點編號（三角形）
#[derive(Default)]
pub struct MeshData {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub col: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
}

/// 單位方塊的第 d 面四個角：從外面看是逆時針（跟 voxel-Bevy 的 box_face 一樣）
pub fn box_face(d: usize) -> [[f32; 3]; 4] {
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
pub fn color(b: u8) -> [f32; 4] {
    match b {
        crate::block::GRASS => [0.35, 0.65, 0.3, 1.0],
        crate::block::DIRT => [0.55, 0.4, 0.25, 1.0],
        _ => [0.5, 0.5, 0.52, 1.0],
    }
}

/// 把區塊 cp 變成網格。位置用區塊裡的座標（0..16），放上畫面時再移到區塊的位置
pub fn build(w: &World, cp: ChunkPos) -> MeshData {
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

/// MeshData 換成 Bevy 的 Mesh：每一樣東西放進對應的頂點屬性
pub fn to_mesh(m: MeshData) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, m.pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, m.nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, m.col);
    mesh.insert_indices(Indices::U32(m.idx));
    mesh
}
