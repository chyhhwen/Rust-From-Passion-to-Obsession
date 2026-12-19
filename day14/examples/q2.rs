//! Day 14 題 2 參考解答
//!
//! 執行：cargo run --example q2

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use day14::terrain::generate;
use day14::world::{Chunk, ChunkPos, World};
use std::collections::HashMap;

/// 看得到幾塊遠（半徑）
const VIEW: i32 = 3;
/// 同時在背景讀幾塊
const LOAD_TASKS: usize = 4;

/// 離你 (dx, dz) 塊的看得到嗎
fn in_view(dx: i32, dz: i32) -> bool {
    dx * dx + dz * dz <= VIEW * VIEW
}

/// 要載入嗎：看得到的，再加旁邊一圈（畫一塊要它旁邊八塊都在）
fn wanted(dx: i32, dz: i32) -> bool {
    in_view((dx.abs() - 1).max(0), (dz.abs() - 1).max(0))
}

/// 要載入的那些，用離你幾塊表示
fn around() -> impl Iterator<Item = ChunkPos> {
    const R: i32 = VIEW + 1;
    (-R..=R)
        .flat_map(|dz| (-R..=R).map(move |dx| (dx, dz)))
        .filter(|&(dx, dz)| wanted(dx, dz))
}

#[derive(Resource)]
struct Map(World);

/// 你在哪一塊
#[derive(Resource)]
struct Center(ChunkPos);

#[derive(Resource, Default)]
struct Chunks {
    loads: HashMap<ChunkPos, Task<Chunk>>,
    /// 開始讀的順序（只記前幾個）
    order: Vec<ChunkPos>,
    loaded: usize,
    unloaded: usize,
    /// true：卸下時多留 2 圈；false：不想要了就卸
    keep_more: bool,
}

/// 跟著你：讀好的放進世界、缺的交給背景讀（近的先）、太遠的卸下
fn stream(mut map: ResMut<Map>, mut ch: ResMut<Chunks>, center: Res<Center>) {
    let c = center.0;
    let mut got = Vec::new();
    ch.loads
        .retain(|&cp, task| match block_on(poll_once(task)) {
            Some(chunk) => {
                got.push((cp, chunk));
                false
            }
            None => true,
        });
    for (cp, chunk) in got {
        map.0.chunks.insert(cp, chunk);
        ch.loaded += 1;
    }

    let mut missing: Vec<(i32, ChunkPos)> = around()
        .map(|(dx, dz)| (dx * dx + dz * dz, (c.0 + dx, c.1 + dz)))
        .filter(|(_, cp)| !map.0.chunks.contains_key(cp) && !ch.loads.contains_key(cp))
        .collect();
    missing.sort_unstable();
    let room = LOAD_TASKS.saturating_sub(ch.loads.len());
    let pool = AsyncComputeTaskPool::get();
    for (_, cp) in missing.into_iter().take(room) {
        if ch.order.len() < 6 {
            ch.order.push(cp);
        }
        ch.loads
            .insert(cp, pool.spawn(async move { generate(cp, 1) }));
    }

    let keep_more = ch.keep_more;
    let far: Vec<ChunkPos> = map
        .0
        .chunks
        .keys()
        .copied()
        .filter(|&(x, z)| {
            let (dx, dz) = (x - c.0, z - c.1);
            if keep_more {
                dx * dx + dz * dz > (VIEW + 3) * (VIEW + 3)
            } else {
                !wanted(dx, dz)
            }
        })
        .collect();
    for cp in far {
        map.0.chunks.remove(&cp);
        ch.unloaded += 1;
    }
}

/// 一直跑到沒有要讀的
fn settle(app: &mut App) {
    loop {
        app.update();
        let ch = app.world().resource::<Chunks>();
        let map = &app.world().resource::<Map>().0;
        let c = app.world().resource::<Center>().0;
        let all_in = around().all(|(dx, dz)| map.chunks.contains_key(&(c.0 + dx, c.1 + dz)));
        if ch.loads.is_empty() && all_in {
            return;
        }
    }
}

fn go(app: &mut App, cp: ChunkPos) {
    app.world_mut().resource_mut::<Center>().0 = cp;
    settle(app);
}

fn counts(app: &App) -> (usize, usize) {
    let ch = app.world().resource::<Chunks>();
    (ch.loaded, ch.unloaded)
}

fn new_app(keep_more: bool) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Map(World::default()))
        .insert_resource(Center((0, 0)))
        .insert_resource(Chunks {
            keep_more,
            ..default()
        })
        .add_systems(Update, stream);
    app
}

fn main() {
    println!(
        "要載入的範圍：{} 塊（看得到的 {} 塊，加旁邊一圈）",
        around().count(),
        {
            let r = VIEW;
            (-r..=r)
                .flat_map(|z| (-r..=r).map(move |x| (x, z)))
                .filter(|&(x, z)| in_view(x, z))
                .count()
        }
    );
    for keep_more in [false, true] {
        let mut app = new_app(keep_more);
        settle(&mut app);
        if !keep_more {
            println!(
                "最先開始讀的 6 塊：{:?}",
                app.world().resource::<Chunks>().order
            );
        }
        for x in 1..=6 {
            go(&mut app, (x, 0));
        }
        let (l0, u0) = counts(&app);
        // 在第 6 塊和第 7 塊的邊界來回走 10 趟
        for _ in 0..10 {
            go(&mut app, (7, 0));
            go(&mut app, (6, 0));
        }
        let (l1, u1) = counts(&app);
        let rule = if keep_more {
            "多留 2 圈才卸下"
        } else {
            "不想要了就卸下"
        };
        println!(
            "{rule}：往東走 6 塊，讀了 {l0} 塊、卸下 {u0} 塊；再來回走 10 趟，又讀了 {} 塊、卸下 {} 塊",
            l1 - l0,
            u1 - u0
        );
    }
}
