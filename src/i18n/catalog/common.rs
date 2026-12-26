//! Words that more than one screen uses: the buttons and labels that would
//! otherwise be translated three times with three different spellings.

zone! {
    /// Buttons, dialog actions and one-word labels shared across screens.
    ///
    /// A word that only one screen uses belongs in that screen's zone, not here.
    ///
    /// **Only keys something reads.** A speculative entry is dead weight that the
    /// compiler reports as an unused field, and that warning is how this feature
    /// verifies coverage: a key nobody reads means a screen that still holds a
    /// literal.
    CommonStrings {
        cancel: "Cancel", "取消", "Cancelar", "İptal", "Abbrechen",
        save: "Save", "保存", "Guardar", "Kaydet", "Speichern",
        delete: "Delete", "删除", "Eliminar", "Sil", "Löschen",
        add: "Add", "添加", "Añadir", "Ekle", "Hinzufügen",
        close: "Close", "关闭", "Cerrar", "Kapat", "Schließen",
        rename: "Rename", "重命名", "Renombrar", "Yeniden adlandır", "Umbenennen",
        refresh: "Refresh", "刷新", "Actualizar", "Yenile", "Aktualisieren",
        retry: "Retry", "重试", "Reintentar", "Tekrar dene", "Erneut versuchen",
        unknown: "Unknown", "未知", "Desconocido", "Bilinmiyor", "Unbekannt",
        error: "Error", "错误", "Error", "Hata", "Fehler",
        undo: "Undo", "撤销", "Deshacer", "Geri al", "Rückgängig",
        // The fill controls: a shape is either a solid colour or an image, and
        // the same two words label that choice on every screen that has one.
        color: "Color", "颜色", "Color", "Renk", "Farbe",
        image: "Image", "图片", "Imagen", "Görsel", "Bild",
        pick_a_color: "Pick a color", "选择颜色", "Elige un color", "Renk seç", "Farbe wählen",
        pick_an_image: "Pick an image", "选择图片", "Elige una imagen", "Görsel seç", "Bild wählen",
        // The macOS MechvibesDX cleanup question: asked once at first start,
        // outside any component, so it reads the saved language directly.
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        mechvibesdx_cleanup_question: "MechvibesDX is now Mechvibes, and the old MechvibesDX app is still in your Applications folder.\n\nMove it to the Trash? Your settings and sound packs stay.", "MechvibesDX 现已更名为 Mechvibes，旧的 MechvibesDX 应用仍在你的“应用程序”文件夹中。\n\n要移到废纸篓吗？你的设置和音效包会保留。", "MechvibesDX ahora es Mechvibes, y la app MechvibesDX anterior sigue en tu carpeta Aplicaciones.\n\n¿La muevo a la Papelera? Tus ajustes y paquetes de sonido se quedan.", "MechvibesDX artık Mechvibes adını taşıyor. Eski MechvibesDX uygulaması hâlâ Uygulamalar klasörünüzde.\n\nÇöp Sepeti’ne taşınsın mı? Ayarlarınız ve ses paketleriniz korunacak.", "MechvibesDX heißt jetzt Mechvibes. Die alte App MechvibesDX liegt noch im Ordner „Programme“.\n\nIn den Papierkorb verschieben? Deine Einstellungen und Soundpakete bleiben erhalten.",
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        mechvibesdx_cleanup_failed: "Mechvibes could not move the old app. You can drag MechvibesDX from your Applications folder to the Trash.", "Mechvibes 无法移动旧应用。你可以把 MechvibesDX 从“应用程序”文件夹拖到废纸篓。", "Mechvibes no pudo mover la app anterior. Puedes arrastrar MechvibesDX de tu carpeta Aplicaciones a la Papelera.", "Mechvibes eski uygulamayı taşıyamadı. MechvibesDX’i Uygulamalar klasöründen Çöp Sepeti’ne sürükleyebilirsiniz.", "Mechvibes konnte die alte App nicht verschieben. Ziehe MechvibesDX aus dem Ordner „Programme“ in den Papierkorb.",
        // The Windows WebView2 notice: shown before the window exists, when the
        // runtime that draws it is missing, so it reads the saved language
        // directly. Both `{}` are the app name.
        #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
        webview2_missing_question: "{} needs Microsoft Edge WebView2 Runtime to show its window, and it is not installed on this PC.\n\nDownload it from Microsoft now? When it is installed, open {} again.", "{} 需要 Microsoft Edge WebView2 Runtime 才能显示窗口，但这台电脑上没有安装。\n\n现在从 Microsoft 下载吗？安装完成后，请重新打开 {}。", "{} necesita Microsoft Edge WebView2 Runtime para mostrar su ventana, y no está instalado en este PC.\n\n¿Descargarlo ahora desde Microsoft? Cuando esté instalado, vuelve a abrir {}.", "{} penceresini görüntülemek için gereken Microsoft Edge WebView2 Runtime bu bilgisayarda yüklü değil.\n\nŞimdi Microsoft’tan indirilsin mi? Yükleme tamamlanınca {} uygulamasını yeniden açın.", "{} benötigt Microsoft Edge WebView2 Runtime, um sein Fenster anzuzeigen. Die Laufzeitumgebung fehlt auf diesem PC.\n\nJetzt von Microsoft herunterladen? Öffne {} nach der Installation erneut.",
    }
}
