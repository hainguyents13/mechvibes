use crate::i18n::catalog::ErrorStrings;
use crate::i18n::fill;
use crate::state::paths;
use crate::state::soundpack::SoundPack;
use crate::state::soundpack::{ SoundpackCache, SoundpackMetadata };
use std::sync::Arc;

use super::audio_context::AudioContext;
use super::engine::{ AudioCommand, EngineState };

/// Why a sound pack could not be loaded.
///
/// The wording is split from the cause on purpose. `Display` is the stable
/// English description the log, the trace and the on-disk soundpack cache get,
/// and it never follows the UI language: a cached `last_error` must read the
/// same after the user changes language. [`SoundpackLoadError::ui_message`] is
/// the sentence the screen shows, composed from the catalog the caller hands
/// in; this layer runs on the engine thread and cannot know which language is
/// in effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoundpackLoadError {
    /// The caller asked for a pack by an empty id, which names no folder.
    EmptyId,
    /// `config.json` inside the pack could not be read.
    ConfigUnreadable(String),
    /// The keyboard loader's `config.json` is not valid JSON.
    ConfigInvalidV2(String),
    /// The mouse loader's `config.json` is not valid JSON. Kept apart from the
    /// keyboard one so the English description stays exactly what it was.
    ConfigInvalid(String),
    /// A keyboard slot holds a pack whose config says it is a mouse pack.
    NotAKeyboardPack,
    /// A mouse slot holds a pack whose config says it is a keyboard pack.
    NotAMousePack,
    /// The config names neither a pack-wide `audio_file` nor per-key files.
    AudioFieldMissing,
    /// The file the config names is not on disk. The `String` is its path.
    AudioFileMissing(String),
    /// The file is there but the decoder failed. The `String` is its cause.
    AudioUnreadable(String),
    /// A "multi" pack names no file at all.
    NoNamedAudioFile,
    /// A "multi" pack's files are all unreadable, so nothing could be combined.
    NoAudioLoadable,
}

impl SoundpackLoadError {
    /// The sentence for this failure in the language `errors` carries.
    ///
    /// The caller resolves the language and passes the `errors` zone; nothing
    /// here reads the config.
    pub fn ui_message(&self, errors: &ErrorStrings) -> String {
        match self {
            SoundpackLoadError::EmptyId => errors.soundpack_id_empty.to_string(),
            SoundpackLoadError::ConfigUnreadable(cause) =>
                fill(errors.soundpack_config_unreadable, &[cause]),
            SoundpackLoadError::ConfigInvalidV2(cause) =>
                fill(errors.soundpack_config_invalid_v2, &[cause]),
            SoundpackLoadError::ConfigInvalid(cause) =>
                fill(errors.soundpack_config_invalid, &[cause]),
            SoundpackLoadError::NotAKeyboardPack => errors.soundpack_is_mouse.to_string(),
            SoundpackLoadError::NotAMousePack => errors.soundpack_is_keyboard.to_string(),
            SoundpackLoadError::AudioFieldMissing => errors.soundpack_audio_field_missing.to_string(),
            SoundpackLoadError::AudioFileMissing(path) =>
                fill(errors.soundpack_audio_file_missing, &[path]),
            SoundpackLoadError::AudioUnreadable(cause) =>
                fill(errors.soundpack_audio_unreadable, &[cause]),
            SoundpackLoadError::NoNamedAudioFile => errors.soundpack_no_named_audio_file.to_string(),
            SoundpackLoadError::NoAudioLoadable => errors.soundpack_no_audio_loadable.to_string(),
        }
    }
}

impl std::fmt::Display for SoundpackLoadError {
    /// Always English: the catalog for it is named here, never read from config,
    /// so the log and the cached `last_error` read the same in every language.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.ui_message(&crate::i18n::Language::En.strings().errors))
    }
}

/// Determine soundpack type based on the soundpack path
fn determine_soundpack_type(soundpack_id: &str) -> crate::state::soundpack::SoundpackType {
    if soundpack_id.starts_with("keyboard/") || soundpack_id.starts_with("keyboard\\") {
        crate::state::soundpack::SoundpackType::Keyboard
    } else if soundpack_id.starts_with("mouse/") || soundpack_id.starts_with("mouse\\") {
        crate::state::soundpack::SoundpackType::Mouse
    } else {
        // Default to keyboard for backwards compatibility
        crate::state::soundpack::SoundpackType::Keyboard
    }
}

/// Requests both keyboard and mouse soundpacks be (re)loaded from config.
/// Loading happens asynchronously on the engine thread - callers that need
/// to know the outcome should watch `UiEvent::PackLoaded` (see `ui.rs`)
/// rather than this function's return value, which only reflects whether
/// the request was sent.
pub fn load_soundpack(context: &AudioContext) -> Result<(), String> {
    let config = crate::state::config_writer::current();
    load_keyboard_soundpack(context, &config.keyboard_soundpack)?;
    load_mouse_soundpack(context, &config.mouse_soundpack)?;
    Ok(())
}

pub fn load_keyboard_soundpack(context: &AudioContext, soundpack_id: &str) -> Result<(), String> {
    load_keyboard_soundpack_with_cache_control(context, soundpack_id, true)
}

/// Sends a `LoadKeyboardPack` command to the engine thread. Errors from the
/// actual load (missing file, parse failure, etc.) surface later via
/// `UiEvent::PackLoaded`, not this function's return value.
pub fn load_keyboard_soundpack_with_cache_control(
    context: &AudioContext,
    soundpack_id: &str,
    update_cache_on_error: bool
) -> Result<(), String> {
    // An empty id means the config has no pack for this slot - a hand-edited
    // or freshly created config, not an error. Nothing to load, and nothing is
    // loaded yet either, so leave the engine alone and let the user pick.
    if soundpack_id.is_empty() {
        crate::always_print!("🎹 No keyboard soundpack selected");
        return Ok(());
    }

    crate::always_print!("🎹 Requesting keyboard soundpack load: {}", soundpack_id);
    context.send(AudioCommand::LoadKeyboardPack {
        soundpack_id: soundpack_id.to_string(),
        update_cache_on_error,
    });
    Ok(())
}

pub fn load_mouse_soundpack(context: &AudioContext, soundpack_id: &str) -> Result<(), String> {
    load_mouse_soundpack_with_cache_control(context, soundpack_id, true)
}

