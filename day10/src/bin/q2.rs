//! Day 10 題 2：斜坡：一個 u8 裝下三件事
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

/// 斜坡從 40 開始，到 76 之前（跟 voxel-Bevy 一樣）
const SLOPE0: u8 = 40;
const SLOPE_END: u8 = 76;

/// 斜坡：SLOPE0 + (fam × 3 + kind) × 4 + dir
/// fam 0 陡（45°）、1 緩坡下半、2 緩坡上半；kind 0 直的、1 外角、2 內角；dir 往哪邊升高：0 +x、1 +z、2 −x、3 −z
const fn slope_id(fam: u8, kind: u8, dir: u8) -> u8 {
    SLOPE0 + (fam * 3 + kind) * 4 + dir
}

// 編譯時就檢查：最後一種斜坡還在範圍裡。改錯了 cargo build 就過不了
const _: () = assert!(slope_id(2, 2, 3) == SLOPE_END - 1);

fn is_slope(b: u8) -> bool {
    (SLOPE0..SLOPE_END).contains(&b)
}

fn slope_fam(b: u8) -> u8 {
    todo!("題 2：減掉 SLOPE0、右移兩位、再除以 3")
}

fn slope_kind(b: u8) -> u8 {
    todo!("題 2：減掉 SLOPE0、右移兩位、再取除以 3 的餘數")
}

fn slope_dir(b: u8) -> u8 {
    todo!("題 2：減掉 SLOPE0 再取低兩位")
}

/// 斜坡是 const fn，所以可以拿來定義常數
const ROOF_UP_X: u8 = slope_id(0, 0, 0);
const ROOF_CORNER: u8 = slope_id(0, 1, 3);

fn main() {
    const FAM: [&str; 3] = ["陡", "緩坡下半", "緩坡上半"];
    const KIND: [&str; 3] = ["直的", "外角", "內角"];
    const DIR: [&str; 4] = ["+x", "+z", "−x", "−z"];
    for b in [ROOF_UP_X, ROOF_CORNER, slope_id(1, 0, 2), SLOPE_END - 1] {
        println!(
            "方塊 {b}：{}、{}、往 {} 升高",
            FAM[slope_fam(b) as usize],
            KIND[slope_kind(b) as usize],
            DIR[slope_dir(b) as usize]
        );
    }
    println!(
        "39 是斜坡嗎？{}　40 呢？{}　76 呢？{}",
        is_slope(39),
        is_slope(40),
        is_slope(76)
    );
    println!("一共 {} 種斜坡", SLOPE_END - SLOPE0);
}
