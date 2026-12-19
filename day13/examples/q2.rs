//! Day 13 題 2 參考解答
//!
//! 執行：cargo run --example q2

use day13::block::{AIR, STONE, TORCH, solid};
use std::collections::VecDeque;

/// 一小塊地：寬 W、高 H、深 D 格（跟題 1 一樣）
struct Grid {
    w: i32,
    h: i32,
    d: i32,
    b: Vec<u8>,
}

impl Grid {
    fn idx(&self, x: i32, y: i32, z: i32) -> usize {
        ((y * self.d + z) * self.w + x) as usize
    }
    /// 編號換回座標
    fn xyz(&self, i: usize) -> (i32, i32, i32) {
        let i = i as i32;
        let layer = self.w * self.d;
        (i % self.w, i / layer, (i % layer) / self.w)
    }
}

/// 從上面看的洞穴：# 石牆、T 火把
const CAVE: [&str; 10] = [
    "################",
    "#..............#",
    "#..T...#.......#",
    "#......#.......#",
    "#......#.......#",
    "#......#.......#",
    "#####..#########",
    "#..............#",
    "#..............#",
    "################",
];

fn cave() -> Grid {
    let mut g = Grid {
        w: 16,
        h: 1,
        d: 10,
        b: vec![AIR; 160],
    };
    for (z, row) in CAVE.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let i = g.idx(x as i32, 0, z as i32);
            g.b[i] = match c {
                '#' => STONE,
                'T' => TORCH,
                _ => AIR,
            };
        }
    }
    g
}

/// 火把 14 級
fn emit(b: u8) -> u8 {
    if b == TORCH { 14 } else { 0 }
}

/// 從佇列裡的格子往外擴散：一格少一級，碰到實心方塊停。回傳推進佇列幾次
fn spread(g: &Grid, light: &mut [u8], mut q: VecDeque<usize>) -> usize {
    let mut pushes = q.len();
    while let Some(i) = q.pop_front() {
        let lv = light[i].saturating_sub(1);
        if lv == 0 {
            continue;
        }
        let (x, y, z) = g.xyz(i);
        for (dx, dy, dz) in [
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ] {
            let (nx, ny, nz) = (x + dx, y + dy, z + dz);
            if nx < 0 || ny < 0 || nz < 0 || nx >= g.w || ny >= g.h || nz >= g.d {
                continue;
            }
            let ni = g.idx(nx, ny, nz);
            // 已經一樣亮或更亮，就不用再走一次
            if solid(g.b[ni]) || light[ni] >= lv {
                continue;
            }
            light[ni] = lv;
            q.push_back(ni);
            pushes += 1;
        }
    }
    pushes
}

/// 整片重算：每個會發光的方塊都放進佇列，一起擴散
fn torch_light(g: &Grid) -> (Vec<u8>, usize) {
    let mut light = vec![0u8; g.b.len()];
    let mut q = VecDeque::new();
    for (i, &b) in g.b.iter().enumerate() {
        if emit(b) > 0 {
            light[i] = emit(b);
            q.push_back(i);
        }
    }
    let pushes = spread(g, &mut light, q);
    (light, pushes)
}

fn show(g: &Grid, light: &[u8]) {
    for z in 0..g.d {
        let row: String = (0..g.w)
            .map(|x| {
                let i = g.idx(x, 0, z);
                if solid(g.b[i]) {
                    '#'
                } else if light[i] == 0 {
                    '.'
                } else {
                    char::from_digit(light[i] as u32, 16).unwrap()
                }
            })
            .collect();
        println!("{row}");
    }
}

fn main() {
    let mut g = cave();
    let (mut light, pushes) = torch_light(&g);
    let lit = light.iter().filter(|&&l| l > 0).count();
    println!("一支火把：照亮 {lit} 格，進佇列 {pushes} 次");
    show(&g, &light);

    // 右邊房間再放一支：只從新的火把開始擴散，不用整片重算
    let b = g.idx(12, 0, 4);
    g.b[b] = TORCH;
    light[b] = 14;
    let pushes = spread(&g, &mut light, VecDeque::from([b]));
    println!("再放一支（只從新的開始擴散）：進佇列 {pushes} 次");
    show(&g, &light);
    let (full, _) = torch_light(&g);
    println!("跟整片重算一樣：{}", light == full);
}