/// Sends a `LoadMousePack` command to the engine thread. See
/// `load_keyboard_soundpack_with_cache_control` for the async-result note.
pub fn load_mouse_soundpack_with_cache_control(
    context: &AudioContext,
    soundpack_id: &str,
    update_cache_on_error: bool
) -> Result<(), String> {
    // See the keyboard loader: an empty slot is tolerated, not unloaded.
    if soundpack_id.is_empty() {
        crate::always_print!("🖱️ No mouse soundpack selected");
        return Ok(());
    }

    crate::always_print!("🖱️ Requesting mouse soundpack load: {}", soundpack_id);
    context.send(AudioCommand::LoadMousePack {
        soundpack_id: soundpack_id.to_string(),
        update_cache_on_error,
    });
    Ok(())
}

/// (samples, channels, sample_rate) for a decoded/resampled audio buffer.
type DecodedAudio = (Vec<f32>, u16, u32);

/// Loads and decodes a soundpack's audio file, then resamples it to
/// `device_rate` if given. Returns `(original, resampled)`; `original` keeps
/// the file's native rate so a later device switch can re-resample without
/// re-reading from disk.
///
/// `device_rate` is passed in by the caller (from `AudioContext`'s cached
/// rate) rather than probed here - probing the device on every soundpack
/// load can briefly interrupt other audio on Linux/ALSA (see the
/// enumeration-avoidance note in `ui.rs`). `None` (rate unknown, or probe
/// failed at startup) means skip resampling and keep the file's native rate,
/// same as pre-resample baseline behavior - guessing a rate would risk
/// resampling twice (once here, once again by rodio realtime).
///
/// A "multi" pack's timings are moved to where each key's file lands in the
/// combined buffer, which is why `soundpack` is taken mutably.
fn load_audio_file(
    soundpack_path: &str,
    soundpack: &mut SoundPack,
    device_rate: Option<u32>
) -> Result<(DecodedAudio, DecodedAudio), SoundpackLoadError> {
    let (samples, channels, file_rate) = if soundpack.definition_method == "multi" {
        decode_multi_pack(soundpack_path, soundpack, device_rate)?
    } else {
        let sound_file_path = soundpack.audio_file
            .as_ref()
            .map(|src| pack_file_path(soundpack_path, src))
            .ok_or(SoundpackLoadError::AudioFieldMissing)?;

        if !std::path::Path::new(&sound_file_path).exists() {
            return Err(SoundpackLoadError::AudioFileMissing(sound_file_path));
        }

        // Use Symphonia for audio loading instead of Rodio
        load_audio_with_symphonia(&sound_file_path)
            .map_err(SoundpackLoadError::AudioUnreadable)?
    };

    match device_rate {
        Some(device_rate) if device_rate != file_rate => {
            let start = std::time::Instant::now();
            let resampled = super::resampler::resample_interleaved(
                &samples,
                channels,
                file_rate,
                device_rate
            );
            crate::always_print!(
                "🔁 Resampled soundpack audio {}Hz -> {}Hz in {:.1}ms",
                file_rate,
                device_rate,
                start.elapsed().as_secs_f64() * 1000.0
            );
            let original = (samples, channels, file_rate);
            Ok((original, (resampled, channels, device_rate)))
        }
        _ => {
            // Either the device rate matches the file rate, or it's unknown
            // (probe failed) - either way, skip resampling and reuse the
            // same buffer for original/resampled (no need to clone: both
            // tuples describe identical audio at the file's native rate).
            let decoded = (samples, channels, file_rate);
            Ok((decoded.clone(), decoded))
        }
    }
}

/// A file named in a pack's config, as a path inside the pack's folder.
fn pack_file_path(soundpack_path: &str, file: &str) -> String {
    format!("{}/{}", soundpack_path, file.trim_start_matches("./"))
}

/// The file a key of a "multi" pack plays from: its own, or the pack's
/// `audio_file` when it names none. An empty name counts as none.
fn multi_key_file<'a>(key_file: Option<&'a String>, pack_file: Option<&'a String>) -> Option<&'a String> {
    let named = |file: &&String| !file.trim().is_empty();
    key_file.filter(named).or(pack_file.filter(named))
}

/// Where one file of a "multi" pack sits in the combined buffer, in ms.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Placement {
    offset: f32,
    duration: f32,
}

/// Decode a "multi" pack, where each key names its own file, into one buffer.
///
/// The pack on disk is left as it is, so it stays a multi pack that the editor
/// can open again. Every file is decoded and appended, and each key's timing
/// is moved to where its file sits. A file that cannot be read is logged and
/// its keys stay silent; the rest of the pack still plays.
fn decode_multi_pack(
    soundpack_path: &str,
    soundpack: &mut SoundPack,
    device_rate: Option<u32>
) -> Result<DecodedAudio, SoundpackLoadError> {
    let mut files: Vec<String> = soundpack.definitions
        .values()
        .filter_map(|key_def| {
            multi_key_file(key_def.audio_file.as_ref(), soundpack.audio_file.as_ref()).cloned()
        })
        .collect();
    files.sort();
    files.dedup();
    if files.is_empty() {
        return Err(SoundpackLoadError::NoNamedAudioFile);
    }

    let mut decoded = Vec::new();
    for file in files {
        match load_audio_with_symphonia(&pack_file_path(soundpack_path, &file)) {
            Ok(audio) => decoded.push((file, audio)),
            Err(e) => crate::always_eprint!("⚠️  {}: could not load {}: {}", soundpack.name, file, e),
        }
    }

    let (combined, placements) = combine_decoded(decoded, device_rate).ok_or(
        SoundpackLoadError::NoAudioLoadable
    )?;
    place_multi_timings(soundpack, &placements);
    Ok(combined)
}

/// Append decoded files into one buffer and return where each one sits.
///
/// The buffer takes the most channels any file has and the device's rate
/// (the highest file rate when that is unknown), so no file is downmixed or
/// downsampled to match another, and the resample to the device that follows
/// has nothing left to do.
fn combine_decoded(
    files: Vec<(String, DecodedAudio)>,
    device_rate: Option<u32>
) -> Option<(DecodedAudio, std::collections::HashMap<String, Placement>)> {
    let channels = files
        .iter()
        .map(|(_, (_, channels, _))| *channels)
        .max()?
        .max(1);
    let rate = device_rate.unwrap_or_else(|| {
        files
            .iter()
            .map(|(_, (_, _, rate))| *rate)
            .max()
            .unwrap_or(44100)
    });
    let to_ms = |frames: usize| ((frames as f64) * 1000.0 / (rate as f64)) as f32;

    let mut combined = Vec::new();
    let mut placements = std::collections::HashMap::new();
    for (file, (samples, from_channels, from_rate)) in files {
        let start = combined.len() / (channels as usize);
        combined.extend(
            crate::utils::config_converter::convert_audio_format(
                &samples,
                from_channels,
                from_rate,
                channels,
                rate
            )
        );
        let end = combined.len() / (channels as usize);
        placements.insert(file, Placement { offset: to_ms(start), duration: to_ms(end - start) });
    }
    Some(((combined, channels, rate), placements))
}

