//! Day 17 題 1 參考解答
//!
//! 執行：cargo run --example q1

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

/// 從上面看的地圖：# 牆、S 起點、G 終點
const MAP: [&str; 9] = [
    "####################",
    "#S.....#...........#",
    "#......#...........#",
    "#......#....####...#",
    "#......#.......#...#",
    "#......#.......#.G.#",
    "#..............#...#",
    "#......#.......#...#",
    "####################",
];

type Pos = (i32, i32);

struct Grid {
    rows: Vec<Vec<u8>>,
}

impl Grid {
    fn free(&self, (x, y): Pos) -> bool {
        self.rows[y as usize][x as usize] != b'#'
    }
    fn find(&self, c: u8) -> Pos {
        for (y, row) in self.rows.iter().enumerate() {
            if let Some(x) = row.iter().position(|&b| b == c) {
                return (x as i32, y as i32);
            }
        }
        panic!("地圖上沒有 {}", c as char);
    }
}

/// 估計還要走多遠：直的 1、斜的 1.414，所以是「長的那邊 + 0.414 × 短的那邊」
fn h(a: Pos, b: Pos) -> f32 {
    let (dx, dy) = ((a.0 - b.0).abs() as f32, (a.1 - b.1).abs() as f32);
    dx.max(dy) + 0.414 * dx.min(dy)
}

/// A*：回傳（路線、看了幾格）。use_h = false 就是 Dijkstra（不估計，四面八方一樣看）；
/// corner = false 斜走時不檢查兩邊
fn find(g: &Grid, a: Pos, b: Pos, use_h: bool, corner: bool) -> (Vec<Pos>, usize) {
    let est = |p: Pos| if use_h { h(p, b) } else { 0.0 };
    // BinaryHeap 是最大的先出來，包一層 Reverse 變成最小的先出來；
    // f32 不能直接排序，乘 16 變成整數
    let mut open = BinaryHeap::new();
    let mut seen: HashMap<Pos, (f32, Pos)> = HashMap::new();
    seen.insert(a, (0.0, a));
    open.push((Reverse((est(a) * 16.0) as u32), a));
    // 看過的格子：同一格可能被放進 open 好幾次（找到更近的路就再放一次），只算第一次
    let mut done = HashSet::new();
    while let Some((_, c)) = open.pop() {
        if c == b {
            break;
        }
        if !done.insert(c) {
            continue;
        }
        let cost_here = seen[&c].0;
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let n = (c.0 + dx, c.1 + dy);
            if !g.free(n) {
                continue;
            }
            let diagonal = dx != 0 && dy != 0;
            // 斜著走：旁邊兩格都要空，不然會從兩道牆的縫中間擠過去
            if diagonal && corner && (!g.free((c.0 + dx, c.1)) || !g.free((c.0, c.1 + dy))) {
                continue;
            }
            let ng = cost_here + if diagonal { 1.414 } else { 1.0 };
            if seen.get(&n).is_none_or(|e| ng < e.0) {
                seen.insert(n, (ng, c));
                open.push((Reverse(((ng + est(n)) * 16.0) as u32), n));
            }
        }
    }
    let mut path = vec![];
    let mut c = b;
    while c != a {
        path.push(c);
        c = seen[&c].1;
    }
    path.reverse();
    (path, done.len())
}

fn show(g: &Grid, path: &[Pos]) {
    for (y, row) in g.rows.iter().enumerate() {
        let line: String = row
            .iter()
            .enumerate()
            .map(|(x, &b)| {
                if b == b'.' && path.contains(&(x as i32, y as i32)) {
                    '*'
                } else {
                    b as char
                }
            })
            .collect();
        println!("{line}");
    }
}

fn length(path: &[Pos], a: Pos) -> f32 {
    let mut from = a;
    let mut len = 0.0;
    for &p in path {
        len += if p.0 != from.0 && p.1 != from.1 {
            1.414
        } else {
            1.0
        };
        from = p;
    }
    len
}

fn main() {
    let g = Grid {
        rows: MAP.iter().map(|r| r.as_bytes().to_vec()).collect(),
    };
    let (a, b) = (g.find(b'S'), g.find(b'G'));
    for (what, use_h) in [("A*", true), ("Dijkstra（不估計）", false)] {
        let (path, looked) = find(&g, a, b, use_h, true);
        println!(
            "{what}：路長 {:.2}，走 {} 步，看了 {looked} 格",
            length(&path, a),
            path.len()
        );
    }
    let (path, _) = find(&g, a, b, true, true);
    show(&g, &path);
    let (path, _) = find(&g, a, b, true, false);
    println!("斜走不檢查兩邊：路長 {:.2}", length(&path, a));
    show(&g, &path);
}
