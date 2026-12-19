//! 挖和放（第 19 天題 1、題 2）：左鍵挖、右鍵放石頭。改過的區塊排去重畫，記在 `Edits` 等存檔。

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use day29::block::{AIR, STONE, solid};
use day29::physics::{PW, Player};
use day29::stream::{Chunks, Map};
use day29::walk::{EYE, Look};
use day29::world::{World, split};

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
pub struct Edits {
    pub dug: u32,
    pub placed: u32,
    pub dirty: std::collections::BTreeSet<(i32, i32)>,
}

/// 做一次：dig = true 挖、false 放石頭。回傳改了哪一格、原本是什麼
pub fn act(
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

pub struct DigPlugin;

impl Plugin for DigPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Edits>().add_systems(Update, dig);
    }
}