/// Move each key's timing to where its file sits in the combined buffer.
///
/// - A key with no timing plays its whole file.
/// - A segment is cut at the end of the key's own file, so an end rounded up,
///   or written as "the whole clip", never runs into the next file; one that
///   starts past the end is dropped.
/// - A key whose file did not load, or that is left with no segment, is
///   dropped, so it stays silent instead of playing some other key's sound.
fn place_multi_timings(
    soundpack: &mut SoundPack,
    placements: &std::collections::HashMap<String, Placement>
) {
    let pack_file = soundpack.audio_file.clone();
    soundpack.definitions.retain(|_, key_def| {
        let Some(place) = multi_key_file(key_def.audio_file.as_ref(), pack_file.as_ref()).and_then(
            |file| placements.get(file)
        ) else {
            return false;
        };
        if key_def.timing.is_empty() {
            key_def.timing = vec![[0.0, place.duration]];
        }
        key_def.timing.retain_mut(|segment| {
            if segment[0] >= place.duration {
                return false;
            }
            segment[1] = segment[1].min(place.duration);
            segment[0] += place.offset;
            segment[1] += place.offset;
            true
        });
        !key_def.timing.is_empty()
    });
}

/// Load audio file using Symphonia for consistent duration detection
fn load_audio_with_symphonia(file_path: &str) -> Result<(Vec<f32>, u16, u32), String> {
    use symphonia::core::audio::{ AudioBufferRef, Signal };
    use symphonia::core::codecs::{ DecoderOptions, CODEC_TYPE_NULL };
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;
    use std::fs::File;

    // First, check if file exists and has content
    let metadata = std::fs
        ::metadata(file_path)
        .map_err(|e| format!("Failed to get file metadata: {}", e))?;
    if metadata.len() == 0 {
        return Err(format!("Audio file is empty: {}", file_path));
    }

    let file = File::open(file_path).map_err(|e| format!("Failed to open file: {}", e))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(extension) = std::path::Path::new(file_path).extension() {
        if let Some(ext_str) = extension.to_str() {
            hint.with_extension(ext_str);
        }
    }

    let meta_opts: MetadataOptions = Default::default();
    let fmt_opts: FormatOptions = Default::default();

    let probed = symphonia::default
        ::get_probe()
        .format(&hint, mss, &fmt_opts, &meta_opts)
        .map_err(|e| {
            format!(
                "Failed to probe format for '{}': {} (file size: {} bytes)",
                file_path,
                e,
                metadata.len()
            )
        })?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or("No supported audio tracks found")?;

    let dec_opts: DecoderOptions = Default::default();
    let mut decoder = symphonia::default
        ::get_codecs()
        .make(&track.codec_params, &dec_opts)
        .map_err(|e| format!("Failed to create decoder: {}", e))?;

    let track_id = track.id;
    let mut samples = Vec::new();
    let mut sample_rate = 44100u32;
    let mut channels = 2u16;

    // Decode audio packets
    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(_) => {
                break;
            } // End of stream
        };

        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                if samples.is_empty() {
                    // Get format info from first decoded buffer
                    sample_rate = decoded.spec().rate;
                    channels = decoded.spec().channels.count() as u16;
                } // Convert audio buffer to f32 samples
                match decoded {
                    AudioBufferRef::F32(buf) => {
                        if channels == 1 {
                            // Mono audio
                            for &sample in buf.chan(0) {
                                samples.push(sample);
                            }
                        } else {
                            // Stereo audio - interleave samples correctly
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                samples.push(*left);
                                samples.push(*right);
                            }
                        }
                    }
                    AudioBufferRef::S32(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                samples.push((sample as f32) / (i32::MAX as f32));
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                samples.push((*left as f32) / (i32::MAX as f32));
                                samples.push((*right as f32) / (i32::MAX as f32));
                            }
                        }
                    }
                    AudioBufferRef::S16(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                samples.push((sample as f32) / (i16::MAX as f32));
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                samples.push((*left as f32) / (i16::MAX as f32));
                                samples.push((*right as f32) / (i16::MAX as f32));
                            }
                        }
                    }
                    AudioBufferRef::U32(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                samples.push(
                                    ((sample as f32) - (u32::MAX as f32) / 2.0) /
                                        ((u32::MAX as f32) / 2.0)
                                );
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                samples.push(
                                    ((*left as f32) - (u32::MAX as f32) / 2.0) /
                                        ((u32::MAX as f32) / 2.0)
                                );
                                samples.push(
                                    ((*right as f32) - (u32::MAX as f32) / 2.0) /
                                        ((u32::MAX as f32) / 2.0)
                                );
                            }
                        }
                    }
                    AudioBufferRef::U16(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                samples.push(
                                    ((sample as f32) - (u16::MAX as f32) / 2.0) /
                                        ((u16::MAX as f32) / 2.0)
                                );
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                samples.push(
                                    ((*left as f32) - (u16::MAX as f32) / 2.0) /
                                        ((u16::MAX as f32) / 2.0)
                                );
                                samples.push(
                                    ((*right as f32) - (u16::MAX as f32) / 2.0) /
                                        ((u16::MAX as f32) / 2.0)
                                );
                            }
                        }
                    }
                    AudioBufferRef::U8(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                samples.push(((sample as f32) - 128.0) / 128.0);
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                samples.push(((*left as f32) - 128.0) / 128.0);
                                samples.push(((*right as f32) - 128.0) / 128.0);
                            }
                        }
                    }
                    AudioBufferRef::S8(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                samples.push((sample as f32) / (i8::MAX as f32));
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                samples.push((*left as f32) / (i8::MAX as f32));
                                samples.push((*right as f32) / (i8::MAX as f32));
                            }
                        }
                    }
                    AudioBufferRef::F64(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                samples.push(sample as f32);
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                samples.push(*left as f32);
                                samples.push(*right as f32);
                            }
                        }
                    }
                    AudioBufferRef::U24(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                let sample_f32 = ((sample.inner() as f32) - 8388608.0) / 8388608.0; // 2^23
                                samples.push(sample_f32);
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                let left_f32 = ((left.inner() as f32) - 8388608.0) / 8388608.0;
                                let right_f32 = ((right.inner() as f32) - 8388608.0) / 8388608.0;
                                samples.push(left_f32);
                                samples.push(right_f32);
                            }
                        }
                    }
                    AudioBufferRef::S24(buf) => {
                        if channels == 1 {
                            for &sample in buf.chan(0) {
                                let sample_f32 = (sample.inner() as f32) / 8388607.0; // 2^23 - 1
                                samples.push(sample_f32);
                            }
                        } else {
                            let left_chan = buf.chan(0);
                            let right_chan = if buf.spec().channels.count() > 1 {
                                buf.chan(1)
                            } else {
                                buf.chan(0)
                            };
                            for (left, right) in left_chan.iter().zip(right_chan.iter()) {
                                let left_f32 = (left.inner() as f32) / 8388607.0;
                                let right_f32 = (right.inner() as f32) / 8388607.0;
                                samples.push(left_f32);
                                samples.push(right_f32);
                            }
                        }
                    }
                }
            }
            Err(e) => {
                crate::always_print!("⚠️ [DEBUG] Decode error (continuing): {}", e);
                continue;
            }
        }
    }

    if samples.is_empty() {
        return Err("No audio data decoded".to_string());
    }

    Ok((samples, channels, sample_rate))
}

