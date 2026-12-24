# Mechvibes Soundpack Config.json V2 Format

This guide describes the V2 soundpack format used by Mechvibes. Use this to create, modify, or understand soundpack configurations.

## Overview

A soundpack is a folder containing audio files and a configuration file that defines which sounds play for each keyboard key or mouse button. Mechvibes ships with curated bundled soundpacks (Cherry MX Black, Topre Purple, etc.) and supports importing custom packs.

### Folder Layout

```
my-soundpack/
├── config.json          (required)  Metadata and key-to-sound mappings
├── sound.ogg           (required)  Audio file (OGG, WAV, MP3, or FLAC)
├── icon.png            (optional)  Display thumbnail for the UI
└── README.md           (optional)  Author notes
```

### Where Custom Packs Live

Custom soundpacks are stored in the system application data directory:

- **Windows:** `%APPDATA%\Mechvibes\soundpacks\`
- **Linux:** `~/.local/share/mechvibes/soundpacks/`
- **macOS:** `~/Library/Application Support/Mechvibes/soundpacks/`

Within that directory, packs are organized by type:
```
soundpacks/
├── keyboard/
│   ├── my-pack-1/
│   └── my-pack-2/
└── mouse/
    └── my-mouse-pack/
```

---

## Full Field Reference

### Required Fields

These two fields are what the validator actually checks. A config missing either of them is rejected with a "Missing required V2 fields" error.

#### `name` (string)
Human-readable name displayed in the UI and settings.
- Example: `"Cherry MX Black - ABS keycaps"`

#### `definitions` or `defs` (object, required)
A mapping of key names to their timing information. Both `"definitions"` and `"defs"` are accepted; use either.

Each key maps to an object with timing data:
```json
{
  "KeyA": { "timing": [[0, 50], [50, 100]] },
  "KeyB": { "timing": [[100, 200]] }
}
```

`timing` is an array of `[start_ms, end_ms]` pairs within the audio file (for `"multi"`, within the key's own file):
- One segment, `[[45750.0, 45832.0]]`, plays when the key goes down. Releasing the key is silent.
- Two segments, `[[45750.0, 45832.0], [45832.0, 45914.0]]`, play the first when the key goes down and the second when it comes up.
- A key with more than two segments in its base `timing` plays nothing. For alternative takes, see [Per-key variants](#per-key-variants).
- Milliseconds can be floats (e.g., `45750.0`)

A pack converted from the original Mechvibes (V1) gets one segment per key, because its clips were recorded as a single press. The app never cuts a clip into a press half and a release half. The bundled packs have two segments because their files were written that way.

### Playback Fields

Not required by the validator, but a pack does not make sound without them.

#### `audio_file` (string)
Path to the main audio file. Can be relative to the soundpack directory.
- Example: `"sound.ogg"`, `"./audio/click.wav"`
- Supported formats: OGG, WAV, MP3, FLAC
- Needed when `definition_method` is `"single"`. In a `"multi"` pack it is optional: a key that names no file of its own plays from it.

#### `definition_method` (string)
How sounds are mapped to keys:
- `"single"`: every key plays a slice of one main audio file, named in `audio_file`.
- `"multi"`: each key names its own file in its definition's `audio_file`. See [Multi packs](#multi-packs).

### Optional Fields

#### `id` (string)
Unique identifier for the soundpack; alphanumeric characters, hyphens, and underscores.
- Example: `"my-keyboard-pack"`, `"cherrymx-black-abs"`
- If omitted on import, the app generates one automatically (e.g., `"imported-<uuid>"`)

#### `config_version` (string or number)
Configuration format version. Should be `"2"` or `2` (both forms are accepted).
- Default: treated as `2` when omitted and the structure is valid
- A value above `2` makes the app report that the pack needs a newer Mechvibes

#### `description` (string)
Longer description of the soundpack (UI tooltip or details).
- Example: `"Cherry MX Black switches with ABS keycaps"`

#### `author` (string)
Pack creator name. Not required: a pack without one is a valid V2 pack and the app shows the author line as `by N/A`. The legacy spelling `m_author` is also accepted.
- Example: `"Mechvibes"`, `"John Smith"`
- A pack converted from V1 has no `author`: V1 configs never named one and the format does not require it, so the conversion leaves the field out.

#### `version` (string)
Pack version in any format (e.g., `"1.0.0"`, `"2025-01-15"`).
- Default: `"1.0.0"`

#### `icon` (string)
Filename of an image file to display as the pack thumbnail.
- Example: `"black.jpg"`, `"icon.png"`
- The image should be placed in the soundpack directory
- Formats: JPEG, PNG recommended
- If the file does not exist, the UI shows a placeholder

#### `tags` (array of strings)
Labels for organizing and searching packs (e.g., `["mechanical", "clicky", "cherry"]`).
- Example: `["Cherry MX", "Black", "ABS"]`
- Default: empty array `[]`

#### `created_at` (string)
ISO 8601 timestamp when the pack was created. Informational only; not used for sorting.
- Example: `"2025-06-17T12:23:39.537516300+00:00"`
- Default: not set

#### `soundpack_type` (string)
Explicitly declare the pack type. Normally auto-detected; use only to override.
- Valid values: `"Keyboard"` or `"Mouse"` (with capital first letter when explicit)
- If omitted, the app detects the type based on key names in `definitions`
- Default: auto-detect

#### `options` (object)
Advanced playback options.

**`recommended_volume`** (float, 0.0-2.0)
- Volume level (1.0 is 100%). Used as a starting point in the UI.
- Example: `0.8`
- Default: `1.0`

**`random_pitch`** (boolean)
- If `true`, each keystroke plays at a slightly randomized pitch (+/- up to 10-15% variation)
- If `false`, all keystrokes play at the original pitch
- Example: `true`, `false`
- Default: `false`

Example:
```json
{
  "options": {
    "recommended_volume": 0.8,
    "random_pitch": true
  }
}
```

---

## Library packs

Packs published through the online library follow a few extra conventions on top of the V2 format. They are conventions between the library server, the web editor and the app, not rules the app enforces today: nothing in the app's Rust code looks for the `mv-` or `default-` prefixes yet (a search of `src/` finds no match). Each claim below about what the app does is tied to the code that does it.

The machine-readable counterpart of this guide is [`soundpack-config-v2.schema.json`](./soundpack-config-v2.schema.json) (JSON Schema draft 2020-12). It describes what `src/utils/soundpack_validator.rs` accepts and nothing stricter, so a server can use it without rejecting a pack the app would load.

### Reserved `id` prefixes

| Prefix | Meaning |
|--------|---------|
| `mv-` | Issued by the library, in the form `mv-<32 hex>` (for example `mv-0123456789abcdef0123456789abcdef`). A pack you make yourself must not use it. |
| `default-` | Reserved for the 14 bundled packs, which are published to the library as `default-<category>-<folder>` (for example `default-keyboard-cherrymx-black-abs`). These ids never come from user uploads. |

- The app uses the config `id` as the install folder name under `<custom_soundpacks_dir>/<keyboard|mouse>/` (`install_into` in `src/utils/soundpack_installer.rs`). An id must therefore be a name every system can store as a folder: a single path component with no `/`, `\` or `:`, not `.` or `..`, none of `<>"|?*` or control characters, no trailing dot or space, and not a Windows device name such as `CON` or `NUL` (`is_portable_name` in `src/utils/soundpack_validator.rs`). Both reserved formats satisfy it.
- When `id` is missing or blank the app mints `imported-<uuid>` (`resolve_soundpack_id` in `src/utils/soundpack_installer.rs`). A library pack always carries an id, so it never takes that path.
- The 14 bundled packs are the folders under `soundpacks/keyboard` and `soundpacks/mouse`. The app registers them as `keyboard/<folder>` and `mouse/<folder>` (`BUILTIN_SOUNDPACKS` in `src/state/paths.rs`). Importing a pack whose `<type>/<id>` equals one of those is refused (`soundpack_conflict_at` in `src/utils/soundpack_installer.rs`). A `default-<category>-<folder>` id never equals `<type>/<folder>`, so a library copy of a bundled pack does not hit that refusal.

