// CRT風スキャンラインのポストプロセス。
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct ScanlineSettings {
    // 0.0 で無効。暗線の濃さ（0.0〜1.0）。
    intensity: f32,
    // 暗線の周期（物理ピクセル）。
    period: f32,
    // 周辺減光の強さ。
    vignette: f32,
    _padding: f32,
}
@group(0) @binding(2) var<uniform> settings: ScanlineSettings;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(screen_texture, texture_sampler, in.uv);
    if settings.intensity <= 0.0 {
        return color;
    }
    let dims = vec2<f32>(textureDimensions(screen_texture));
    let y = in.uv.y * dims.y;
    // 周期の前半を明、後半を暗にする滑らかな波。
    let wave = 0.5 + 0.5 * cos(6.2831853 * y / settings.period);
    let line = 1.0 - settings.intensity * (1.0 - wave);
    // 画面端をわずかに暗くする。
    let c = in.uv - vec2<f32>(0.5);
    let vig = 1.0 - settings.vignette * dot(c, c) * 2.0;
    return vec4<f32>(color.rgb * line * vig, color.a);
}
