//! The Settings page: the page header, its seven `Collapse` sections and the
//! footer.
//!
//! The selectors the Devices section renders (audio output, keyboards, mice)
//! keep their copy in [`super::devices`], because they are separate components
//! with their own counts and plurals.
//!
//! **The tray noun is two keys, not one.** `TRAY_NAME` used to be a constant
//! that read `menu bar` on macOS and `tray` elsewhere, and it is spliced into two
//! sentences ("Start hidden in the {}", "Click the {} icon"). The platform picks
//! the word; the language picks the spelling, so both words are catalog entries
//! and the call site chooses by `cfg!(target_os = "macos")`.
//!
//! Emoji, the space around the heart in the footer and the `❌` in front of an
//! error stay at the call site: the catalog holds words, and an editor trimming
//! a trailing space must not be able to change what the user sees.

zone! {
    /// Settings page copy.
    SettingsStrings {
        // ----- The Language section (shipped with the selector) -----
        language_section_title: "Language", "语言", "Idioma", "Dil", "언어",
        language_system: "System", "跟随系统", "Sistema", "Sistem", "시스템 설정 따르기",

        // ----- Page header -----
        page_title: "Settings", "设置", "Ajustes", "Ayarlar", "설정",
        page_subtitle: "Config your {} experience.", "配置你的 {} 体验。", "Configura tu experiencia con {}.", "{} deneyiminizi kişiselleştirin.", "{} 앱을 원하는 대로 설정하세요.",

        // ----- The section titles -----
        section_general: "General", "通用", "General", "Genel", "일반",
        section_devices: "Devices", "设备", "Dispositivos", "Aygıtlar", "장치",
        section_updates: "Updates", "更新", "Actualizaciones", "Güncellemeler", "업데이트",
        section_privacy: "Privacy", "隐私", "Privacidad", "Gizlilik", "개인정보 보호",
        section_app_info: "App info", "应用信息", "Información de la app", "Uygulama bilgileri", "앱 정보",
        section_debug: "Debug", "调试", "Depuración", "Hata ayıklama", "디버그",
        section_danger_zone: "Danger zone", "危险区域", "Zona de peligro", "Riskli işlemler", "주의가 필요한 설정",

        // ----- The tray noun, chosen by platform at the call site -----
        tray_noun_menu_bar: "menu bar", "菜单栏", "barra de menús", "menü çubuğunda", "메뉴 막대",
        tray_noun_tray: "tray", "托盘", "bandeja", "sistem tepsisinde", "시스템 트레이",

        // ----- General: the togglers -----
        volume_boost_title: "Volume boost (200% max)", "音量增强（最高 200%）", "Aumento de volumen (máx. 200%)", "Sesi güçlendir (en fazla %200)", "볼륨 증폭(최대 200%)",
        volume_boost_description: "Allow volume sliders to go up to 200%. May cause audio distortion at high levels.", "允许音量滑块最高到 200%。高音量时可能导致音频失真。", "Permite que los controles de volumen lleguen al 200%. Puede causar distorsión a volúmenes altos.", "Ses düzeyini %200’e kadar artırmanıza izin verir. Yüksek düzeylerde ses bozulabilir.", "볼륨 슬라이더의 최대값을 200%로 높입니다. 볼륨을 높게 설정하면 소리가 왜곡될 수 있습니다.",
        mute_mic_title: "Mute while the microphone is in use", "麦克风使用期间静音", "Silenciar mientras se usa el micrófono", "Mikrofon kullanımdayken sesi kapat", "마이크 사용 중 음소거",
        mute_mic_description: "{} goes quiet during calls and recordings, and comes back when your microphone is free.", "通话和录音期间 {} 会静音，麦克风空闲后自动恢复。", "{} se silencia durante llamadas y grabaciones, y vuelve cuando tu micrófono queda libre.", "{} görüşme ve kayıt sırasında sessize alınır. Mikrofonu kullanmayı bıraktığınızda ses yeniden açılır.", "{} 앱은 통화나 녹음 중에 음소거되며, 마이크 사용이 끝나면 소리를 다시 켭니다.",
        mute_mood_title: "Mute Mood with your keyboard and mouse", "键盘和鼠标操作时静音 Mood", "Silenciar Mood con tu teclado y ratón", "Klavye ve fareyle birlikte ortam seslerini de kapat", "키보드와 마우스 소리를 끌 때 배경음도 끄기",
        // The product name and the shortcut are part of the sentence: they read
        // the same in every language, and splitting them out would leave a
        // translator guessing at word order.
        mute_mood_description: "When you mute Mechvibes from the tray, with Ctrl+Alt+M or during a call, the Mood sounds go quiet too.", "当你从托盘、按 Ctrl+Alt+M 或在通话中让 Mechvibes 静音时，Mood 的声音也会静音。", "Cuando silencias Mechvibes desde la bandeja, con Ctrl+Alt+M o durante una llamada, los sonidos de Mood también se silencian.", "Mechvibes sistem tepsisinden, Ctrl+Alt+M ile veya görüşme sırasında sessize alındığında ortam sesleri de kapanır.", "시스템 트레이 또는 Ctrl+Alt+M으로 Mechvibes를 음소거하거나 통화 중에 음소거되면 배경음도 꺼집니다.",
        auto_start_title: "Start at login", "登录时启动", "Iniciar al iniciar sesión", "Oturum açıldığında başlat", "로그인 시 시작",
        auto_start_description: "Automatically start {} when you log in", "登录时自动启动 {}", "Iniciar {} automáticamente al iniciar sesión", "Oturum açtığınızda {} otomatik olarak başlasın", "로그인할 때 {} 앱을 자동으로 시작합니다",
        start_minimized_title: "Start minimized to tray", "启动时最小化到托盘", "Iniciar minimizado en la bandeja", "Sistem tepsisine küçültülmüş olarak başlat", "시작할 때 시스템 트레이로 최소화",
        start_minimized_description: "When starting at login, open minimized to the system tray", "登录启动时最小化到系统托盘", "Al iniciar sesión, abrir minimizado en la bandeja del sistema", "Oturum açıldığında uygulamayı sistem tepsisine küçültülmüş olarak başlat", "로그인할 때 자동으로 시작하는 경우 시스템 트레이로 최소화합니다",
        start_hidden_title: "Start hidden in the {}", "启动时隐藏到{}", "Iniciar oculto en la {}", "Başlangıçta {} gizle", "시작할 때 {}에 숨기기",
        start_hidden_description: "Every time {} starts, it plays sounds in the background with its window hidden. Click the {} icon or open {} again to show it.", "每次启动 {} 时，它都会在窗口隐藏的情况下于后台播放音效。点击{}图标或再次打开 {} 即可显示窗口。", "Cada vez que {} se inicia, reproduce sonidos en segundo plano con la ventana oculta. Haz clic en el icono de la {} o abre {} de nuevo para mostrarla.", "{} her açılışta pencereyi gizleyerek arka planda ses çalar. Pencereyi görmek için {} görünen simgeye tıklayın veya {} uygulamasını yeniden açın.", "{} 앱이 시작될 때마다 창을 숨기고 백그라운드에서 소리를 재생합니다. 창을 표시하려면 {} 아이콘을 클릭하거나 {} 앱을 다시 여세요.",
        floating_dock_title: "Floating dock", "浮动停靠栏", "Barra flotante", "Yüzen alt çubuk", "떠 있는 하단 바",
        floating_dock_description: "Show the bottom bar as a floating pill instead of a full-width bar.", "将底栏显示为浮动的胶囊，而不是全宽条。", "Muestra la barra inferior como una píldora flotante en lugar de una barra de ancho completo.", "Alt çubuğu ekran boyunca uzatmak yerine yuvarlatılmış, yüzen bir çubuk olarak göster.", "하단 바를 화면 너비 전체에 펼치지 않고 둥근 모양으로 띄워 표시합니다.",

        // ----- Devices: the hint under the selector -----
        on_screen_keys_title: "Play on-screen keyboards", "播放屏幕键盘", "Reproducir teclados en pantalla", "Ekran klavyesi için de ses çal", "화상 키보드 소리 재생",
        on_screen_keys_description: "Also play keys typed on an on-screen keyboard or sent by apps like AutoHotkey. Leave it off if you type with Telex or another input method that corrects words as you type.", "同时为屏幕键盘或 AutoHotkey 等应用发送的按键播放声音。如果你使用 Telex 等会在输入时纠正词语的输入法，请保持关闭。", "Reproduce también las teclas escritas en un teclado en pantalla o enviadas por apps como AutoHotkey. Déjalo apagado si escribes con Telex u otro método de entrada que corrige palabras mientras escribes.", "Ekran klavyesiyle yazılan veya AutoHotkey gibi uygulamalardan gönderilen tuşlar için de ses çal. Telex veya yazarken sözcükleri düzelten başka bir giriş yöntemi kullanıyorsanız bu seçeneği kapalı bırakın.", "화상 키보드나 AutoHotkey 같은 앱에서 보낸 키 입력에도 소리를 재생합니다. Telex처럼 입력 중에 단어를 고치는 입력 방식을 쓴다면 이 옵션을 끈 상태로 두세요.",
        devices_hint: "Device changes apply immediately — no restart needed. If audio ever stops working (e.g. after unplugging a device), restarting the app can help.", "设备更改会立即生效，无需重启。如果音频停止工作（例如拔掉设备后），重启应用可能有帮助。", "Los cambios de dispositivo se aplican al instante — no hace falta reiniciar. Si el audio deja de funcionar (p. ej. tras desconectar un dispositivo), reiniciar la app puede ayudar.", "Aygıt değişiklikleri hemen uygulanır. Yeniden başlatmanız gerekmez. Örneğin bir aygıtı çıkardıktan sonra ses kesilirse uygulamayı yeniden başlatmak işe yarayabilir.", "장치 변경은 즉시 적용됩니다. 장치를 분리한 뒤처럼 오디오가 재생되지 않을 때는 앱을 다시 시작해 보세요.",

        // ----- Updates -----
        updates_silent_hint: "Update checking runs every 24 hours. Nothing is downloaded until you choose to install.", "每 24 小时检查一次更新。在你选择安装之前不会下载任何内容。", "La búsqueda de actualizaciones se ejecuta cada 24 horas. No se descarga nada hasta que elijas instalarlo.", "Güncellemeler 24 saatte bir denetlenir. Yüklemeyi seçene kadar hiçbir şey indirilmez.", "24시간마다 업데이트를 확인합니다. 설치를 선택하면 다운로드가 시작됩니다.",
        updates_manual_hint: "Update checking runs every 24 hours in the background. Updates are installed manually from the releases page.", "每 24 小时在后台检查一次更新。更新需从发布页面手动安装。", "La búsqueda de actualizaciones se ejecuta cada 24 horas en segundo plano. Las actualizaciones se instalan a mano desde la página de versiones.", "Güncellemeler arka planda 24 saatte bir denetlenir. Güncellemeleri sürümler sayfasından elle yükleyebilirsiniz.", "백그라운드에서 24시간마다 업데이트를 확인합니다. 업데이트는 릴리스 페이지에서 직접 설치할 수 있습니다.",
        checking: "Checking...", "正在检查…", "Comprobando…", "Denetleniyor...", "확인 중...",
        check_for_updates: "Check for Updates", "检查更新", "Buscar actualizaciones", "Güncellemeleri denetle", "업데이트 확인",
        last_checked: "Last checked: {}", "上次检查：{}", "Última comprobación: {}", "Son denetim: {}", "마지막 확인: {}",
        never_checked: "Never checked", "从未检查", "Nunca comprobado", "Henüz denetlenmedi", "확인한 적 없음",
        // The error text itself comes from the updater and stays in English for
        // now; this is only the sentence that introduces it.
        update_check_failed: "Failed to check for updates: {}", "检查更新失败：{}", "No se pudo comprobar si hay actualizaciones: {}", "Güncellemeler denetlenemedi: {}", "업데이트를 확인하지 못했습니다. {}",
        update_available: "Update available: v{}", "有可用更新：v{}", "Actualización disponible: v{}", "Yeni sürüm mevcut: v{}", "새 업데이트: v{}",
        view_release_notes: "View release notes", "查看发行说明", "Ver notas de la versión", "Sürüm notlarını görüntüle", "릴리스 노트 보기",
        up_to_date: "You're running the latest version (v{})", "你正在使用最新版本（v{}）", "Estás usando la última versión (v{})", "En son sürümü kullanıyorsunuz (v{})", "최신 버전을 사용 중입니다(v{})",
        current_version: "Current version: v{}", "当前版本：v{}", "Versión actual: v{}", "Mevcut sürüm: v{}", "현재 버전: v{}",

        // ----- Privacy -----
        telemetry_title: "Share anonymous usage stats", "共享匿名使用统计", "Compartir estadísticas de uso anónimas", "Anonim kullanım istatistiklerini paylaş", "익명 사용 통계 공유",
        telemetry_description: "Sends one anonymous ping when the app starts, with your OS and its version, the app version and your system language. Never your keystrokes or any personal data.", "应用启动时发送一次匿名 ping，仅包含你的操作系统及其版本、应用版本和系统语言。绝不包含你的按键或个人数据。", "Envía un ping anónimo al iniciar la app, solo con tu sistema operativo y su versión, la versión de la app y el idioma del sistema. Nunca tus pulsaciones ni datos personales.", "Uygulama açıldığında işletim sisteminizi, işletim sistemi sürümünü, uygulama sürümünü ve sistem dilinizi içeren tek bir anonim bildirim gönderir. Tuş vuruşlarınız ve kişisel verileriniz asla gönderilmez.", "앱을 시작할 때마다 운영체제 종류와 버전, 앱 버전, 시스템 언어를 담은 익명 신호를 한 번 보냅니다. 키 입력이나 개인정보는 전송하지 않습니다.",

        // ----- Danger zone -----
        danger_zone_body: "Reset all settings to their default values. This action cannot be undone.", "将所有设置恢复为默认值。此操作无法撤销。", "Restablece todos los ajustes a sus valores predeterminados. Esta acción no se puede deshacer.", "Tüm ayarları varsayılan değerlerine döndürür. Bu işlem geri alınamaz.", "모든 설정을 기본값으로 되돌립니다. 이 작업은 되돌릴 수 없습니다.",
        reset_to_defaults: "Reset to Defaults", "恢复默认值", "Restablecer valores predeterminados", "Varsayılanlara dön", "기본값으로 재설정",

        // ----- Footer -----
        // The heart icon and the links sit between these words, so the sentence
        // is split into four keys. Each piece is a word, and the single spaces
        // that join them belong to the call site.
        made_with: "Made with", "用爱制作", "Hecho con", "Sevgiyle geliştirildi", "정성을 담아",
        made_by: "by", "由", "por", "Geliştirenler:", "제작:",
        footer_and: "and", "和", "y", "ve", "그리고",
        footer_contributors: "these awesome people", "这些了不起的贡献者", "estas personas increíbles", "katkıda bulunanlar", "함께한 멋진 사람들",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// English is the language the app already shipped in, so the text of every
    /// key here is a contract: this slice moves it, it does not re-word it. A
    /// translator editing the English column by accident fails here, next to the
    /// key, instead of in a screenshot nobody compares.
    #[test]
    fn english_keeps_the_text_the_page_already_had() {
        let expected = [
            ("page_title", EN.page_title, "Settings"),
            ("page_subtitle", EN.page_subtitle, "Config your {} experience."),
            ("section_general", EN.section_general, "General"),
            ("section_devices", EN.section_devices, "Devices"),
            (
                "on_screen_keys_title",
                EN.on_screen_keys_title,
                "Play on-screen keyboards"
            ),
            ("section_updates", EN.section_updates, "Updates"),
            ("section_privacy", EN.section_privacy, "Privacy"),
            ("section_app_info", EN.section_app_info, "App info"),
            ("section_debug", EN.section_debug, "Debug"),
            ("section_danger_zone", EN.section_danger_zone, "Danger zone"),
            ("tray_noun_menu_bar", EN.tray_noun_menu_bar, "menu bar"),
            ("tray_noun_tray", EN.tray_noun_tray, "tray"),
            ("volume_boost_title", EN.volume_boost_title, "Volume boost (200% max)"),
            (
                "volume_boost_description",
                EN.volume_boost_description,
                "Allow volume sliders to go up to 200%. May cause audio distortion at high levels.",
            ),
            ("mute_mic_title", EN.mute_mic_title, "Mute while the microphone is in use"),
            (
                "mute_mic_description",
                EN.mute_mic_description,
                "{} goes quiet during calls and recordings, and comes back when your microphone is free.",
            ),
            ("mute_mood_title", EN.mute_mood_title, "Mute Mood with your keyboard and mouse"),
            (
                "mute_mood_description",
                EN.mute_mood_description,
                "When you mute Mechvibes from the tray, with Ctrl+Alt+M or during a call, the Mood sounds go quiet too.",
            ),
            ("auto_start_title", EN.auto_start_title, "Start at login"),
            ("auto_start_description", EN.auto_start_description, "Automatically start {} when you log in"),
            ("start_minimized_title", EN.start_minimized_title, "Start minimized to tray"),
            (
                "start_minimized_description",
                EN.start_minimized_description,
                "When starting at login, open minimized to the system tray",
            ),
            ("start_hidden_title", EN.start_hidden_title, "Start hidden in the {}"),
            ("floating_dock_title", EN.floating_dock_title, "Floating dock"),
            (
                "floating_dock_description",
                EN.floating_dock_description,
                "Show the bottom bar as a floating pill instead of a full-width bar.",
            ),
            (
                "devices_hint",
                EN.devices_hint,
                "Device changes apply immediately — no restart needed. If audio ever stops working (e.g. after unplugging a device), restarting the app can help.",
            ),
            (
                "updates_silent_hint",
                EN.updates_silent_hint,
                "Update checking runs every 24 hours. Nothing is downloaded until you choose to install.",
            ),
            (
                "updates_manual_hint",
                EN.updates_manual_hint,
                "Update checking runs every 24 hours in the background. Updates are installed manually from the releases page.",
            ),
            ("checking", EN.checking, "Checking..."),
            ("check_for_updates", EN.check_for_updates, "Check for Updates"),
            ("last_checked", EN.last_checked, "Last checked: {}"),
            ("never_checked", EN.never_checked, "Never checked"),
            ("update_check_failed", EN.update_check_failed, "Failed to check for updates: {}"),
            ("update_available", EN.update_available, "Update available: v{}"),
            ("view_release_notes", EN.view_release_notes, "View release notes"),
            ("up_to_date", EN.up_to_date, "You're running the latest version (v{})"),
            ("current_version", EN.current_version, "Current version: v{}"),
            ("telemetry_title", EN.telemetry_title, "Share anonymous usage stats"),
            (
                "telemetry_description",
                EN.telemetry_description,
                "Sends one anonymous ping when the app starts, with your OS and its version, the app version and your system language. Never your keystrokes or any personal data.",
            ),
            (
                "danger_zone_body",
                EN.danger_zone_body,
                "Reset all settings to their default values. This action cannot be undone.",
            ),
            ("reset_to_defaults", EN.reset_to_defaults, "Reset to Defaults"),
            ("made_with", EN.made_with, "Made with"),
            ("made_by", EN.made_by, "by"),
            ("footer_and", EN.footer_and, "and"),
            ("footer_contributors", EN.footer_contributors, "these awesome people"),
        ];
        for (key, actual, shipped) in expected {
            assert_eq!(actual, shipped, "settings.{key} changed text users already had");
        }
    }

    /// The templates carry values the page fills in; an English column that
    /// drops a `{}` would silently stop showing the app name, the tray noun or
    /// the version.
    #[test]
    fn english_templates_keep_their_placeholders() {
        for (key, template, placeholders) in [
            ("page_subtitle", EN.page_subtitle, 1),
            ("mute_mic_description", EN.mute_mic_description, 1),
            ("auto_start_description", EN.auto_start_description, 1),
            ("start_hidden_title", EN.start_hidden_title, 1),
            ("start_hidden_description", EN.start_hidden_description, 3),
            ("update_check_failed", EN.update_check_failed, 1),
            ("update_available", EN.update_available, 1),
            ("last_checked", EN.last_checked, 1),
            ("up_to_date", EN.up_to_date, 1),
            ("current_version", EN.current_version, 1),
        ] {
            assert_eq!(
                template.matches("{}").count(),
                placeholders,
                "settings.{key} needs {placeholders} placeholder(s): {template:?}"
            );
        }
        assert_eq!(
            EN.start_hidden_description,
            "Every time {} starts, it plays sounds in the background with its window hidden. Click the {} icon or open {} again to show it.",
        );
    }

    /// Spanish is the language where the two platform words disagree on gender
    /// with the article in front of them, so the sentences that splice the noun
    /// in must read correctly for both (`la bandeja`, `la barra de menús`).
    #[test]
    fn the_tray_noun_fits_both_sentences() {
        for noun in [ES.tray_noun_tray, ES.tray_noun_menu_bar] {
            let title = crate::i18n::fill(ES.start_hidden_title, &[&noun]);
            assert!(title.contains(noun), "Spanish start_hidden_title drops {noun}: {title}");
            let description = crate::i18n::fill(
                ES.start_hidden_description,
                &[&"Mechvibes", &noun, &"Mechvibes"],
            );
            assert!(
                description.contains(noun),
                "Spanish start_hidden_description drops {noun}: {description}"
            );
        }
    }
}
