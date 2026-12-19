//! Day 29 題 1 參考解答
//!
//! 執行：cargo run --example q1
//!
//! 完整的迷你方塊世界，全部寫在一個檔：走路（第 15、16 天）、背景讀區塊和畫區塊（第 14 天）、
//! 怪物追你（第 17、18 天）、挖方塊和放方塊（第 19 天）、改過的區塊存起來（第 20、21 天）、
//! 天色會變（第 28 天）、MINI_FPS=1 每秒印一行幀數（第 27 天）。
//! 點畫面抓住滑鼠，WASD 走、Space 跳；左鍵挖、右鍵放石頭；Esc 放開滑鼠。
//!
//! MINI_SHOT=shot.png cargo run --example q1：自己往前走 2 秒，挖 3 格、放 1 格，存檔，黃昏時截圖、結束。

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use day29::block::{AIR, STONE, name, solid};
use day29::mobs::MobsPlugin;
use day29::physics::{PW, Player};
use day29::save::save_chunk;
use day29::sky::{Clock, SkyPlugin};
use day29::stream::{Chunks, Map, StreamPlugin, center, in_view, seen_ready};
use day29::walk::{Auto, EYE, Look, Steps, WalkPlugin, spawn_player};
use day29::world::{World, split};

// ---------------------------------------------------------------- 挖和放（第 19 天題 1、題 2）

/// 手搆得到多遠（格）
const REACH: f32 = 7.0;

/// 看到的那一格，和它前面那一格（放方塊放在這裡）
struct Hit {
    block: [i32; 3],
    prev: [i32; 3],
}

/// 從眼睛 o 往 d（單位向量）看過去，一格一格走（DDA），碰到第一個不是空氣的就停
fn target(w: &World, o: [f32; 3], d: [f32; 3]) -> Option<Hit> {
    let mut g = o.map(|v| v.floor() as i32);
    let st = d.map(|v| if v > 0.0 { 1 } else { -1 });
    let td = d.map(|v| (1.0 / v).abs());
    let mut tm = [0f32; 3];
    for i in 0..3 {
        tm[i] = if d[i] != 0.0 {
            (g[i] as f32 + if d[i] > 0.0 { 1.0 } else { 0.0 } - o[i]) / d[i]
        } else {
            f32::INFINITY
        };
    }
    let (mut prev, mut t) = (g, 0.0);
    while t <= REACH {
        if w.get(g[0], g[1], g[2]) != AIR {
            return Some(Hit { block: g, prev });
        }
        prev = g;
        let i = if tm[0] < tm[1] {
            if tm[0] < tm[2] { 0 } else { 2 }
        } else if tm[1] < tm[2] {
            1
        } else {
            2
        };
        t = tm[i];
        tm[i] += td[i];
        g[i] += st[i];
    }
    None
}

/// 放的方塊會不會卡到自己的身體
fn touches(p: &Player, [x, y, z]: [i32; 3]) -> bool {
    let (px, py, pz) = (p.pos[0], p.pos[1], p.pos[2]);
    px + PW > x as f32
        && px - PW < x as f32 + 1.0
        && py + 1.6 > y as f32
        && py < y as f32 + 1.0
        && pz + PW > z as f32
        && pz - PW < z as f32 + 1.0
}

/// 改過的區塊要重畫：自己，還有碰到邊的話隔壁那塊（光和面都會跨區塊）；也記下來等一下存檔
fn changed(ch: &mut Chunks, edits: &mut Edits, [x, _, z]: [i32; 3]) {
    for dz in -1..=1 {
        for dx in -1..=1 {
            let cp = split(x + dx, z + dz).0;
            ch.pending.insert(cp);
        }
    }
    edits.dirty.insert(split(x, z).0);
}

/// 這一次改了什麼：挖掉的、放的，和還沒存檔的區塊
#[derive(Resource, Default)]
struct Edits {
    dug: u32,
    placed: u32,
    dirty: std::collections::BTreeSet<(i32, i32)>,
}

/// 做一次：dig = true 挖、false 放石頭。回傳改了哪一格、原本是什麼
fn act(
    map: &mut Map,
    ch: &mut Chunks,
    edits: &mut Edits,
    p: &Player,
    look: &Look,
    dig: bool,
) -> Option<([i32; 3], u8)> {
    let eye = [p.pos[0], p.pos[1] + EYE, p.pos[2]];
    let f = Quat::from_euler(EulerRot::YXZ, look.yaw, look.pitch, 0.0) * Vec3::NEG_Z;
    let hit = target(&map.0, eye, f.to_array())?;
    let (at, new) = if dig {
        (hit.block, AIR)
    } else {
        (hit.prev, STONE)
    };
    if !dig && (touches(p, at) || solid(map.0.get(at[0], at[1], at[2]))) {
        return None;
    }
    let old = map.0.get(at[0], at[1], at[2]);
    if !map.0.set(at[0], at[1], at[2], new) {
        return None;
    }
    if dig {
        edits.dug += 1;
    } else {
        edits.placed += 1;
    }
    changed(ch, edits, at);
    Some((at, old))
}

