//! CRT風スキャンラインのポストプロセス（ADR-0006/0007 の将来拡張、README の予定項目）。
//!
//! カメラに `ScanlineSettings` を付けると、描画後の画面に暗線と周辺減光を重ねる。
//! `[F3]` で入切する（`scanline_toggle_system`）。

use bevy::{
    asset::load_internal_asset,
    core_pipeline::{
        core_2d::graph::{Core2d, Node2d},
        fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    },
    ecs::query::QueryItem,
    prelude::*,
    render::{
        extract_component::{ComponentUniforms, ExtractComponentPlugin, UniformComponentPlugin},
        render_graph::{
            NodeRunError, RenderGraphApp, RenderGraphContext, RenderLabel, ViewNode, ViewNodeRunner,
        },
        render_resource::{
            binding_types::{sampler, texture_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice},
        view::ViewTarget,
        RenderApp,
    },
};

const SCANLINE_SHADER: Handle<Shader> =
    Handle::weak_from_u128(0x6c79_7068_6661_6c6c_5363_616e_6c69_6e65);

/// 既定の暗線の濃さ。
pub const DEFAULT_INTENSITY: f32 = 0.22;
/// 既定の暗線の周期（物理ピクセル）。
pub const DEFAULT_PERIOD: f32 = 3.0;
/// 既定の周辺減光。
pub const DEFAULT_VIGNETTE: f32 = 0.35;

// ShaderType の派生は構造体の外に補助関数 `check` を生成し、未使用の警告が出る。
// 構造体に付けた allow は届かないので、モジュールに閉じ込めて抑える。
mod settings {
    #![allow(dead_code)]

    use bevy::{
        prelude::*,
        render::{extract_component::ExtractComponent, render_resource::ShaderType},
    };

    /// カメラに付けるスキャンラインの設定。`intensity` が 0 なら何もしない。
    #[derive(Component, Clone, Copy, Debug, ExtractComponent, ShaderType)]
    pub struct ScanlineSettings {
        pub intensity: f32,
        pub period: f32,
        pub vignette: f32,
        pub _padding: f32,
    }
}
pub use settings::ScanlineSettings;

impl Default for ScanlineSettings {
    fn default() -> Self {
        Self {
            intensity: DEFAULT_INTENSITY,
            period: DEFAULT_PERIOD,
            vignette: DEFAULT_VIGNETTE,
            _padding: 0.0,
        }
    }
}

impl ScanlineSettings {
    pub fn is_enabled(&self) -> bool {
        self.intensity > 0.0
    }

    /// 入切を反転する。切るときは濃さを 0 に、入れるときは既定値に戻す。
    pub fn toggle(&mut self) {
        if self.is_enabled() {
            self.intensity = 0.0;
        } else {
            self.intensity = DEFAULT_INTENSITY;
        }
    }
}

pub struct ScanlinePlugin;

impl Plugin for ScanlinePlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, SCANLINE_SHADER, "scanline.wgsl", Shader::from_wgsl);

        app.add_plugins((
            ExtractComponentPlugin::<ScanlineSettings>::default(),
            UniformComponentPlugin::<ScanlineSettings>::default(),
        ));

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_render_graph_node::<ViewNodeRunner<ScanlineNode>>(Core2d, ScanlineLabel)
            .add_render_graph_edges(
                Core2d,
                (
                    Node2d::Tonemapping,
                    ScanlineLabel,
                    Node2d::EndMainPassPostProcessing,
                ),
            );
    }

    fn finish(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app.init_resource::<ScanlinePipeline>();
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
struct ScanlineLabel;

#[derive(Default)]
struct ScanlineNode;

impl ViewNode for ScanlineNode {
    type ViewQuery = (&'static ViewTarget, &'static ScanlineSettings);

    fn run(
        &self,
        _graph: &mut RenderGraphContext,
        render_context: &mut RenderContext,
        (view_target, _settings): QueryItem<Self::ViewQuery>,
        world: &World,
    ) -> Result<(), NodeRunError> {
        let pipeline = world.resource::<ScanlinePipeline>();
        let pipeline_cache = world.resource::<PipelineCache>();
        let Some(render_pipeline) = pipeline_cache.get_render_pipeline(pipeline.pipeline_id) else {
            return Ok(());
        };
        let settings_uniforms = world.resource::<ComponentUniforms<ScanlineSettings>>();
        let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
            return Ok(());
        };

        let post_process = view_target.post_process_write();
        let bind_group = render_context.render_device().create_bind_group(
            "scanline_bind_group",
            &pipeline.layout,
            &BindGroupEntries::sequential((
                post_process.source,
                &pipeline.sampler,
                settings_binding.clone(),
            )),
        );

        let mut render_pass = render_context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("scanline_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post_process.destination,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        render_pass.set_render_pipeline(render_pipeline);
        render_pass.set_bind_group(0, &bind_group, &[]);
        render_pass.draw(0..3, 0..1);
        Ok(())
    }
}

#[derive(Resource)]
struct ScanlinePipeline {
    layout: BindGroupLayout,
    sampler: Sampler,
    pipeline_id: CachedRenderPipelineId,
}

impl FromWorld for ScanlinePipeline {
    fn from_world(world: &mut World) -> Self {
        let render_device = world.resource::<RenderDevice>();
        let layout = render_device.create_bind_group_layout(
            "scanline_bind_group_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    uniform_buffer::<ScanlineSettings>(false),
                ),
            ),
        );
        let sampler = render_device.create_sampler(&SamplerDescriptor::default());
        let pipeline_id =
            world
                .resource_mut::<PipelineCache>()
                .queue_render_pipeline(RenderPipelineDescriptor {
                    label: Some("scanline_pipeline".into()),
                    layout: vec![layout.clone()],
                    vertex: fullscreen_shader_vertex_state(),
                    fragment: Some(FragmentState {
                        shader: SCANLINE_SHADER,
                        shader_defs: vec![],
                        entry_point: "fragment".into(),
                        targets: vec![Some(ColorTargetState {
                            format: TextureFormat::bevy_default(),
                            blend: None,
                            write_mask: ColorWrites::ALL,
                        })],
                    }),
                    primitive: PrimitiveState::default(),
                    depth_stencil: None,
                    multisample: MultisampleState::default(),
                    push_constant_ranges: vec![],
                    zero_initialize_workgroup_memory: false,
                });
        Self {
            layout,
            sampler,
            pipeline_id,
        }
    }
}

/// `[F3]` でスキャンラインを入切する。
pub fn scanline_toggle_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut cameras: Query<&mut ScanlineSettings>,
) {
    if keyboard.just_pressed(KeyCode::F3) {
        for mut settings in &mut cameras {
            settings.toggle();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toggle_switches_on_and_off() {
        let mut s = ScanlineSettings::default();
        assert!(s.is_enabled());
        s.toggle();
        assert!(!s.is_enabled());
        s.toggle();
        assert!(s.is_enabled());
        assert_eq!(s.intensity, DEFAULT_INTENSITY);
    }
}
