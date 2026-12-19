//! Day 27 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//!
//! 你往前走 6 秒，每跨進一塊新的區塊，前面就要讀一排新的區塊、重畫旁邊的。
//! 這一題不用背景執行緒，全部在「這一幀」裡做，量每一步花多少時間，
//! 找出最慢的那一幀卡在哪一步；再改成每幀最多畫 2 塊，比比看。

use std::collections::BTreeSet;
use std::collections::hash_map::Entry;
use std::time::Instant;

use day27::light::Pad;
use day27::mesh::{build, to_mesh};
use day27::stream::{in_view, wanted};
use day27::terrain::generate;
use day27::world::{CW, ChunkPos, World};

/// 一幀裡每一步花了幾毫秒
#[derive(Default)]
struct Frame {
    parts: Vec<(&'static str, f32)>,
}

impl Frame {
    /// 跑 f，把花的時間記在 name 底下（同一個名字加在一起）
    fn timed<T>(&mut self, name: &'static str, f: impl FnOnce() -> T) -> T {
        let t = Instant::now();
        let out = f();
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        match self.parts.iter_mut().find(|(n, _)| *n == name) {
            Some((_, v)) => *v += ms,
            None => self.parts.push((name, ms)),
        }
        out
    }

    fn total(&self) -> f32 {
        self.parts.iter().map(|(_, v)| v).sum()
    }
}

/// 最慢的一幀：第幾幀、總共幾毫秒、每一步（花最多的排前面）
fn worst(frames: &[Frame]) -> (usize, f32, Vec<(&'static str, f32)>) {
    let (i, f) = frames
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total().total_cmp(&b.1.total()))
        .unwrap();
    let mut parts = f.parts.clone();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    (i, f.total(), parts)
}

/// 讀進來、還沒畫的；畫好了的
struct Stream {
    world: World,
    pending: BTreeSet<ChunkPos>,
    drawn: BTreeSet<ChunkPos>,
}

impl Stream {
    fn around(c: ChunkPos) -> impl Iterator<Item = ChunkPos> {
        (-4..=4)
            .flat_map(move |dz| (-4..=4).map(move |dx| (dx, dz)))
            .filter(|&(dx, dz)| wanted(dx, dz))
            .map(move |(dx, dz)| (c.0 + dx, c.1 + dz))
    }

    /// 這一幀：缺的區塊讀進來，要畫的畫掉（`budget`：每幀最多畫幾塊）
    fn frame(&mut self, c: ChunkPos, budget: usize, f: &mut Frame) {
        for cp in Stream::around(c) {
            if let Entry::Vacant(e) = self.world.chunks.entry(cp) {
                e.insert(f.timed("生地形", || generate(cp, 1)));
                // 旁邊的光和面都可能變了：自己和旁邊八塊都要重畫
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        self.pending.insert((cp.0 + dx, cp.1 + dz));
                    }
                }
            }
        }
        let whole = |w: &World, cp: ChunkPos| {
            (-1..=1).all(|dz| (-1..=1).all(|dx| w.chunks.contains_key(&(cp.0 + dx, cp.1 + dz))))
        };
        let todo: Vec<ChunkPos> = self
            .pending
            .iter()
            .copied()
            .filter(|&cp| in_view(cp.0 - c.0, cp.1 - c.1) && whole(&self.world, cp))
            .take(budget)
            .collect();
        for cp in todo {
            self.pending.remove(&cp);
            let mut pad = f.timed("抄到 Pad", || Pad::copy(&self.world, cp));
            f.timed("算光", || pad.light());
            let m = f.timed("做網格", || build(&pad, 1.0));
            f.timed("轉成 Mesh", || to_mesh(m));
            self.drawn.insert(cp);
        }
    }
}

fn walk(budget: usize) -> Vec<Frame> {
    let mut s = Stream {
        world: World::default(),
        pending: BTreeSet::new(),
        drawn: BTreeSet::new(),
    };
    // 出發前先把身邊的讀好、畫好（不算時間）
    let mut f = Frame::default();
    s.frame((0, 0), usize::MAX, &mut f);
    // 往 +x 走，每秒 5 格，60 fps，走 6 秒
    (0..360)
        .map(|i| {
            // 走到第 3 秒（第 180 幀）傳送到 800 格外，像是死掉重生、坐傳送門
            let x = 8.0 + i as f32 * 5.0 / 60.0 + if i >= 180 { 800.0 } else { 0.0 };
            let c = ((x / CW as f32).floor() as i32, 0);
            let mut f = Frame::default();
            s.frame(c, budget, &mut f);
            f
        })
        .collect()
}

fn report(name: &str, frames: &[Frame]) {
    let ms: Vec<f32> = frames.iter().map(|f| f.total()).collect();
    let busy = ms.iter().filter(|&&t| t > 0.0).count();
    let slow = ms.iter().filter(|&&t| t > 33.3 - 16.7).count();
    let (i, total, parts) = worst(frames);
    println!(
        "{name}：360 幀裡有 {busy} 幀在讀或畫區塊，{slow} 幀超過 16.6 ms（加上畫面的 16.7 ms 就超過 33 ms）"
    );
    let list: Vec<String> = parts.iter().map(|(n, v)| format!("{n} {v:.1}")).collect();
    println!("  最慢的是第 {i} 幀：{total:.1} ms（{}）", list.join("、"));
}

fn main() {
    let all = walk(usize::MAX);
    report("一次畫完", &all);
    let two = walk(2);
    report("每幀最多畫 2 塊", &two);
}
