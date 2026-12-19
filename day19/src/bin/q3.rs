//! Day 19 題 3（挑戰）：會流的水
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use day19::block::{AIR, STONE, TALL, WATER, solid};
use day19::world::{CH, Chunk, World};
use std::collections::{BTreeSet, HashMap};

type Cell = (i32, i32, i32);

/// 水從源頭最多流幾格
const REACH: u8 = 4;
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// 水可以流進去的：空氣、雜草
fn open(b: u8) -> bool {
    b == AIR || b == TALL
}

/// 世界加上水的狀態：每格水離源頭幾步（源頭是 0），和下一步要檢查的格子
struct Sim {
    w: World,
    flow: HashMap<Cell, u8>,
    /// 用 BTreeSet：拿出來的時候照座標排好，每次跑的順序都一樣
    wake: BTreeSet<Cell>,
}

impl Sim {
    fn get(&self, (x, y, z): Cell) -> u8 {
        self.w.get(x, y, z)
    }
    fn flow(&self, p: Cell) -> u8 {
        self.flow.get(&p).copied().unwrap_or(0)
    }
    /// 這格和旁邊六格下一步都要檢查
    fn poke(&mut self, (x, y, z): Cell) {
        for p in [
            (x, y, z),
            (x + 1, y, z),
            (x - 1, y, z),
            (x, y, z + 1),
            (x, y, z - 1),
            (x, y - 1, z),
            (x, y + 1, z),
        ] {
            if (0..CH).contains(&p.1) && self.get(p) == WATER {
                self.wake.insert(p);
            }
        }
    }
    /// 放一格（換掉方塊、記下水的步數，叫醒旁邊）
    fn set(&mut self, p: Cell, b: u8, f: u8) {
        self.w.set(p.0, p.1, p.2, b);
        if b == WATER {
            self.flow.insert(p, f);
        } else {
            self.flow.remove(&p);
        }
        self.poke(p);
    }
    /// 旁邊的水看這格：上面有水流下來的，當成源頭（0）
    fn level(&self, p: Cell) -> u8 {
        if self.get((p.0, p.1 + 1, p.2)) == WATER {
            0
        } else {
            self.flow(p)
        }
    }
    /// 這格水會不會往旁邊餵：源頭，或底下有東西撐著（懸空的水只往下流）
    fn spreads(&self, p: Cell) -> bool {
        if self.level(p) == 0 {
            return true;
        }
        let dn = self.get((p.0, p.1 - 1, p.2));
        !open(dn) && dn != WATER
    }
    /// 一格水走一步
    fn step(&mut self, p: Cell) {
        todo!(
            "流動中的先看還有沒有源頭（沒有就乾掉）；下面空就往下流；不然往旁邊流一格，步數加 1，最多 4"
        )
    }
    /// 一步：把等著的格子照順序拿出來，每格走一步（這一步新叫醒的，下一步才處理）
    fn tick(&mut self) -> usize {
        todo!("把 wake 照順序拿出來，還是水的每格走一步；回傳處理了幾格")
    }
    /// 從上面看第 y 層：# 石頭、S 源頭、1–4 水離源頭幾步、v 往下流、. 空氣
    fn show(&self, y: i32) {
        for z in 0..7 {
            let row: String = (0..13)
                .map(|x| match self.get((x, y, z)) {
                    WATER if self.get((x, y - 1, z)) == WATER => 'v',
                    WATER if self.flow((x, y, z)) == 0 => 'S',
                    WATER => char::from_digit(self.flow((x, y, z)) as u32, 10).unwrap(),
                    b if solid(b) => '#',
                    _ => '.',
                })
                .collect();
            println!("  {row}");
        }
    }
}

/// 一個水池：y = 0、1 是石頭地板，四周 y = 2 圍一圈牆；(8..=9, 1, 2..=4) 挖了一個坑
fn basin() -> World {
    let mut w = World::default();
    w.chunks.insert((0, 0), Chunk::empty());
    for z in 0..7 {
        for x in 0..13 {
            w.set(x, 0, z, STONE);
            w.set(x, 1, z, STONE);
            if x == 0 || z == 0 || x == 12 || z == 6 {
                w.set(x, 2, z, STONE);
            }
        }
    }
    for z in 2..=4 {
        for x in 8..=9 {
            w.set(x, 1, z, AIR);
        }
    }
    w
}

fn main() {
    let mut s = Sim {
        w: basin(),
        flow: HashMap::new(),
        wake: BTreeSet::new(),
    };
    let src = (5, 2, 3);
    s.set(src, WATER, 0);
    let mut n = 0;
    while !s.wake.is_empty() {
        let k = s.tick();
        n += 1;
        if n <= 2 {
            println!("第 {n} 步（處理 {k} 格）：");
            s.show(2);
        }
    }
    println!("第 {n} 步停下來（沒有要檢查的格子）：");
    s.show(2);
    println!("  坑裡（y = 1）：");
    s.show(1);
    let water = |s: &Sim| s.flow.len();
    println!("水一共 {} 格", water(&s));

    // 拿掉源頭
    s.set(src, AIR, 0);
    let mut m = 0;
    while !s.wake.is_empty() {
        s.tick();
        m += 1;
    }
    println!("拿掉源頭：{m} 步後剩 {} 格水", water(&s));
}