### `version`

For a library pack `version` is an integer written as a string (`"1"`, `"2"`, ...) and equals the `revision` the server holds for that pack. The server rewrites it on every publish.

- Keep it a string. The validator reads `version` only when it is a JSON string and otherwise treats it as absent (`validate_soundpack_config` in `src/utils/soundpack_validator.rs`). The metadata loader does the same and falls back to `"1.0.0"` (`load_soundpack_metadata` in `src/utils/soundpack.rs`), so a bare number would show as `1.0.0`.
- For an id starting with `mv-`, the app compares `version` as a number with the revision it is offered, both for an install link and for a ZIP imported by hand, and updates the installed copy only when the offer is newer (`config_revision` and `library_install_at` in `src/utils/soundpack_installer.rs`).

### `author` and `author_url`

- The server writes `author` when it publishes a library pack, replacing whatever the upload carried. The validator does not require it (`validate_v2_structure` in `src/utils/soundpack_validator.rs`): the documented schema requires `name` alone, and a V1 pack never had an author to give. The legacy `m_author` spelling is accepted too.
- The server may also write `author_url`, a link to the author's profile. It is optional and informational.

### Unknown fields

The app ignores fields it does not know, so the server can add fields without breaking older releases. The pack is deserialized into `SoundPack` (`src/state/soundpack.rs`), which does not set `deny_unknown_fields`, so serde skips anything else. The metadata loader reads individual keys from the parsed JSON (`load_soundpack_metadata` in `src/utils/soundpack.rs`) and never rejects extras. `author_url` is one such field.