/// Derives the `type/name` id the cache is keyed by from a pack's absolute
/// path, trying both soundpack roots.
///
/// Kept separate from the two roots themselves so the path logic can be tested
/// without a filesystem: `relative_soundpack_id` does the work.
fn soundpack_id_from_path(soundpack_path: &str) -> String {
    let roots = [
        crate::utils::path::get_soundpacks_dir_absolute(),
        crate::utils::path::get_custom_soundpacks_dir_absolute(),
    ];
    relative_soundpack_id(soundpack_path, &roots)
}

/// The id for `soundpack_path` relative to whichever of `roots` contains it.
///
/// Falls back to the last two path components rather than the folder name
/// alone: an id without its `keyboard/`/`mouse/` prefix does not match the key
/// the directory scanner uses, and inserting under it duplicates the pack in
/// the cache and in every list rendered from it.
fn relative_soundpack_id(soundpack_path: &str, roots: &[String]) -> String {
    let path = std::path::Path::new(soundpack_path);

    for root in roots {
        if let Ok(relative) = path.strip_prefix(root) {
            return relative.to_string_lossy().replace('\\', "/");
        }
    }

    let mut tail: Vec<&str> = path
        .components()
        .rev()
        .take(2)
        .filter_map(|component| component.as_os_str().to_str())
        .collect();
    tail.reverse();

    if tail.is_empty() { "unknown".to_string() } else { tail.join("/") }
}

fn create_soundpack_metadata(
    soundpack_path: &str,
    soundpack: &SoundPack
) -> Result<SoundpackMetadata, String> {
    // Extract the soundpack ID from the full path
    // e.g., "/path/to/soundpacks/keyboard/Apex by teia" -> "keyboard/Apex by teia"
    //
    // Both roots have to be tried. Packs live under either the bundled
    // directory or the custom one in app data, and the id has to come out as
    // `type/name` for either: the scanner keys the cache that way, so an id
    // that loses its `keyboard/` prefix here inserts a second entry for a pack
    // already in the cache and the UI lists it twice. That is why only
    // imported packs duplicated - bundled ones matched the first root and
    // never reached the fallback.
    let id = soundpack_id_from_path(soundpack_path);

    // Get file metadata
    let last_modified = match std::fs::metadata(soundpack_path) {
        Ok(metadata) =>
            metadata
                .modified()
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
                .duration_since(std::time::SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        Err(_) => 0,
    };

    Ok(SoundpackMetadata {
        id: id.clone(), // Use calculated relative path ID instead of config ID
        name: soundpack.name.clone(),
        author: soundpack.author.clone(),
        description: soundpack.description.clone(),
        version: soundpack.version.clone().unwrap_or_else(|| "1.0".to_string()),
        tags: soundpack.tags.clone().unwrap_or_default(),
        icon: {
            // Generate dynamic URL for icon instead of base64 conversion
            if let Some(icon_filename) = &soundpack.icon {
                let icon_path = format!("{}/{}", soundpack_path, icon_filename);
                if std::path::Path::new(&icon_path).exists() {
                    // Create dynamic URL that will be served by the asset handler
                    Some(format!("/soundpack-images/{}/{}", id, icon_filename))
                } else {
                    Some(String::new()) // Empty string if icon file not found
                }
            } else {
                Some(String::new()) // Empty string if no icon specified
            }
        },
        soundpack_type: soundpack.soundpack_type.clone(), // Include the mouse field
        folder_path: id, // Use the derived folder path for loading
        last_modified,
        last_accessed: std::time::SystemTime
            ::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(), // Add validation fields with default values
        config_version: Some(soundpack.config_version_num),
        is_valid_v2: true, // Assume valid since it loaded successfully
        validation_status: "valid".to_string(),
        can_be_converted: false,
        // Error tracking - None since we successfully created metadata
        last_error: None,
    })
}

fn create_key_mappings(
    soundpack: &SoundPack,
    _samples: &[f32]
) -> std::collections::HashMap<String, Vec<(f64, f64)>> {
    let mut key_mappings = std::collections::HashMap::new(); // For keyboard soundpacks, use the definitions field for keyboard mappings
    // For mouse soundpacks, return empty key mappings
    if soundpack.soundpack_type == crate::state::soundpack::SoundpackType::Keyboard {
        for (key, key_def) in &soundpack.definitions {
            // Convert KeyDefinition timing to Vec<(f64, f64)>
            let converted_mappings: Vec<(f64, f64)> = key_def.timing
                .iter()
                .map(|pair| (pair[0] as f64, pair[1] as f64))
                .collect();
            key_mappings.insert(key.clone(), converted_mappings);
        }
    }

    key_mappings
}

/// Translates a mouse pack's definition key into the button code the runtime
/// actually emits.
///
/// V2 packs name their buttons directly (`MouseLeft`) and pass through
/// untouched. The keyboard names are what Mechvibes V1 mouse packs carry: they
/// were authored in the keyboard editor against iohook codes 1/2/3, which the
/// V1 converter read through its keyboard table into `Escape`/`Digit1`/
/// `Digit2`. The converter no longer does that, but packs converted by an
/// earlier build are already on disk with those keys, so they are accepted
/// here rather than left permanently silent.
fn mouse_button_for_definition(definition: &str) -> &str {
    match definition {
        "Escape" => "MouseLeft",
        "Digit1" => "MouseRight",
        "Digit2" => "MouseMiddle",
        other => other,
    }
}

/// Whether any of a mouse pack's definition keys is a wheel sound.
///
/// Keys go through `mouse_button_for_definition` first, the same translation
/// the loader applies, so the answer matches what the engine will play.
fn definitions_have_wheel_sound<'a>(mut keys: impl Iterator<Item = &'a str>) -> bool {
    keys.any(|key| super::engine::is_wheel_code(mouse_button_for_definition(key)))
}

