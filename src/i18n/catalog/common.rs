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
        cancel: "Cancel", "取消", "Cancelar", "İptal", "취소",
        save: "Save", "保存", "Guardar", "Kaydet", "저장",
        delete: "Delete", "删除", "Eliminar", "Sil", "삭제",
        add: "Add", "添加", "Añadir", "Ekle", "추가",
        close: "Close", "关闭", "Cerrar", "Kapat", "닫기",
        rename: "Rename", "重命名", "Renombrar", "Yeniden adlandır", "이름 변경",
        refresh: "Refresh", "刷新", "Actualizar", "Yenile", "새로 고침",
        retry: "Retry", "重试", "Reintentar", "Tekrar dene", "다시 시도",
        unknown: "Unknown", "未知", "Desconocido", "Bilinmiyor", "알 수 없음",
        error: "Error", "错误", "Error", "Hata", "오류",
        undo: "Undo", "撤销", "Deshacer", "Geri al", "실행 취소",
        // The fill controls: a shape is either a solid colour or an image, and
        // the same two words label that choice on every screen that has one.
        color: "Color", "颜色", "Color", "Renk", "색상",
        image: "Image", "图片", "Imagen", "Görsel", "이미지",
        pick_a_color: "Pick a color", "选择颜色", "Elige un color", "Renk seç", "색상 선택",
        pick_an_image: "Pick an image", "选择图片", "Elige una imagen", "Görsel seç", "이미지 선택",
        // The macOS MechvibesDX cleanup question: asked once at first start,
        // outside any component, so it reads the saved language directly.
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        mechvibesdx_cleanup_question: "MechvibesDX is now Mechvibes, and the old MechvibesDX app is still in your Applications folder.\n\nMove it to the Trash? Your settings and sound packs stay.", "MechvibesDX 现已更名为 Mechvibes，旧的 MechvibesDX 应用仍在你的“应用程序”文件夹中。\n\n要移到废纸篓吗？你的设置和音效包会保留。", "MechvibesDX ahora es Mechvibes, y la app MechvibesDX anterior sigue en tu carpeta Aplicaciones.\n\n¿La muevo a la Papelera? Tus ajustes y paquetes de sonido se quedan.", "MechvibesDX artık Mechvibes adını taşıyor. Eski MechvibesDX uygulaması hâlâ Uygulamalar klasörünüzde.\n\nÇöp Sepeti’ne taşınsın mı? Ayarlarınız ve ses paketleriniz korunacak.", "MechvibesDX의 이름이 Mechvibes로 변경되었습니다. 이전 MechvibesDX 앱은 응용 프로그램 폴더에 남아 있습니다.\n\n이전 앱을 휴지통으로 옮길까요? 설정과 사운드 팩은 그대로 유지됩니다.",
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        mechvibesdx_cleanup_failed: "Mechvibes could not move the old app. You can drag MechvibesDX from your Applications folder to the Trash.", "Mechvibes 无法移动旧应用。你可以把 MechvibesDX 从“应用程序”文件夹拖到废纸篓。", "Mechvibes no pudo mover la app anterior. Puedes arrastrar MechvibesDX de tu carpeta Aplicaciones a la Papelera.", "Mechvibes eski uygulamayı taşıyamadı. MechvibesDX’i Uygulamalar klasöründen Çöp Sepeti’ne sürükleyebilirsiniz.", "Mechvibes가 이전 앱을 옮길 수 없습니다. 응용 프로그램 폴더에서 MechvibesDX를 휴지통으로 끌어다 놓으세요.",
        // The Windows WebView2 notice: shown before the window exists, when the
        // runtime that draws it is missing, so it reads the saved language
        // directly. Both `{}` are the app name.
        #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
        webview2_missing_question: "{} needs Microsoft Edge WebView2 Runtime to show its window, and it is not installed on this PC.\n\nDownload it from Microsoft now? When it is installed, open {} again.", "{} 需要 Microsoft Edge WebView2 Runtime 才能显示窗口，但这台电脑上没有安装。\n\n现在从 Microsoft 下载吗？安装完成后，请重新打开 {}。", "{} necesita Microsoft Edge WebView2 Runtime para mostrar su ventana, y no está instalado en este PC.\n\n¿Descargarlo ahora desde Microsoft? Cuando esté instalado, vuelve a abrir {}.", "{} penceresini görüntülemek için gereken Microsoft Edge WebView2 Runtime bu bilgisayarda yüklü değil.\n\nŞimdi Microsoft’tan indirilsin mi? Yükleme tamamlanınca {} uygulamasını yeniden açın.", "{} 앱의 창을 표시하려면 Microsoft Edge WebView2 Runtime이 필요하지만, 이 PC에 설치되어 있지 않습니다.\n\n지금 Microsoft에서 다운로드할까요? 설치한 후 {} 앱을 다시 열어 주세요.",
    }
}
