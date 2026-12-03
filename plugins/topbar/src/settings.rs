//! topbar: settings (split out of main.rs; shares its items through `super::*`).
use super::*;

/// The gear's menu: one short page in plain words, each row showing its current value on the right. A row with "›" opens
/// a small page of choices; picking there keeps the page open, so choices can be tried in a row.
pub(crate) unsafe fn style_menu() {
    use i18n::style as st;
    let items = vec![
        fly::MItem::head(t!("Внешний вид", "Look", ja: "外観", pt: "Aparência", zh: "外观", es: "Apariencia")),
        fly::MItem::new(t!("Тема", "Theme", ja: "テーマ", pt: "Tema", zh: "主题", es: "Tema")).hint(style_name(style())).swatch(i18n::style::pal().accent),
        fly::MItem::new(t!("Форма и углы", "Shape & corners", ja: "形状と角丸", pt: "Forma e cantos", zh: "形状与圆角", es: "Forma y esquinas")).hint(shape_name(st::bar_shape())),
        fly::MItem::new(t!("Цвета и прозрачность", "Colors and transparency", ja: "色と透明度", pt: "Cores e transparência", zh: "颜色与透明度", es: "Colores y transparencia")).hint("›"),
        fly::MItem::new(t!("Сохранённые виды", "Saved looks", ja: "保存した外観", pt: "Aparências salvas", zh: "已保存的外观", es: "Apariencias guardadas")).hint("›"),
        fly::MItem::new(t!("Язык", "Language", ja: "言語", pt: "Idioma", zh: "语言", es: "Idioma")).hint(i18n::lang().name()),
        fly::MItem::head(t!("Панель", "Bar", ja: "バー", pt: "Barra", zh: "任务栏", es: "Barra")).sep(),
        fly::MItem::new(t!("Где панель", "Where the bar is", ja: "バーの位置", pt: "Onde fica a barra", zh: "任务栏位置", es: "Dónde está la barra")).hint(side_name(st::side())),
        fly::MItem::new(t!("Размер", "Size", ja: "サイズ", pt: "Tamanho", zh: "大小", es: "Tamaño")).hint(format!("{} · {} %", size_name(st::bar_size()), st::icon_size())),
        fly::MItem::new(t!("Кнопки на панели", "Buttons on the bar", ja: "バーのボタン", pt: "Botões na barra", zh: "任务栏按钮", es: "Botones en la barra")).hint(match st::buttons_align() {
            1 => t!("слева", "left", ja: "左", pt: "à esquerda", zh: "靠左", es: "a la izquierda"),
            2 => t!("центр свободного места", "free-space center", ja: "空き領域の中央", pt: "centro livre", zh: "剩余空间居中", es: "centro libre"),
            3 => t!("справа", "right", ja: "右", pt: "à direita", zh: "靠右", es: "a la derecha"),
            _ => t!("по центру", "centered", ja: "中央", pt: "no centro", zh: "居中", es: "centrados"),
        }),
        fly::MItem::new(t!("Анимации", "Animations", ja: "アニメーション", pt: "Animações", zh: "动画", es: "Animaciones")).hint("›"),
        fly::MItem::new(t!("Прятать панель, пока она не нужна", "Hide the bar until needed", ja: "必要なときだけバーを表示", pt: "Esconder a barra até ser necessária", zh: "不用时隐藏任务栏", es: "Ocultar la barra hasta que se necesite")).on(st::autohide()),
        fly::MItem::new(t!("Окна и мониторы", "Windows and monitors", ja: "ウィンドウとモニター", pt: "Janelas e monitores", zh: "窗口与显示器", es: "Ventanas y monitores")).hint("›"),
        fly::MItem::new(t!("Сбросить всё по умолчанию…", "Reset everything to defaults…", ja: "すべて初期設定に戻す…", pt: "Restaurar tudo ao padrão…", zh: "将所有设置恢复默认…", es: "Restablecer todo por defecto…")).danger().sep(),
    ];
    gear_page("\u{E713}", t!("Настройки панели", "Bar settings", ja: "バーの設定", pt: "Configurações da barra", zh: "任务栏设置", es: "Configuración de la barra"), t!("Вид панели и программ WinRust", "Look of the bar and the WinRust programs", ja: "バーと WinRust プログラムの外観", pt: "Aparência da barra e dos programas da WinRust", zh: "任务栏与 WinRust 程序的外观", es: "Apariencia de la barra y de los programas de WinRust"), items, |i| match i {
        1 => theme_page(),
        2 => shape_page(),
        3 => colors_page(),
        4 => templates_page(),
        5 => language_page(),
        7 => side_page(),
        8 => size_page(),
        9 => buttons_page(),
        10 => anim_page(),
        11 => {
            st::set_autohide(!st::autohide()); // the reserved strip comes or goes with it
            relook(true);
            style_menu();
        }
        12 => windows_page(),
        13 => reset_page(),
        _ => {}
    });
}

/// One page of the gear's menu, opened at the gear.
pub(crate) unsafe fn gear_page(glyph: &'static str, title: &str, sub: &str, items: Vec<fly::MItem>, pick: impl FnOnce(usize) + 'static) {
    let bar = BAR.load(Relaxed) as HWND;
    fly::menu(tip_cx(&bar_layout(bar), GEAR), Some((null_mut(), glyph, title.to_string(), sub.to_string())), items, pick);
}

pub(crate) fn back() -> fly::MItem {
    fly::MItem::new(t!("‹   Назад", "‹   Back", ja: "‹   戻る", pt: "‹   Voltar", zh: "‹   返回", es: "‹   Atrás"))
}

