// 有光的方塊（第 13 天題 3）：材質陣列的顏色 × 頂點帶來的光。

struct In {
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv_b: vec2<f32>,
    // 頂點顏色：這裡放的是光（0 黑、1 正常、超過 1 會發光）
    @location(5) color: vec4<f32>,
};

@group(3) @binding(0) var tex: texture_2d_array<f32>;
@group(3) @binding(1) var samp: sampler;

@fragment
fn fragment(in: In) -> @location(0) vec4<f32> {
    let layer = i32(in.uv_b.x + 0.5);
    let c = textureSample(tex, samp, in.uv, layer);
    // 面向上的亮一點，讓地形看得出起伏
    let shade = 0.75 + 0.25 * normalize(in.world_normal).y;
    return vec4<f32>(c.rgb * in.color.rgb * shade, 1.0);
}
