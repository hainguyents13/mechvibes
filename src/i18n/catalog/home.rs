//! The Home page: the pack pickers, the volume sliders and the
//! update banner.
//!
//! The pickers themselves (`soundpack_selector.rs`) and the sliders
//! (`volume_slider.rs`) read their own zones — `soundpacks` and `chrome` — and
//! this file holds only the copy that lives in `pages/home.rs` and in
//! `components/update_button.rs`: the "Enable all sounds" row, the editor link
//! and every sentence the update banner can show.
//!
//! **The relative-time pairs** (`time_*_one` / `time_*_other`) are read by
//! [`crate::utils::time::format_relative_time_in`]. Each member carries its own
//! number, so the singular is a finished sentence (`"1 minute ago"`) and the
//! plural is a template (`"{} minutes ago"`): the formatter picks a member with
//! [`crate::i18n::plural`] and always runs it through [`crate::i18n::fill`],
//! which leaves a template without `{}` untouched. It never assembles the
//! sentence itself, so a language can word it in any order. Chinese does not
//! inflect for number, so both members of a Chinese pair read the same apart
//! from the number they carry.
//!
//! **The update failure reasons** are the one place where copy arrives from
//! outside this component. `UpdateStage::Failed` carries a `String` built in
//! `auto_updater`/`update_installer`, where translating is not allowed (their
//! `Display` is a stable English description that also reaches the log). The
//! keys below give the frame of each of those sentences a translation; the
//! detail inside the frame — a hash, an OS error, a URL — stays exactly as the
//! failing layer wrote it.