pub(crate) fn style_name(s: i18n::style::Style) -> &'static str {
    use i18n::style::Style::*;
    match s {
        Normal => t!("Обычный", "Normal", ja: "通常", pt: "Normal", zh: "正常", es: "Normal"),
        Terminal => t!("Терминал", "Terminal", ja: "ターミナル", pt: "Terminal", zh: "终端", es: "Terminal"),
        Dock => t!("Плавающий док", "Floating dock", ja: "フローティング ドック", pt: "Dock flutuante", zh: "悬浮停靠", es: "Dock flotante"),
        MacOS => "macOS",
        Tiling => t!("Тайлинг", "Tiling", ja: "タイル表示", pt: "Lado a lado", zh: "平铺", es: "Mosaico"),
        Road => t!("Белая дорога", "White road", ja: "白い道", pt: "Estrada branca", zh: "白色道路", es: "Camino blanco"),
        Ruby => t!("Рубин", "Ruby", ja: "ルビー", pt: "Rubi", zh: "红宝石", es: "Rubí"),
        Win98 => "Windows 98",
        Win7 => "Windows 7",
    }
}

pub(crate) fn shape_name(s: i18n::style::BarShape) -> &'static str {
    use i18n::style::BarShape::*;
    match s {
        Auto => t!("Авто (по теме)", "Auto (by theme)", ja: "自動 (テーマ別)", pt: "Auto (por tema)", zh: "自动（按主题）", es: "Auto (según tema)"),
        Full => t!("На всю ширину", "Full width", ja: "全幅", pt: "Largura total", zh: "全宽", es: "Ancho completo"),
        FloatingRounded => t!("Плавающая скруглённая", "Floating rounded", ja: "フローティング角丸", pt: "Flutuante arredondada", zh: "悬浮圆角", es: "Flotante redondeada"),
        FloatingPill => t!("Плавающая капсула", "Floating pill", ja: "フローティングピル", pt: "Cápsula flutuante", zh: "悬浮胶囊", es: "Píldora flotante"),
        CompactFit => t!("macOS Док (по содержимому)", "macOS Dock (content fit)", ja: "macOS ドック (中身に合わせる)", pt: "Dock macOS (ajustado ao conteúdo)", zh: "macOS 停靠栏（贴合内容）", es: "Dock macOS (ajustado al contenido)"),
    }
}

pub(crate) fn radius_name(r: u8) -> String {
    match r {
        0 => t!("Острые (0 px)", "Square (0 px)", ja: "角ばった (0 px)", pt: "Retos (0 px)", zh: "直角 (0 px)", es: "Cuadrados (0 px)").into(),
        99 => t!("Капсула (макс.)", "Pill (max)", ja: "ピル型 (最大)", pt: "Cápsula (máx.)", zh: "胶囊 (最大)", es: "Píldora (máx.)").into(),
        255 => t!("Авто (по теме)", "Auto (by theme)", ja: "自動 (テーマ別)", pt: "Auto (por tema)", zh: "自动（按主题）", es: "Auto (según tema)").into(),
        v => format!("{}: {v} px", t!("Скругление", "Radius", ja: "角丸", pt: "Raio", zh: "圆角", es: "Radio")),
    }
}

pub(crate) unsafe fn shape_page() {
    use i18n::style::{self as st, BarShape};
    const SHAPES: [BarShape; 5] = [BarShape::Auto, BarShape::Full, BarShape::FloatingRounded, BarShape::FloatingPill, BarShape::CompactFit];
    const RADII: [u8; 4] = [255, 0, 14, 99];
    const MARGINS: [u8; 6] = [255, 0, 4, 8, 12, 16];
    let cur_r = st::corner_radius();
    let eff_r = if cur_r <= 32 { cur_r } else { 14 };
    let bw = st::border_width();
    let mg = st::bar_margin();
    let mut items = vec![back(), fly::MItem::head(t!("Форма панели", "Bar shape", ja: "バーの形状", pt: "Forma da barra", zh: "任务栏形状", es: "Forma de la barra")).sep()];
    items.extend(SHAPES.iter().map(|&sh| fly::MItem::new(shape_name(sh)).on(st::bar_shape() == sh)));
    items.push(fly::MItem::head(radius_name(cur_r)));
    items.push(fly::MItem::new(t!("Уменьшить скругление (−2 px)", "Less roundness (−2 px)", ja: "角丸を小さく (−2 px)", pt: "Menos arredondado (−2 px)", zh: "减小圆角 (−2 px)", es: "Menos redondeo (−2 px)")));
    items.push(fly::MItem::new(t!("Увеличить скругление (+2 px)", "More roundness (+2 px)", ja: "角丸を大きく (+2 px)", pt: "Mais arredondado (+2 px)", zh: "增大圆角 (+2 px)", es: "Más redondeo (+2 px)")));
    items.extend(RADII.iter().map(|&r| fly::MItem::new(radius_name(r)).on(cur_r == r)));
    items.push(fly::MItem::head(t!("Толщина рамки", "Border thickness", ja: "枠線の太さ", pt: "Espessura da borda", zh: "边框粗细", es: "Grosor del borde")));
    items.extend((0..4u8).map(|v| fly::MItem::new(format!("{v} px")).on(bw == v)));
    items.push(fly::MItem::head(t!("Отступ от края экрана", "Screen edge margin", ja: "画面端からの余白", pt: "Margem da borda da tela", zh: "距屏幕边缘间距", es: "Margen al borde de pantalla")));
    items.extend(MARGINS.iter().map(|&m| {
        let label = if m == 255 {
            t!("Авто (по теме)", "Auto (by theme)", ja: "自動 (テーマ別)", pt: "Auto (por tema)", zh: "自动（按主题）", es: "Auto (según tema)").to_string()
        } else {
            format!("{m} px")
        };
        fly::MItem::new(label).on(mg == m)
    }));
    gear_page("\u{E7C4}", t!("Форма и углы", "Shape & corners", ja: "形状と角丸", pt: "Forma e cantos", zh: "形状与圆角", es: "Forma y esquinas"), t!("Ширина, скругление, рамка и отступ", "Footprint, corner radius, border, and margin", ja: "幅、角丸、枠線、余白", pt: "Formato, cantos, borda e margem", zh: "形态、圆角、边框与边距", es: "Forma, esquinas, borde y margen"), items, move |i| {
        if let Some(&sh) = i.checked_sub(2).and_then(|k| SHAPES.get(k)) {
            st::set_bar_shape(sh);
        } else if i == 8 {
            st::set_corner_radius(eff_r.saturating_sub(2));
        } else if i == 9 {
            st::set_corner_radius((eff_r + 2).min(32));
        } else if let Some(&r) = i.checked_sub(10).and_then(|k| RADII.get(k)) {
            st::set_corner_radius(r);
        } else if (15..=18).contains(&i) {
            st::set_border_width((i - 15) as u8);
        } else if let Some(&m) = i.checked_sub(20).and_then(|k| MARGINS.get(k)) {
            st::set_bar_margin(m);
        } else {
            return style_menu();
        }
        relook(true);
        shape_page();
    });
}

