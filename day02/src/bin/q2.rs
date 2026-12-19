//! Day 2 題 2：讓三個系統照順序跑
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 先不要改，直接跑一次，看看三行印出來的順序。再跑幾次，看會不會變。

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
    // 題 2：讓每一幀都照「讀鍵盤 → 移動 → 畫畫面」的順序跑。
    // 這一行的 tuple 是故意亂排的，用 .chain() 或 .after()／.before() 修好它。
    app.add_plugins(MinimalPlugins)
        .add_systems(Update, (draw, move_player, read_keys));

    for f in 0..3 {
        println!("--- 第 {f} 幀");
        app.update();
    }
}
