//! Day 14 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//! 點一下畫面抓住滑鼠，WASD 走、滑鼠看，Esc 放開滑鼠。往前飛，新的區塊會在背景讀好、畫好再出現。
//! MINI_SHOT=shot.png cargo run --example q3：看得到的都畫好之後截一張圖，然後結束。

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use day14::cam::{CamPlugin, Me};
use day14::light::Pad;
use day14::mesh::{LitMesh, build, to_mesh};
use day14::terrain::generate;
use day14::tex::{LitMaterial, texture_array};
use day14::world::{CW, Chunk, ChunkPos, World, split};
use std::collections::{HashMap, HashSet};

const VIEW: i32 = 3;
const LOAD_TASKS: usize = 4;
const MESH_TASKS: usize = 4;

fn in_view(dx: i32, dz: i32) -> bool {
    dx * dx + dz * dz <= VIEW * VIEW
}

fn wanted(dx: i32, dz: i32) -> bool {
    in_view((dx.abs() - 1).max(0), (dz.abs() - 1).max(0))
}

fn around() -> impl Iterator<Item = ChunkPos> {
    const R: i32 = VIEW + 1;
    (-R..=R)
        .flat_map(|dz| (-R..=R).map(move |dx| (dx, dz)))
        .filter(|&(dx, dz)| wanted(dx, dz))
}

#[derive(Resource)]
struct Map(World);

#[derive(Resource, Default)]
struct Chunks {
    /// 背景在讀的
    loads: HashMap<ChunkPos, Task<Chunk>>,
    /// 要（重）畫的
    pending: HashSet<ChunkPos>,
    /// 背景在畫的
    tasks: HashMap<ChunkPos, Task<LitMesh>>,
    /// 畫好放上畫面的
    entities: HashMap<ChunkPos, Entity>,
    mat: Handle<LitMaterial>,
    read: usize,
}

/// 相機在哪一塊
fn center(tf: &Transform) -> ChunkPos {
    split(
        tf.translation.x.floor() as i32,
        tf.translation.z.floor() as i32,
    )
    .0
}

/// 旁邊八塊都讀好了嗎（光會跨區塊，少一塊就畫不對）
fn whole(w: &World, cp: ChunkPos) -> bool {
    (-1..=1).all(|dz| (-1..=1).all(|dx| w.chunks.contains_key(&(cp.0 + dx, cp.1 + dz))))
}

/// 一塊讀好了：它和旁邊八塊都要重畫
fn mark_around(w: &World, ch: &mut Chunks, cp: ChunkPos) {
    for dz in -1..=1 {
        for dx in -1..=1 {
            let n = (cp.0 + dx, cp.1 + dz);
            if w.chunks.contains_key(&n) {
                ch.pending.insert(n);
            }
        }
    }
}

/// 題 2 的 stream，多了：讀好要標記重畫、卸下要拿掉畫面上的實體
fn stream(
    mut commands: Commands,
    mut map: ResMut<Map>,
    mut ch: ResMut<Chunks>,
    me: Single<&Transform, With<Me>>,
) {
    let c = center(&me);
    let mut got = Vec::new();
    ch.loads.retain(|&(x, z), task| {
        if !wanted(x - c.0, z - c.1) {
            return false; // 讀到一半你走遠了
        }
        match block_on(poll_once(task)) {
            Some(chunk) => {
                got.push(((x, z), chunk));
                false
            }
            None => true,
        }
    });
    for (cp, chunk) in got {
        map.0.chunks.insert(cp, chunk);
        ch.read += 1;
        mark_around(&map.0, &mut ch, cp);
    }

    let mut missing: Vec<(i32, ChunkPos)> = around()
        .map(|(dx, dz)| (dx * dx + dz * dz, (c.0 + dx, c.1 + dz)))
        .filter(|(_, cp)| !map.0.chunks.contains_key(cp) && !ch.loads.contains_key(cp))
        .collect();
    missing.sort_unstable();
    let room = LOAD_TASKS.saturating_sub(ch.loads.len());
    let pool = AsyncComputeTaskPool::get();
    for (_, cp) in missing.into_iter().take(room) {
        ch.loads
            .insert(cp, pool.spawn(async move { generate(cp, 1) }));
    }

    let far: Vec<ChunkPos> = map
        .0
        .chunks
        .keys()
        .copied()
        .filter(|&(x, z)| (x - c.0).pow(2) + (z - c.1).pow(2) > (VIEW + 3) * (VIEW + 3))
        .collect();
    for cp in far {
        map.0.chunks.remove(&cp);
        ch.pending.remove(&cp);
        ch.tasks.remove(&cp);
        if let Some(e) = ch.entities.remove(&cp) {
            commands.entity(e).despawn();
        }
    }
}