pub(crate) unsafe fn anim_page() {
    use i18n::style as st;
    const DELAYS: [u16; 5] = [120, 250, 350, 600, 900];
    let hv = st::hover_anim();
    let dl = st::hide_delay_ms();
    let mut items = vec![
        back(),
        fly::MItem::head(t!("Панель и меню", "Bar & menus", ja: "バーとメニュー", pt: "Barra e menus", zh: "任务栏与菜单", es: "Barra y menús")).sep(),
        fly::MItem::new(t!("Плавное скрытие и появление панели", "Smooth bar hide/reveal", ja: "バーの滑らかな表示・非表示", pt: "Ocultar/mostrar barra suave", zh: "平滑隐藏/显示任务栏", es: "Mostrar/ocultar barra suave")).on(st::bar_anim_on()),
        fly::MItem::new(t!("Плавное меню Пуск и всплывающие окна", "Smooth Start & flyouts", ja: "スタートとポップアップの滑らかな動き", pt: "Iniciar e painéis suaves", zh: "开始菜单与浮窗平滑动画", es: "Inicio y paneles suaves")).on(st::fly_anim_on()),
        fly::MItem::head(t!("Задержка автоскрытия", "Auto-hide delay", ja: "自動非表示の遅延", pt: "Atraso para ocultar", zh: "自动隐藏延迟", es: "Retraso al ocultar")),
    ];
    items.extend(DELAYS.iter().map(|&ms| fly::MItem::new(format!("{ms} ms")).on(dl == ms)));
    items.extend([
        fly::MItem::head(t!("Наведение на значки", "Icons on hover", ja: "ホバー時のアイコン", pt: "Ícones ao passar o mouse", zh: "悬停图标效果", es: "Iconos al pasar el cursor")),
        fly::MItem::new(t!("Выкл", "Off", ja: "オフ", pt: "Desativado", zh: "关闭", es: "Desactivado")).on(hv == 0),
        fly::MItem::new(t!("Мягкий подъём", "Subtle lift", ja: "控えめな浮き上がり", pt: "Elevação sutil", zh: "柔和微抬", es: "Elevación sutil")).on(hv == 1),
        fly::MItem::new(t!("Увеличение macOS по всей панели", "macOS full-bar magnification", ja: "macOS 全バー拡大ウェーブ", pt: "Ampliação macOS em toda a barra", zh: "macOS 全栏放大波浪", es: "Ampliación macOS en toda la barra")).on(hv == 2),
        fly::MItem::new(t!("Сила и волна увеличения", "Magnification strength & ripple", ja: "拡大率と波及範囲", pt: "Força e alcance da ampliação", zh: "放大倍率与波及范围", es: "Fuerza y alcance de ampliación")).hint(format!("{} % · {} %", st::mag_scale(), st::mag_spread())),
        fly::MItem::head(t!("Нажатие и запуск", "Click & open", ja: "クリックと起動", pt: "Clique e abertura", zh: "点击与启动", es: "Clic y apertura")),
        fly::MItem::new(t!("Подпрыгивание и всплеск при нажатии", "Bounce & launch feedback", ja: "クリック時のバウンス", pt: "Animação de salto ao abrir", zh: "点击弹跳反馈", es: "Rebote al pulsar y abrir")).on(st::open_anim()),
    ]);
    gear_page("\u{E945}", t!("Анимации", "Animations", ja: "アニメーション", pt: "Animações", zh: "动画", es: "Animaciones"), t!("Плавность панели, меню и значков", "Smoothness of bar, menus, and icons", ja: "バー・メニュー・アイコンの滑らかさ", pt: "Suavidade da barra, menus e ícones", zh: "任务栏、菜单和图标的流畅度", es: "Fluidez de la barra, menús e iconos"), items, move |i| {
        if i == 2 {
            st::set_bar_anim_on(!st::bar_anim_on());
        } else if i == 3 {
            st::set_fly_anim_on(!st::fly_anim_on());
        } else if let Some(&ms) = i.checked_sub(5).and_then(|k| DELAYS.get(k)) {
            st::set_hide_delay_ms(ms);
        } else if (11..=13).contains(&i) {
            st::set_hover_anim((i - 11) as u8);
        } else if i == 14 {
            return mag_page();
        } else if i == 16 {
            st::set_open_anim(!st::open_anim());
        } else {
            return style_menu();
        }
        invalidate_bar(BAR.load(Relaxed) as HWND);
        second::redraw_all();
        anim_page();
    });
}

