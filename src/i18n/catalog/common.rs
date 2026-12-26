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
        cancel: "Cancel", "取消", "Cancelar", "İptal", "Annuler",
        save: "Save", "保存", "Guardar", "Kaydet", "Enregistrer",
        delete: "Delete", "删除", "Eliminar", "Sil", "Supprimer",
        add: "Add", "添加", "Añadir", "Ekle", "Ajouter",
        close: "Close", "关闭", "Cerrar", "Kapat", "Fermer",
        rename: "Rename", "重命名", "Renombrar", "Yeniden adlandır", "Renommer",
        refresh: "Refresh", "刷新", "Actualizar", "Yenile", "Actualiser",
        retry: "Retry", "重试", "Reintentar", "Tekrar dene", "Réessayer",
        unknown: "Unknown", "未知", "Desconocido", "Bilinmiyor", "Inconnu",
        error: "Error", "错误", "Error", "Hata", "Erreur",
        undo: "Undo", "撤销", "Deshacer", "Geri al", "Annuler la modification",
        // The fill controls: a shape is either a solid colour or an image, and
        // the same two words label that choice on every screen that has one.
        color: "Color", "颜色", "Color", "Renk", "Couleur",
        image: "Image", "图片", "Imagen", "Görsel", "Image",
        pick_a_color: "Pick a color", "选择颜色", "Elige un color", "Renk seç", "Choisir une couleur",
        pick_an_image: "Pick an image", "选择图片", "Elige una imagen", "Görsel seç", "Choisir une image",
        // The macOS MechvibesDX cleanup question: asked once at first start,
        // outside any component, so it reads the saved language directly.
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        mechvibesdx_cleanup_question: "MechvibesDX is now Mechvibes, and the old MechvibesDX app is still in your Applications folder.\n\nMove it to the Trash? Your settings and sound packs stay.", "MechvibesDX 现已更名为 Mechvibes，旧的 MechvibesDX 应用仍在你的“应用程序”文件夹中。\n\n要移到废纸篓吗？你的设置和音效包会保留。", "MechvibesDX ahora es Mechvibes, y la app MechvibesDX anterior sigue en tu carpeta Aplicaciones.\n\n¿La muevo a la Papelera? Tus ajustes y paquetes de sonido se quedan.", "MechvibesDX artık Mechvibes adını taşıyor. Eski MechvibesDX uygulaması hâlâ Uygulamalar klasörünüzde.\n\nÇöp Sepeti’ne taşınsın mı? Ayarlarınız ve ses paketleriniz korunacak.", "MechvibesDX s’appelle désormais Mechvibes. L’ancienne application MechvibesDX est toujours dans votre dossier Applications.\n\nLa placer dans la corbeille ? Vos paramètres et packs de sons seront conservés.",
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        mechvibesdx_cleanup_failed: "Mechvibes could not move the old app. You can drag MechvibesDX from your Applications folder to the Trash.", "Mechvibes 无法移动旧应用。你可以把 MechvibesDX 从“应用程序”文件夹拖到废纸篓。", "Mechvibes no pudo mover la app anterior. Puedes arrastrar MechvibesDX de tu carpeta Aplicaciones a la Papelera.", "Mechvibes eski uygulamayı taşıyamadı. MechvibesDX’i Uygulamalar klasöründen Çöp Sepeti’ne sürükleyebilirsiniz.", "Mechvibes n’a pas pu déplacer l’ancienne application. Vous pouvez faire glisser MechvibesDX du dossier Applications vers la corbeille.",
        // The Windows WebView2 notice: shown before the window exists, when the
        // runtime that draws it is missing, so it reads the saved language
        // directly. Both `{}` are the app name.
        #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
        webview2_missing_question: "{} needs Microsoft Edge WebView2 Runtime to show its window, and it is not installed on this PC.\n\nDownload it from Microsoft now? When it is installed, open {} again.", "{} 需要 Microsoft Edge WebView2 Runtime 才能显示窗口，但这台电脑上没有安装。\n\n现在从 Microsoft 下载吗？安装完成后，请重新打开 {}。", "{} necesita Microsoft Edge WebView2 Runtime para mostrar su ventana, y no está instalado en este PC.\n\n¿Descargarlo ahora desde Microsoft? Cuando esté instalado, vuelve a abrir {}.", "{} penceresini görüntülemek için gereken Microsoft Edge WebView2 Runtime bu bilgisayarda yüklü değil.\n\nŞimdi Microsoft’tan indirilsin mi? Yükleme tamamlanınca {} uygulamasını yeniden açın.", "{} a besoin de Microsoft Edge WebView2 Runtime pour afficher sa fenêtre. Ce composant manque sur ce PC.\n\nLe télécharger depuis Microsoft ? Une fois installé, ouvrez à nouveau {}.",
    }
}