/// 滑鼠抓住的時候：左鍵挖、右鍵放
fn dig(
    mut map: ResMut<Map>,
    mut ch: ResMut<Chunks>,
    mut edits: ResMut<Edits>,
    mouse: Res<ButtonInput<MouseButton>>,
    cursor: Single<&CursorOptions, With<PrimaryWindow>>,
    me: Single<(&Player, &Look)>,
) {
    if cursor.grab_mode == CursorGrabMode::None {
        return;
    }
    let (p, look) = me.into_inner();
    for (b, d) in [(MouseButton::Left, true), (MouseButton::Right, false)] {
        if mouse.just_pressed(b) {
            act(&mut map, &mut ch, &mut edits, p, look, d);
        }
    }
}

// ---------------------------------------------------------------- 存檔（第 20、21 天）

/// 存檔的資料夾
#[derive(Resource)]
struct SaveDir(PathBuf);

/// 每 5 秒、還有結束的時候，把改過的區塊存起來
fn autosave(
    time: Res<Time>,
    mut t: Local<f32>,
    map: Res<Map>,
    mut edits: ResMut<Edits>,
    dir: Res<SaveDir>,
    exit: MessageReader<AppExit>,
) {
    *t += time.delta_secs();
    if *t < 5.0 && exit.is_empty() {
        return;
    }
    *t = 0.0;
    for cp in std::mem::take(&mut edits.dirty) {
        if let Some(c) = map.0.chunks.get(&cp)
            && let Err(e) = save_chunk(&dir.0, cp, c)
        {
            eprintln!("存不了區塊 {cp:?}：{e}");
        }
    }
}

// ---------------------------------------------------------------- 量幀數（第 27 天）

fn fps_log(time: Res<Time<Real>>, mut acc: Local<(u32, f32, f32, u32, f32)>) {
    let ms = time.delta_secs() * 1000.0;
    let (n, sum, worst, slow, t) = &mut *acc;
    *n += 1;
    *sum += ms;
    *worst = worst.max(ms);
    *slow += (ms > 33.3) as u32;
    *t += time.delta_secs();
    if *t >= 1.0 {
        println!(
            "[fps] {:.0} 幀/秒 平均 {:.1} ms 最慢 {:.1} ms 超過 33 ms 的 {} 幀",
            *n as f32 / *t,
            *sum / *n as f32,
            *worst,
            *slow
        );
        *acc = default();
    }
}

// ---------------------------------------------------------------- 截圖（MINI_SHOT）

/// 走完 128 步：往下看，一幀做一件事（挖、挖、挖、放），全部畫好後截圖
#[allow(clippy::too_many_arguments)]
fn shot(
    mut commands: Commands,
    mut map: ResMut<Map>,
    mut ch: ResMut<Chunks>,
    mut edits: ResMut<Edits>,
    steps: Res<Steps>,
    me: Single<(&Player, &mut Look, &Transform)>,
    mut stage: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    let (p, mut look, tf) = me.into_inner();
    if steps.0 < 128 {
        return;
    }
    *stage += 1;
    match *stage {
        1 => {
            println!(
                "走完 {} 步：腳在 ({:.2}, {:.2}, {:.2})",
                steps.0, p.pos[0], p.pos[1], p.pos[2]
            );
            look.pitch = -0.9;
        }
        2..=4 => {
            if let Some((at, old)) = act(&mut map, &mut ch, &mut edits, p, &look, true) {
                println!("挖掉 {at:?} 的{}", name(old));
            }
        }
        5 => {
            look.pitch = -0.5;
        }
        6 => {
            if let Some((at, _)) = act(&mut map, &mut ch, &mut edits, p, &look, false) {
                println!("在 {at:?} 放了石頭");
            }
        }
        7.. if *stage < 1000 && drawn(&ch, center(tf)) => {
            println!(
                "挖了 {} 格、放了 {} 格，改過的區塊 {} 塊",
                edits.dug,
                edits.placed,
                edits.dirty.len()
            );
            // 轉一點、抬頭一點，看得到挖的洞、放的石頭和天空
            look.yaw += 2.6;
            look.pitch = 0.15;
            *stage = 1000;
        }
        1003 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
        }
        1030 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

/// 看得到的區塊都畫好了，也沒有等著重畫的
fn drawn(ch: &Chunks, c: (i32, i32)) -> bool {
    seen_ready(ch, c) && !ch.pending.iter().any(|cp| in_view(cp.0 - c.0, cp.1 - c.1))
}

fn setup(mut commands: Commands) {
    spawn_player(&mut commands, [-0.5, 64.0, 18.5], 2.2, -0.2);
}

fn main() {
    let test = std::env::var_os("MINI_SHOT").is_some();
    let dir = std::env::temp_dir().join("mini-world-day29");
    let _ = std::fs::create_dir_all(&dir);
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "迷你方塊世界".into(),
            ..default()
        }),
        ..default()
    }))
    .add_plugins((StreamPlugin, WalkPlugin, MobsPlugin, SkyPlugin))
    .insert_resource(SaveDir(dir))
    .init_resource::<Edits>()
    .add_systems(Startup, setup)
    .add_systems(Update, (dig, shot))
    .add_systems(Last, autosave)
    .add_systems(
        Last,
        fps_log.run_if(|| std::env::var_os("MINI_FPS").is_some()),
    );
    if test {
        // 截圖：自己走 128 步（2 秒），天色停在黃昏
        app.insert_resource(Auto(128)).insert_resource(Clock {
            t: 0.74,
            speed: 0.0,
        });
    }
    app.run();
}
