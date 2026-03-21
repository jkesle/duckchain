use nih_plug::prelude::*;
use nih_plug_vizia::vizia::{prelude::*, vg::{Color as VgColor, Paint, Path}};
use nih_plug_vizia::widgets::*;
use nih_plug_vizia::{assets, create_vizia_editor, ViziaState, ViziaTheming };
use std::sync::Arc;

#[derive(Enum, PartialEq, Clone, Copy)]
pub enum CurveShape {
    #[name = "Classic Chain"]
    Classic,

    #[name = "Tight"]
    Tight,

    #[name = "Linear Pump"]
    Linear,

    #[name = "Gentle Swell"]
    Gentle
}

struct Duckchain {
    params: Arc<DuckchainParams>,
    editor_state: Arc<ViziaState>,
    current_gain: f32
}

#[derive(Params)]
struct DuckchainParams {
    #[id = "mix"]
    pub mix: FloatParam,

    #[id = "curve"]
    pub curve: EnumParam<CurveShape>,

    #[id = "shift"]
    pub shift: FloatParam
}

#[derive(Lens)]
struct Data {
    params: Arc<DuckchainParams>
}

impl Model for Data {}

impl Default for DuckchainParams {
    fn default() -> Self {
        Self {
            mix: FloatParam::new("Mix", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_unit(" %").with_value_to_string(formatters::v2s_f32_percentage(2)),
            curve: EnumParam::new("Curve", CurveShape::Classic),
            shift: FloatParam::new("Offset", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_value_to_string(formatters::v2s_f32_percentage(2))
        }
    }
}

impl Default for Duckchain {
    fn default() -> Self {
        Self {
            params: Arc::new(DuckchainParams::default()),
            editor_state: ViziaState::new(|| (600, 350)),
            current_gain: 1.0
        }
    }
}

struct CurveView;

impl CurveView {
    pub fn new(ctx: &mut Context) -> Handle<Self> {
        Self {}.build(ctx, |_| {})
    }
}

impl View for CurveView {
    fn draw(&self, ctx: &mut DrawContext, canvas: &mut Canvas) {
        let bounds: BoundingBox = ctx.bounds();
        let data: &Data = ctx.data::<Data>().unwrap();
        let mix: f32 = data.params.mix.value();
        let curve: CurveShape = data.params.curve.value();
        let shift: f32 = data.params.shift.value();

        let mut bg_path = Path::new();
        bg_path.rect(bounds.x, bounds.y, bounds.w, bounds.h);
        canvas.fill_path(&mut bg_path, &Paint::color(VgColor::rgb(20, 20, 20)));
        let mut path = Path::new();
        let mut first = true;

        for i in 0..bounds.w as u32 {
            let x_norm = i as f32/ bounds.w;
            let phase = (x_norm + shift) % 1.0;
            let envelope = match curve {
                CurveShape::Tight => phase.powi(4),
                CurveShape::Classic => phase.powi(2),
                CurveShape::Linear => phase,
                CurveShape::Gentle => (phase * std::f32::consts::PI / 2.0).sin()
            };
            
            let gain = 1.0 - mix + (mix * envelope);
            let x = bounds.x + i as f32;
            let y = bounds.y + bounds.h - (bounds.h * gain);
            if first {
                path.move_to(x, y);
                first = false;
            } else { path.line_to(x, y); }
        }

        let mut paint = Paint::color(VgColor::rgb(252, 64, 142));
        paint.set_line_width(4.0);
        canvas.stroke_path(&mut path, &paint);
    }
}

impl Plugin for Duckchain {
    const NAME: &str = "Duckchain";
    const VENDOR: &str = "Josh Kesler";
    const URL: &str = "https://www.joshkesler.com";
    const EMAIL: &str = "joshua.e.kesler@gmail.com";
    const VERSION: &str = "1.0.0";

    type BackgroundTask = ();
    type SysExMessage = ();

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    
    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        let editor_state = self.editor_state.clone();

        create_vizia_editor(
            editor_state,
            ViziaTheming::Custom,
            move |ctx, _gui_ctx| {
                assets::register_noto_sans_light(ctx);
                assets::register_noto_sans_bold(ctx);
                Data { params: params.clone() }.build(ctx);
                
                VStack::new(ctx, |ctx| {
                    Label::new(ctx, "DUCKCHAIN")
                        .font_family(vec![FamilyOwned::Name(String::from(assets::NOTO_SANS))])
                        .font_size(32.0)
                        .bottom(Pixels(20.0));

                    HStack::new(ctx, |ctx| {
                        VStack::new(ctx, |ctx| {
                            Label::new(ctx, "Mix").color(Color::black()).font_size(18.0);
                            ParamSlider::new(ctx, Data::params, |p| &p.mix).height(Pixels(40.0)).width(Pixels(150.0)).background_color(Color::rgb(20, 20, 20)); 
                        }).width(Pixels(200.0));

                        VStack::new(ctx, |ctx| {
                                Binding::new(ctx, Data::params, |ctx, _| {
                                    CurveView::new(ctx).height(Pixels(150.0)).width(Stretch(1.0));
                                });

                                Label::new(ctx, "Drag").color((Color::black())).top(Pixels(10.0));
                                ParamSlider::new(ctx, Data::params, |p| &p.shift).height(Pixels(20.0));

                                Label::new(ctx, "Preset Curve").color(Color::black()).top(Pixels(10.0));
                                ParamSlider::new(ctx, Data::params, |p| &p.curve).height(Pixels(30.0));
                            }).width(Stretch(1.0));
                        });
                    }).child_space(Pixels(20.0));
                }
            )
        }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let transport = context.transport();
        if !transport.playing { return ProcessStatus::Normal; }
        
        let sample_rate = transport.sample_rate as f64;
        let tempo = transport.tempo.unwrap_or(120.0);
        let beat_increment_per_sample = (tempo / 60.0) / sample_rate;
        let mut current_beat = transport.pos_beats().unwrap_or(0.0);

        for mut channel_samples in buffer.iter_samples() {
            let mix = self.params.mix.smoothed.next() as f64;
            let shift = self.params.shift.smoothed.next() as f64;
            let curve = self.params.curve.value();
            let phase = (current_beat + shift) % 1.0;
            let envelope = match curve {
                CurveShape::Tight => phase.powi(4),
                CurveShape::Classic => phase.powi(2),
                CurveShape::Linear => phase,
                CurveShape::Gentle => (phase * std::f64::consts::PI / 2.0).sin()
            };

            let target_gain = (1.0 - mix + (mix * envelope)) as f32;
            self.current_gain += 0.005 * (target_gain - self.current_gain);
            for sample in channel_samples.iter_mut() {
                *sample *= self.current_gain as f32;
            }

            current_beat += beat_increment_per_sample;
        }

        ProcessStatus::Normal
    }
}

impl Vst3Plugin for Duckchain {
    const VST3_CLASS_ID: [u8; 16] = *b"DuckchainPlug001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Dynamics];
}

impl ClapPlugin for Duckchain {
    const CLAP_ID: &'static str = "com.joshkesler.duckchain";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("A flawless volume envelope ducker");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;

    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Utility
    ];
}

nih_export_clap!(Duckchain);
nih_export_vst3!(Duckchain);

clap_wrapper::export_auv2!();