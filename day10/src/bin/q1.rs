//! Day 10 題 1：作物格：一個 u8 裝下作物和階段
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

/// 作物格從 128 開始：128 + 作物編號 × 4 + 階段（跟 voxel-Bevy 一樣）
const CROP0: u8 = 128;

/// 第 c 種作物、第 st 階段（0 發芽、1 小苗、2 長大、3 成熟）的方塊編號
const fn crop_id(c: u8, st: u8) -> u8 {
    CROP0 + c * 4 + st
}

/// 方塊編號 → 第幾種作物。先減掉 128，再右移兩位（等於除以 4）
fn crop_of(b: u8) -> u8 {
    todo!("題 1：減掉 CROP0 再右移兩位")
}

/// 方塊編號 → 第幾階段。低兩位（& 3 等於除以 4 的餘數）
fn stage_of(b: u8) -> u8 {
    todo!("題 1：減掉 CROP0 再取低兩位（& 3）")
}

fn main() {
    for (c, st) in [(0, 0), (0, 3), (1, 0), (5, 2), (31, 3)] {
        let b = crop_id(c, st);
        println!(
            "作物 {c:>2} 第 {st} 階段 → 方塊 {b:>3} → 作物 {:>2} 第 {} 階段",
            crop_of(b),
            stage_of(b)
        );
    }
    // 32 種作物 × 4 個階段，全部換過去再換回來都要一樣
    let ok = (0..32).all(|c| {
        (0..4).all(|st| {
            let b = crop_id(c, st);
            crop_of(b) == c && stage_of(b) == st
        })
    });
    println!("32 種 × 4 階段全部換得回來：{ok}");
    println!("最後一個作物格是 {}，u8 最大是 {}", crop_id(31, 3), u8::MAX);
}