/// Magnification peak scale & neighbor wave spread settings page.
pub(crate) unsafe fn mag_page() {
    use i18n::style as st;
    const SCALE_PRESETS: [u8; 4] = [115, 135, 160, 185];
    const SPREAD_PRESETS: [u8; 4] = [0, 30, 60, 100];
    let cur_s = st::mag_scale();
    let cur_sp = st::mag_spread();
    let spread_labels = [
        format!("0 % · {}", t!("Только под курсором", "Hovered icon only", ja: "カーソル下のみ", pt: "Só no ícone atual", zh: "仅当前图标", es: "Solo icono actual")),
        format!("30 % · {}", t!("Ближайшие значки", "Nearby icons", ja: "近くのアイコン", pt: "Ícones próximos", zh: "相邻图标", es: "Iconos cercanos")),
        format!("60 % · {}", t!("Средняя волна", "Medium wave", ja: "中程度の波", pt: "Onda média", zh: "中等波浪", es: "Onda media")),
        format!("100 % · {}", t!("На всю панель", "Full-bar wave", ja: "バー全体の波", pt: "Onda em toda a barra", zh: "全栏波浪", es: "Onda en toda la barra")),
    ];
    let mut items = vec![
        back(),
        fly::MItem::head(format!("{}: {cur_s} %", t!("Увеличение значка", "Icon magnification", ja: "アイコンの拡大率", pt: "Ampliação do ícone", zh: "图标放大倍率", es: "Ampliación del icono"))).sep(),
        fly::MItem::new(t!("Меньше (−10 %)", "Less (−10 %)", ja: "小さく (−10 %)", pt: "Menor (−10 %)", zh: "减小 (−10 %)", es: "Menor (−10 %)")),
        fly::MItem::new(t!("Больше (+10 %)", "More (+10 %)", ja: "大きく (+10 %)", pt: "Maior (+10 %)", zh: "增大 (+10 %)", es: "Mayor (+10 %)")),
    ];
    items.extend(SCALE_PRESETS.iter().map(|&v| fly::MItem::new(format!("{v} %")).on(cur_s == v)));
    items.push(fly::MItem::head(format!("{}: {cur_sp} %", t!("Реакция соседних значков", "Neighbor ripple spread", ja: "隣接アイコンへの波及", pt: "Alcance nos vizinhos", zh: "相邻图标波及范围", es: "Repercusión en vecinos"))));
    items.push(fly::MItem::new(t!("Уже (−10 %)", "Narrower (−10 %)", ja: "狭く (−10 %)", pt: "Mais estreito (−10 %)", zh: "收窄 (−10 %)", es: "Más estrecho (−10 %)")));
    items.push(fly::MItem::new(t!("Шире (+10 %)", "Wider (+10 %)", ja: "広く (+10 %)", pt: "Mais amplo (+10 %)", zh: "加宽 (+10 %)", es: "Más amplio (+10 %)")));
    items.extend(SPREAD_PRESETS.iter().zip(spread_labels.iter()).map(|(&v, lbl)| fly::MItem::new(lbl.clone()).on(cur_sp == v)));
    gear_page("\u{E71E}", t!("Увеличение macOS", "macOS magnification", ja: "macOS 拡大効果", pt: "Ampliação macOS", zh: "macOS 放大效果", es: "Ampliación macOS"), t!("Сила роста значков и ширина волны", "Icon growth strength and ripple spread", ja: "拡大の大きさと周囲への広がり", pt: "Força do zoom e alcance nos vizinhos", zh: "放大强度与相邻波及范围", es: "Tamaño del zoom y alcance en los demás iconos"), items, move |i| {
        if i == 0 {
            return anim_page();
        } else if i == 2 {
            st::set_mag_scale(cur_s.saturating_sub(10).max(105));
        } else if i == 3 {
            st::set_mag_scale((cur_s + 10).min(200));
        } else if let Some(&v) = i.checked_sub(4).and_then(|k| SCALE_PRESETS.get(k)) {
            st::set_mag_scale(v);
        } else if i == 9 {
            st::set_mag_spread(cur_sp.saturating_sub(10));
        } else if i == 10 {
            st::set_mag_spread((cur_sp + 10).min(100));
        } else if let Some(&v) = i.checked_sub(11).and_then(|k| SPREAD_PRESETS.get(k)) {
            st::set_mag_spread(v);
        } else {
            return anim_page();
        }
        if st::hover_anim() != 2 {
            st::set_hover_anim(2);
        }
        invalidate_bar(BAR.load(Relaxed) as HWND);
        second::redraw_all();
        mag_page();
    });
}

/// Repaints the bar in the new look; `moved` = its place or size may have changed too.
pub(crate) unsafe fn relook(moved: bool) {
    let bar = BAR.load(Relaxed) as HWND;
    place(bar);
    if moved {
        bar_anim(bar);
    }
    invalidate_bar(bar);
}

/// The language of every WinRust program (written to lang.txt; the others pick it up when they start).
pub(crate) unsafe fn language_page() {
    use i18n::Lang::*;
    let mut items = vec![back()];
    for (k, l) in [En, Ru, Ja, Pt, Zh, Es].into_iter().enumerate() {
        let it = fly::MItem::new(l.name()).on(l == i18n::lang());
        items.push(if k == 0 { it.sep() } else { it });
    }
    gear_page("\u{E774}", t!("Язык", "Language", ja: "言語", pt: "Idioma", zh: "语言", es: "Idioma"), t!("Язык всех программ WinRust", "The language of every WinRust program", ja: "すべての WinRust プログラムの言語", pt: "O idioma de todos os programas da WinRust", zh: "所有 WinRust 程序的语言", es: "El idioma de todos los programas de WinRust"), items, move |i| {
        let Some(&l) = i.checked_sub(1).and_then(|k| [En, Ru, Ja, Pt, Zh, Es].get(k)) else { return style_menu() };
        i18n::set_lang(l);
        invalidate_bar(BAR.load(Relaxed) as HWND);
        language_page();
    });
}

pub(crate) unsafe fn theme_page() {
    let mut items = vec![back()];
    for (k, &s) in i18n::style::ALL.iter().enumerate() {
        let it = fly::MItem::new(style_name(s)).swatch(i18n::style::PALS[k].accent).on(s == style()).beta(s.beta());
        items.push(if k == 0 { it.sep() } else { it });
    }
    gear_page("\u{E790}", t!("Тема", "Theme", ja: "テーマ", pt: "Tema", zh: "主题", es: "Tema"), t!("Готовый вид панели и окон", "A ready-made look for the bar and windows", ja: "バーとウィンドウのできあいの外観", pt: "Uma aparência pronta para a barra e as janelas", zh: "任务栏和窗口的现成外观", es: "Una apariencia lista para la barra y las ventanas"), items, |i| {
        let Some(&s) = i.checked_sub(1).and_then(|k| i18n::style::ALL.get(k)) else { return style_menu() };
        i18n::style::set_style(s);
        relook(false);
        theme_page();
    });
}

