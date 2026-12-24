# Credits and licenses

The Mechvibes code is licensed under the [MIT License](LICENSE). The files below ship with the app too, each under its own license.

| What | Where | Made by | License |
|---|---|---|---|
| Built-in keyboard and mouse sound packs (sounds, switch images, configs) | [`soundpacks/`](soundpacks) | Hai Nguyen, the Mechvibes maintainer | [CC BY 4.0](soundpacks/LICENSE). Credit: "Keyboard sounds from Mechvibes (https://mechvibes.com)" |
| Mood sounds (rain, forest, coffee shop and the rest) | [`assets/sounds/`](assets/sounds) | Freesound authors, one per sound, listed in [`assets/sounds/CREDITS.md`](assets/sounds/CREDITS.md) | CC0 1.0 |
| Lato font | [`assets/fonts/`](assets/fonts) | Łukasz Dziedzic (tyPoland) | [SIL Open Font License 1.1](assets/fonts/OFL.txt) |
| Starter themes | [`assets/starter-themes/`](assets/starter-themes) | Mechvibes | MIT, see [`assets/starter-themes/CREDITS.md`](assets/starter-themes/CREDITS.md) |
| App and file icons | `assets/icon.png`, `assets/icon.ico`, `assets/theme-file.ico`, `favicon.ico` | Mechvibes | MIT |
| Language flags (United States, China, Spain, Türkiye) | [`assets/flags/`](assets/flags) | National flags, drawn as SVG | Public domain |
| Interface icons | Compiled into the app from the [`lucide-dioxus`](https://crates.io/crates/lucide-dioxus) crate | [Lucide](https://lucide.dev) contributors | ISC |
| Keyboard input on macOS and Linux | [`patches/rdev/`](patches/rdev), a patched copy of [rdev](https://github.com/Narsil/rdev) 0.5.3 | Nicolas Patry and contributors, patch by Mechvibes | [MIT](patches/rdev/LICENSE) |

The Rust libraries the app is built with are listed in [`Cargo.lock`](Cargo.lock), each under its own open source license (MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0 or Unicode-3.0).

On Windows, the installer downloads Microsoft Edge WebView2 Runtime from Microsoft when a PC does not have it. It is Microsoft's software under Microsoft's terms and is not part of Mechvibes.
