//! Day 5 題 2：包裡已經有了，就不要再拿一次
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 編譯得過，一跑就停下來。先跑一次讀錯誤訊息，再改 tick，函式外面的程式不用改。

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

fn tick(mut g: Game, clock: Res<Clock>) {
    g.pass();
    println!("第 {} 天 {:02}:00", clock.day, (clock.tod * 24.0) as u32);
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