pub(crate) fn side_name(s: i18n::style::Side) -> &'static str {
    use i18n::style::Side::*;
    match s {
        Bottom => t!("Снизу", "Bottom", ja: "下", pt: "Embaixo", zh: "底部", es: "Abajo"),
        Top => t!("Сверху", "Top", ja: "上", pt: "Em cima", zh: "顶部", es: "Arriba"),
        Left => t!("Слева", "Left", ja: "左", pt: "Esquerda", zh: "左侧", es: "Izquierda"),
        Right => t!("Справа", "Right", ja: "右", pt: "Direita", zh: "右侧", es: "Derecha"),
    }
}

pub(crate) fn size_name(n: u8) -> &'static str {
    match n {
        0 => t!("Маленькая", "Small", ja: "小", pt: "Pequena", zh: "小", es: "Pequeña"),
        2 => t!("Большая", "Large", ja: "大", pt: "Grande", zh: "大", es: "Grande"),
        3 => t!("Очень большая", "Extra large", ja: "特大", pt: "Extragrande", zh: "超大", es: "Muy grande"),
        _ => t!("Обычная", "Normal", ja: "通常", pt: "Normal", zh: "正常", es: "Normal"),
    }
}

/// Which edge of the screen the bar sits on.
pub(crate) unsafe fn side_page() {
    use i18n::style::{self as st, Side};
    const SIDES: [Side; 4] = [Side::Bottom, Side::Top, Side::Left, Side::Right];
    let mut items = vec![back()];
    for (k, &s) in SIDES.iter().enumerate() {
        let it = fly::MItem::new(side_name(s)).on(st::side() == s);
        items.push(if k == 0 { it.sep() } else { it });
    }
    gear_page("\u{E8A1}", t!("Где панель", "Where the bar is", ja: "バーの位置", pt: "Onde fica a barra", zh: "任务栏位置", es: "Dónde está la barra"), t!("У какого края экрана", "Which edge of the screen", ja: "画面のどの端に置くか", pt: "Em qual borda da tela", zh: "位于屏幕哪一边", es: "En qué borde de la pantalla"), items, |i| {
        let Some(&s) = i.checked_sub(1).and_then(|k| SIDES.get(k)) else { return style_menu() };
        st::set_side(s);
        relook(true);
        side_page();
    });
}

/// The bar's thickness and the size of the icons on it, on one page.
pub(crate) unsafe fn size_page() {
    use i18n::style as st;
    const ICONS: [u8; 9] = [40, 50, 60, 70, 80, 90, 100, 115, 130];
    let cur_h = if st::bar_height_px() > 0 { st::bar_height_px() } else { (40 + [-6, 0, 8, 16][st::bar_size() as usize % 4]) as u8 };
    let cur_ic = st::icon_size();
    let mut items = vec![
        back(),
        fly::MItem::head(format!("{}: {cur_h} px", t!("Высота панели", "Bar height", ja: "バーの高さ", pt: "Altura da barra", zh: "任务栏高度", es: "Altura de la barra"))).sep(),
        fly::MItem::new(t!("Тоньше (−2 px)", "Thinner (−2 px)", ja: "細くする (−2 px)", pt: "Mais fina (−2 px)", zh: "更窄 (−2 px)", es: "Más delgada (−2 px)")),
        fly::MItem::new(t!("Выше (+2 px)", "Taller (+2 px)", ja: "高くする (+2 px)", pt: "Mais alta (+2 px)", zh: "更高 (+2 px)", es: "Más alta (+2 px)")),
    ];
    items.extend((0..4u8).map(|n| fly::MItem::new(size_name(n)).on(st::bar_height_px() == 0 && st::bar_size() == n)));
    items.push(fly::MItem::head(format!("{}: {cur_ic} %", t!("Размер значков", "Icon size", ja: "アイコンの大きさ", pt: "Tamanho dos ícones", zh: "图标大小", es: "Tamaño de iconos"))));
    items.push(fly::MItem::new(t!("Меньше (−5 %)", "Smaller (−5 %)", ja: "小さく (−5 %)", pt: "Menores (−5 %)", zh: "更小 (−5 %)", es: "Más pequeños (−5 %)")));
    items.push(fly::MItem::new(t!("Больше (+5 %)", "Larger (+5 %)", ja: "大きく (+5 %)", pt: "Maiores (+5 %)", zh: "更大 (+5 %)", es: "Más grandes (+5 %)")));
    items.extend(ICONS.iter().map(|&v| fly::MItem::new(format!("{v} %")).on(cur_ic == v)));
    gear_page("\u{E740}", t!("Размер", "Size", ja: "サイズ", pt: "Tamanho", zh: "大小", es: "Tamaño"), t!("Высота панели и размер значков", "Exact bar height and icon scale", ja: "バーの高さとアイコンの大きさ", pt: "Altura da barra e escala dos ícones", zh: "任务栏高度与图标比例", es: "Altura exacta de la barra y escala de iconos"), items, move |i| {
        if i == 2 {
            st::set_bar_height_px(cur_h.saturating_sub(2).max(28));
            relook(true);
        } else if i == 3 {
            st::set_bar_height_px((cur_h + 2).min(72));
            relook(true);
        } else if (4..=7).contains(&i) {
            st::set_bar_height_px(0);
            st::set_bar_size((i - 4) as u8);
            relook(true);
        } else if i == 9 {
            st::set_icon_size(cur_ic.saturating_sub(5).max(35));
            reload_icons();
            relook(false);
        } else if i == 10 {
            st::set_icon_size((cur_ic + 5).min(150));
            reload_icons();
            relook(false);
        } else if let Some(&v) = i.checked_sub(11).and_then(|k| ICONS.get(k)) {
            st::set_icon_size(v);
            reload_icons();
            relook(false);
        } else {
            return style_menu();
        }
        size_page();
    });
}

