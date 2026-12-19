//! 方塊編號：存檔和連線存的是這些數字，所以只能往後加，不能改既有的（第 10 天）。

pub const AIR: u8 = 0;
pub const DIRT: u8 = 2;
pub const TORCH: u8 = 6;
pub const STONE: u8 = 7;
pub const GRASS: u8 = 11;
pub const WATER: u8 = 16;
pub const TALL: u8 = 17;
/// 最後一個方塊編號：之後到作物之前的編號都當空氣
pub const LAST: u8 = 17;
/// 作物格：128 + 作物 × 4 + 階段
pub const CROP0: u8 = 128;

/// 擋不擋得住身體。空氣、作物、火把、水、雜草、不認得的編號都不擋
pub fn solid(b: u8) -> bool {
    if b == AIR || b > LAST {
        return false;
    }
    !matches!(b, TORCH | WATER | TALL)
}

/// 方塊的名字。不認得的編號當成空氣
pub fn name(b: u8) -> &'static str {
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
