//! Day 10 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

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
    if b == AIR || b > LAST {
        return false;
    }
    !matches!(b, TORCH | WATER | TALL)
}

/// 方塊的名字。不認得的編號（比這一版還新的存檔）當成空氣
fn name(b: u8) -> &'static str {
    match b {
        AIR => "空氣",
        DIRT => "泥土",
        TORCH => "火把",
        STONE => "石頭",
        GRASS => "草地",
        WATER => "水",
        TALL => "雜草",
        CROP0.. => "作物",
        _ => "空氣",
    }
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
