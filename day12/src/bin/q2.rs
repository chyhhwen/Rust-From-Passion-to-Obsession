//! Day 12 題 2：材質陣列
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};
use day12::block::{DIRT, GRASS, STONE};
use day12::terrain::hash;

/// 每一層 16 × 16 像素
const T: u32 = 16;
/// 四層：0 草地頂、1 草地側面、2 泥土、3 石頭
const LAYERS: u32 = 4;

/// 第 layer 層 (x, y) 這個像素的顏色。y 從上往下數
fn pixel(layer: u32, x: u32, y: u32) -> [u8; 4] {
    todo!("照層號決定草、土、石頭的顏色，再乘一點亮暗")
}

/// 四層疊成一張「材質陣列」：資料一層接一層排，檢視方式告訴 GPU 這是陣列
fn texture_array() -> Image {
    todo!("把四層排成一份資料，做成 Image，檢視方式設 D2Array、取樣設 Nearest")
}

/// 方塊 b 的第 d 面用第幾層（d：0 +x、1 -x、2 上、3 下、4 +z、5 -z）
fn layer_of(b: u8, d: usize) -> u32 {
    todo!("草頂 0、草側 1、草底和泥土 2、石頭 3")
}

fn main() {
    let img = texture_array();
    let s = img.texture_descriptor.size;
    println!(
        "圖片 {} × {}，{} 層，資料 {} bytes",
        s.width,
        s.height,
        s.depth_or_array_layers,
        img.data.as_ref().map_or(0, |d| d.len())
    );
    let view = img
        .texture_view_descriptor
        .as_ref()
        .and_then(|v| v.dimension);
    println!("檢視方式 {view:?}");
    let faces: Vec<u32> = (0..6).map(|d| layer_of(GRASS, d)).collect();
    println!("草地六面用的層：{faces:?}");
    let faces: Vec<u32> = (0..6).map(|d| layer_of(STONE, d)).collect();
    println!("石頭六面用的層：{faces:?}");
    // 第 1 層（草地側面）的上面 6 排印出來看：綠的印 G，棕的印 d
    println!("第 1 層的上面 6 排：");
    for y in 0..6 {
        let row: String = (0..T)
            .map(|x| {
                let p = pixel(1, x, y);
                if p[1] > p[0] { 'G' } else { 'd' }
            })
            .collect();
        println!("{row}");
    }
}
