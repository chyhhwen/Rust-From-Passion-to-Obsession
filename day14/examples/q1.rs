//! Day 14 題 1 參考解答
//!
//! 執行：cargo run --example q1

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use day14::light::Pad;
use day14::mesh::{LitMesh, build};
use day14::terrain::generate;
use day14::world::{ChunkPos, World};
use std::collections::HashMap;
use std::time::Instant;

/// 一塊要做的事：生地形、算光、做網格。回傳面數
fn work(cp: ChunkPos) -> usize {
    let mut w = World::default();
    w.chunks.insert(cp, generate(cp, 1));
    let mut pad = Pad::copy(&w, cp);
    pad.light();
    let m: LitMesh = build(&pad, 1.0);
    m.idx.len() / 6
}

/// 7 × 7 塊
fn all() -> Vec<ChunkPos> {
    (-3..=3)
        .flat_map(|z| (-3..=3).map(move |x| (x, z)))
        .collect()
}

/// 做好的塊數和面數
#[derive(Resource, Default)]
struct Done {
    chunks: usize,
    faces: usize,
}

/// 背景裡還在做的
#[derive(Resource, Default)]
struct Loads(HashMap<ChunkPos, Task<usize>>);

/// 寫法一：同一幀全部做完
fn load_now(mut done: ResMut<Done>) {
    if done.chunks > 0 {
        return;
    }
    for cp in all() {
        done.faces += work(cp);
        done.chunks += 1;
    }
}

/// 寫法二：第一幀全部交給背景，之後每一幀看看哪些做好了
fn start_loads(mut loads: ResMut<Loads>, mut started: Local<bool>) {
    if *started {
        return;
    }
    *started = true;
    let pool = AsyncComputeTaskPool::get();
    for cp in all() {
        loads.0.insert(cp, pool.spawn(async move { work(cp) }));
    }
}

fn finish_loads(mut loads: ResMut<Loads>, mut done: ResMut<Done>) {
    // poll_once 只看一眼：做好了拿到 Some，還沒好是 None，不會等
    loads.0.retain(|_, task| match block_on(poll_once(task)) {
        Some(faces) => {
            done.faces += faces;
            done.chunks += 1;
            false
        }
        None => true,
    });
}

/// 跑到 49 塊都做好，回傳（幾幀、最長的一幀幾毫秒、面數）
fn run(mut app: App) -> (u32, f64, usize) {
    let (mut frames, mut worst) = (0, 0.0f64);
    loop {
        let t = Instant::now();
        app.update();
        worst = worst.max(t.elapsed().as_secs_f64() * 1000.0);
        frames += 1;
        let d = app.world().resource::<Done>();
        if d.chunks == 49 {
            return (frames, worst, d.faces);
        }
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Done>()
        .add_systems(Update, load_now);
    let (frames, worst, faces) = run(app);
    println!("在主執行緒做：{frames} 幀做完 49 塊（{faces} 面），最長的一幀 {worst:.0} ms");

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Done>()
        .init_resource::<Loads>()
        .add_systems(Update, (start_loads, finish_loads).chain());
    let (frames, worst, faces) = run(app);
    println!("交給背景做：{frames} 幀做完 49 塊（{faces} 面），最長的一幀 {worst:.0} ms");
    println!(
        "背景有 {} 條執行緒",
        AsyncComputeTaskPool::get().thread_num()
    );
}