/// Whether the mouse pack `soundpack_id` defines a scroll sound, read from its
/// `config.json`. `None` when the config cannot be read or has no
/// `definitions` object, so the caller shows nothing rather than a wrong note.
///
/// The engine never substitutes another sound for an undefined wheel code, so
/// a pack without one is silent on scroll; the Home picker uses this to say so.
pub fn mouse_pack_has_wheel_sound(soundpack_id: &str) -> Option<bool> {
    let content = std::fs::read_to_string(paths::soundpacks::config_json(soundpack_id)).ok()?;
    let config: serde_json::Value = serde_json::from_str(&content).ok()?;
    let definitions = config.get("definitions")?.as_object()?;
    Some(definitions_have_wheel_sound(definitions.keys().map(String::as_str)))
}

fn create_mouse_mappings(
    soundpack: &SoundPack,
    _samples: &[f32]
) -> std::collections::HashMap<String, Vec<(f64, f64)>> {
    let mut mouse_mappings = std::collections::HashMap::new(); // For mouse soundpacks, use the definitions field directly
    if soundpack.soundpack_type == crate::state::soundpack::SoundpackType::Mouse {
        // This is a mouse soundpack, use definitions field for mouse mappings
        for (button, key_def) in &soundpack.definitions {
            // Convert KeyDefinition timing to Vec<(f64, f64)>
            let converted_mappings: Vec<(f64, f64)> = key_def.timing
                .iter()
                .map(|pair| (pair[0] as f64, pair[1] as f64))
                .collect();
            mouse_mappings.insert(
                mouse_button_for_definition(button).to_string(),
                converted_mappings
            );
        }
    } else {
        // This is a keyboard soundpack, create default mouse mappings from keyboard sounds
        crate::always_print!(
            "🖱️ No mouse definitions found, creating default mouse mappings from keyboard sounds"
        );

        // Use common keyboard keys as fallback for mouse buttons
        let fallback_mappings = [
            ("MouseLeft", "Space"),
            ("MouseRight", "Enter"),
            ("MouseMiddle", "Tab"),
            ("MouseWheelUp", "ArrowUp"),
            ("MouseWheelDown", "ArrowDown"),
            ("Mouse4", "Backspace"),
            ("Mouse5", "Delete"),
            ("Mouse6", "Home"),
            ("Mouse7", "End"),
            ("Mouse8", "PageUp"),
        ];
        for (mouse_button, keyboard_key) in &fallback_mappings {
            if let Some(key_def) = soundpack.definitions.get(*keyboard_key) {
                let converted_mappings: Vec<(f64, f64)> = key_def.timing
                    .iter()
                    .map(|pair| (pair[0] as f64, pair[1] as f64))
                    .collect();
                mouse_mappings.insert(mouse_button.to_string(), converted_mappings);
            }
        }
    }

    mouse_mappings
}

/// Loads a keyboard soundpack directly into engine-owned state (Phase 3).
/// Mirrors `load_keyboard_soundpack_optimized` but writes to `EngineState`
/// fields instead of an `&AudioContext`, since the engine thread owns its
/// data as plain fields rather than `Arc<Mutex<...>>`.
///
/// The failure is typed and travels to the screen inside
/// `UiEvent::PackLoaded`; the log and the on-disk cache print it through
/// `Display`, which is the same English sentence in every language.
pub(super) fn load_keyboard_pack_into_engine_typed(
    state: &mut EngineState,
    soundpack_id: &str,
    update_cache_on_error: bool
) -> Result<String, SoundpackLoadError> {
    if soundpack_id.is_empty() {
        return Err(SoundpackLoadError::EmptyId);
    }

    match load_keyboard_pack_into_engine_inner(state, soundpack_id) {
        Ok(name) => Ok(name),
        Err(e) => {
            if update_cache_on_error {
                capture_soundpack_loading_error(soundpack_id, &e.to_string());
            }
            Err(e)
        }
    }
}

fn load_keyboard_pack_into_engine_inner(
    state: &mut EngineState,
    soundpack_id: &str
) -> Result<String, SoundpackLoadError> {
    let soundpack_path = paths::soundpacks::soundpack_dir(soundpack_id);
    let config_path = paths::soundpacks::config_json(soundpack_id);
    let config_content = std::fs
        ::read_to_string(&config_path)
        .map_err(|e| SoundpackLoadError::ConfigUnreadable(e.to_string()))?;
    let mut soundpack: SoundPack = serde_json
        ::from_str(&config_content)
        .map_err(|e| SoundpackLoadError::ConfigInvalidV2(e.to_string()))?;
    soundpack.soundpack_type = determine_soundpack_type(soundpack_id);

    if soundpack.soundpack_type != crate::state::soundpack::SoundpackType::Keyboard {
        return Err(SoundpackLoadError::NotAKeyboardPack);
    }

    let (original, resampled) = load_audio_file(&soundpack_path, &mut soundpack, state.device_rate)?;
    let key_mappings = create_key_mappings(&soundpack, &resampled.0);

    let (audio_samples, channels, sample_rate) = resampled;
    state.keyboard_samples = Some((Arc::new(audio_samples), channels, sample_rate));
    let (orig_samples, orig_channels, orig_rate) = original;
    state.keyboard_samples_original = Some((Arc::new(orig_samples), orig_channels, orig_rate));

    state.key_map.clear();
    for (key, mappings) in key_mappings {
        let converted: Vec<[f32; 2]> = mappings
            .into_iter()
            .map(|(start, end)| [start as f32, end as f32])
            .collect();
        state.key_map.insert(key, converted);
    }
    state.key_sinks.clear();

    update_soundpack_cache(&soundpack_path, &soundpack, soundpack_id);
    crate::always_print!("✅ [Engine] Loaded keyboard soundpack: {}", soundpack.name);
    Ok(soundpack.name)
}

/// Loads a mouse soundpack directly into engine-owned state (Phase 3).
/// See `load_keyboard_pack_into_engine_typed` for the rationale.
pub(super) fn load_mouse_pack_into_engine_typed(
    state: &mut EngineState,
    soundpack_id: &str,
    update_cache_on_error: bool
) -> Result<String, SoundpackLoadError> {
    if soundpack_id.is_empty() {
        return Err(SoundpackLoadError::EmptyId);
    }

    match load_mouse_pack_into_engine_inner(state, soundpack_id) {
        Ok(name) => Ok(name),
        Err(e) => {
            if update_cache_on_error {
                capture_soundpack_loading_error(soundpack_id, &e.to_string());
            }
            Err(e)
        }
    }
}