One exception: converting a V1 pack rebuilds the config from a fixed list of fields (`convert_v1_to_v2` in `src/utils/config_converter.rs`), so unknown fields on a V1 pack are dropped by the conversion. Library packs are V2 and are not converted.

### Editor behavior

The web editor does not invent an `id` for a new pack. It keeps the `id` only when it imports a zip that already has one, so a published pack's zip still carries its `mv-` id after editing. This is an editor rule, not app code: a pack exported without an `id` is given `imported-<uuid>` by the app on import (`resolve_soundpack_id` in `src/utils/soundpack_installer.rs`).

A library pack is created on the website from a zip the editor exported. The website issues the `mv-` id and, on every publish, writes the pack's `id`, `version`, `name`, `description`, `tags` and `author` into `config.json`, so those fields in an uploaded zip are only a starting point.

---

## Key Naming Reference

Use these identifiers in the `definitions` object. The app follows the W3C Web IDL `KeyboardEvent.code` standard with extensions for mouse.

### Keyboard Keys

**Alphanumeric:**
```
KeyA, KeyB, KeyC, ... KeyZ  (letters)
Digit0, Digit1, ... Digit9  (number row)
```

**Function Keys:**
```
F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12
```

**Navigation:**
```
Home, End, PageUp, PageDown, Insert, Delete, Tab
```

**Modifiers:**
```
ShiftLeft, ShiftRight
ControlLeft, ControlRight
AltLeft, AltRight
```

**Special Keys:**
```
Enter, Escape, Backspace, Space, CapsLock, NumLock
PrintScreen, ScrollLock, Pause
```

**Punctuation/Symbols:**
```
Comma, Period, Semicolon, Quote, Backquote, Backslash
BracketLeft, BracketRight, Slash, Minus, Equal
```

**Arrows:**
```
ArrowUp, ArrowDown, ArrowLeft, ArrowRight
```

**Numpad:**
```
Numpad0, Numpad1, ... Numpad9
NumpadAdd, NumpadSubtract, NumpadMultiply, NumpadDivide
NumpadDecimal, NumpadEnter
```

### Mouse Keys

The engine understands these exact code strings, but which of them the app can
actually capture depends on the platform:

| Code | Emitted when | Captured on |
|------|--------------|-------------|
| `MouseLeft` | Left button press/release | Everywhere |
| `MouseRight` | Right button press/release | Everywhere |
| `MouseMiddle` | Middle (wheel) button press/release | Windows, Linux |
| `MouseWheelUp` | Wheel scrolled up | Windows (since v3.5.0), and Linux under Wayland |
| `MouseWheelDown` | Wheel scrolled down | Windows (since v3.5.0), and Linux under Wayland |
| `Mouse4` | First extra button (usually Back) | Windows, and Linux under Wayland |
| `Mouse5` | Second extra button (usually Forward) | Windows, and Linux under Wayland |
| `Mouse6`, `Mouse7` | Further extra buttons, on mice that have them | Linux under Wayland |
| `Mouse8` | Third extra button; on X11, the Back button | Linux |

Three limits are worth knowing before you build a pack around these codes:

- **macOS reports the left and right buttons only.** The other codes never reach
  the engine there, whatever the pack defines.
- **On X11 the extra buttons do not arrive as `Mouse4` or `Mouse5`.** rdev reads
  X11 buttons 4 to 7 as wheel axes, so the side buttons reach it as unknown
  codes: Back is reported as `Mouse8` and Forward is dropped. The `Mouse4` and
  `Mouse5` pair comes from Wayland only.
