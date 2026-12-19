//! 光（第 13 天題 1、題 2）：抄出一個區塊和四周各 16 格，算天光和火把光。
//!
//! 第 13 天題 3 算的是固定的一大片；搬進來時改成跟 voxel-Bevy 一樣以一塊為中心，
//! 這樣每一塊可以分開算，也就能丟到背景去算（第 14 天）。

use crate::block::{AIR, TORCH, solid};
use crate::world::{CH, CW, Chunk, ChunkPos, OUTSIDE, World};
use std::collections::VecDeque;

/// 往外多帶幾格：火把光最多走 13 格，16 格就夠
pub const PAD: i32 = CW;
/// 抄出來的寬度：16 + 16 + 16 = 48
pub const PX: i32 = CW + 2 * PAD;
const LAYER: usize = (PX * PX) as usize;

const STEP: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

/// 一塊加上四周：座標從這塊的角落算，x、z 可以是 -16..32
pub struct Pad {
    pub cp: ChunkPos,
    pub b: Vec<u8>,
    pub sky: Vec<u8>,
    pub torch: Vec<u8>,
}

pub fn pidx(x: i32, y: i32, z: i32) -> usize {
    (y as usize) * LAYER + ((z + PAD) * PX + x + PAD) as usize
}

fn inside(x: i32, y: i32, z: i32) -> bool {
    (-PAD..CW + PAD).contains(&x) && (0..CH).contains(&y) && (-PAD..CW + PAD).contains(&z)
}

impl Pad {
    /// 從世界抄出來（光還沒算）。沒載入的區塊當成石頭
    pub fn copy(w: &World, cp: ChunkPos) -> Pad {
        let mut b = vec![OUTSIDE; LAYER * CH as usize];
        for dz in -1..=1 {
            for dx in -1..=1 {
                let Some(c) = w.chunks.get(&(cp.0 + dx, cp.1 + dz)) else {
                    continue;
                };
                for y in 0..CH {
                    for z in 0..CW {
                        let src = Chunk::idx(0, y, z);
                        let dst = pidx(dx * CW, y, dz * CW + z);
                        b[dst..dst + CW as usize]
                            .copy_from_slice(&c.blocks[src..src + CW as usize]);
                    }
                }
            }
        }
        Pad {
            cp,
            b,
            sky: Vec::new(),
            torch: Vec::new(),
        }
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if y < 0 {
            return OUTSIDE;
        }
        if y >= CH {
            return AIR;
        }
        self.b[pidx(x, y, z)]
    }

    /// 算天光和火把光
    pub fn light(&mut self) {
        let mut sky = vec![0u8; self.b.len()];
        for col in 0..LAYER {
            let mut s = 255u8;
            for y in (0..CH as usize).rev() {
                let i = y * LAYER + col;
                if solid(self.b[i]) {
                    s = 0;
                }
                sky[i] = s;
            }
        }
        let mut torch = vec![0u8; self.b.len()];
        let mut q = VecDeque::new();
        for (i, &b) in self.b.iter().enumerate() {
            if b == TORCH {
                torch[i] = 14;
                q.push_back(i);
            }
        }
        while let Some(i) = q.pop_front() {
            let lv = torch[i].saturating_sub(1);
            if lv == 0 {
                continue;
            }
            let y = (i / LAYER) as i32;
            let r = (i % LAYER) as i32;
            let (x, z) = (r % PX - PAD, r / PX - PAD);
            for s in STEP {
                let (nx, ny, nz) = (x + s[0], y + s[1], z + s[2]);
                if !inside(nx, ny, nz) {
                    continue;
                }
                let ni = pidx(nx, ny, nz);
                if solid(self.b[ni]) || torch[ni] >= lv {
                    continue;
                }
                torch[ni] = lv;
                q.push_back(ni);
            }
        }
        self.sky = sky;
        self.torch = torch;
    }

    /// (x, y, z) 的光：天光乘上白天的亮度，跟火把光（平方過）取亮的。0..1
    pub fn light_at(&self, x: i32, y: i32, z: i32, day: f32) -> f32 {
        if y >= CH {
            return day;
        }
        if !inside(x, y, z) {
            return 0.0;
        }
        let i = pidx(x, y, z);
        let sky = self.sky[i] as f32 / 255.0 * day;
        let torch = (self.torch[i] as f32 / 14.0).powi(2);
        sky.max(torch)
    }
}
