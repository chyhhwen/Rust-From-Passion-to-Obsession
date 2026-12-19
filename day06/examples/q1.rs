//! Day 6 題 1 參考解答
//!
//! 執行：cargo run --example q1

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;

/// 現在在哪。只會往後走：Title → Loading → Play（跟 voxel-Bevy 的 gui/title.rs 一樣）
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Title,
    Loading,
    Play,
}

/// 載入了幾成（0..1）
#[derive(Resource, Default)]
struct Progress(f32);

/// 給 run_if 用：進遊戲了才跑的系統
fn playing(stage: Res<Stage>) -> bool {
    *stage == Stage::Play
}

/// 主畫面和載入：第 2 幀假裝玩家按了「進入遊戲」，之後每一幀載入五成
fn title(frames: Res<FrameCount>, mut stage: ResMut<Stage>, mut progress: ResMut<Progress>) {
    match *stage {
        Stage::Title if frames.0 == 2 => {
            println!("第 {} 幀：按下進入遊戲", frames.0);
            *stage = Stage::Loading;
        }
        Stage::Title => println!("第 {} 幀：主畫面", frames.0),
        Stage::Loading => {
            progress.0 += 0.5;
            println!("第 {} 幀：載入 {:.0}%", frames.0, progress.0 * 100.0);
            if progress.0 >= 1.0 {
                *stage = Stage::Play;
            }
        }
        Stage::Play => {}
    }
}

/// 進遊戲了才跑
fn play(frames: Res<FrameCount>) {
    println!("第 {} 幀：在玩", frames.0);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Stage::Title)
        .init_resource::<Progress>()
        .add_systems(
            Update,
            (title.run_if(not(playing)), play.run_if(playing)).chain(),
        );

    for _ in 0..7 {
        app.update();
    }
}