/// 要重畫的交給背景畫，近的先。旁邊還沒到齊的先等著，看不到的不畫
fn start_meshing(mut ch: ResMut<Chunks>, map: Res<Map>, me: Single<&Transform, With<Me>>) {
    let c = center(&me);
    let mut list: Vec<(i32, ChunkPos)> = ch
        .pending
        .iter()
        .filter(|&&cp| {
            !ch.tasks.contains_key(&cp) && in_view(cp.0 - c.0, cp.1 - c.1) && whole(&map.0, cp)
        })
        .map(|&cp| ((cp.0 - c.0).pow(2) + (cp.1 - c.1).pow(2), cp))
        .collect();
    list.sort_unstable();
    let room = MESH_TASKS.saturating_sub(ch.tasks.len());
    let pool = AsyncComputeTaskPool::get();
    for (_, cp) in list.into_iter().take(room) {
        ch.pending.remove(&cp);
        // 抄一份帶到背景：主執行緒的世界可以繼續變
        let pad = Pad::copy(&map.0, cp);
        let task = pool.spawn(async move {
            let mut pad = pad;
            pad.light();
            build(&pad, 1.0)
        });
        ch.tasks.insert(cp, task);
    }
}

/// 畫好的放上畫面，換掉舊的
fn finish_meshing(
    mut commands: Commands,
    mut ch: ResMut<Chunks>,
    map: Res<Map>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let mut done = Vec::new();
    for (cp, task) in ch.tasks.iter_mut() {
        if let Some(m) = block_on(poll_once(task)) {
            done.push((*cp, m));
        }
    }
    for (cp, m) in done {
        ch.tasks.remove(&cp);
        if !map.0.chunks.contains_key(&cp) {
            continue; // 畫到一半被卸下了
        }
        if let Some(old) = ch.entities.remove(&cp) {
            commands.entity(old).despawn();
        }
        let e = commands
            .spawn((
                Mesh3d(meshes.add(to_mesh(m))),
                MeshMaterial3d(ch.mat.clone()),
                Transform::from_xyz((cp.0 * CW) as f32, 0.0, (cp.1 * CW) as f32),
            ))
            .id();
        ch.entities.insert(cp, e);
    }
}

fn setup(
    mut commands: Commands,
    mut materials: ResMut<Assets<LitMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mat = materials.add(LitMaterial {
        tex: images.add(texture_array()),
    });
    commands.insert_resource(Chunks { mat, ..default() });
    commands.spawn((
        // 從很高的地方往下看，看得出載入的範圍是圓的
        Me {
            yaw: 0.0,
            pitch: -1.55,
        },
        Camera3d::default(),
        Transform::from_xyz(8.0, 150.0, 8.0).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            0.0,
            -1.55,
            0.0,
        )),
    ));
}

/// MINI_SHOT 有設：看得到的都畫好了就截圖，30 幀後結束
fn shot(
    mut commands: Commands,
    ch: Res<Chunks>,
    me: Single<&Transform, With<Me>>,
    frames: Res<FrameCount>,
    mut at: Local<Option<u32>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    let c = center(&me);
    let seen: Vec<ChunkPos> = around()
        .filter(|&(dx, dz)| in_view(dx, dz))
        .map(|(dx, dz)| (c.0 + dx, c.1 + dz))
        .collect();
    let ready = seen.iter().all(|cp| ch.entities.contains_key(cp)) && ch.tasks.is_empty();
    if at.is_none() && ready {
        println!(
            "看得到的 {} 塊都畫好了，一共讀了 {} 塊",
            seen.len(),
            ch.read
        );
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        *at = Some(frames.0);
    }
    if at.is_some_and(|f| frames.0 >= f + 30) {
        exit.write(AppExit::Success);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "迷你方塊世界".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MaterialPlugin::<LitMaterial>::default())
        .add_plugins(CamPlugin)
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .insert_resource(Map(World::default()))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (stream, start_meshing, finish_meshing, shot).chain(),
        )
        .run();
}
