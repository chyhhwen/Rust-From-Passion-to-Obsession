//! 材質陣列（第 12 天題 2、題 3）：四層 16 × 16 的圖、哪個方塊哪一面用哪一層、用它的材質。
//!
//! 用法：app.add_plugins(MaterialPlugin::<ArrayMaterial>::default())，
//! 再 materials.add(ArrayMaterial { tex: images.add(texture_array()) })。

use crate::block::{DIRT, GRASS, STONE};
use crate::terrain::hash;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor,
    TextureViewDimension,
};
use bevy::shader::ShaderRef;

/// 用材質陣列的材質：0 號放圖、1 號放取樣方式
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct ArrayMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    pub tex: Handle<Image>,
}

impl Material for ArrayMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/array.wesl".into()
    }
}

/// 每一層 16 × 16 像素
pub const T: u32 = 16;
/// 四層：0 草地頂、1 草地側面、2 泥土、3 石頭
pub const LAYERS: u32 = 4;

/// 第 layer 層 (x, y) 這個像素的顏色。y 從上往下數
pub fn pixel(layer: u32, x: u32, y: u32) -> [u8; 4] {
    let grass = [90, 160, 70];
    let dirt = [130, 95, 60];
    let stone = [125, 125, 130];
    let base = match layer {
        0 => grass,
        // 側面：上面 2 到 4 排是草（每一行不一樣長，看起來像草垂下來），下面是土
        1 if y < 2 + (hash(x as i32, 0, 9) * 3.0) as u32 => grass,
        1 | 2 => dirt,
        _ => stone,
    };
    // 每個像素亮暗差一點：0.85 到 1.15 倍
    let k = 0.85 + 0.3 * hash(x as i32, y as i32 + 100 * layer as i32, 7);
    let c = |v: u8| (v as f32 * k).min(255.0) as u8;
    [c(base[0]), c(base[1]), c(base[2]), 255]
}

/// 四層疊成一張「材質陣列」：資料一層接一層排，檢視方式告訴 GPU 這是陣列
pub fn texture_array() -> Image {
    let mut data = Vec::with_capacity((T * T * LAYERS * 4) as usize);
    for layer in 0..LAYERS {
        for y in 0..T {
            for x in 0..T {
                data.extend(pixel(layer, x, y));
            }
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: T,
            height: T,
            depth_or_array_layers: LAYERS,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    // 沒有這行，GPU 會把它當成一張普通的圖（只看得到第 0 層）
    img.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    // 方塊要像素風：放大時取最近的像素，不要模糊
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}

/// 方塊 b 的第 d 面用第幾層（d：0 +x、1 -x、2 上、3 下、4 +z、5 -z）
pub fn layer_of(b: u8, d: usize) -> u32 {
    match (b, d) {
        (GRASS, 2) => 0,
        (GRASS, 3) => 2,
        (GRASS, _) => 1,
        (DIRT, _) => 2,
        (STONE, _) => 3,
        _ => 3,
    }
}
