//! Day 10 題 3（挑戰）：不認得的方塊當成空氣
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

const AIR: u8 = 0;
const DIRT: u8 = 2;
const TORCH: u8 = 6;
const STONE: u8 = 7;
const GRASS: u8 = 11;
const WATER: u8 = 16;
const TALL: u8 = 17;
/// 最後一個方塊編號：之後到作物之前的編號都當空氣
const LAST: u8 = 17;
const CROP0: u8 = 128;

/// 擋不擋得住身體。空氣、作物、火把、水、雜草都不擋
fn solid(b: u8) -> bool {
    todo!("題 3：AIR 和大於 LAST 的都不擋；TORCH、WATER、TALL 也不擋（用 matches!）")
}

/// 方塊的名字。不認得的編號（比這一版還新的存檔）當成空氣
fn name(b: u8) -> &'static str {
    todo!("題 3：用 match 回傳名字；CROP0 以上是「作物」，其他不認得的是「空氣」")
}

fn main() {
    // 一欄從下往上讀出來的方塊。100 是比這一版新的方塊：別的版本存的，這一版不認得
    let column = [STONE, STONE, DIRT, GRASS, TALL, 100, TORCH, 130, AIR];
    for (y, &b) in column.iter().enumerate() {
        println!(
            "y = {y}：{b:>3} {}，{}",
            name(b),
            if solid(b) { "擋路" } else { "走得過" }
        );
    }
    let stand = column.iter().rposition(|&b| solid(b)).unwrap();
    println!("站得住的最高一格是 y = {stand}，人站在 y = {}", stand + 1);
}