/// Where the buttons sit and which extra buttons the bar shows.
pub(crate) unsafe fn buttons_page() {
    use i18n::style as st;
    let ba = st::buttons_align();
    let bp = st::bar_align();
    let items = vec![
        back(),
        fly::MItem::head(t!("Кнопки программ", "App buttons", ja: "アプリのボタン", pt: "Botões dos aplicativos", zh: "应用按钮", es: "Botones de aplicaciones")).sep(),
        fly::MItem::new(t!("По центру экрана", "Centered on screen", ja: "画面の中央", pt: "No centro da tela", zh: "屏幕居中", es: "Centrados en pantalla")).on(ba == 0),
        fly::MItem::new(t!("Слева", "On the left", ja: "左寄せ", pt: "À esquerda", zh: "靠左", es: "A la izquierda")).on(ba == 1),
        fly::MItem::new(t!("По центру свободного места", "Centered in free space", ja: "空き領域の中央", pt: "Centro do espaço livre", zh: "剩余空间居中", es: "Centrados en espacio libre")).on(ba == 2),
        fly::MItem::new(t!("Справа (у трея)", "On the right (near tray)", ja: "右寄せ (トレイ側)", pt: "À direita (perto da bandeja)", zh: "靠右（靠近托盘）", es: "A la derecha (junto a la bandeja)")).on(ba == 3),
        fly::MItem::head(t!("Положение плавающей панели", "Floating bar placement", ja: "フローティングバーの位置", pt: "Posição da barra flutuante", zh: "悬浮栏水平位置", es: "Posición de barra flotante")),
        fly::MItem::new(t!("По центру", "Centered", ja: "中央", pt: "No centro", zh: "居中", es: "Centrada")).on(bp == 0),
        fly::MItem::new(t!("Слева", "Left", ja: "左", pt: "Esquerda", zh: "左侧", es: "Izquierda")).on(bp == 1),
        fly::MItem::new(t!("Справа", "Right", ja: "右", pt: "Direita", zh: "右侧", es: "Derecha")).on(bp == 2),
        fly::MItem::head(t!("Кнопка Пуск", "Start button", ja: "スタート ボタン", pt: "Botão Iniciar", zh: "开始按钮", es: "Botón Inicio")),
        fly::MItem::new(t!("Вместе с кнопками программ", "With the app buttons", ja: "アプリのボタンと一緒", pt: "Junto com os botões dos aplicativos", zh: "与应用按钮在一起", es: "Junto con los botones de aplicaciones")).on(!st::start_left()),
        fly::MItem::new(t!("Отдельно, в самом углу", "On its own, in the corner", ja: "単独で隅に配置", pt: "Sozinho, no canto", zh: "单独放在角落", es: "Solo, en la esquina")).on(st::start_left()),
        fly::MItem::head(t!("Ещё", "Extra", ja: "その他", pt: "Extras", zh: "其他", es: "Más")),
        fly::MItem::new(t!("Кнопки перезагрузки и выключения", "Restart and shut down buttons", ja: "再起動とシャットダウンのボタン", pt: "Botões de reiniciar e desligar", zh: "重启和关机按钮", es: "Botones de reiniciar y apagar")).on(crate::power_shown()),
    ];
    gear_page("\u{E8A9}", t!("Кнопки на панели", "Buttons on the bar", ja: "バーのボタン", pt: "Botões na barra", zh: "任务栏按钮", es: "Botones en la barra"), t!("Выравнивание панели и кнопок", "Bar placement and button alignment", ja: "バーの配置とボタンの並び", pt: "Posição da barra e alinhamento dos botões", zh: "任务栏定位与按钮对齐", es: "Posición de barra y alineación de botones"), items, |i| {
        match i {
            2..=5 => st::set_buttons_align((i - 2) as u8),
            7..=9 => st::set_bar_align((i - 7) as u8),
            11 | 12 => st::set_start_left(i == 12),
            14 => crate::set_power_shown(!crate::power_shown()),
            _ => return style_menu(),
        }
        relook(true);
        buttons_page();
    });
}

/// How windows behave and where the bar shows up on several monitors.
pub(crate) unsafe fn windows_page() {
    use i18n::style as st;
    let items = vec![
        back(),
        fly::MItem::head(t!("Окна", "Windows", ja: "ウィンドウ", pt: "Janelas", zh: "窗口", es: "Ventanas")).sep(),
        fly::MItem::new(t!("Прилипают к краям экрана и друг к другу", "Snap to screen edges and to each other", ja: "画面の端やほかのウィンドウに吸着", pt: "Grudam nas bordas da tela e umas nas outras", zh: "吸附到屏幕边缘和其他窗口", es: "Se ajustan a los bordes de la pantalla y entre sí")).on(crate::stick()),
        fly::MItem::new(t!("Разложить открытые окна плиткой", "Tile the open windows", ja: "開いているウィンドウを並べて表示", pt: "Organizar as janelas abertas lado a lado", zh: "平铺打开的窗口", es: "Organizar ventanas abiertas en mosaico")).hint("Ctrl+Alt+T"),
        fly::MItem::head(t!("Несколько мониторов", "Several monitors", ja: "複数のモニター", pt: "Vários monitores", zh: "多显示器", es: "Varios monitores")),
        fly::MItem::new(t!("Панель на каждом мониторе", "A bar on every monitor", ja: "すべてのモニターにバー", pt: "Uma barra em cada monitor", zh: "每个显示器都有任务栏", es: "Una barra en cada monitor")).on(second::enabled()),
        fly::MItem::new(t!("Alt+Tab показывает окна только своего монитора", "Alt+Tab shows only the windows of its monitor", ja: "Alt+Tab はそのモニターのウィンドウだけを表示", pt: "Alt+Tab mostra só as janelas do próprio monitor", zh: "Alt+Tab 只显示本显示器上的窗口", es: "Alt+Tab muestra solo las ventanas de su monitor")).on(st::alttab_per_monitor()),
    ];
    gear_page("\u{E7F4}", t!("Окна и мониторы", "Windows and monitors", ja: "ウィンドウとモニター", pt: "Janelas e monitores", zh: "窗口与显示器", es: "Ventanas y monitores"), t!("Как ведут себя окна", "How windows behave", ja: "ウィンドウの動作", pt: "Como as janelas se comportam", zh: "窗口的行为", es: "Cómo se comportan las ventanas"), items, |i| {
        match i {
            2 => crate::set_stick(!crate::stick()),
            3 => return tile_windows(), // an action: the menu closes so the windows can be seen
            5 => {
                second::set_enabled(!second::enabled());
                relook(true);
            }
            6 => st::set_alttab_per_monitor(!st::alttab_per_monitor()),
            _ => return style_menu(),
        }
        windows_page();
    });
}

