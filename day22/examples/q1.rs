//! Day 22 題 1 參考解答
//!
//! 執行：cargo run --example q1

use day22::block::{AIR, DIRT, STONE, name};
use day22::terrain::generate;
use day22::world::{CH, World};
use std::sync::mpsc::{Receiver, Sender, channel};

/// 客人送給房主的：我想做什麼
#[derive(Debug, Clone)]
enum Ask {
    Dig([i32; 3]),
    Place([i32; 3], u8),
}

/// 房主送給客人的：這幾格現在是什麼
#[derive(Debug, Clone)]
struct Edits(Vec<([i32; 3], u8)>);

fn world() -> World {
    let mut w = World::default();
    for cz in -1..=1 {
        for cx in -1..=1 {
            w.chunks.insert((cx, cz), generate((cx, cz), 1));
        }
    }
    w
}

/// 地面最上面那一格實心的高度
fn top(w: &World, x: i32, z: i32) -> i32 {
    (0..CH).rev().find(|&y| w.get(x, y, z) != AIR).unwrap()
}

/// 一個客人：自己的世界、送給房主的那一頭、收房主的那一頭
struct Guest {
    name: &'static str,
    w: World,
    to_host: Sender<Ask>,
    from_host: Receiver<Edits>,
}

impl Guest {
    /// 自己先做（畫面馬上有反應），再告訴房主
    fn act(&mut self, a: Ask) {
        match &a {
            Ask::Dig([x, y, z]) => {
                self.w.set(*x, *y, *z, AIR);
            }
            Ask::Place([x, y, z], b) => {
                if self.w.get(*x, *y, *z) == AIR {
                    self.w.set(*x, *y, *z, *b);
                }
            }
        }
        self.to_host.send(a).unwrap();
    }
    /// 房主說的算：收到的每一格照抄
    fn sync(&mut self) {
        while let Ok(Edits(list)) = self.from_host.try_recv() {
            for ([x, y, z], b) in list {
                self.w.set(x, y, z, b);
            }
        }
    }
}

/// 房主：真正的世界，每個客人一條送、一條收
struct Host {
    w: World,
    links: Vec<(Receiver<Ask>, Sender<Edits>)>,
}

impl Host {
    /// 照客人的順序，一件一件檢查、做；做不到的也要告訴他那格現在是什麼（讓他改回來）
    fn tick(&mut self) {
        let mut out = Vec::new();
        for (rx, _) in &self.links {
            while let Ok(a) = rx.try_recv() {
                let p = match a {
                    Ask::Dig([x, y, z]) => {
                        // 最底層挖不掉、空氣挖不到
                        if y > 0 && self.w.get(x, y, z) != AIR {
                            self.w.set(x, y, z, AIR);
                        }
                        [x, y, z]
                    }
                    Ask::Place([x, y, z], b) => {
                        // 只能放進空氣：先到的先放
                        if self.w.get(x, y, z) == AIR {
                            self.w.set(x, y, z, b);
                        }
                        [x, y, z]
                    }
                };
                out.push((p, self.w.get(p[0], p[1], p[2])));
            }
        }
        if out.is_empty() {
            return;
        }
        for (_, tx) in &self.links {
            tx.send(Edits(out.clone())).unwrap();
        }
    }
}

fn main() {
    let mut host = Host {
        w: world(),
        links: Vec::new(),
    };
    let mut guests = Vec::new();
    for name in ["小明", "小華"] {
        let (to_host, host_rx) = channel();
        let (host_tx, from_host) = channel();
        host.links.push((host_rx, host_tx));
        guests.push(Guest {
            name,
            w: world(),
            to_host,
            from_host,
        });
    }
    let (x, z) = (4, 4);
    let y = top(&host.w, x, z) + 1;
    let p = [x, y, z];
    // 同一個時候，兩個人都想在同一格放東西
    guests[0].act(Ask::Place(p, STONE));
    guests[1].act(Ask::Place(p, DIRT));
    // 小華想挖最底層（自己這邊先挖了）
    guests[1].act(Ask::Dig([2, 0, 2]));
    let show = |what: &str, host: &Host, guests: &[Guest]| {
        let cell = |w: &World, q: [i32; 3]| name(w.get(q[0], q[1], q[2]));
        println!("{what}");
        println!(
            "  房主：{p:?} {}，(2, 0, 2) {}",
            cell(&host.w, p),
            cell(&host.w, [2, 0, 2])
        );
        for g in guests {
            println!(
                "  {}：{p:?} {}，(2, 0, 2) {}",
                g.name,
                cell(&g.w, p),
                cell(&g.w, [2, 0, 2])
            );
        }
    };
    show("各自先做完：", &host, &guests);
    host.tick();
    for g in &mut guests {
        g.sync();
    }
    show("房主處理完、大家照房主的改：", &host, &guests);
}
