// 題 1 的著色器：頂點顏色 × 材質的色調 × 一點點打光。
// 只寫片段著色器（每個像素的顏色），頂點著色器用 Bevy 本來的。

// Bevy 的頂點著色器交出來的東西。只拿要用的幾個，編號要跟 Bevy 的一樣
struct In {
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(5) color: vec4<f32>,
};

// 材質放在第 3 組。binding 的編號就是 Rust 那邊 #[uniform(0)] 的 0
@group(3) @binding(0) var<uniform> tint: vec4<f32>;

@fragment
fn fragment(in: In) -> @location(0) vec4<f32> {
    // 太陽從斜上方照下來：面向太陽的面亮，背對的面剩 45%
    let sun = normalize(vec3<f32>(0.4, 1.0, 0.25));
    let lit = 0.45 + 0.55 * max(dot(normalize(in.world_normal), sun), 0.0);
    return vec4<f32>(in.color.rgb * tint.rgb * lit, 1.0);
}