/// Bar transparency from the colours page (per-pixel UpdateLayeredWindow alpha; 100 % = opaque).
pub(crate) unsafe fn apply_opacity(hwnd: HWND) {
    crate::update_bar_opacity(hwnd);
}

/// The user's own look: every colour of the bar and the WinRust windows, and the bar's transparency. Each colour opens
/// the Windows colour dialog; the last row goes back to the chosen theme's colours.
pub(crate) unsafe fn colors_page() {
    use windows_sys::Win32::UI::Controls::Dialogs::{CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW};
    const PCT: [u8; 10] = [100, 95, 90, 85, 80, 70, 60, 50, 40, 30];
    let presets = [
        (t!("Обсидиановое стекло", "Obsidian glass", ja: "オブシディアンガラス", pt: "Vidro obsidiana", zh: "黑曜石玻璃", es: "Cristal obsidiana"), rgb(22, 24, 30), rgb(10, 132, 255), rgb(246, 247, 250), 85u8),
        (t!("Океанский бриз", "Ocean mist", ja: "オーシャンミスト", pt: "Brisa oceânica", zh: "海雾蓝", es: "Brisa oceánica"), rgb(14, 28, 44), rgb(56, 189, 248), rgb(240, 248, 255), 85u8),
        (t!("Тёплый песок", "Warm sand", ja: "ウォームサンド", pt: "Areia morna", zh: "暖沙色", es: "Arena cálida"), rgb(242, 238, 229), rgb(180, 118, 42), rgb(30, 28, 24), 95u8),
        (t!("Изумрудная ночь", "Emerald night", ja: "エメラルドナイト", pt: "Noite esmeralda", zh: "翡翠之夜", es: "Noche esmeralda"), rgb(12, 26, 22), rgb(52, 211, 153), rgb(236, 248, 242), 85u8),
    ];
    let colors = [
        t!("Фон", "Background", ja: "背景", pt: "Fundo", zh: "背景", es: "Fondo"),
        t!("Линии и рамки", "Lines and borders", ja: "線と枠", pt: "Linhas e bordas", zh: "线条与边框", es: "Líneas y bordes"),
        t!("Наведение", "Hover", ja: "ホバー", pt: "Passar o mouse", zh: "悬停", es: "Al pasar el cursor"),
        t!("Нажатие и выбранное", "Pressed and selected", ja: "押下中と選択中", pt: "Pressionado e selecionado", zh: "按下和选中", es: "Al pulsar y seleccionado"),
        t!("Акцент", "Accent", ja: "アクセント", pt: "Destaque", zh: "强调色", es: "Énfasis"),
        t!("Текст", "Text", ja: "テキスト", pt: "Texto", zh: "文本", es: "Texto"),
        t!("Второстепенный текст", "Secondary text", ja: "補助テキスト", pt: "Texto secundário", zh: "次要文本", es: "Texto secundario"),
    ];
    let cur = i18n::style::custom_colors().unwrap_or([u32::MAX; 7]);
    let p = i18n::style::pal();
    let now = [p.bg, p.line, p.hover, p.active, p.accent, p.text, p.dim]; // what is shown now: the dialog starts there
    let mut items = vec![back(), fly::MItem::head(t!("Готовые палитры", "Color presets", ja: "プリセット", pt: "Predefinições", zh: "配色预设", es: "Preajustes de color")).sep()];
    items.extend(presets.iter().map(|(name, bg, acc, _, _)| fly::MItem::new(*name).swatch(*acc).on(cur[0] == *bg && cur[4] == *acc)));
    items.push(fly::MItem::head(t!("Цвета (точка справа: изменён вами)", "Colors (dot on the right: changed by you)", ja: "色 (右の点: 変更済み)", pt: "Cores (ponto à direita: alterada por você)", zh: "颜色（右侧圆点：已由你更改）", es: "Colores (punto a la derecha: modificado por ti)")));
    items.extend(colors.iter().enumerate().map(|(i, n)| fly::MItem::new(*n).swatch(now[i]).on(cur[i] != u32::MAX)));
    items.push(fly::MItem::head(t!("Непрозрачность панели", "Bar opacity", ja: "バーの不透明度", pt: "Opacidade da barra", zh: "任务栏不透明度", es: "Opacidad de la barra")));
    items.extend(PCT.iter().map(|&v| fly::MItem::new(if v == 100 { t!("100 %, без прозрачности", "100 %, solid", ja: "100 %、不透明", pt: "100 %, sólida", zh: "100 %，不透明", es: "100 %, sólida").to_string() } else { format!("{v} %") }).on(i18n::style::bar_opacity() == v)));
    items.push(fly::MItem::new(t!("Вернуть цвета темы", "Back to the theme's colors", ja: "テーマの色に戻す", pt: "Voltar às cores do tema", zh: "恢复主题颜色", es: "Volver a los colores del tema")).danger().sep());
    let (p0, c0, o0) = (2, 3 + presets.len(), 4 + presets.len() + colors.len());
    gear_page("\u{E790}", t!("Цвета и прозрачность", "Colors and transparency", ja: "色と透明度", pt: "Cores e transparência", zh: "颜色与透明度", es: "Colores y transparencia"), t!("Поверх выбранной темы", "On top of the chosen theme", ja: "選択したテーマの上に適用", pt: "Sobre o tema escolhido", zh: "在所选主题之上", es: "Encima del tema elegido"), items, move |i| {
        let bar = BAR.load(Relaxed) as HWND;
        if i == 0 {
            return style_menu();
        } else if let Some(&(_, bg, acc, txt, op)) = i.checked_sub(p0).and_then(|k| presets.get(k)) {
            i18n::style::reset_custom();
            i18n::style::set_custom_color(0, Some(bg));
            i18n::style::set_custom_color(4, Some(acc));
            i18n::style::set_custom_color(5, Some(txt));
            i18n::style::set_bar_opacity(op);
        } else if (c0..c0 + colors.len()).contains(&i) {
            static CUST: std::sync::Mutex<[u32; 16]> = std::sync::Mutex::new([0xFFFFFF; 16]);
            let mut cust = CUST.lock().unwrap();
            let mut cc: CHOOSECOLORW = zeroed();
            cc.lStructSize = size_of::<CHOOSECOLORW>() as u32;
            cc.hwndOwner = bar;
            cc.rgbResult = now[i - c0];
            cc.lpCustColors = cust.as_mut_ptr();
            cc.Flags = CC_RGBINIT | CC_FULLOPEN;
            if ChooseColorW(&mut cc) != 0 {
                i18n::style::set_custom_color(i - c0, Some(cc.rgbResult));
            }
        } else if let Some(&v) = i.checked_sub(o0).and_then(|k| PCT.get(k)) {
            i18n::style::set_bar_opacity(v);
        } else {
            i18n::style::reset_custom();
        }
        apply_opacity(bar);
        colors_page();
    });
}

