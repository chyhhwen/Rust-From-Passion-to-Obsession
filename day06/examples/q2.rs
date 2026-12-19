//! Day 6 題 2 參考解答
//!
//! 執行：cargo run --example q2

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

/// 用 Bevy 的 States 寫同一件事。States 要能比較、能雜湊、有預設值
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stage {
    #[default]
    Title,
    Loading,
    Play,
}

#[derive(Resource, Default)]
struct Progress(f32);

fn title(frames: Res<FrameCount>, mut next: ResMut<NextState<Stage>>) {
    if frames.0 == 2 {
        println!("第 {} 幀：按下進入遊戲", frames.0);
        // 不是馬上換：下一幀開頭的 StateTransition 才換過去
        next.set(Stage::Loading);
    } else {
        println!("第 {} 幀：主畫面", frames.0);
    }
}

fn loading(
    frames: Res<FrameCount>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<Stage>>,
) {
    progress.0 += 0.5;
    println!("第 {} 幀：載入 {:.0}%", frames.0, progress.0 * 100.0);
    if progress.0 >= 1.0 {
        next.set(Stage::Play);
    }
}

/// 進到 Play 的那一刻跑一次
fn spawn_world(frames: Res<FrameCount>) {
    println!("第 {} 幀：進入 Play，生出世界", frames.0);
}

fn play(frames: Res<FrameCount>) {
    println!("第 {} 幀：在玩", frames.0);
}

fn main() {
    let mut app = App::new();
    // MinimalPlugins 沒有 StatesPlugin，要自己加；DefaultPlugins 已經有了
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_state::<Stage>()
        .init_resource::<Progress>()
        .add_systems(OnEnter(Stage::Play), spawn_world)
        .add_systems(
            Update,
            (
                title.run_if(in_state(Stage::Title)),
                loading.run_if(in_state(Stage::Loading)),
                play.run_if(in_state(Stage::Play)),
            ),
        );

    for _ in 0..8 {
        app.update();
    }
}