- **The wheel works on Windows (since v3.5.0) and on Linux under Wayland.** The
  Windows Raw Input listener reports each vertical wheel step as a press-only
  `MouseWheelUp`/`MouseWheelDown`; horizontal tilt is not reported. On X11 and
  macOS the rdev branch that would report the wheel is commented out, so neither
  forwards it: on macOS rdev does see the wheel, the app just does not act on
  it. Touchpad scrolling on Linux is not covered either: two-finger scrolling is
  synthesized by the compositor and produces no `REL_WHEEL` delta, so it makes
  no sound.
- **The wheel has no release.** Define it with a single timing window, which
  plays on each step. The engine caps wheel sounds at one per 120 ms, shared by
  both directions, so fast scrolling does not machine-gun the sound.

**A mouse code a pack does not define produces no sound.** The app deliberately
does not substitute another sound: a wheel that sounds like the left click is
worse than silence. So a pack that wants wheel, wheel-click or extra-button
sounds has to define them; a pack that defines only `MouseLeft`/`MouseRight`
simply stays silent for the rest. The mouse pack picker on Home says so under
the selected pack when it has no wheel sound. The built-in mouse packs define
both wheel codes with a short slice of their own audio.

Define a mouse sound by adding its timing entry to `definitions`:

```json
"definitions": {
  "MouseLeft": { "timing": [[0, 100], [100, 200]] },
  "MouseRight": { "timing": [[200, 300], [300, 400]] },
  "MouseMiddle": { "timing": [[400, 500], [500, 600]] },
  "MouseWheelUp": { "timing": [[600, 700]] }
}
```

Wheel codes are impulses: a scroll has no release event, so a single
`[start, end]` pair is enough. The app rate-limits wheel sounds to one per
120 ms, so a fast scroll cannot machine-gun the sound. Up and down share that
limit.

The app auto-detects mouse packs by checking if key names start with `Mouse`,
`Button`, or `Wheel`.

---

## Templates

### Minimal Keyboard Pack

```json
{
  "config_version": "2",
  "id": "my-first-pack",
  "name": "My First Soundpack",
  "author": "Your Name",
  "definition_method": "single",
  "audio_file": "click.ogg",
  "definitions": {
    "KeyA": { "timing": [[0, 50]] },
    "KeyB": { "timing": [[50, 100]] },
    "Space": { "timing": [[100, 150]] }
  }
}
```

Save this as `config.json` in a folder with `click.ogg`, then import via the app.

### Full-Featured Keyboard Pack

```json
{
  "config_version": "2",
  "id": "cherry-mx-custom",
  "name": "Custom Cherry MX",
  "author": "Your Name",
  "description": "Custom Cherry MX switches with multiple sound variants",
  "version": "1.0.0",
  "definition_method": "single",
  "audio_file": "keyboard.ogg",
  "icon": "icon.png",
  "soundpack_type": "Keyboard",
  "created_at": "2025-08-13T00:00:00Z",
  "tags": ["Cherry MX", "Mechanical", "Custom"],
  "options": {
    "recommended_volume": 0.9,
    "random_pitch": true
  },
  "definitions": {
    "KeyA": { "timing": [[100, 150], [150, 200]] },
    "KeyB": { "timing": [[200, 250], [250, 300]] },
    "Space": { "timing": [[10000, 10100]] }
  }
}
```

### Minimal Mouse Pack

```json
{
  "config_version": "2",
  "id": "mouse-clicks",
  "name": "Simple Mouse Clicks",
  "author": "Your Name",
  "definition_method": "single",
  "audio_file": "mouse.ogg",
  "definitions": {
    "MouseLeft": { "timing": [[0, 100]] },
    "MouseRight": { "timing": [[100, 200]] }
  }
}
```

The app auto-detects this as a mouse pack because the key names start with `Mouse`.

### Explicit Mouse Pack (with Type Declaration)

```json
{
  "config_version": "2",
  "id": "mouse-sounds",
  "name": "Mouse Sounds",
  "author": "Your Name",
  "soundpack_type": "Mouse",
  "definition_method": "single",
  "audio_file": "clicks.ogg",
  "definitions": {
    "MouseLeft": { "timing": [[0, 80]] },
    "MouseRight": { "timing": [[80, 160]] }
  }
}
```

---

## Classic Mechvibes Packs (V1 Format)

### V1 to V2 Conversion

Old Mechvibes soundpacks (V1 format) are auto-converted on import or when the app loads them:

1. The app detects the V1 format based on the presence of `defines` and `sound` fields
2. A backup is created at `config.json.v1.backup` (in the soundpack directory)
3. The `config.json` is automatically converted to V2 format
4. Multi-method V1 packs are further converted to single-method for V2 storage