zone! {
    /// See the module comment.
    HomeStrings {
        // ----- The Home page body -----
        enable_all_sounds: "Enable all sounds", "启用所有声音", "Activar todos los sonidos", "Tüm sesleri etkinleştir",
        sound_pack_editor: "Sound pack editor", "音效包编辑器", "Editor de paquetes de sonido", "Ses paketi düzenleyicisi",
        editor_open: "Open", "打开", "Abrir", "Aç",

        // ----- The weekly feature stats question -----
        // What the user agrees to: every language has to name the same data and
        // the same exclusions as the English text.
        feature_stats_title: "Help decide what to improve?", "帮助我们决定改进什么？", "¿Ayudas a decidir qué mejorar?", "Neyi geliştireceğimize karar vermemize yardımcı olur musunuz?",
        feature_stats_body: "Once a week, Mechvibes can send which features you use, such as Mood and its sounds, and which settings are on. It never sends your keystrokes, file names, sound pack names, device names or any ID.", "Mechvibes 可以每周发送一次你使用了哪些功能（例如“氛围”及其声音）以及开启了哪些设置。绝不发送你的按键、文件名、音效包名称、设备名称或任何 ID。", "Una vez por semana, Mechvibes puede enviar qué funciones usas, como Ambiente y sus sonidos, y qué ajustes están activados. Nunca envía tus pulsaciones, nombres de archivos, nombres de paquetes de sonido, nombres de dispositivos ni ningún ID.", "Mechvibes haftada bir kez, Ortam ve sesleri gibi hangi özellikleri kullandığınızı ve hangi ayarların açık olduğunu gönderebilir. Tuş vuruşlarınızı, dosya adlarını, ses paketi adlarını, cihaz adlarını veya herhangi bir kimliği asla göndermez.",
        feature_stats_no_thanks: "No thanks", "不用了", "No, gracias", "Hayır, teşekkürler",
        feature_stats_share: "Share", "共享", "Compartir", "Paylaş",

        // ----- The update banner -----
        update_now: "Update now", "立即更新", "Actualizar ahora", "Şimdi güncelle",
        update_downloading: "Downloading new version...", "正在下载新版本…", "Descargando la nueva versión…", "Yeni sürüm indiriliyor...",
        update_installing: "Installing...", "正在安装…", "Instalando…", "Yükleniyor...",
        // The version arrives already carrying its `v` from the call site: that
        // prefix is part of the version, not of the sentence.
        update_ready: "{} downloaded and verified.", "{} 已下载并校验。", "{} descargada y verificada.", "{} indirildi ve doğrulandı.",
        update_get_version: "Get {}", "获取 {}", "Obtener {}", "{} sürümünü indir",
        update_open_page: "Open download page", "打开下载页面", "Abrir la página de descarga", "İndirme sayfasını aç",

        // ----- Why the update failed -----
        // The three sentences `auto_updater` writes itself.
        update_failed_no_asset: "No installer asset in this release", "此版本没有安装程序文件", "Esta versión no incluye instalador", "Bu sürümde kurulum dosyası yok",
        update_failed_no_checksums: "This release has no published checksums; use the download page.", "此版本没有发布校验和，请使用下载页面。", "Esta versión no publica sumas de verificación; usa la página de descarga.", "Bu sürümün sağlama toplamları yayımlanmamış. İndirme sayfasını kullanın.",
        update_failed_checksum_discarded: "The downloaded installer failed verification and was discarded.", "下载的安装程序未通过校验，已被丢弃。", "El instalador descargado no pasó la verificación y se descartó.", "İndirilen kurulum dosyası doğrulanamadığı için silindi.",
        // `StageError`'s `Display` frames, re-stated here so the frame can be
        // read in the user's language while the detail inside it is not touched.
        update_failed_download: "Download failed: {}", "下载失败：{}", "Error de descarga: {}", "İndirme başarısız: {}",
        update_failed_checksum_unavailable: "Checksum unavailable: {}", "校验和不可用：{}", "Suma de verificación no disponible: {}", "Sağlama toplamı alınamadı: {}",
        update_failed_checksum_mismatch: "Checksum mismatch: expected {}, got {}", "校验和不匹配：期望 {}，实际 {}", "Suma de verificación distinta: se esperaba {}, se obtuvo {}", "Sağlama toplamı uyuşmuyor. Beklenen: {}, alınan: {}",
        update_failed_io: "I/O error: {}", "I/O 错误：{}", "Error de E/S: {}", "Giriş/çıkış hatası: {}",
        update_failed_unsupported: "Unsupported: {}", "不支持：{}", "No compatible: {}", "Desteklenmiyor: {}",

        // ----- Relative time, read by utils/time.rs -----
        // The thresholds are Rust's, in `format_relative_time_in`; only the
        // wording lives here. One pair per unit, the singular a finished
        // sentence and the plural a template.
        time_just_now: "Just now", "刚刚", "Ahora mismo", "Az önce",
        time_minute_one: "1 minute ago", "1 分钟前", "Hace 1 minuto", "1 dakika önce",
        time_minute_other: "{} minutes ago", "{} 分钟前", "Hace {} minutos", "{} dakika önce",
        time_hour_one: "1 hour ago", "1 小时前", "Hace 1 hora", "1 saat önce",
        time_hour_other: "{} hours ago", "{} 小时前", "Hace {} horas", "{} saat önce",
        time_day_one: "1 day ago", "1 天前", "Hace 1 día", "1 gün önce",
        time_day_other: "{} days ago", "{} 天前", "Hace {} días", "{} gün önce",
        time_week_one: "1 week ago", "1 周前", "Hace 1 semana", "1 hafta önce",
        time_week_other: "{} weeks ago", "{} 周前", "Hace {} semanas", "{} hafta önce",
        time_month_one: "1 month ago", "1 个月前", "Hace 1 mes", "1 ay önce",
        time_month_other: "{} months ago", "{} 个月前", "Hace {} meses", "{} ay önce",
        time_year_one: "1 year ago", "1 年前", "Hace 1 año", "1 yıl önce",
        time_year_other: "{} years ago", "{} 年前", "Hace {} años", "{} yıl önce",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{ fill, plural };

    /// English is the language the app already shipped in, so its text is a
    /// contract: this migration re-words nothing on screen. A translator editing
    /// the English column by accident fails here, next to the key, instead of in
    /// a screenshot nobody compares.
    #[test]
    fn english_keeps_the_text_the_page_already_had() {
        let expected = [
            ("enable_all_sounds", EN.enable_all_sounds, "Enable all sounds"),
            ("sound_pack_editor", EN.sound_pack_editor, "Sound pack editor"),
            ("editor_open", EN.editor_open, "Open"),
            ("feature_stats_title", EN.feature_stats_title, "Help decide what to improve?"),
            (
                "feature_stats_body",
                EN.feature_stats_body,
                "Once a week, Mechvibes can send which features you use, such as Mood and its sounds, and which settings are on. It never sends your keystrokes, file names, sound pack names, device names or any ID.",
            ),
            ("feature_stats_no_thanks", EN.feature_stats_no_thanks, "No thanks"),
            ("feature_stats_share", EN.feature_stats_share, "Share"),
            ("update_now", EN.update_now, "Update now"),
            ("update_downloading", EN.update_downloading, "Downloading new version..."),
            ("update_installing", EN.update_installing, "Installing..."),
            ("update_ready", EN.update_ready, "{} downloaded and verified."),
            ("update_get_version", EN.update_get_version, "Get {}"),
            ("update_open_page", EN.update_open_page, "Open download page"),
            ("update_failed_no_asset", EN.update_failed_no_asset, "No installer asset in this release"),
            (
                "update_failed_no_checksums",
                EN.update_failed_no_checksums,
                "This release has no published checksums; use the download page.",
            ),
            (
                "update_failed_checksum_discarded",
                EN.update_failed_checksum_discarded,
                "The downloaded installer failed verification and was discarded.",
            ),
            ("update_failed_download", EN.update_failed_download, "Download failed: {}"),
            (
                "update_failed_checksum_unavailable",
                EN.update_failed_checksum_unavailable,
                "Checksum unavailable: {}",
            ),
            (
                "update_failed_checksum_mismatch",
                EN.update_failed_checksum_mismatch,
                "Checksum mismatch: expected {}, got {}",
            ),
            ("update_failed_io", EN.update_failed_io, "I/O error: {}"),
            ("update_failed_unsupported", EN.update_failed_unsupported, "Unsupported: {}"),
            ("time_just_now", EN.time_just_now, "Just now"),
            ("time_minute_one", EN.time_minute_one, "1 minute ago"),
            ("time_minute_other", EN.time_minute_other, "{} minutes ago"),
            ("time_hour_one", EN.time_hour_one, "1 hour ago"),
            ("time_hour_other", EN.time_hour_other, "{} hours ago"),
            ("time_day_one", EN.time_day_one, "1 day ago"),
            ("time_day_other", EN.time_day_other, "{} days ago"),
            ("time_week_one", EN.time_week_one, "1 week ago"),
            ("time_week_other", EN.time_week_other, "{} weeks ago"),
            ("time_month_one", EN.time_month_one, "1 month ago"),
            ("time_month_other", EN.time_month_other, "{} months ago"),
            ("time_year_one", EN.time_year_one, "1 year ago"),
            ("time_year_other", EN.time_year_other, "{} years ago"),
        ];
        for (key, actual, shipped) in expected {
            assert_eq!(actual, shipped, "home.{key} changed text users already had");
        }
    }

    /// The singular member is a finished sentence and the plural one is a
    /// template, so `fill` must produce the same sentence from either when the
    /// count is 1. A language that inflects for number has to agree with itself
    /// here: this is what makes the formatter's "pick a member, then fill it"
    /// shape work without ever branching on the count to build the sentence.
    #[test]
    fn the_singular_member_is_already_a_whole_sentence() {
        for strings in [&EN, &ZH, &ES, &TR] {
            for (one, other) in [
                (strings.time_minute_one, strings.time_minute_other),
                (strings.time_hour_one, strings.time_hour_other),
                (strings.time_day_one, strings.time_day_other),
                (strings.time_week_one, strings.time_week_other),
                (strings.time_month_one, strings.time_month_other),
                (strings.time_year_one, strings.time_year_other),
            ] {
                assert_eq!(
                    fill(plural(one, other, 1), &[&1]),
                    one,
                    "the singular `{one}` is not what the pair says for 1"
                );
            }
        }
    }

    /// Chinese has no plural inflection, so its two members differ only in the
    /// number they carry — the plural template filled with 1 must read exactly
    /// like the singular. A translator who writes a different wording for the
    /// two halves of a Chinese pair fails here.
    #[test]
    fn chinese_does_not_inflect_for_number() {
        for (one, other) in [
            (ZH.time_minute_one, ZH.time_minute_other),
            (ZH.time_hour_one, ZH.time_hour_other),
            (ZH.time_day_one, ZH.time_day_other),
            (ZH.time_week_one, ZH.time_week_other),
            (ZH.time_month_one, ZH.time_month_other),
            (ZH.time_year_one, ZH.time_year_other),
        ] {
            assert_eq!(fill(other, &[&1]), one, "zh `{one}` / `{other}` inflect differently");
        }
    }

    /// The version arrives with its `v` from the call site, so both sentences
    /// have to read exactly as the banner did once it is filled in.
    #[test]
    fn the_version_sentences_still_read_as_shipped() {
        assert_eq!(fill(EN.update_get_version, &[&"v1.2.3"]), "Get v1.2.3");
        assert_eq!(fill(EN.update_ready, &[&"v1.2.3"]), "v1.2.3 downloaded and verified.");
    }
}
