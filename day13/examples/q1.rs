//! Day 13 題 1 參考解答
//!
//! 執行：cargo run --example q1

use day13::block::{AIR, DIRT, GRASS, STONE, solid};

/// 今天才用到的兩種方塊，編號跟 voxel-Bevy 一樣（明天搬進 block.rs）
const WOOD: u8 = 3;
const LEAF: u8 = 4;

/// 一小塊地：寬 W、高 H、深 D 格，一層一層排（同一層的 z、x 連在一起）
struct Grid {
    w: i32,
    h: i32,
    d: i32,
    b: Vec<u8>,
}

impl Grid {
    fn new(w: i32, h: i32, d: i32) -> Self {
        Grid {
            w,
            h,
            d,
            b: vec![AIR; (w * h * d) as usize],
        }
    }
    fn idx(&self, x: i32, y: i32, z: i32) -> usize {
        ((y * self.d + z) * self.w + x) as usize
    }
    fn set(&mut self, x: i32, y: i32, z: i32, b: u8) {
        let i = self.idx(x, y, z);
        self.b[i] = b;
    }
}

/// 天光照不照得進去：不擋路的照得進去，樹葉擋路但透光
fn sky_pass(b: u8) -> bool {
    !solid(b) || b == LEAF
}

/// 每一欄從天空往下：一開始 255，碰到不透光的就變 0，穿過一格樹葉剩 0.55 倍
fn sky_light(g: &Grid) -> Vec<u8> {
    let mut sky = vec![0u8; g.b.len()];
    for z in 0..g.d {
        for x in 0..g.w {
            let mut s = 255.0f32;
            for y in (0..g.h).rev() {
                let i = g.idx(x, y, z);
                let b = g.b[i];
                if !sky_pass(b) {
                    s = 0.0;
                } else if b == LEAF {
                    s *= 0.55;
                }
                sky[i] = s as u8;
            }
        }
    }
    sky
}

/// 側面看過去的一片地：地面、一棵樹、一個屋簷
fn scene() -> Grid {
    let mut g = Grid::new(16, 10, 1);
    for x in 0..16 {
        for y in 0..3 {
            g.set(x, y, 0, STONE);
        }
        g.set(x, 3, 0, DIRT);
        g.set(x, 4, 0, GRASS);
    }
    // 樹：x = 4 的樹幹，上面三層樹葉
    for y in 5..7 {
        g.set(4, y, 0, WOOD);
    }
    for y in 7..10 {
        for x in 2..7 {
            g.set(x, y, 0, LEAF);
        }
    }
    // 屋簷：x = 10..15、y = 8 一片石頭，下面是空的
    for x in 10..15 {
        g.set(x, 8, 0, STONE);
    }
    g
}

fn main() {
    let g = scene();
    let sky = sky_light(&g);
    println!("方塊（# 石頭土草、| 樹幹、* 樹葉）：");
    for y in (0..g.h).rev() {
        let row: String = (0..g.w)
            .map(|x| match g.b[g.idx(x, y, 0)] {
                AIR => '.',
                WOOD => '|',
                LEAF => '*',
                _ => '#',
            })
            .collect();
        println!("{row}");
    }
    println!("天光（0 到 9，# 是不透光的方塊）：");
    for y in (0..g.h).rev() {
        let row: String = (0..g.w)
            .map(|x| {
                let i = g.idx(x, y, 0);
                if !sky_pass(g.b[i]) {
                    '#'
                } else {
                    char::from_digit(sky[i] as u32 * 9 / 255, 10).unwrap()
                }
            })
            .collect();
        println!("{row}");
    }
    println!("樹下（x = 2, y = 5）：{}", sky[g.idx(2, 5, 0)]);
    println!("屋簷下（x = 12, y = 5）：{}", sky[g.idx(12, 5, 0)]);
}
