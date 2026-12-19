//! 怪物找路（第 17 天題 2）：格子上的 A*。站得住 = 腳下實心、身體兩格空；
//! 一步最多爬 1 格、掉 3 格，斜走兩邊要空；走不到就去看過最近的那格。

use crate::block::{WATER, solid};
use crate::world::World;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// 一次最多看幾格（太遠或繞太大圈就放棄，先走到看過最近的那格）
pub const NODES: usize = 1200;

pub type Cell = [i32; 3];

/// 身體可以在這格：不是實心的
pub fn free(w: &World, x: i32, y: i32, z: i32) -> bool {
    !solid(w.get(x, y, z))
}

/// 站得住：腳下實心、身體兩格空
pub fn stand(w: &World, x: i32, y: i32, z: i32) -> bool {
    free(w, x, y, z) && free(w, x, y + 1, z) && solid(w.get(x, y - 1, z))
}

/// 從 (x, y, z) 往旁邊走一格到 (nx, nz)，會站在哪一層：
/// 同一層、往上爬 1 格（頭上要有空間）、往下掉 1 到 3 格
pub fn next_y(w: &World, x: i32, y: i32, z: i32, nx: i32, nz: i32) -> Option<i32> {
    if stand(w, nx, y, nz) {
        return Some(y);
    }
    if stand(w, nx, y + 1, nz) && free(w, x, y + 2, z) {
        return Some(y + 1);
    }
    if free(w, nx, y, nz) && free(w, nx, y + 1, nz) {
        for k in 1..=3 {
            if stand(w, nx, y - k, nz) {
                return Some(y - k);
            }
            if !free(w, nx, y - k, nz) {
                break;
            }
        }
    }
    None
}

fn h(a: Cell, b: Cell) -> f32 {
    let (dx, dz) = ((a[0] - b[0]).abs() as f32, (a[2] - b[2]).abs() as f32);
    dx.max(dz) + 0.414 * dx.min(dz)
}

/// A*：從 a 走到 b 的路（不含 a）。走不到就走到看過離 b 最近的那格。None：a 站不住
pub fn find(w: &World, a: Cell, b: Cell) -> Option<Vec<Cell>> {
    if !stand(w, a[0], a[1], a[2]) {
        return None;
    }
    let mut open = BinaryHeap::new();
    let mut seen: HashMap<Cell, (f32, Cell)> = HashMap::new();
    seen.insert(a, (0.0, a));
    open.push((Reverse((h(a, b) * 16.0) as u32), a));
    // 離 b 最近的那格：水平估計加上高度差
    let (mut best, mut best_h) = (a, h(a, b) + (a[1] - b[1]).abs() as f32);
    let mut n = 0;
    while let Some((_, c)) = open.pop() {
        if c == b {
            best = c;
            break;
        }
        n += 1;
        if n > NODES {
            break;
        }
        let g = seen[&c].0;
        let ch = h(c, b) + (c[1] - b[1]).abs() as f32;
        if ch < best_h {
            (best, best_h) = (c, ch);
        }
        for (dx, dz) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (nx, nz) = (c[0] + dx, c[2] + dz);
            let diagonal = dx != 0 && dz != 0;
            let ny = if diagonal {
                // 斜著：只走同一層，兩邊的身體位置都要空
                let y = c[1];
                let sides = free(w, c[0] + dx, y, c[2])
                    && free(w, c[0] + dx, y + 1, c[2])
                    && free(w, c[0], y, c[2] + dz)
                    && free(w, c[0], y + 1, c[2] + dz);
                if !stand(w, nx, y, nz) || !sides {
                    continue;
                }
                y
            } else {
                match next_y(w, c[0], c[1], c[2], nx, nz) {
                    Some(y) => y,
                    None => continue,
                }
            };
            let nc = [nx, ny, nz];
            // 爬上去多算 1，泡在水裡多算 2：能不爬就不爬、能不游就不游
            let mut cost = if diagonal { 1.414 } else { 1.0 };
            if ny > c[1] {
                cost += 1.0;
            }
            if w.get(nx, ny, nz) == WATER {
                cost += 2.0;
            }
            let ng = g + cost;
            if seen.get(&nc).is_none_or(|e| ng < e.0) {
                seen.insert(nc, (ng, c));
                open.push((Reverse(((ng + h(nc, b)) * 16.0) as u32), nc));
            }
        }
    }
    let mut out = vec![];
    let mut c = best;
    while c != a {
        out.push(c);
        c = seen[&c].1;
    }
    out.reverse();
    Some(out)
}

/// 腳在 p 時站在哪一格（跳起來時往下找 3 格）
pub fn cell_of(w: &World, p: [f32; 3]) -> Option<Cell> {
    let (x, z) = (p[0].floor() as i32, p[2].floor() as i32);
    let y = (p[1] + 0.05).floor() as i32;
    (0..4)
        .map(|k| y - k)
        .find(|&yy| stand(w, x, yy, z))
        .map(|yy| [x, yy, z])
}
