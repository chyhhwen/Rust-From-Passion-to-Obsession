//! Day 2 題 2 參考解答
//!
//! 執行：cargo run --example q2

use bevy::prelude::*;

fn read_keys() {
    println!("1. 讀鍵盤");
}

fn move_player() {
    println!("2. 移動");
}

fn draw() {
    println!("3. 畫畫面");
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        // 寫法一：.chain() 讓 tuple 照寫的順序一個接一個跑，所以 tuple 也要照順序排
        .add_systems(Update, (read_keys, move_player).chain())
        // 寫法二：不想放進同一個 tuple 時，用 .after() 說「我要排在誰後面」
        .add_systems(Update, draw.after(move_player));

    for f in 0..3 {
        println!("--- 第 {f} 幀");
        app.update();
    }
}
