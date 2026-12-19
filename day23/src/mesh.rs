//! 方塊網格（第 11–13 天）：只畫看得到的面，每個頂點帶位置、法線、uv、層號和光。

use crate::block::{TORCH, solid};
use crate::light::Pad;
use crate::tex::layer_of;
use crate::world::{CH, CW};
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

#[derive(Default)]
pub struct LitMesh {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub lay: Vec<[f32; 2]>,
    pub col: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
}

impl LitMesh {
    /// 放一面：四個頂點，光都一樣
    fn face(
        &mut self,
        at: [f32; 3],
        corners: [[f32; 3]; 4],
        d: usize,
        layer: u32,
        light: [f32; 4],
    ) {
        let base = self.pos.len() as u32;
        for (c, uv) in corners.into_iter().zip(FACE_UV) {
            self.pos.push([at[0] + c[0], at[1] + c[1], at[2] + c[2]]);
            self.nrm.push(NORMALS[d]);
            self.uv.push(uv);
            self.lay.push([layer as f32, 0.0]);
            self.col.push(light);
        }
        self.idx
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 一面的光：看這一面「前面」那一格（光是從那裡照過來的），太暗的留一點點
fn face_light(p: &Pad, x: i32, y: i32, z: i32, d: usize, day: f32) -> [f32; 4] {
    let s = STEP[d];
    let l = p.light_at(x + s[0], y + s[1], z + s[2], day).max(0.04);
    [l, l, l, 1.0]
}

/// 把 Pad 中間那一塊畫成網格（光要先算好）
pub fn build(p: &Pad, day: f32) -> LitMesh {
    let mut m = LitMesh::default();
    for y in 0..CH {
        for z in 0..CW {
            for x in 0..CW {
                let b = p.get(x, y, z);
                let at = [x as f32, y as f32, z as f32];
                if b == TORCH {
                    // 火把：一根細細的棒子，顏色超過 1，看起來在發光
                    for d in 0..6 {
                        let c = box_face(d)
                            .map(|p| [0.42 + p[0] * 0.16, p[1] * 0.6, 0.42 + p[2] * 0.16]);
                        m.face(at, c, d, 2, [2.0, 1.4, 0.6, 1.0]);
                    }
                    continue;
                }
                if !solid(b) {
                    continue;
                }
                for (d, s) in STEP.iter().enumerate() {
                    if solid(p.get(x + s[0], y + s[1], z + s[2])) {
                        continue;
                    }
                    let light = face_light(p, x, y, z, d, day);
                    m.face(at, box_face(d), d, layer_of(b, d), light);
                }
            }
        }
    }
    m
}

pub fn to_mesh(m: LitMesh) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, m.pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, m.nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, m.uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, m.lay);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, m.col);
    mesh.insert_indices(Indices::U32(m.idx));
    mesh
}
