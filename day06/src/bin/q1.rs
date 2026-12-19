//! Day 6 題 1 參考解答
//!
//! 執行：cargo run --example q1

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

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
    todo!("題 1：Stage 是 Play 時回傳 true")
}

/// 主畫面和載入：第 2 幀假裝玩家按了「進入遊戲」，之後每一幀載入五成
fn title(frames: Res<FrameCount>, mut stage: ResMut<Stage>, mut progress: ResMut<Progress>) {
    todo!(
        "題 1：Title 時第 2 幀印「按下進入遊戲」並換成 Loading，其他幀印「主畫面」；Loading 時進度加 0.5、印出百分比，到 1 就換成 Play"
    )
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
