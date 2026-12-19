// 材質陣列的著色器（第 12 天題 3）：從材質陣列取顏色，再打一點光。

struct In {
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    // 面上的位置 0..1（UV_0）
    @location(2) uv: vec2<f32>,
    // 第二組 UV（UV_1）借來放層號：x 是第幾層
    @location(3) uv_b: vec2<f32>,
};

// Rust 那邊：#[texture(0, dimension = "2d_array")] 和 #[sampler(1)]
@group(3) @binding(0) var tex: texture_2d_array<f32>;
@group(3) @binding(1) var samp: sampler;

@fragment
fn fragment(in: In) -> @location(0) vec4<f32> {
    // 層號是整數，傳過來變成浮點數，加 0.5 再取整才不會 2.9999 變成 2
    let layer = i32(in.uv_b.x + 0.5);
    let c = textureSample(tex, samp, in.uv, layer);
    let sun = normalize(vec3<f32>(0.4, 1.0, 0.25));
    let lit = 0.45 + 0.55 * max(dot(normalize(in.world_normal), sun), 0.0);
    return vec4<f32>(c.rgb * lit, 1.0);
}
