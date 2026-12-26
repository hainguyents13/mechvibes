//! Customize: the page, its four tabs and the dialogs they open.
//!
//! **Theme names are content, the theme *mode* is copy.** `Light`, `Dark` and
//! `System` are the app's own words for the three looks it ships with, so they
//! are catalog keys here. Every other built-in name (`Cupcake`, `Dracula`, …) is
//! a DaisyUI identifier: it names a theme in files people share and in the CSS
//! the app ships, so it is written the same in every language and is never a
//! key. `theme_mode_*` is what a `format!("{:?}", …)` became.
//!
//! **A word's position is part of its key.** `text` is the logo's text colour,
//! a standalone label; `color_text` is the same English word inside the list of
//! theme colours a logo colour can follow. Spanish lower-cases a word inside a
//! sentence and capitalises a label, and Chinese does not capitalise at all, so
//! one key per position is what keeps both right without touching case at
//! runtime.

zone! {
    /// The Customize page, its tabs, and every dialog behind them.
    CustomizeStrings {
        // ---- The page ----
        page_title: "Customize", "自定义", "Personalizar", "Özelleştir", "꾸미기",
        page_subtitle: "Vibe it your way!", "按你的风格来！", "¡Dale tu estilo!", "Tarzınızı yansıtın!", "내 취향대로 꾸며 보세요!",

        // ---- The tabs ----
        tab_themes: "Themes", "主题", "Temas", "Temalar", "테마",
        tab_colors: "Colors", "颜色", "Colores", "Renkler", "색상",
        tab_logo: "Logo", "标志", "Logotipo", "Logo", "로고",
        tab_background: "Background", "背景", "Fondo", "Arka plan", "배경",

        // ---- The theme on screen ----
        share: "Share", "分享", "Compartir", "Paylaş", "공유",
        import_theme: "Import", "导入", "Importar", "İçe aktar", "가져오기",
        find_more: "Find more", "发现更多", "Ver más", "Tema bul", "더 찾아보기",
        theme_mode_light: "Light", "浅色", "Claro", "Açık", "라이트",
        theme_mode_dark: "Dark", "深色", "Oscuro", "Koyu", "다크",
        theme_mode_system: "System", "跟随系统", "Sistema", "Sistem", "시스템 설정 따르기",

        // ---- The Themes tab ----
        themes_intro: "A theme is a whole look: colors, logo and background. Put one on, then change any part in the Colors, Logo and Background tabs.",
        "主题是一整套外观：颜色、标志和背景。先套用一个主题，再到颜色、标志和背景标签页里调整任意部分。",
        "Un tema es un aspecto completo: colores, logotipo y fondo. Pon uno y luego cambia lo que quieras en las pestañas Colores, Logotipo y Fondo.",
        "Tema, renkleri, logoyu ve arka planı bir araya getirir. Temayı uyguladıktan sonra Renkler, Logo ve Arka plan sekmelerinden istediğiniz öğeyi değiştirebilirsiniz.",
        "테마는 색상, 로고, 배경을 한 번에 바꿉니다. 테마를 적용한 다음 색상, 로고, 배경 탭에서 각 항목을 원하는 대로 바꿀 수 있습니다.",
        themes_file_hint_double_click: "Got a theme file? Double-click it, or drop it on this window.",
        "有主题文件？双击它，或把它拖到此窗口。",
        "¿Tienes un archivo de tema? Haz doble clic en él o arrástralo a esta ventana.",
        "Tema dosyanız varsa çift tıklayın veya bu pencereye sürükleyip bırakın.",
        "테마 파일이 있나요? 파일을 두 번 클릭하거나 이 창에 끌어다 놓으세요.",
        themes_file_hint_drop: "Got a theme file? Drop it on this window, or use Import.",
        "有主题文件？把它拖到此窗口，或使用“导入”。",
        "¿Tienes un archivo de tema? Arrástralo a esta ventana o usa Importar.",
        "Tema dosyanız varsa bu pencereye sürükleyip bırakın veya İçe aktar’ı seçin.",
        "테마 파일이 있나요? 이 창에 끌어다 놓거나 가져오기를 사용하세요.",
        group_ready_made: "Ready-made", "预设", "Prediseñados", "Hazır temalar", "기본 제공",
        group_my_themes: "My themes", "我的主题", "Mis temas", "Temalarım", "내 테마",
        group_installed: "Installed", "已安装", "Instalados", "Yüklü", "설치됨",
        default_look_is_on: "Default look is on.", "已启用默认外观。", "El aspecto predeterminado está activo.", "Varsayılan görünüm etkin.", "기본 테마를 사용 중입니다.",
        themes_made_by_others: "Themes made by other people", "其他人制作的主题", "Temas creados por otras personas", "Topluluk temaları", "다른 사용자가 만든 테마",
        delete_title: "Delete {}?", "删除 {}？", "¿Eliminar {}?", "“{}” silinsin mi?", "{} 테마를 삭제할까요?",
        delete_message: "This cannot be undone.", "此操作无法撤销。", "Esto no se puede deshacer.", "Bu işlem geri alınamaz.", "이 작업은 되돌릴 수 없습니다.",

        // ---- A card's menu ----
        duplicate: "Duplicate", "创建副本", "Duplicar", "Kopyasını oluştur", "복제",
        more: "More", "更多", "Más", "Diğer seçenekler", "더 보기",
        more_for: "More for {}", "{} 的更多操作", "Más opciones para {}", "“{}” için diğer seçenekler", "{} 테마 옵션 더 보기",

        // ---- The Colors tab ----
        colors_intro: "Pick the app colors, or make your own",
        "选择应用的颜色，或创建自己的颜色",
        "Elige los colores de la app o crea los tuyos",
        "Uygulamanın renklerini seçin veya kendi renklerinizi oluşturun",
        "앱 색상을 고르거나 나만의 색상을 만드세요",
        colors_ready_made: "Ready-made colors", "预设颜色", "Colores prediseñados", "Hazır renkler", "기본 색상",
        colors_mine: "My colors", "我的颜色", "Mis colores", "Renklerim", "내 색상",
        colors_none_yet: "You have not made any colors yet",
        "你还没有创建任何颜色",
        "Todavía no has creado ningún color",
        "Henüz kendi renklerinizi oluşturmadınız",
        "아직 만든 색상이 없습니다",
        edit: "Edit", "编辑", "Editar", "Düzenle", "편집",
        new_colors: "New colors", "新建颜色", "Colores nuevos", "Yeni renkler", "새 색상",
        colors_in_use: "These colors belong to the theme you are using. Pick other colors first, then delete them.",
        "这些颜色属于你正在使用的主题。请先选择其他颜色，再删除它们。",
        "Estos colores pertenecen al tema que estás usando. Elige otros colores primero y luego elimínalos.",
        "Bu renkler etkin temaya ait. Silmek için önce başka renkler seçin.",
        "현재 테마에서 사용 중인 색상입니다. 먼저 다른 색상을 선택한 후 삭제하세요.",

        // ---- The colors editor ----
        name_first: "Give it a name first.", "请先输入名称。", "Primero ponle un nombre.", "Önce bir ad verin.", "먼저 이름을 입력하세요.",
        colors_no_colors: "There are no colors here. Each line should look like --color-primary: #3b82f6;",
        "这里没有颜色。每一行应形如 --color-primary: #3b82f6;",
        "Aquí no hay colores. Cada línea debería verse así: --color-primary: #3b82f6;",
        "Burada renk yok. Her satır şu biçimde olmalı: --color-primary: #3b82f6;",
        "색상이 없습니다. 각 줄은 --color-primary: #3b82f6; 형식이어야 합니다.",
        colors_some_lines_left_out: "Some lines were left out because they are not colors.",
        "有些行被忽略，因为它们不是颜色。",
        "Algunas líneas se omitieron porque no son colores.",
        "Renk tanımlamayan satırlar atlandı.",
        "색상이 아닌 줄은 제외했습니다.",
        edit_colors: "Edit colors", "编辑颜色", "Editar colores", "Renkleri düzenle", "색상 편집",
        name: "Name", "名称", "Nombre", "Ad", "이름",
        colors_name_placeholder: "My colors", "我的颜色", "Mis colores", "Renklerim", "내 색상",
        colors_code_legend: "Color code (advanced)", "颜色代码（高级）", "Código de color (avanzado)", "Renk kodu (gelişmiş)", "색상 코드(고급)",
        colors_code_help: "Change the values after each colon. Each line is one color.",
        "修改每个冒号后面的值。每一行代表一种颜色。",
        "Cambia los valores después de cada dos puntos. Cada línea es un color.",
        "İki noktadan sonraki değerleri değiştirin. Her satır bir renktir.",
        "콜론 뒤의 값을 바꾸세요. 한 줄에 색상 하나를 입력합니다.",

        // ---- The rename dialog ----
        rename_theme_title: "Rename theme", "重命名主题", "Renombrar tema", "Temayı yeniden adlandır", "테마 이름 변경",

        // ---- The Background tab ----
        use_my_background: "Use my own background", "使用我自己的背景", "Usar mi propio fondo", "Kendi arka planımı kullan", "사용자 지정 배경 사용",
        background_field: "Background", "背景", "Fondo", "Arka plan", "배경",

        // ---- The Logo tab ----
        use_my_logo: "Use my own logo", "使用我自己的标志", "Usar mi propio logotipo", "Kendi logomu kullan", "사용자 지정 로고 사용",
        sound_on: "Sound on", "有声", "Con sonido", "Ses açık", "소리 켜짐",
        sound_off: "Sound off", "静音", "Sin sonido", "Ses kapalı", "소리 꺼짐",
        border: "Border", "边框", "Borde", "Kenarlık", "테두리",
        text: "Text", "文字", "Texto", "Metin", "텍스트",
        shadow: "Shadow", "阴影", "Sombra", "Gölge", "그림자",
        logo_background: "Logo background", "标志背景", "Fondo del logotipo", "Logo arka planı", "로고 배경",
        logo_muted_background: "Logo background when sound is off",
        "静音时的标志背景",
        "Fondo del logotipo sin sonido",
        "Ses kapalıyken logo arka planı",
        "소리가 꺼졌을 때 로고 배경",
        logo_fade_when_muted: "Fade the logo when sound is off", "静音时淡化标志", "Atenuar el logotipo sin sonido", "Ses kapalıyken logoyu soluk göster", "소리가 꺼졌을 때 로고 흐리게 표시",

        // ---- The panel the Logo and Background tabs share ----
        preview: "Preview", "预览", "Vista previa", "Önizleme", "미리 보기",
        part_panel_note: "Changing anything below turns this on.",
        "更改下面的任何设置都会启用此项。",
        "Cambiar cualquier cosa de abajo lo activa.",
        "Aşağıdaki ayarlardan birini değiştirdiğinizde bu seçenek açılır.",
        "아래 항목을 편집하면 이 옵션이 켜집니다.",
        start_over: "Start over", "重新开始", "Empezar de nuevo", "Baştan başla", "초기화",
        changes_save_themselves: "Changes save on their own.", "更改会自动保存。", "Los cambios se guardan solos.", "Değişiklikler otomatik kaydedilir.", "변경 사항은 자동으로 저장됩니다.",

        // ---- The colours a logo or background colour can follow ----
        color_main: "Main color", "主色", "Color principal", "Ana renk", "기본 색상",
        color_text_on_main: "Text on main color", "主色上的文字", "Texto sobre el color principal", "Ana renk üzerindeki metin", "기본 색상 위의 텍스트",
        color_second: "Second color", "次色", "Color secundario", "İkincil renk", "보조 색상",
        color_text_on_second: "Text on second color", "次色上的文字", "Texto sobre el color secundario", "İkincil renk üzerindeki metin", "보조 색상 위의 텍스트",
        color_text: "Text", "文字", "Texto", "Metin", "텍스트",
        color_background: "Background", "背景", "Fondo", "Arka plan", "배경",
        color_panel: "Panel", "面板", "Recuadro", "Panel", "패널",
        color_panel_edge: "Panel edge", "面板边框", "Borde del recuadro", "Panel kenarı", "패널 테두리",
        color_success: "Success", "成功", "Éxito", "Başarı", "성공",
        color_text_on_success: "Text on success", "成功色上的文字", "Texto sobre el color de éxito", "Başarı mesajı metni", "성공 배경 위의 텍스트",
        color_warning: "Warning", "警告", "Advertencia", "Uyarı", "경고",
        color_text_on_warning: "Text on warning", "警告色上的文字", "Texto sobre el color de advertencia", "Uyarı metni", "경고 배경 위의 텍스트",
        color_text_on_error: "Text on error", "错误色上的文字", "Texto sobre el color de error", "Hata metni", "오류 배경 위의 텍스트",
        color_type_placeholder: "Or type a color, like #ff0000",
        "或输入颜色，例如 #ff0000",
        "O escribe un color, como #ff0000",
        "Renk: #ff0000",
        "또는 #ff0000과 같이 색상 코드를 입력하세요",

        // ---- The theme import dialog ----
        import_title_use: "Use this theme?", "使用此主题？", "¿Usar este tema?", "Bu tema uygulansın mı?", "이 테마를 사용할까요?",
        import_title_on: "Theme is on", "主题已启用", "El tema está activo", "Tema uygulandı", "테마를 적용했습니다",
        import_title_failed: "Could not use this theme", "无法使用此主题", "No se pudo usar este tema", "Bu tema uygulanamadı", "이 테마를 적용할 수 없습니다",
        import_wait_opening: "Opening the theme...", "正在打开主题…", "Abriendo el tema...", "Tema açılıyor...", "테마를 여는 중...",
        import_wait_looking_up: "Looking up the theme...", "正在查找主题…", "Buscando el tema...", "Tema aranıyor...", "테마를 찾는 중...",
        import_wait_downloading: "Downloading the theme...", "正在下载主题…", "Descargando el tema...", "Tema indiriliyor...", "테마를 다운로드하는 중...",
        import_wait_putting_on: "Putting the theme on...", "正在应用主题…", "Aplicando el tema...", "Tema uygulanıyor...", "테마를 적용하는 중...",
        import_choose: "Choose what to use", "选择要使用的内容", "Elige qué usar", "Uygulanacak öğeleri seçin", "적용할 항목 선택",
        import_untick_note: "Anything you untick stays as you have it now.",
        "取消勾选的内容会保持现在的样子。",
        "Lo que desmarques se queda como lo tienes ahora.",
        "İşaretini kaldırdığınız öğeler değişmez.",
        "선택을 해제한 항목은 현재 설정대로 유지됩니다.",
        import_yours_stays: "Your current theme stays in the Themes tab.",
        "你当前的主题仍会保留在“主题”标签页。",
        "Tu tema actual permanece en la pestaña Temas.",
        "Mevcut temanız Temalar sekmesinde kalır.",
        "현재 테마는 테마 탭에 남아 있습니다.",
        import_find_it: "Find it any time in Customize > Themes. The look you had before is there too.",
        "随时可以在“自定义 > 主题”里找到它。你之前的外观也在那里。",
        "Lo encontrarás en Personalizar > Temas. El aspecto que tenías también está ahí.",
        "Temayı istediğiniz zaman Özelleştir > Temalar bölümünde bulabilirsiniz. Önceki görünümünüz de orada.",
        "꾸미기 > 테마에서 언제든 찾을 수 있습니다. 이전 테마도 거기에 있습니다.",
        import_use: "Use this theme", "使用此主题", "Usar este tema", "Bu temayı uygula", "이 테마 사용",
        // One full sentence per part: "Kept your {}" would need Spanish to agree
        // in number and gender with the word inside it, which a template cannot.
        import_kept_colors: "Kept your colors", "已保留你的颜色", "Conservaste tus colores", "Renkleriniz korundu", "기존 색상을 유지했습니다",
        import_kept_logo: "Kept your logo", "已保留你的标志", "Conservaste tu logotipo", "Logonuz korundu", "기존 로고를 유지했습니다",
        import_kept_background: "Kept your background", "已保留你的背景", "Conservaste tu fondo", "Arka planınız korundu", "기존 배경을 유지했습니다",
        import_colors_line: "Colors: {}", "颜色：{}", "Colores: {}", "Renkler: {}", "색상: {}",
        // What the theme brings for a part, as `theme_share::SharedTheme` reads
        // it from the file. The part's own name, when the theme brings nothing,
        // is the tab word above (`tab_logo`, `tab_background`) reused rather
        // than repeated here: same word, same position on screen.
        custom_colors: "Custom colors", "自定义颜色", "Colores personalizados", "Özel renkler", "사용자 지정 색상",
        logo_with_images: "Logo with images", "带图片的标志", "Logotipo con imágenes", "Görselli logo", "이미지가 있는 로고",
        logo_style: "Logo style", "标志样式", "Estilo del logotipo", "Logo stili", "로고 스타일",
        background_image: "Background image", "背景图片", "Imagen de fondo", "Arka plan görseli", "배경 이미지",
        background_color: "Background color", "背景颜色", "Color de fondo", "Arka plan rengi", "배경색",
        // What ticking a part does to the user's own part, and what a part the
        // theme leaves out does (nothing at all).
        import_not_in_theme: "Not in this theme. Yours stays as it is.",
        "此主题不含此项。你的设置保持不变。",
        "Este tema no incluye esto. Lo tuyo se queda como está.",
        "Bu temada yok. Mevcut ayarınız korunacak.",
        "이 테마에 해당 항목이 없어 현재 설정을 유지합니다.",
        import_replaces_logo: "Replaces your logo", "将替换你的标志", "Reemplaza tu logotipo", "Logonuzun yerini alır", "현재 로고를 바꿉니다",
        import_replaces_background: "Replaces your background", "将替换你的背景", "Reemplaza tu fondo", "Arka planınızın yerini alır", "현재 배경을 바꿉니다",
        by_author: "by {}", "作者：{}", "por {}", "Hazırlayan: {}", "제작: {}",
        error_opening_stopped: "Opening stopped unexpectedly.",
        "打开意外中断。",
        "La apertura se interrumpió inesperadamente.",
        "Açma işlemi beklenmedik şekilde durdu.",
        "테마를 여는 중 예기치 않게 중단되었습니다.",
        done: "Done", "完成", "Listo", "Bitti", "완료",

        // ---- Words from the look editor, shown as a toast ----
        could_not_put_on: "Could not put {} on. {}", "无法启用 {}。{}", "No se pudo activar {}. {}", "“{}” uygulanamadı. {}", "{} 테마를 적용할 수 없습니다. {}",
        could_not_copy: "Could not copy {}. {}", "无法复制 {}。{}", "No se pudo copiar {}. {}", "“{}” kopyalanamadı. {}", "{} 항목을 복사할 수 없습니다. {}",
        no_colors_to_copy: "This theme has no colors to copy.",
        "此主题没有可复制的颜色。",
        "Este tema no tiene colores para copiar.",
        "Bu temada kopyalanacak renk yok.",
        "이 테마에 복사할 색상이 없습니다.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tab labels are the four words on the Customize tab bar and the four
    /// the page showed before this migration. A translator touching the English
    /// column fails here, next to the key.
    #[test]
    fn multiline_theme_text_keeps_its_language_columns() {
        assert!(ZH.themes_intro.starts_with("主题"));
        assert!(ES.themes_intro.starts_with("Un tema"));
        assert!(TR.themes_intro.starts_with("Tema"));
    }

    #[test]
    fn english_keeps_the_words_customize_already_showed() {
        let expected = [
            ("page_title", EN.page_title, "Customize"),
            ("page_subtitle", EN.page_subtitle, "Vibe it your way!"),
            ("tab_themes", EN.tab_themes, "Themes"),
            ("tab_colors", EN.tab_colors, "Colors"),
            ("tab_logo", EN.tab_logo, "Logo"),
            ("tab_background", EN.tab_background, "Background"),
            ("group_ready_made", EN.group_ready_made, "Ready-made"),
            ("group_my_themes", EN.group_my_themes, "My themes"),
            ("group_installed", EN.group_installed, "Installed"),
        ];
        for (key, actual, shipped) in expected {
            assert_eq!(actual, shipped, "customize.{key} changed the words users already had");
        }
    }

    /// The lines the theme import dialog showed while they were literals in
    /// `utils::theme_share`. The move into the catalog must not rewrite one
    /// word of them.
    #[test]
    fn english_keeps_the_words_the_import_checklist_showed() {
        let expected = [
            ("custom_colors", EN.custom_colors, "Custom colors"),
            ("logo_with_images", EN.logo_with_images, "Logo with images"),
            ("logo_style", EN.logo_style, "Logo style"),
            ("background_image", EN.background_image, "Background image"),
            ("background_color", EN.background_color, "Background color"),
            (
                "import_not_in_theme",
                EN.import_not_in_theme,
                "Not in this theme. Yours stays as it is.",
            ),
            ("import_replaces_logo", EN.import_replaces_logo, "Replaces your logo"),
            ("import_replaces_background", EN.import_replaces_background, "Replaces your background"),
        ];
        for (key, actual, shipped) in expected {
            assert_eq!(actual, shipped, "customize.{key} changed the words users already had");
        }
    }

    /// The theme mode is app copy; a DaisyUI name is an identifier. Only these
    /// three are keys, and they are keys because the screen used to print
    /// `format!("{:?}", …)`.
    #[test]
    fn the_theme_mode_is_the_only_theme_name_in_the_catalog() {
        let entries: Vec<&str> = ENTRIES
            .iter()
            .filter(|(key, ..)| key.starts_with("theme_mode_"))
            .map(|(key, ..)| *key)
            .collect();
        assert_eq!(entries, ["theme_mode_light", "theme_mode_dark", "theme_mode_system"]);
    }
}
