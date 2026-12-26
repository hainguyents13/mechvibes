//! The application shell: the window title bar, the header, the volume slider,
//! the app-info panel and the small pieces every page is built from.
//!
//! `header.rs` has no text of its own (it only injects CSS) and `logo.rs` draws
//! the "Mechvibes" wordmark from a constant: a brand is not a translation, so
//! neither contributes a key here.
//!
//! Punctuation around a value stays at the call site, not in the catalog: the
//! space after `Volume`, the `%` after the number and the `:` after a label are
//! layout, and an editor trimming trailing whitespace must not be able to change
//! what the user sees.
//!
//! `zone!` takes one entry per line, so the three languages of a long sentence
//! sit side by side on a wide line rather than wrapped onto three.

zone! {
    /// See the module comment.
    ChromeStrings {
        // Title bar. `Minimize`, `Hide to tray` and `Quit` are tooltips, and the
        // bar has no room to spare: keep these to one short word or phrase.
        new_version_available: "New version {} available!", "新版本 {} 可用！", "¡Nueva versión {} disponible!", "Yeni sürüm {} çıktı!", "Διαθέσιμη νέα έκδοση {}!",
        minimize: "Minimize", "最小化", "Minimizar", "Simge durumuna küçült", "Ελαχιστοποίηση",
        hide_to_tray: "Hide to tray", "隐藏到托盘", "Ocultar en la bandeja", "Sistem tepsisine gizle", "Απόκρυψη στην περιοχή ειδοποιήσεων",
        quit: "Quit", "退出", "Salir", "Çıkış", "Έξοδος",

        // Volume slider.
        volume: "Volume", "音量", "Volumen", "Ses düzeyi", "Ένταση",
        mute: "Mute", "静音", "Silenciar", "Sesi kapat", "Σίγαση",
        unmute: "Unmute", "取消静音", "Reactivar sonido", "Sesi aç", "Κατάργηση σίγασης",

        // The app-info panel. `OS` and `Arch` are abbreviations, not identifiers:
        // each language shortens them its own way, so they are translated too.
        application_paths: "Application Paths", "应用路径", "Rutas de la aplicación", "Uygulama yolları", "Διαδρομές εφαρμογής",
        executable: "Executable", "可执行文件", "Ejecutable", "Çalıştırılabilir dosya", "Εκτελέσιμο αρχείο",
        working_dir: "Working Dir", "工作目录", "Directorio de trabajo", "Çalışma dizini", "Κατάλογος εργασίας",
        file_system_status: "File System Status", "文件系统状态", "Estado del sistema de archivos", "Dosya sistemi durumu", "Κατάσταση συστήματος αρχείων",
        system_info: "System info", "系统信息", "Información del sistema", "Sistem bilgileri", "Πληροφορίες συστήματος",
        os: "OS", "操作系统", "SO", "İşletim sistemi", "Λειτουργικό σύστημα",
        arch: "Arch", "架构", "Arquitectura", "Mimari", "Αρχιτεκτονική",
        open_app_directory: "Open app directory", "打开应用目录", "Abrir la carpeta de la app", "Uygulama klasörünü aç", "Άνοιγμα φακέλου εφαρμογής",

        // The Debug section's log viewer.
        debug_log_blurb: "Recent activity from the app. Installed builds have no console, so this is where log lines go. They are also saved to a log file on this device, and nothing leaves your device unless you send it.", "应用最近的活动记录。安装版没有控制台，日志就出现在这里。日志也会保存到本机的日志文件中，除非你自己发送，否则不会离开你的设备。", "Actividad reciente de la app. Las versiones instaladas no tienen consola, así que aquí van las líneas de registro. También se guardan en un archivo de registro en este equipo, y nada sale de tu equipo salvo que lo envíes tú.", "Uygulamanın son etkinlikleri burada görünür. Kurulu sürümlerde konsol olmadığı için günlük kayıtları burada gösterilir. Kayıtlar ayrıca bu cihazda bir dosyaya kaydedilir. Siz göndermedikçe hiçbir veri cihazınızdan çıkmaz.", "Πρόσφατη δραστηριότητα της εφαρμογής. Οι εγκατεστημένες εκδόσεις δεν έχουν κονσόλα, οπότε οι καταγραφές εμφανίζονται εδώ. Αποθηκεύονται επίσης σε ένα αρχείο σε αυτή τη συσκευή. Τα δεδομένα παραμένουν στη συσκευή σας, εκτός αν τα στείλετε εσείς.",
        // The log files on disk. `last-run.log` is a file name, not a word.
        log_files_blurb: "Each run is also saved in this folder, the last {} runs. If the window ever opens blank, send last-run.log from here.", "每次运行的日志也会保存在这个文件夹中，保留最近 {} 次。如果窗口打开后一片空白，请发送这里的 last-run.log。", "Cada ejecución también se guarda en esta carpeta (las últimas {}). Si la ventana se abre en blanco, envía el archivo last-run.log de aquí.", "Son {} oturumun günlükleri de bu klasörde saklanır. Pencere boş açılırsa buradaki last-run.log dosyasını gönderin.", "Σε αυτόν τον φάκελο αποθηκεύονται και οι καταγραφές από τις {} τελευταίες εκκινήσεις. Αν το παράθυρο ανοίξει κενό, στείλτε το αρχείο last-run.log από αυτόν τον φάκελο.",
        open_log_folder: "Open log folder", "打开日志文件夹", "Abrir la carpeta de registros", "Günlük klasörünü aç", "Άνοιγμα φακέλου καταγραφών",
        // Safe mode: the window drawn without the GPU after it failed to draw.
        safe_mode_on: "Safe mode is on: the window is drawn without the graphics card.", "安全模式已开启：窗口不使用显卡绘制。", "El modo seguro está activado: la ventana se dibuja sin la tarjeta gráfica.", "Güvenli mod açık. Pencere görüntülenirken ekran kartı kullanılmıyor.", "Η ασφαλής λειτουργία είναι ενεργή. Το παράθυρο εμφανίζεται χωρίς χρήση της κάρτας γραφικών.",
        safe_mode_turn_off: "Use the graphics card again", "重新使用显卡", "Volver a usar la tarjeta gráfica", "Ekran kartını yeniden kullan", "Χρήση της κάρτας γραφικών ξανά",
        safe_mode_turned_off: "The next start uses the graphics card again.", "下次启动时将重新使用显卡。", "El próximo inicio volverá a usar la tarjeta gráfica.", "Bir sonraki açılışta ekran kartı yeniden kullanılacak.", "Στην επόμενη εκκίνηση θα χρησιμοποιηθεί ξανά η κάρτα γραφικών.",
        safe_mode_turn_off_failed: "Could not turn safe mode off: {}", "无法关闭安全模式：{}", "No se pudo desactivar el modo seguro: {}", "Güvenli mod kapatılamadı: {}", "Δεν ήταν δυνατή η απενεργοποίηση της ασφαλούς λειτουργίας: {}",
        no_log_lines: "No log lines captured yet.", "尚未捕获到日志。", "Todavía no se ha capturado ninguna línea de registro.", "Henüz günlük kaydı yok.", "Δεν υπάρχουν ακόμη καταγραφές.",
        export_logs: "Export logs", "导出日志", "Exportar registros", "Günlükleri dışa aktar", "Εξαγωγή καταγραφών",
        // Two counts and no noun that inflects for number in any of the three
        // languages, so this is one template with two placeholders rather than a
        // `_one` / `_other` pair.
        log_counts: "{} shown, {} kept", "已显示 {} 条，共保留 {} 条", "{} visibles, {} en memoria", "Gösterilen: {} · Saklanan: {}", "Εμφανίζονται: {}, διατηρούνται: {}",
        log_saved: "Log file saved.", "日志文件已保存。", "Archivo de registro guardado.", "Günlük dosyası kaydedildi.", "Το αρχείο καταγραφής αποθηκεύτηκε.",
        log_save_failed: "Could not save the log file: {}", "无法保存日志文件：{}", "No se pudo guardar el archivo de registro: {}", "Günlük dosyası kaydedilemedi: {}", "Δεν ήταν δυνατή η αποθήκευση του αρχείου καταγραφής: {}",
        verbose_logging: "Verbose logging", "详细日志", "Registro detallado", "Ayrıntılı günlük kaydı", "Αναλυτική καταγραφή",
        verbose_logging_description: "Adds per-keystroke timing lines, useful for latency reports. Key identities are always masked. Resets to off every time the app starts.", "增加每次按键的耗时记录，便于分析延迟问题。按键标识始终会被遮蔽。每次启动应用后都会恢复为关闭状态。", "Añade tiempos por pulsación, útiles para informes de latencia. Las teclas siempre van enmascaradas. Vuelve a desactivarse cada vez que arranca la app.", "Gecikme sorunlarını bildirmeyi kolaylaştırmak için her tuş vuruşunun zamanlamasını kaydeder. Hangi tuşa basıldığı her zaman gizlenir. Uygulama her açıldığında bu seçenek kapanır.", "Καταγράφει τον χρόνο κάθε πατήματος πλήκτρου για τη διάγνωση καθυστερήσεων. Τα στοιχεία για το ποια πλήκτρα πατήθηκαν παραμένουν πάντα κρυφά. Η επιλογή απενεργοποιείται σε κάθε εκκίνηση της εφαρμογής.",

        // The notice toasts.
        show_file: "Show file", "显示文件", "Mostrar archivo", "Dosyayı göster", "Εμφάνιση αρχείου",

        // The image field. The dialog action it shares with other screens
        // (`pick_an_image`) lives in `common`.
        paste_image_link: "Paste an image link", "粘贴图片链接", "Pega un enlace de imagen", "Görsel bağlantısını yapıştırın", "Επικολλήστε έναν σύνδεσμο εικόνας",
        images_filter: "Images", "图片", "Imágenes", "Görseller", "Εικόνες",
        image_unusable: "Could not use this image. Try another one.", "无法使用这张图片，请换一张。", "No se pudo usar esta imagen. Prueba con otra.", "Bu görsel kullanılamadı. Başka bir görsel deneyin.", "Δεν ήταν δυνατή η χρήση αυτής της εικόνας. Δοκιμάστε κάποια άλλη.",
        image_hint: "Pick an image, or paste a web link", "选择一张图片，或粘贴网页链接", "Elige una imagen o pega un enlace web", "Bir görsel seçin veya web bağlantısı yapıştırın", "Επιλέξτε μια εικόνα ή επικολλήστε έναν σύνδεσμο",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// English is the language the app already shipped in, so these labels are a
    /// contract: this migration re-words nothing on screen. A translator editing
    /// the English column by accident fails here, next to the key, instead of in
    /// a screenshot nobody compares.
    #[test]
    fn english_keeps_the_words_the_shell_already_had() {
        let expected = [
            ("minimize", EN.minimize, "Minimize"),
            ("hide_to_tray", EN.hide_to_tray, "Hide to tray"),
            ("quit", EN.quit, "Quit"),
            ("volume", EN.volume, "Volume"),
            ("mute", EN.mute, "Mute"),
            ("unmute", EN.unmute, "Unmute"),
            ("application_paths", EN.application_paths, "Application Paths"),
            ("executable", EN.executable, "Executable"),
            ("working_dir", EN.working_dir, "Working Dir"),
            ("file_system_status", EN.file_system_status, "File System Status"),
            ("system_info", EN.system_info, "System info"),
            ("os", EN.os, "OS"),
            ("arch", EN.arch, "Arch"),
            ("open_app_directory", EN.open_app_directory, "Open app directory"),
            ("no_log_lines", EN.no_log_lines, "No log lines captured yet."),
            ("export_logs", EN.export_logs, "Export logs"),
            ("log_saved", EN.log_saved, "Log file saved."),
            ("verbose_logging", EN.verbose_logging, "Verbose logging"),
            ("show_file", EN.show_file, "Show file"),
            ("paste_image_link", EN.paste_image_link, "Paste an image link"),
            ("images_filter", EN.images_filter, "Images"),
            ("image_unusable", EN.image_unusable, "Could not use this image. Try another one."),
            ("image_hint", EN.image_hint, "Pick an image, or paste a web link"),
        ];
        for (key, actual, shipped) in expected {
            assert_eq!(actual, shipped, "chrome.{key} changed the text users already had");
        }
    }

    /// The two templates carry their placeholder in a sentence the shell shows
    /// with a value filled in; a reworded English column that drops the `{}` would
    /// silently stop showing the version or the counts.
    #[test]
    fn english_templates_keep_their_placeholders() {
        assert_eq!(EN.new_version_available, "New version {} available!");
        assert_eq!(EN.log_counts, "{} shown, {} kept");
        assert_eq!(EN.log_save_failed, "Could not save the log file: {}");
    }
}