fn load_mouse_pack_into_engine_inner(
    state: &mut EngineState,
    soundpack_id: &str
) -> Result<String, SoundpackLoadError> {
    let soundpack_path = paths::soundpacks::soundpack_dir(soundpack_id);
    let config_path = paths::soundpacks::config_json(soundpack_id);
    let config_content = std::fs
        ::read_to_string(&config_path)
        .map_err(|e| SoundpackLoadError::ConfigUnreadable(e.to_string()))?;
    let mut soundpack: SoundPack = serde_json
        ::from_str(&config_content)
        .map_err(|e| SoundpackLoadError::ConfigInvalid(e.to_string()))?;
    soundpack.soundpack_type = determine_soundpack_type(soundpack_id);

    if soundpack.soundpack_type != crate::state::soundpack::SoundpackType::Mouse {
        return Err(SoundpackLoadError::NotAMousePack);
    }

    let (original, resampled) = load_audio_file(&soundpack_path, &mut soundpack, state.device_rate)?;
    let mouse_mappings = create_mouse_mappings(&soundpack, &resampled.0);

    let (audio_samples, channels, sample_rate) = resampled;
    state.mouse_samples = Some((Arc::new(audio_samples), channels, sample_rate));
    let (orig_samples, orig_channels, orig_rate) = original;
    state.mouse_samples_original = Some((Arc::new(orig_samples), orig_channels, orig_rate));

    state.mouse_map.clear();
    for (button, mappings) in mouse_mappings {
        let converted: Vec<[f32; 2]> = mappings
            .into_iter()
            .map(|(start, end)| [start as f32, end as f32])
            .collect();
        state.mouse_map.insert(button, converted);
    }
    state.mouse_sinks.clear();

    update_soundpack_cache(&soundpack_path, &soundpack, soundpack_id);
    crate::always_print!("✅ [Engine] Loaded mouse soundpack: {}", soundpack.name);
    Ok(soundpack.name)
}

/// Shared metadata-cache update used by both engine loaders (extracted from
/// the duplicated tail of `load_keyboard_soundpack_optimized`/
/// `load_mouse_soundpack_optimized`).
fn update_soundpack_cache(soundpack_path: &str, soundpack: &SoundPack, soundpack_id: &str) {
    let mut cache = SoundpackCache::load();
    match create_soundpack_metadata(soundpack_path, soundpack) {
        Ok(metadata) => {
            cache.add_soundpack(metadata);
        }
        Err(e) => {
            crate::always_print!("⚠️ Failed to create metadata for {}: {}", soundpack_id, e);
        }
    }
    cache.save();
}

