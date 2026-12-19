//! 跟著相機載入區塊（第 14 天題 3）：背景讀、背景畫，近的先，卸下多留 2 圈。
//!
//! 用法：app.add_plugins(StreamPlugin)，再生一個 Camera3d。世界在 `Res<Map>`。

use crate::light::Pad;
use crate::mesh::{LitMesh, build, to_mesh};
use crate::terrain::generate;
use crate::tex::{LitMaterial, texture_array};
use crate::world::{CW, Chunk, ChunkPos, World, split};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use std::collections::{HashMap, HashSet};

pub const VIEW: i32 = 3;
const LOAD_TASKS: usize = 4;
const MESH_TASKS: usize = 4;

pub fn in_view(dx: i32, dz: i32) -> bool {
    dx * dx + dz * dz <= VIEW * VIEW
}

pub fn wanted(dx: i32, dz: i32) -> bool {
    in_view((dx.abs() - 1).max(0), (dz.abs() - 1).max(0))
}

pub fn around() -> impl Iterator<Item = ChunkPos> {
    const R: i32 = VIEW + 1;
    (-R..=R)
        .flat_map(|dz| (-R..=R).map(move |dx| (dx, dz)))
        .filter(|&(dx, dz)| wanted(dx, dz))
}

/// 載入了的世界
#[derive(Resource, Default)]
pub struct Map(pub World);

#[derive(Resource, Default)]
pub struct Chunks {
    /// 背景在讀的
    pub loads: HashMap<ChunkPos, Task<Chunk>>,
    /// 要（重）畫的
    pub pending: HashSet<ChunkPos>,
    /// 背景在畫的
    pub tasks: HashMap<ChunkPos, Task<LitMesh>>,
    /// 畫好放上畫面的
    pub entities: HashMap<ChunkPos, Entity>,
    pub mat: Handle<LitMaterial>,
    pub read: usize,
}

/// 相機在哪一塊
pub fn center(tf: &Transform) -> ChunkPos {
    split(
        tf.translation.x.floor() as i32,
        tf.translation.z.floor() as i32,
    )
    .0
}

/// 旁邊八塊都讀好了嗎（光會跨區塊，少一塊就畫不對）
pub fn whole(w: &World, cp: ChunkPos) -> bool {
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
    me: Single<&Transform, With<Camera3d>>,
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
fn start_meshing(mut ch: ResMut<Chunks>, map: Res<Map>, me: Single<&Transform, With<Camera3d>>) {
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
}

/// 看得到的都畫好了嗎（截圖、測試用）
pub fn seen_ready(ch: &Chunks, c: ChunkPos) -> bool {
    around()
        .filter(|&(dx, dz)| in_view(dx, dz))
        .all(|(dx, dz)| ch.entities.contains_key(&(c.0 + dx, c.1 + dz)))
        && ch.tasks.is_empty()
}

/// 區塊跟著相機（Camera3d）讀進、卸下，在背景算光、做網格
pub struct StreamPlugin;

impl Plugin for StreamPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<LitMaterial>::default())
            .init_resource::<Map>()
            .add_systems(Startup, setup)
            .add_systems(Update, (stream, start_meshing, finish_meshing).chain());
    }
}
