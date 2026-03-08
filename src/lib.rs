use nih_plug::prelude::*;
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::widgets::*;
use nih_plug_vizia::{assets, create_vizia_editor, ViziaState, ViziaTheming };
use std::sync::Arc;

struct Duckchain {
    params: Arc<DuckchainParams>,
    editor_state: Arc<ViziaState>
}

#[derive(Params)]
struct DuckchainParams {
    #[id = "depth"]
    pub depth: FloatParam,

    #[id = "curve"]
    pub curve: FloatParam
}

#[derive(Lens)]
struct Data {
    params: Arc<DuckchainParams>
}
impl Model for Data {}

impl Default for DuckchainParams {
    fn default() -> Self {
        Self {
            depth: FloatParam::new("Depth", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_unit(" %").with_value_to_string(formatters::v2s_f32_percentage(2)),
            curve: FloatParam::new("Curve Shape", 2.5, FloatRange::Skewed { min: 0.1, max: 10.0, factor: FloatRange::skew_factor(-1.0)})
        }
    }
}

impl Default for Duckchain {
    fn default() -> Self {
        Self {
            params: Arc::new(DuckchainParams::default()),
            editor_state: ViziaState::new(|| (400, 300))
        }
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
                assets::register_noto_sans_thin(ctx);

                Data {
                    params: params.clone()
                }.build(ctx);

                VStack::new(ctx, |ctx| {
                    Label::new(ctx, "DUCKCHAIN")
                        .font_family(vec![FamilyOwned::Name(String::from(assets::NOTO_SANS))])
                        .font_size(36.0)
                        .height(Pixels(50.0))
                        .child_top(Stretch(1.0))
                        .child_bottom(Pixels(0.0))
                        .child_left(Stretch(1.0))
                        .child_right(Stretch(1.0));

                    Label::new(ctx, "Ducking Depth").top(Pixels(20.0));
                    ParamSlider::new(ctx, Data::params, |params| &params.depth);

                    Label::new(ctx, "Curve Tension").top(Pixels(15.0));
                    ParamSlider::new(ctx, Data::params, |params| &params.curve);
                }).row_between(Pixels(0.0)).child_left(Stretch(1.0)).child_right(Stretch(1.0)).child_top(Pixels(20.0));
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
            let phase = current_beat % 1.0;
            let depth = self.params.depth.smoothed.next() as f64;
            let curve = self.params.curve.smoothed.next() as f64;
            let envelope = phase.powf(curve);
            let gain = 1.0 -depth + (depth * envelope);
            
            for sample in channel_samples.iter_mut() {
                *sample *= gain as f32;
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
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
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