/// Capture soundpack loading error and update the cache
fn capture_soundpack_loading_error(soundpack_id: &str, error: &str) {
    // Skip creating cache entries for empty soundpack IDs
    if soundpack_id.is_empty() {
        crate::always_print!("⚠️ Skipping cache entry for empty soundpack ID: {}", error);
        return;
    }

    crate::always_print!("📝 Capturing loading error for {}: {}", soundpack_id, error);

    let mut cache = SoundpackCache::load();

    // Check if we already have metadata for this soundpack
    if let Some(existing_metadata) = cache.soundpacks.get_mut(soundpack_id) {
        // Update existing metadata with error
        existing_metadata.last_error = Some(error.to_string());
        existing_metadata.validation_status = "loading_error".to_string();
    } else {
        // Create minimal metadata entry with error information
        let error_metadata = SoundpackMetadata {
            id: soundpack_id.to_string(),
            name: format!("Error: {}", soundpack_id),
            author: None,
            description: Some(format!("Loading failed: {}", error)),
            version: "unknown".to_string(),
            tags: vec!["error".to_string()],
            icon: None,
            soundpack_type: determine_soundpack_type(soundpack_id),
            folder_path: soundpack_id.to_string(), // Add folder_path for error entries
            last_modified: 0,
            last_accessed: std::time::SystemTime
                ::now()
                .duration_since(std::time::SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            config_version: None,
            is_valid_v2: false,
            validation_status: "loading_error".to_string(),
            can_be_converted: false,
            last_error: Some(error.to_string()),
        };

        cache.soundpacks.insert(soundpack_id.to_string(), error_metadata);
    }

    cache.save();
    crate::always_print!("💾 Updated cache with error information for {}", soundpack_id);
}

#[cfg(test)]
mod tests {
    use super::{
        definitions_have_wheel_sound,
        mouse_button_for_definition,
        relative_soundpack_id,
        SoundPack,
        SoundpackLoadError,
    };

    /// Joins with the running platform's separator. `Path::components` only
    /// splits on the native one, so a hard-coded `\` is a single component on
    /// Linux and the assertions below would be testing nothing there.
    fn native_path(parts: &[&str]) -> String {
        parts.join(std::path::MAIN_SEPARATOR_STR)
    }

    fn builtin_root() -> String {
        native_path(&["", "opt", "Mechvibes", "soundpacks"])
    }

    fn custom_root() -> String {
        native_path(&["", "home", "someone", ".local", "share", "mechvibes", "soundpacks"])
    }

    fn roots() -> Vec<String> {
        vec![builtin_root(), custom_root()]
    }

    #[test]
    fn an_imported_pack_gets_the_same_id_the_scanner_uses() {
        // Only the built-in root used to be tried, so a pack in app data fell
        // through to a bare folder name. The scanner keys the cache by
        // `mouse/Viper Mini`, so inserting `Viper Mini` alongside it left two
        // entries for one pack and the selector listed it twice. Built-in
        // packs matched the first root and never showed the bug.
        assert_eq!(
            relative_soundpack_id(
                &native_path(&[&custom_root(), "mouse", "Viper Mini"]),
                &roots()
            ),
            "mouse/Viper Mini"
        );
        assert_eq!(
            relative_soundpack_id(
                &native_path(&[&builtin_root(), "keyboard", "eg-oreo"]),
                &roots()
            ),
            "keyboard/eg-oreo"
        );
    }

    #[test]
    fn a_path_under_no_known_root_still_keeps_its_type_prefix() {
        // The fallback keeps two components rather than one, so even an
        // unexpected location cannot produce a prefix-less id.
        assert_eq!(
            relative_soundpack_id(
                &native_path(&["", "elsewhere", "mouse", "Model O"]),
                &roots()
            ),
            "mouse/Model O"
        );
    }

    #[test]
    fn v1_era_definition_keys_map_onto_real_mouse_buttons() {
        // Packs converted by an earlier build carry the keyboard names the old
        // converter produced from iohook codes 1/2/3. Left silent, they load
        // fine and never play - the whole of issue #38.
        assert_eq!(mouse_button_for_definition("Escape"), "MouseLeft");
        assert_eq!(mouse_button_for_definition("Digit1"), "MouseRight");
        assert_eq!(mouse_button_for_definition("Digit2"), "MouseMiddle");
    }

    #[test]
    fn a_pack_with_a_wheel_definition_has_a_scroll_sound() {
        assert!(definitions_have_wheel_sound(["MouseLeft", "MouseWheelUp"].into_iter()));
        assert!(definitions_have_wheel_sound(["MouseWheelDown"].into_iter()));
    }

    #[test]
    fn a_pack_with_only_buttons_has_no_scroll_sound() {
        assert!(!definitions_have_wheel_sound(["MouseLeft", "MouseRight", "MouseMiddle"].into_iter()));
        // V1-era keys map onto buttons, never onto the wheel.
        assert!(!definitions_have_wheel_sound(["Escape", "Digit1", "Digit2"].into_iter()));
        assert!(!definitions_have_wheel_sound(std::iter::empty()));
    }

    #[test]
    fn every_built_in_mouse_pack_has_a_short_scroll_sound() {
        // The bundled mouse packs used to define only the two primary buttons,
        // so scrolling was silent with all of them. Each now carries a short
        // slice of its own audio for both wheel directions: one window, since
        // the wheel has no release, and short enough to read as a tick rather
        // than a full click.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("soundpacks/mouse");
        for pack in ["chat", "ping", "vibrate", "wooden"] {
            let path = root.join(pack).join("config.json");
            let content = std::fs::read_to_string(&path).expect("built-in pack config");
            let soundpack: SoundPack = serde_json::from_str(&content).expect("valid pack config");
            for code in ["MouseWheelUp", "MouseWheelDown"] {
                let definition = soundpack.definitions
                    .get(code)
                    .unwrap_or_else(|| panic!("{pack} has no {code}"));
                assert_eq!(definition.timing.len(), 1, "{pack} {code} is press-only");
                let [start, end] = definition.timing[0];
                assert!(end > start, "{pack} {code} window is empty");
                assert!(end - start <= 30.0, "{pack} {code} should be a short tick");
            }
        }
    }

    #[test]
    fn v2_definition_keys_pass_through_unchanged() {
        for button in ["MouseLeft", "MouseRight", "MouseMiddle"] {
            assert_eq!(mouse_button_for_definition(button), button);
        }
    }

    fn multi_pack(json: &str) -> crate::state::soundpack::SoundPack {
        serde_json::from_str(json).expect("valid multi pack")
    }

    /// Two files of 100 ms and 50 ms at 1 kHz mono: the second starts at 100 ms.
    fn two_files() -> Vec<(String, super::DecodedAudio)> {
        vec![
            ("a.ogg".to_string(), (vec![0.1; 100], 1, 1000)),
            ("b.ogg".to_string(), (vec![0.2; 50], 1, 1000))
        ]
    }

    fn placed(pack: &mut crate::state::soundpack::SoundPack) {
        let (_, placements) = super::combine_decoded(two_files(), None).expect("combined");
        super::place_multi_timings(pack, &placements);
    }

    #[test]
    fn files_are_appended_and_each_one_records_where_it_sits() {
        let ((samples, channels, rate), placements) = super::combine_decoded(two_files(), None).expect(
            "combined"
        );
        assert_eq!((samples.len(), channels, rate), (150, 1, 1000));
        assert_eq!(placements["a.ogg"], super::Placement { offset: 0.0, duration: 100.0 });
        assert_eq!(placements["b.ogg"], super::Placement { offset: 100.0, duration: 50.0 });
    }

    /// A mono file first must not pull the whole pack down to mono, nor a low
    /// rate file down to its rate: the buffer takes the widest layout and the
    /// highest rate.
    #[test]
    fn the_buffer_takes_the_most_channels_and_the_highest_rate() {
        let files = vec![
            ("a.ogg".to_string(), (vec![0.1; 50], 1, 500)),
            ("b.ogg".to_string(), (vec![0.2; 200], 2, 1000))
        ];
        let ((samples, channels, rate), placements) = super::combine_decoded(files, None).expect(
            "combined"
        );
        assert_eq!((channels, rate), (2, 1000));
        assert_eq!(placements["a.ogg"].duration, 100.0);
        assert_eq!(placements["b.ogg"], super::Placement { offset: 100.0, duration: 100.0 });
        assert_eq!(samples.len(), 400);
    }

    #[test]
    fn a_known_device_rate_is_used_directly() {
        let ((_, _, rate), placements) = super::combine_decoded(two_files(), Some(2000)).expect(
            "combined"
        );
        assert_eq!(rate, 2000);
        assert_eq!(placements["b.ogg"].offset, 100.0);
    }

    #[test]
    fn nothing_to_combine_is_none() {
        assert!(super::combine_decoded(Vec::new(), None).is_none());
    }

    /// Timings in a multi pack are within each key's own file, so they move by
    /// where that file landed. Both segments move, so a key with a press and a
    /// release keeps both, and a key with one segment keeps one.
    #[test]
    fn each_key_moves_by_its_own_files_offset() {
        let mut pack = multi_pack(
            r#"{
  "id": "multi", "name": "Multi", "definition_method": "multi",
  "definitions": {
    "KeyA": { "audio_file": "a.ogg", "timing": [[0, 40]] },
    "KeyB": { "audio_file": "b.ogg", "timing": [[0, 20], [20, 50]] }
  }
}"#
        );
        placed(&mut pack);
        assert_eq!(pack.definitions["KeyA"].timing, vec![[0.0, 40.0]]);
        assert_eq!(pack.definitions["KeyB"].timing, vec![[100.0, 120.0], [120.0, 150.0]]);
    }

    /// An end past the key's own file is cut there instead of running into the
    /// next file, and a segment that starts past it is dropped.
    #[test]
    fn a_segment_never_runs_into_the_next_file() {
        let mut pack = multi_pack(
            r#"{
  "id": "multi", "name": "Multi", "definition_method": "multi",
  "definitions": {
    "KeyA": { "audio_file": "a.ogg", "timing": [[0, 1000]] },
    "KeyB": { "audio_file": "a.ogg", "timing": [[0, 30], [120, 160]] },
    "KeyC": { "audio_file": "a.ogg", "timing": [[150, 200]] }
  }
}"#
        );
        placed(&mut pack);
        assert_eq!(pack.definitions["KeyA"].timing, vec![[0.0, 100.0]]);
        assert_eq!(pack.definitions["KeyB"].timing, vec![[0.0, 30.0]]);
        assert!(!pack.definitions.contains_key("KeyC"), "nothing left to play");
    }

    #[test]
    fn a_key_without_timing_plays_its_whole_file() {
        let mut pack = multi_pack(
            r#"{
  "id": "multi", "name": "Multi", "definition_method": "multi",
  "definitions": { "KeyB": { "audio_file": "b.ogg" } }
}"#
        );
        placed(&mut pack);
        assert_eq!(pack.definitions["KeyB"].timing, vec![[100.0, 150.0]]);
    }

    #[test]
    fn a_key_without_its_own_file_uses_the_packs_file() {
        let mut pack = multi_pack(
            r#"{
  "id": "multi", "name": "Multi", "definition_method": "multi", "audio_file": "b.ogg",
  "definitions": {
    "Space": { "timing": [[5, 45]] },
    "Enter": { "audio_file": "", "timing": [[0, 10]] }
  }
}"#
        );
        placed(&mut pack);
        assert_eq!(pack.definitions["Space"].timing, vec![[105.0, 145.0]]);
        assert_eq!(pack.definitions["Enter"].timing, vec![[100.0, 110.0]], "an empty name counts as none");
    }

    /// A key whose file did not load stays silent rather than playing a slice
    /// of whichever file happens to sit at that position.
    #[test]
    fn a_key_whose_file_did_not_load_is_dropped() {
        let mut pack = multi_pack(
            r#"{
  "id": "multi", "name": "Multi", "definition_method": "multi",
  "definitions": {
    "KeyA": { "audio_file": "a.ogg", "timing": [[0, 40]] },
    "KeyC": { "audio_file": "missing.ogg", "timing": [[0, 40]] }
  }
}"#
        );
        placed(&mut pack);
        assert!(pack.definitions.contains_key("KeyA"));
        assert!(!pack.definitions.contains_key("KeyC"));
    }

    #[test]
    fn a_pack_that_names_no_file_says_so() {
        let mut pack = multi_pack(
            r#"{ "id": "multi", "name": "Multi", "definition_method": "multi", "definitions": { "KeyA": { "timing": [[0, 40]] } } }"#
        );
        let error = super::decode_multi_pack("nowhere", &mut pack, None).expect_err("no file");
        assert_eq!(error.to_string(), "The pack names no audio file");
    }

    fn write_silence_wav(path: &std::path::Path, sample_rate: u32, channels: u16, duration_ms: u32) {
        let spec = hound::WavSpec {
            channels,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(path, spec).expect("create wav");
        for _ in 0..((sample_rate * duration_ms) / 1000) * (channels as u32) {
            writer.write_sample(0i16).expect("write sample");
        }
        writer.finalize().expect("finalize wav");
    }

    /// The whole path from disk: real files are decoded, combined and the
    /// timings moved, and the pack's config.json is not touched.
    #[test]
    fn a_multi_pack_on_disk_loads_without_being_rewritten() {
        let dir = std::env::temp_dir().join(format!("mechvibes-multi-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("pack dir");
        write_silence_wav(&dir.join("a.wav"), 44100, 2, 200);
        write_silence_wav(&dir.join("b.wav"), 22050, 1, 100);
        let config = r#"{
  "id": "multi", "name": "Multi", "definition_method": "multi",
  "definitions": {
    "KeyA": { "audio_file": "a.wav", "timing": [[0, 50]] },
    "KeyB": { "audio_file": "b.wav", "timing": [[10, 60]] }
  }
}"#;
        std::fs::write(dir.join("config.json"), config).expect("config");

        let mut pack = multi_pack(config);
        let (samples, channels, rate) = super::decode_multi_pack(
            dir.to_str().unwrap(),
            &mut pack,
            None
        ).expect("decode");

        assert_eq!((channels, rate), (2, 44100));
        let ms = ((samples.len() as f64) / 2.0 / 44.1).round();
        assert_eq!(ms, 300.0, "200 ms of a.wav, then 100 ms of b.wav at the shared rate");
        assert_eq!(pack.definitions["KeyB"].timing, vec![[210.0, 260.0]]);
        assert_eq!(std::fs::read_to_string(dir.join("config.json")).expect("config"), config);
    }

    /// The descriptions are the contract: the log, the trace and the on-disk
    /// `last_error` read the same in every language, and only `ui_message`
    /// follows the catalog.
    #[test]
    fn a_description_is_english_whatever_language_the_catalog_is_in() {
        use crate::i18n::Language;

        let failures = [
            SoundpackLoadError::EmptyId,
            SoundpackLoadError::ConfigUnreadable("denied".to_string()),
            SoundpackLoadError::ConfigInvalidV2("expected value".to_string()),
            SoundpackLoadError::ConfigInvalid("expected value".to_string()),
            SoundpackLoadError::NotAKeyboardPack,
            SoundpackLoadError::NotAMousePack,
            SoundpackLoadError::AudioFieldMissing,
            SoundpackLoadError::AudioFileMissing("/packs/keyboard/x/1.wav".to_string()),
            SoundpackLoadError::AudioUnreadable("bad codec".to_string()),
            SoundpackLoadError::NoNamedAudioFile,
            SoundpackLoadError::NoAudioLoadable,
        ];
        for failure in &failures {
            let english = failure.to_string();
            assert_eq!(
                english,
                failure.ui_message(&Language::En.strings().errors),
                "the English catalog is the description"
            );
            for language in [Language::Zh, Language::Es] {
                assert_eq!(
                    failure.to_string(),
                    english,
                    "`{failure:?}` changed with {language:?}: a description must not follow the UI language"
                );
            }
        }
        // The exact wording the log had before the catalog was involved.
        assert_eq!(SoundpackLoadError::EmptyId.to_string(), "empty soundpack ID");
        assert_eq!(
            SoundpackLoadError::NotAKeyboardPack.to_string(),
            "This is a mouse soundpack, not a keyboard soundpack"
        );
        assert_eq!(
            SoundpackLoadError::AudioFileMissing("/x/1.wav".to_string()).to_string(),
            "Sound file not found: /x/1.wav"
        );
        assert_eq!(
            SoundpackLoadError::NoAudioLoadable.ui_message(&Language::Es.strings().errors),
            "No se pudo cargar ninguno de los archivos de audio del paquete"
        );
    }
}
