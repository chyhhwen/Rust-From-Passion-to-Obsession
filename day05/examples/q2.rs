//! Day 5 題 2 參考解答
//!
//! 執行：cargo run --example q2

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[derive(Resource)]
struct Clock {
    day: u32,
    tod: f32,
}

/// 串起整個遊戲的那幾個系統用的一大包
#[derive(SystemParam)]
struct Game<'w> {
    clock: ResMut<'w, Clock>,
}

impl Game<'_> {
    /// 過 6 個小時
    fn pass(&mut self) {
        self.clock.tod += 0.25;
        if self.clock.tod >= 1.0 {
            self.clock.tod -= 1.0;
            self.clock.day += 1;
        }
    }
}

/// Game 裡已經有 ResMut<Clock>，再多拿一個 Res<Clock>，就是同一份資源同時被借成 &mut 和 &。
/// 要讀時間就從包裡讀：g.clock
fn tick(mut g: Game) {
    g.pass();
    println!(
        "第 {} 天 {:02}:00",
        g.clock.day,
        (g.clock.tod * 24.0) as u32
    );
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Clock { day: 1, tod: 0.25 })
        .add_systems(Update, tick);

    for _ in 0..3 {
        app.update();
    }
}
