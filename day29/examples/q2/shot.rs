//! 截圖（MINI_SHOT）：自己走 128 步，挖 3 格、放 1 格，全部畫好後截圖、結束。

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use day29::block::name;
use day29::physics::Player;
use day29::sky::Clock;
use day29::stream::{Chunks, Map, center, in_view, seen_ready};
use day29::walk::{Auto, Look, Steps};

use crate::dig::{Edits, act};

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

/// 沒設 MINI_SHOT 就什麼都不做
pub struct ShotPlugin;

impl Plugin for ShotPlugin {
    fn build(&self, app: &mut App) {
        if std::env::var_os("MINI_SHOT").is_none() {
            return;
        }
        // 自己走 128 步（2 秒），天色停在黃昏
        app.insert_resource(Auto(128))
            .insert_resource(Clock {
                t: 0.74,
                speed: 0.0,
            })
            .add_systems(Update, shot);
    }
}