### What Changed

| Aspect | V1 | V2 |
|--------|----|----|
| **Version field** | `"config_version": 1` | `"config_version": "2"` |
| **Definitions** | `"defines": { "1": [0, 100], "2": [100, 200] }` | `"definitions": { "KeyA": { "timing": [[0, 100]] } }` |
| **Audio reference** | `"sound": "file.ogg"` or multiple files (multi method) | `"audio_file": "file.ogg"` (single method) |
| **Key naming** | IOHook numeric codes | W3C Web `KeyboardEvent.code` strings |

### After-Import Advice

If you reimport a V1 pack after the app already converted it:

1. The app detects it is already V2 and skips re-conversion
2. Backup is not overwritten unless conversion is needed
3. No manual action required; the pack plays the same

If some keys sounded sped up or too high-pitched in a pack you converted before, that converter bug was fixed (see issue #63). Re-import the original classic pack to get the corrected sound; the `.v1.backup` file keeps your original config either way.

---

## Troubleshooting

### Common Validation Errors

#### "Missing required fields: name"
The `name` field is not in the config. Add it:
```json
{
  "name": "My Pack",
  ...
}
```

#### "Missing required fields: definitions"
The `definitions` (or `defs`) field is empty or missing. Ensure at least one key is defined:
```json
{
  "definitions": {
    "KeyA": { "timing": [[0, 50]] }
  }
}
```

#### "Invalid definitions entry for 'KeyX': expected timing array"
The timing format is wrong. Each key must map to `{ "timing": [[start, end], ...] }`:
```json
"KeyA": { "timing": [[0, 50]] }  // Correct
"KeyA": [[0, 50]]                 // Wrong: missing "timing" key
```

#### "Invalid timing array for 'KeyX[0]': expected [start, end]"
A timing pair is malformed. Each pair must be exactly two numbers:
```json
"timing": [[0, 50]]        // Correct
"timing": [[0, 50, 100]]   // Wrong: three values instead of two
```

#### "Invalid JSON format: ..."
The JSON syntax is invalid. Common issues:
- Missing commas between fields: `{ "name": "Pack" "id": "..." }` (missing comma after `"Pack"`)
- Trailing commas: `{ "tags": ["a", "b",] }` (trailing comma in array)
- Unquoted strings: `{ name: "Pack" }` (keys must be quoted)

Use a JSON validator (e.g., [jsonlint.com](https://www.jsonlint.com)) to check syntax.

#### "This soundpack requires a newer version of Mechvibes"
The `config_version` is higher than the app supports. Update Mechvibes or downgrade the config version to `2`.

#### "No audio files found in soundpack"
For single-method packs, at least one audio file must be present in the soundpack folder. Check:
- File exists in the pack directory
- Filename is correct in `audio_file` field
- Format is OGG, WAV, MP3, or FLAC

### Pack Won't Import

1. **Ensure `config.json` is valid JSON**
   - Check for syntax errors (unmatched braces, missing commas)
   - Use an online JSON validator

2. **Verify required fields exist**
   - `name`, `definitions` (or `defs`), `definition_method`, `audio_file`

3. **Confirm audio file exists**
   - File must be in the soundpack folder
   - Path in `audio_file` must match exactly (case-sensitive on Linux/macOS)

4. **Check for ID conflicts**
   - If an ID is already used, the app may reject the pack or auto-generate a new ID
   - Ensure the `id` field is unique

### Timing Values Are Too Large/Small

If timing values seem out of range:

- **Too large:** Check if the audio file duration is actually shorter than the timing values. Use a media player to confirm file duration in milliseconds.
- **Too small:** Timing values can be very precise (fractional milliseconds). This is normal.

In a `"single"` pack, a segment that runs past the end of the file is cut at the end of the file. In a `"multi"` pack it is cut at the end of the key's own file (see [Multi packs](#multi-packs)).

### No Sound on Certain Keys

1. Check that the key name matches the W3C standard (e.g., `"KeyA"` not `"Key A"`)
2. Ensure timing values are within the audio file duration
3. Verify `audio_file` points to an existing file
4. Check the app's debug log (Settings > Debug) for load errors

---

## Best Practices

### Timing Precision

- Timing values are in milliseconds and can be floats (e.g., `45750.5`)
- Use precise timing for realistic sound playback; avoid rounding to whole numbers unnecessarily
- When creating timing data, measure the audio file's actual sample positions, not just estimates

### Per-key variants

For a single-file keyboard pack, keep the usual `timing` and add optional
`variants` on any key with more than one recording. All times refer to the
same audio file, in milliseconds. This example gives Space three choices.

```json
{
  "Space": {
    "timing": [[0, 60], [70, 115]],
    "variants": [
      { "timing": [[130, 189], [200, 249]] },
      { "timing": [[260, 318], [330, 378]] }
    ]
  }
}
```

With **Settings → General → Vary key sounds** enabled (the default),
each press picks uniformly from eligible takes on that key. With four or
more takes the last two are excluded. With two or three only the last is
excluded. Two takes necessarily alternate, so include at least four for
more variety. Holding a key keeps its selection. The release plays the
second segment of the selected take, if present, even if the setting
changed while the key was held. Switching the option off selects the base
timing on subsequent presses. Other keys keep their own histories.

Each alternative needs one or two positive-length segments that start inside the file.
Ends past EOF are clipped to the last complete frame, just like the base timing.
The player ignores malformed alternatives, empty slices and duplicate effective press ranges.
Older players use only the base timing. Mouse and multi-file packs ignore
variants. The structural validator still checks the base definition, so a
valid pack can contain skipped alternatives.

### Press and release

If you recorded a separate "press" and "release" sound, list both in the timing array:
```json
"KeyA": { "timing": [[0, 50], [50, 100]] }
```
The first plays when the key goes down, the second when it comes up.

### Audio File Format

- **OGG Vorbis** recommended for best compression and compatibility
- **WAV** is lossless but larger (suitable for small packs or high-fidelity needs)
- **MP3** supported but older codec; not recommended for new packs
- **FLAC** lossless and smaller than WAV; good alternative

All formats are resampled to the system audio output rate on load for optimal quality.

### Icon Selection

- Create a square image (512x512 or similar) for best scaling
- Keep file size small (< 200 KB) for fast UI rendering
- Use PNG for transparency, JPEG for photographs

### Testing

Before sharing:
1. Import into the app: **Sound packs** > **Keyboard** or **Mouse** > **Add**
2. Select for keyboard or mouse sounds
3. Test multiple keys to verify timing is correct
4. Check volume level (adjust `recommended_volume` if needed)
5. Confirm no keys are missing or have wrong sounds

---

## Advanced Topics

### Multi packs

A pack with `"definition_method": "multi"` gives each key its own file:

```json
{
  "definition_method": "multi",
  "definitions": {
    "KeyA": { "audio_file": "a.ogg", "timing": [[0, 50]] },
    "KeyB": { "audio_file": "b.ogg", "timing": [[0, 30], [30, 75]] }
  }
}
```

- Each key's `timing` is measured within its own file, and one or two segments work as described under [`timing`](#definitions-or-defs-object-required).
- `timing` is optional here: a key without it plays its whole file.
- A segment is cut at the end of the key's own file, so an end rounded up (or written as a large number to mean "the whole clip") never plays into the next file. A segment that starts past the end is dropped.
- A key without `audio_file`, or with an empty one, plays from the pack's `audio_file`.
- The app plays the pack as it is and never rewrites it. When the pack loads, it decodes each file and joins them in memory, using the most channels any file has and the output device's sample rate, so no file is downmixed or downsampled to match another (`decode_multi_pack` in `src/libs/audio/soundpack_loader.rs`).
- A file that cannot be read is logged, and only the keys that use it stay silent.

This is transparent; you do not need to do anything.

### Skipped Fields

The following fields are recognized but do not affect playback:
- `description` - UI only
- `tags` - UI organization only
- `created_at` - Informational only
- `license` - Informational only
- `version` - Informational only (not the config version)

### Generated Fields

The app may add or modify these on load:
- `config_version_num` - Internal field, do not set manually
- `soundpack_type` - Auto-set if not explicit; do not rely on manual entry

---

## Spec Compliance

- **Config version:** 2
- **Key naming:** W3C `KeyboardEvent.code` standard
- **Timing unit:** milliseconds (float)
- **Audio formats:** OGG (Vorbis), WAV (PCM), MP3 (MPEG), FLAC (lossless)
- **Character encoding:** UTF-8 for JSON and all strings

---

## See Also

- [Mechvibes README](../README.md#soundpacks) - Basic soundpack import and usage
- [Config JSON Schema](./soundpack-config-v2.schema.json) - Machine-readable description of the fields the validator accepts
- [System Architecture](./system-architecture.md) - Audio engine and soundpack loading details
- [W3C KeyboardEvent.code Spec](https://w3c.github.io/uievents-code/) - Full key naming reference