/// Saved looks (theme + colours + opacity): apply one, save what is on screen, delete.
pub(crate) unsafe fn templates_page() {
    use i18n::style::{ALL, PALS, Theme};
    let list = i18n::style::themes();
    let now = Theme::current("");
    let mut items = vec![back(), fly::MItem::head(t!("Мои виды", "My looks", ja: "マイ外観", pt: "Minhas aparências", zh: "我的外观", es: "Mis apariencias")).sep()];
    if list.is_empty() {
        items.push(fly::MItem::head(t!("Пока пусто: настройте вид и сохраните", "None yet: set up a look and save it", ja: "まだありません: 外観を設定して保存してください", pt: "Nenhum ainda: monte uma aparência e salve", zh: "暂无：设置好外观后保存", es: "Ninguna aún: configura una apariencia y guárdala")));
    }
    let first = items.len(); // index of the first template row
    for th in &list {
        let accent = if th.colors[4] != u32::MAX { th.colors[4] } else { PALS[ALL.iter().position(|&s| s == th.style).unwrap_or(0)].accent };
        let same = (th.style, th.colors, th.opacity) == (now.style, now.colors, now.opacity);
        items.push(fly::MItem::new(th.name.clone()).hint(style_name(th.style)).swatch(accent).on(same));
    }
    let save = items.len();
    items.push(fly::MItem::new(t!("Запомнить то, что сейчас на экране", "Save what is on screen now", ja: "今の外観を保存", pt: "Salvar o que está na tela agora", zh: "保存当前外观", es: "Guardar lo que está en pantalla ahora")).sep());
    if !list.is_empty() {
        items.push(fly::MItem::new(t!("Удалить шаблон…", "Delete a template…", ja: "テンプレートを削除…", pt: "Excluir um modelo…", zh: "删除模板…", es: "Eliminar una plantilla…")).danger());
    }
    gear_page("\u{E8F1}", t!("Сохранённые виды", "Saved looks", ja: "保存した外観", pt: "Aparências salvas", zh: "已保存的外观", es: "Apariencias guardadas"), t!("Свои наборы на любое настроение", "Your own looks for any mood", ja: "気分に合わせたオリジナルの外観", pt: "Suas próprias aparências para qualquer humor", zh: "随心保存自己的外观", es: "Tus propias apariencias para cada ocasión"), items, move |i| {
        let mut list = list;
        if i == 0 {
            return style_menu();
        } else if (first..save).contains(&i) {
            list[i - first].apply();
            relook(false);
        } else if i == save {
            let name = |n: usize| tf!("Шаблон {}", "Template {}", ja: "テンプレート {}", pt: "Modelo {}", zh: "模板 {}", es: "Plantilla {}", n);
            let n = (1..).find(|&n| !list.iter().any(|t| t.name == name(n))).unwrap_or(1);
            list.push(Theme::current(&name(n)));
            i18n::style::save_themes(&list);
        } else {
            return delete_page();
        }
        templates_page();
    });
}

pub(crate) unsafe fn delete_page() {
    let list = i18n::style::themes();
    let mut items = vec![back()];
    for (k, th) in list.iter().enumerate() {
        let it = fly::MItem::new(th.name.clone()).hint(style_name(th.style)).danger();
        items.push(if k == 0 { it.sep() } else { it });
    }
    gear_page("\u{E74D}", t!("Удалить шаблон", "Delete a template", ja: "テンプレートを削除", pt: "Excluir um modelo", zh: "删除模板", es: "Eliminar una plantilla"), t!("Нажмите на шаблон, чтобы удалить", "Click a template to delete it", ja: "削除するテンプレートをクリック", pt: "Clique em um modelo para excluí-lo", zh: "点击模板即可删除", es: "Haz clic en una plantilla para eliminarla"), items, move |i| {
        let mut list = list;
        if i == 0 || i > list.len() {
            return templates_page();
        }
        list.remove(i - 1);
        i18n::style::save_themes(&list);
        if list.is_empty() { templates_page() } else { delete_page() }
    });
}

pub(crate) unsafe fn reset_page() {
    let items = vec![fly::MItem::new(t!("Да, сбросить", "Yes, reset", ja: "はい、リセットします", pt: "Sim, restaurar", zh: "是，重置", es: "Sí, restablecer")).danger(), fly::MItem::new(t!("Отмена", "Cancel", ja: "キャンセル", pt: "Cancelar", zh: "取消", es: "Cancelar"))];
    gear_page("\u{E777}", t!("Сбросить всё?", "Reset everything?", ja: "すべてをリセットしますか?", pt: "Restaurar tudo?", zh: "全部重置？", es: "¿Restablecer todo?"), t!("Тема, цвета, панель. Сохранённые виды останутся", "Theme, colors, bar. Saved looks stay", ja: "テーマ、色、バー。保存した外観は残ります", pt: "Tema, cores, barra. As aparências salvas permanecem", zh: "主题、颜色、任务栏。已保存的外观保留", es: "Tema, colores, barra. Las apariencias guardadas se mantienen"), items, |i| {
        if i == 0 {
            i18n::style::reset_all();
            relook(true);
        }
        style_menu();
    });
}
