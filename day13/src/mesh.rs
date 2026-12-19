//! 方塊網格（第 11 天題 3、第 12 天題 3）：只畫看得到的面，每個頂點帶位置、法線、uv 和層號。

use crate::block::solid;
use crate::tex::layer_of;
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

/// 一面的四個角在圖上的位置：跟 box_face 的頂點順序對齊，圖的上緣（v = 0）對著方塊的上緣
pub const FACE_UV: [[f32; 2]; 4] = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];

/// 比第 11 天的網格多兩樣：每個頂點在圖上的位置（uv）和用第幾層（lay）
#[derive(Default)]
pub struct TexMesh {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub lay: Vec<[f32; 2]>,
    pub idx: Vec<u32>,
}

pub fn build(w: &World, cp: ChunkPos) -> TexMesh {
    let mut m = TexMesh::default();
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
                    let base = m.pos.len() as u32;
                    let layer = layer_of(b, d) as f32;
                    for (c, uv) in box_face(d).into_iter().zip(FACE_UV) {
                        m.pos
                            .push([x as f32 + c[0], y as f32 + c[1], z as f32 + c[2]]);
                        m.nrm.push(NORMALS[d]);
                        m.uv.push(uv);
                        m.lay.push([layer, 0.0]);
                    }
                    m.idx
                        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
    }
    m
}

/// 多放兩個頂點屬性：UV_0 和 UV_1。著色器的 location(2)、(3) 就是它們
pub fn to_mesh(m: TexMesh) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, m.pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, m.nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, m.uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, m.lay);
    mesh.insert_indices(Indices::U32(m.idx));
    mesh
}
