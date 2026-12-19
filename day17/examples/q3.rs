//! Day 17 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//! 點一下畫面抓住滑鼠，WASD 走、Space 跳、滑鼠看，Esc 放開滑鼠。紅色的怪物會找路追你。
//! MINI_SHOT=shot.png cargo run --example q3：你站著不動，怪物追到你面前就截圖，然後結束。

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use day17::block::{WATER, solid};
use day17::physics::{self, PH, Player, jump};
use day17::stream::{Chunks, Map, StreamPlugin, center, seen_ready};
use day17::walk::{Look, WalkPlugin, around_loaded, spawn_player};
use day17::world::{CH, World};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// 一次最多看幾格（太遠或繞太大圈就放棄，先走到看過最近的那格）
const NODES: usize = 1200;

type Cell = [i32; 3];

/// 身體可以在這格：不是實心的
fn free(w: &World, x: i32, y: i32, z: i32) -> bool {
    !solid(w.get(x, y, z))
}

/// 站得住：腳下實心、身體兩格空
fn stand(w: &World, x: i32, y: i32, z: i32) -> bool {
    free(w, x, y, z) && free(w, x, y + 1, z) && solid(w.get(x, y - 1, z))
}

/// 從 (x, y, z) 往旁邊走一格到 (nx, nz)，會站在哪一層：
/// 同一層、往上爬 1 格（頭上要有空間）、往下掉 1 到 3 格
fn next_y(w: &World, x: i32, y: i32, z: i32, nx: i32, nz: i32) -> Option<i32> {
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
fn find(w: &World, a: Cell, b: Cell) -> Option<Vec<Cell>> {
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
fn cell_of(w: &World, p: [f32; 3]) -> Option<Cell> {
    let (x, z) = (p[0].floor() as i32, p[2].floor() as i32);
    let y = (p[1] + 0.05).floor() as i32;
    (0..4)
        .map(|k| y - k)
        .find(|&yy| stand(w, x, yy, z))
        .map(|yy| [x, yy, z])
}

/// 怪物：自己的身體（跟玩家用同一套物理）、要走的路、幾步後重算
#[derive(Component)]
struct Mob {
    body: Player,
    path: Vec<Cell>,
    think: u32,
    ready: bool,
}

/// 追到你了嗎、算了幾次路（MINI_SHOT 用）
#[derive(Resource, Default)]
struct Chase {
    /// 第幾步追到、那時算了幾次路
    caught: Option<(u32, u32)>,
    plans: u32,
    steps: u32,
}

/// 怪物每秒走幾格
const MOB_SPEED: f32 = 3.5;
/// 離你多近就算追到
const NEAR: f32 = 3.0;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 你在 (-0.5, 18.5) 這片平地上，怪物在右前方 (10, -8) 遠的地方
    let (px, pz, dx, dz) = (-0.5f32, 18.5f32, 10.0f32, -8.0f32);
    spawn_player(&mut commands, [px, CH as f32, pz], (-dx).atan2(-dz), -0.25);
    commands.spawn((
        Mob {
            body: Player::new([px + dx, CH as f32, pz + dz]),
            path: Vec::new(),
            think: 0,
            ready: false,
        },
        Mesh3d(meshes.add(Cuboid::new(0.6, PH, 0.6))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.85, 0.15, 0.1),
            unlit: true,
            ..default()
        })),
        Transform::default(),
    ));
}

/// 每 32 步（半秒）重算一次路；照路一格一格走，下一格比較高就跳
fn chase(
    time: Res<Time>,
    map: Res<Map>,
    mut info: ResMut<Chase>,
    you: Single<&Player>,
    mut mob: Single<&mut Mob>,
) {
    let w = &map.0;
    let m = &mut **mob;
    if !around_loaded(w, m.body.pos) || !around_loaded(w, you.pos) {
        return;
    }
    if !m.ready {
        // 第一次：站到地面上
        let (x, z) = (m.body.pos[0].floor() as i32, m.body.pos[2].floor() as i32);
        let y = (0..CH).rev().find(|&y| solid(w.get(x, y, z))).unwrap_or(0);
        m.body.pos[1] = y as f32 + 1.0;
        m.ready = true;
    }
    info.steps += 1;
    let (dx, dz) = (you.pos[0] - m.body.pos[0], you.pos[2] - m.body.pos[2]);
    if dx.hypot(dz) < NEAR {
        let now = info.steps;
        let plans = info.plans;
        info.caught.get_or_insert((now, plans));
        m.path.clear();
    } else if m.think == 0 {
        if let (Some(a), Some(b)) = (cell_of(w, m.body.pos), cell_of(w, you.pos)) {
            m.path = find(w, a, b).unwrap_or_default();
            info.plans += 1;
        }
        m.think = 32;
    }
    m.think = m.think.saturating_sub(1);
    // 走向路上的下一格（格子的中心），到了就換下一格
    let (mut mv, mut yaw) = (0.0, 0.0);
    if let Some(&next) = m.path.first() {
        let (tx, tz) = (next[0] as f32 + 0.5, next[2] as f32 + 0.5);
        let (ddx, ddz) = (tx - m.body.pos[0], tz - m.body.pos[2]);
        if ddx.hypot(ddz) < 0.25 {
            m.path.remove(0);
        } else {
            // 物理的角度：0 是 +z，π/2 是 +x
            yaw = ddx.atan2(ddz);
            mv = 1.0;
            if next[1] as f32 > m.body.pos[1] + 0.5 {
                jump(&mut m.body);
            }
        }
    }
    physics::step(w, &mut m.body, time.delta_secs(), yaw, 0.0, mv, MOB_SPEED);
}

/// 盒子的中心在腳底往上半個身高
fn place(mut q: Query<(&Mob, &mut Transform)>) {
    for (m, mut tf) in &mut q {
        tf.translation = Vec3::new(m.body.pos[0], m.body.pos[1] + PH / 2.0, m.body.pos[2]);
    }
}

/// MINI_SHOT 有設：追到你、看得到的都畫好了，先轉過去看著怪物，下一幀截圖，30 幀後結束
fn shot(
    mut commands: Commands,
    (info, ch): (Res<Chase>, Res<Chunks>),
    cam: Single<(&Transform, &mut Look, &Player)>,
    mob: Single<&Mob>,
    frames: Res<FrameCount>,
    mut at: Local<Option<u32>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    let (tf, mut look, you) = cam.into_inner();
    if let Some((step, plans)) = info.caught
        && at.is_none()
        && seen_ready(&ch, center(tf))
    {
        let (dx, dz) = (mob.body.pos[0] - you.pos[0], mob.body.pos[2] - you.pos[2]);
        look.yaw = (-dx).atan2(-dz);
        look.pitch = -0.3;
        println!(
            "怪物第 {step} 步追到你（{:.1} 秒），路算了 {} 次",
            step as f32 / 64.0,
            plans
        );
        *at = Some(frames.0);
    }
    if at.is_some_and(|f| frames.0 == f + 2) {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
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
        .add_plugins((StreamPlugin, WalkPlugin))
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .init_resource::<Chase>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, chase.after(day17::walk::physics))
        .add_systems(Update, (place, shot).chain())
        .run();
}
