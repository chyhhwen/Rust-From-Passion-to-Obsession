// 有天色和霧的方塊（第 28 天）：lit.wesl 再乘上天空的亮度，遠的混進霧的顏色。
// 天空的參數放在材質的 uniform 裡（第 28 天題 3 的「改之前」）：每幀改它，材質就算改過。

struct Sky {
    light: vec4<f32>, // x 天空的亮度 0..1
    fog: vec4<f32>,   // rgb 霧（天空）的顏色，w 霧從幾格開始
    eye: vec4<f32>,   // xyz 眼睛在哪，w 1 / 霧的厚度（幾格之後全白）
};

struct In {
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv_b: vec2<f32>,
    @location(5) color: vec4<f32>,
};

@group(3) @binding(0) var tex: texture_2d_array<f32>;
@group(3) @binding(1) var samp: sampler;
@group(3) @binding(2) var<uniform> sky: Sky;

@fragment
fn fragment(in: In) -> @location(0) vec4<f32> {
    let layer = i32(in.uv_b.x + 0.5);
    let c = textureSample(tex, samp, in.uv, layer);
    let shade = 0.75 + 0.25 * normalize(in.world_normal).y;
    let lit = c.rgb * in.color.rgb * shade * sky.light.x;
    let d = distance(in.world_position.xyz, sky.eye.xyz);
    let f = clamp((d - sky.fog.w) * sky.eye.w, 0.0, 1.0);
    return vec4<f32>(mix(lit, sky.fog.rgb, f), 1.0);
}
