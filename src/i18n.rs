// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - internacionalização (English, Português do Brasil, Español, Русский, 简体中文, العربية).

use chrono::{DateTime, Datelike, Local, Months, NaiveDate, NaiveDateTime, Timelike, Utc};
use serde::{Deserialize, Serialize};

use crate::model::{DateFormat, IntervalUnit, NotificationKind, NotificationSound, TimeFormat};

/// Idiomas suportados pela interface. Inglês é o padrão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    En,
    PtBr,
    Es,
    Ru,
    Zh,
    Ar,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::En,
        Language::PtBr,
        Language::Es,
        Language::Ru,
        Language::Zh,
        Language::Ar,
    ];

    /// Tabela de textos do idioma.
    pub fn tr(self) -> &'static Tr {
        match self {
            Language::En => &EN,
            Language::PtBr => &PT,
            Language::Es => &ES,
            Language::Ru => &RU,
            Language::Zh => &ZH,
            Language::Ar => &AR,
        }
    }
}

#[derive(Clone, Copy)]
enum TimeUnit {
    Second,
    Minute,
    Hour,
    Day,
    Month,
}

/// Escolhe a forma plural russa (1, 2–4, 5+ e exceções de 11–14).
fn ru_plural(n: u32, one: &'static str, few: &'static str, many: &'static str) -> &'static str {
    let n = n % 100;
    if (11..=14).contains(&n) {
        return many;
    }
    match n % 10 {
        1 => one,
        2..=4 => few,
        _ => many,
    }
}

/// Escolhe a forma plural árabe (1, 2, 3–10, 11+).
fn ar_plural(
    n: u32,
    one: &'static str,
    two: &'static str,
    few: &'static str,
    many: &'static str,
) -> &'static str {
    let n = n % 100;
    if n == 1 {
        one
    } else if n == 2 {
        two
    } else if (3..=10).contains(&n) {
        few
    } else {
        many
    }
}

/// Define a estrutura `Tr` e as tabelas de tradução a partir de uma única
/// lista de campos (inglês, português, espanhol, russo, chinês e árabe),
/// garantindo que nenhum texto fique faltando em algum idioma.
macro_rules! define_tr {
    ($( $field:ident : $en:expr, $pt:expr, $es:expr, $ru:expr, $zh:expr, $ar:expr; )*) => {
        pub struct Tr {
            pub lang: Language,
            $(pub $field: &'static str,)*
        }

        static EN: Tr = Tr { lang: Language::En, $($field: $en,)* };
        static PT: Tr = Tr { lang: Language::PtBr, $($field: $pt,)* };
        static ES: Tr = Tr { lang: Language::Es, $($field: $es,)* };
        static RU: Tr = Tr { lang: Language::Ru, $($field: $ru,)* };
        static ZH: Tr = Tr { lang: Language::Zh, $($field: $zh,)* };
        static AR: Tr = Tr { lang: Language::Ar, $($field: $ar,)* };
    };
}

impl Tr {
    // ----- Textos adaptados por plataforma ----------------------------------

    #[cfg(target_os = "android")]
    pub fn settings_subtitle_platform(&self) -> &'static str {
        match self.lang {
            Language::En => "Adjust appearance, language, calendar date and time formats, notification delivery, free game alerts, remote notifications, and where your data is stored.",
            Language::Ru => "Настройте внешний вид, язык, форматы даты и времени календаря, доставку уведомлений, бесплатные игровые оповещения, удаленные уведомления и место хранения ваших данных.",
            Language::Zh => "调整外观、语言、日历日期和时间格式、通知传递、免费游戏警报、远程通知以及数据存储位置。",
            Language::Ar => "اضبط المظهر واللغة وتاريخ التقويم وتنسيقات الوقت وتسليم الإشعارات وتنبيهات الألعاب المجانية والإشعارات عن بعد ومكان تخزين بياناتك.",
            Language::PtBr => "Ajuste aparência, idioma, formatos de data e horário do calendário, entrega das notificações, alertas de jogos grátis, notificações remotas e onde seus dados ficam salvos.",
            Language::Es => "Ajusta apariencia, idioma, formatos de fecha y hora del calendario, entrega de notificaciones, alertas de juegos gratis, notificaciones remotas y dónde se guardan tus datos.",
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn settings_subtitle_platform(&self) -> &'static str {
        self.settings_subtitle
    }

    #[cfg(target_os = "android")]
    pub fn notification_delivery_desc_platform(&self) -> &'static str {
        match self.lang {
            Language::En => "Choose whether local alerts appear as system notifications, in-app popups, or both. Free game alerts use the same delivery choice.",
            Language::Ru => "Выберите, будут ли локальные оповещения отображаться в виде системных уведомлений, всплывающих окон в приложении или и того, и другого. Бесплатные игровые оповещения используют тот же вариант доставки.",
            Language::Zh => "选择本地警报是否显示为系统通知、应用程序内弹出窗口或两者。免费游戏提醒使用相同的传送选择。",
            Language::Ar => "اختر ما إذا كانت التنبيهات المحلية ستظهر كإشعارات النظام أو النوافذ المنبثقة داخل التطبيق أو كليهما. تستخدم تنبيهات الألعاب المجانية نفس خيار التسليم.",
            Language::PtBr => "Escolha se os avisos locais aparecem como notificações do sistema, popups no app ou ambos. Os alertas de jogos grátis usam a mesma escolha.",
            Language::Es => "Elige si los avisos locales aparecen como notificaciones del sistema, ventanas emergentes en la app o ambos. Los avisos de juegos gratis usan la misma elección.",
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn notification_delivery_desc_platform(&self) -> &'static str {
        self.notification_delivery_desc
    }

    #[cfg(target_os = "android")]
    pub fn notification_delivery_system_platform(&self) -> &'static str {
        match self.lang {
            Language::En => "System only",
            Language::Ru => "Только система",
            Language::Zh => "仅限系统",
            Language::Ar => "النظام فقط",
            Language::PtBr => "Somente sistema",
            Language::Es => "Solo sistema",
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn notification_delivery_system_platform(&self) -> &'static str {
        self.notification_delivery_system
    }

    #[cfg(target_os = "android")]
    pub fn language_desc_platform(&self) -> &'static str {
        match self.lang {
            Language::En => "Changes the app, notifications and dialogs right away.",
            Language::Ru => "Сразу меняет приложение, уведомления и диалоги.",
            Language::Zh => "立即更改应用程序、通知和对话框。",
            Language::Ar => "يغير التطبيق والإشعارات ومربعات الحوار على الفور.",
            Language::PtBr => "Muda o app, as notificações e os diálogos na hora.",
            Language::Es => "Cambia la app, las notificaciones y los diálogos al instante.",
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn language_desc_platform(&self) -> &'static str {
        self.language_desc
    }

    #[cfg(target_os = "android")]
    pub fn sound_file_hint_platform(&self) -> &'static str {
        match self.lang {
            Language::En => "Pick an audio file from your device (WAV, MP3 and other formats supported by your device). It replaces the built-in sound for this notification type. Built-in notification sounds were generated with Eleven Labs Sound Effects.",
            Language::Ru => "Выберите аудиофайл со своего устройства (WAV, MP3 и другие форматы, поддерживаемые вашим устройством). Он заменяет встроенный звук для этого типа уведомлений. Встроенные звуки уведомлений были созданы с помощью звуковых эффектов Eleven Labs.",
            Language::Zh => "从您的设备中选择一个音频文件（WAV、MP3 以及您的设备支持的其他格式）。它取代了此通知类型的内置声音。内置通知声音是通过 11 Labs Sound Effects 生成的。",
            Language::Ar => "اختر ملفًا صوتيًا من جهازك (WAV وMP3 والتنسيقات الأخرى التي يدعمها جهازك). فهو يستبدل الصوت المدمج لهذا النوع من الإشعارات. تم إنشاء أصوات الإشعارات المضمنة باستخدام تأثيرات صوتية من Eleven Labs.",
            Language::PtBr => "Escolha um arquivo de áudio do seu dispositivo (WAV, MP3 e outros formatos compatíveis com o dispositivo). Ele substitui o som padrão deste tipo de notificação. Os sons padrão das notificações foram gerados com Eleven Labs Sound Effects.",
            Language::Es => "Elige un archivo de audio de tu dispositivo (WAV, MP3 y otros formatos compatibles con tu dispositivo). Reemplaza el sonido predeterminado de este tipo de notificación. Los sonidos predeterminados de las notificaciones se generaron con Eleven Labs Sound Effects.",
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn sound_file_hint_platform(&self) -> &'static str {
        self.sound_file_hint
    }

    #[cfg(target_os = "android")]
    pub fn data_location_platform(&self) -> &'static str {
        match self.lang {
            Language::En => "Your reminders and calendar events are saved on this device at:",
            Language::Ru => {
                "Ваши напоминания и события календаря сохраняются на этом устройстве по адресу:"
            }
            Language::Zh => "您的提醒和日历事件保存在此设备上：",
            Language::Ar => "يتم حفظ التذكيرات وأحداث التقويم على هذا الجهاز على:",
            Language::PtBr => {
                "Seus lembretes e eventos do calendário ficam salvos neste dispositivo em:"
            }
            Language::Es => {
                "Tus recordatorios y eventos del calendario se guardan en este dispositivo en:"
            }
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn data_location_platform(&self) -> &'static str {
        self.data_location
    }

    #[cfg(target_os = "android")]
    pub fn backup_hint_platform(&self) -> &'static str {
        match self.lang {
            Language::En => "The backup includes reminders and calendar events (credentials are never included). Use it to move your data to another device or recover after reinstalling the app.",
            Language::Ru => "Резервная копия включает напоминания и события календаря (учетные данные никогда не включаются). Используйте его для перемещения данных на другое устройство или восстановления после переустановки приложения.",
            Language::Zh => "备份包括提醒和日历事件（从不包括凭据）。使用它将您的数据移动到另一台设备或在重新安装应用程序后恢复。",
            Language::Ar => "تتضمن النسخة الاحتياطية تذكيرات وأحداث تقويم (لا يتم تضمين بيانات الاعتماد مطلقًا). استخدمه لنقل بياناتك إلى جهاز آخر أو استعادتها بعد إعادة تثبيت التطبيق.",
            Language::PtBr => "O backup inclui lembretes e eventos do calendário (as credenciais nunca entram). Use para levar seus dados para outro dispositivo ou recuperar depois de reinstalar o app.",
            Language::Es => "La copia de seguridad incluye recordatorios y eventos del calendario (las credenciales nunca se incluyen). Úsala para llevar tus datos a otro dispositivo o recuperarlos después de reinstalar la app.",
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn backup_hint_platform(&self) -> &'static str {
        self.backup_hint
    }

    #[cfg(target_os = "android")]
    pub fn sounds_desc_platform(&self) -> &'static str {
        match self.lang {
            Language::En => "Choose the sound played for each notification type. Choose an option to hear it right away; changes are saved automatically.",
            Language::Ru => "Выберите звук, воспроизводимый для каждого типа уведомлений. Выберите вариант, чтобы услышать его сразу; изменения сохраняются автоматически.",
            Language::Zh => "选择为每种通知类型播放的声音。选择一个选项即可立即收听；更改会自动保存。",
            Language::Ar => "اختر الصوت الذي يتم تشغيله لكل نوع من أنواع الإشعارات. اختر خيارًا للاستماع إليه على الفور؛ يتم حفظ التغييرات تلقائيا.",
            Language::PtBr => "Escolha o som tocado para cada tipo de notificação. Escolha uma opção para ouvir na hora; as alterações são salvas automaticamente.",
            Language::Es => "Elige el sonido que se reproduce para cada tipo de notificación. Elige una opción para escucharlo al instante; los cambios se guardan automáticamente.",
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn sounds_desc_platform(&self) -> &'static str {
        self.sounds_desc
    }

    // ----- Pluralização e unidades de tempo --------------------------------

    fn unit_word(&self, unit: TimeUnit, n: u32) -> &'static str {
        let one = n == 1;
        match (self.lang, unit, one) {
            (Language::En, TimeUnit::Second, true) => "second",
            (Language::En, TimeUnit::Second, false) => "seconds",
            (Language::En, TimeUnit::Minute, true) => "minute",
            (Language::En, TimeUnit::Minute, false) => "minutes",
            (Language::En, TimeUnit::Hour, true) => "hour",
            (Language::En, TimeUnit::Hour, false) => "hours",
            (Language::En, TimeUnit::Day, true) => "day",
            (Language::En, TimeUnit::Day, false) => "days",
            (Language::En, TimeUnit::Month, true) => "month",
            (Language::En, TimeUnit::Month, false) => "months",
            (Language::PtBr, TimeUnit::Second, true) => "segundo",
            (Language::PtBr, TimeUnit::Second, false) => "segundos",
            (Language::PtBr, TimeUnit::Minute, true) => "minuto",
            (Language::PtBr, TimeUnit::Minute, false) => "minutos",
            (Language::PtBr, TimeUnit::Hour, true) => "hora",
            (Language::PtBr, TimeUnit::Hour, false) => "horas",
            (Language::PtBr, TimeUnit::Day, true) => "dia",
            (Language::PtBr, TimeUnit::Day, false) => "dias",
            (Language::PtBr, TimeUnit::Month, true) => "mês",
            (Language::PtBr, TimeUnit::Month, false) => "meses",
            (Language::Es, TimeUnit::Second, true) => "segundo",
            (Language::Es, TimeUnit::Second, false) => "segundos",
            (Language::Es, TimeUnit::Minute, true) => "minuto",
            (Language::Es, TimeUnit::Minute, false) => "minutos",
            (Language::Es, TimeUnit::Hour, true) => "hora",
            (Language::Es, TimeUnit::Hour, false) => "horas",
            (Language::Es, TimeUnit::Day, true) => "día",
            (Language::Es, TimeUnit::Day, false) => "días",
            (Language::Es, TimeUnit::Month, true) => "mes",
            (Language::Es, TimeUnit::Month, false) => "meses",
            (Language::Ru, TimeUnit::Second, _) => ru_plural(n, "секунда", "секунды", "секунд"),
            (Language::Ru, TimeUnit::Minute, _) => ru_plural(n, "минута", "минуты", "минут"),
            (Language::Ru, TimeUnit::Hour, _) => ru_plural(n, "час", "часа", "часов"),
            (Language::Ru, TimeUnit::Day, _) => ru_plural(n, "день", "дня", "дней"),
            (Language::Ru, TimeUnit::Month, _) => ru_plural(n, "месяц", "месяца", "месяцев"),
            (Language::Zh, TimeUnit::Second, _) => "秒",
            (Language::Zh, TimeUnit::Minute, _) => "分钟",
            (Language::Zh, TimeUnit::Hour, _) => "小时",
            (Language::Zh, TimeUnit::Day, _) => "天",
            (Language::Zh, TimeUnit::Month, _) => "个月",
            (Language::Ar, TimeUnit::Second, _) => {
                ar_plural(n, "ثانية", "ثانيتان", "ثوانٍ", "ثانية")
            }
            (Language::Ar, TimeUnit::Minute, _) => {
                ar_plural(n, "دقيقة", "دقيقتان", "دقائق", "دقيقة")
            }
            (Language::Ar, TimeUnit::Hour, _) => ar_plural(n, "ساعة", "ساعتان", "ساعات", "ساعة"),
            (Language::Ar, TimeUnit::Day, _) => ar_plural(n, "يوم", "يومان", "أيام", "يوماً"),
            (Language::Ar, TimeUnit::Month, _) => ar_plural(n, "شهر", "شهران", "أشهر", "شهراً"),
        }
    }

    fn plural(&self, n: u32, unit: TimeUnit) -> String {
        let n = n.max(1);
        if self.lang == Language::Ar && n == 2 {
            self.unit_word(unit, n).to_string()
        } else {
            format!("{n} {}", self.unit_word(unit, n))
        }
    }

    pub fn interval_word(&self, unit: IntervalUnit, n: u32) -> &'static str {
        let one = n == 1;
        match (self.lang, unit, one) {
            (Language::En, IntervalUnit::Seconds, true) => "second",
            (Language::En, IntervalUnit::Seconds, false) => "seconds",
            (Language::En, IntervalUnit::Minutes, true) => "minute",
            (Language::En, IntervalUnit::Minutes, false) => "minutes",
            (Language::En, IntervalUnit::Hours, true) => "hour",
            (Language::En, IntervalUnit::Hours, false) => "hours",
            (Language::En, IntervalUnit::Days, true) => "day",
            (Language::En, IntervalUnit::Days, false) => "days",
            (Language::En, IntervalUnit::Weeks, true) => "week",
            (Language::En, IntervalUnit::Weeks, false) => "weeks",
            (Language::En, IntervalUnit::Months, true) => "month",
            (Language::En, IntervalUnit::Months, false) => "months",
            (Language::En, IntervalUnit::Years, true) => "year",
            (Language::En, IntervalUnit::Years, false) => "years",
            (Language::PtBr, IntervalUnit::Seconds, true) => "segundo",
            (Language::PtBr, IntervalUnit::Seconds, false) => "segundos",
            (Language::PtBr, IntervalUnit::Minutes, true) => "minuto",
            (Language::PtBr, IntervalUnit::Minutes, false) => "minutos",
            (Language::PtBr, IntervalUnit::Hours, true) => "hora",
            (Language::PtBr, IntervalUnit::Hours, false) => "horas",
            (Language::PtBr, IntervalUnit::Days, true) => "dia",
            (Language::PtBr, IntervalUnit::Days, false) => "dias",
            (Language::PtBr, IntervalUnit::Weeks, true) => "semana",
            (Language::PtBr, IntervalUnit::Weeks, false) => "semanas",
            (Language::PtBr, IntervalUnit::Months, true) => "mês",
            (Language::PtBr, IntervalUnit::Months, false) => "meses",
            (Language::PtBr, IntervalUnit::Years, true) => "ano",
            (Language::PtBr, IntervalUnit::Years, false) => "anos",
            (Language::Es, IntervalUnit::Seconds, true) => "segundo",
            (Language::Es, IntervalUnit::Seconds, false) => "segundos",
            (Language::Es, IntervalUnit::Minutes, true) => "minuto",
            (Language::Es, IntervalUnit::Minutes, false) => "minutos",
            (Language::Es, IntervalUnit::Hours, true) => "hora",
            (Language::Es, IntervalUnit::Hours, false) => "horas",
            (Language::Es, IntervalUnit::Days, true) => "día",
            (Language::Es, IntervalUnit::Days, false) => "días",
            (Language::Es, IntervalUnit::Weeks, true) => "semana",
            (Language::Es, IntervalUnit::Weeks, false) => "semanas",
            (Language::Es, IntervalUnit::Months, true) => "mes",
            (Language::Es, IntervalUnit::Months, false) => "meses",
            (Language::Es, IntervalUnit::Years, true) => "año",
            (Language::Es, IntervalUnit::Years, false) => "años",
            (Language::Ru, IntervalUnit::Seconds, _) => {
                ru_plural(n, "секунда", "секунды", "секунд")
            }
            (Language::Ru, IntervalUnit::Minutes, _) => ru_plural(n, "минута", "минуты", "минут"),
            (Language::Ru, IntervalUnit::Hours, _) => ru_plural(n, "час", "часа", "часов"),
            (Language::Ru, IntervalUnit::Days, _) => ru_plural(n, "день", "дня", "дней"),
            (Language::Ru, IntervalUnit::Weeks, _) => ru_plural(n, "неделя", "недели", "недель"),
            (Language::Ru, IntervalUnit::Months, _) => ru_plural(n, "месяц", "месяца", "месяцев"),
            (Language::Ru, IntervalUnit::Years, _) => ru_plural(n, "год", "года", "лет"),
            (Language::Zh, IntervalUnit::Seconds, _) => "秒",
            (Language::Zh, IntervalUnit::Minutes, _) => "分钟",
            (Language::Zh, IntervalUnit::Hours, _) => "小时",
            (Language::Zh, IntervalUnit::Days, _) => "天",
            (Language::Zh, IntervalUnit::Weeks, _) => "周",
            (Language::Zh, IntervalUnit::Months, _) => "个月",
            (Language::Zh, IntervalUnit::Years, _) => "年",
            (Language::Ar, IntervalUnit::Seconds, _) => {
                ar_plural(n, "ثانية", "ثانيتان", "ثوانٍ", "ثانية")
            }
            (Language::Ar, IntervalUnit::Minutes, _) => {
                ar_plural(n, "دقيقة", "دقيقتان", "دقائق", "دقيقة")
            }
            (Language::Ar, IntervalUnit::Hours, _) => {
                ar_plural(n, "ساعة", "ساعتان", "ساعات", "ساعة")
            }
            (Language::Ar, IntervalUnit::Days, _) => ar_plural(n, "يوم", "يومان", "أيام", "يوماً"),
            (Language::Ar, IntervalUnit::Weeks, _) => {
                ar_plural(n, "أسبوع", "أسبوعان", "أسابيع", "أسبوعاً")
            }
            (Language::Ar, IntervalUnit::Months, _) => ar_plural(n, "شهر", "شهران", "أشهر", "شهراً"),
            (Language::Ar, IntervalUnit::Years, _) => ar_plural(n, "سنة", "سنتان", "سنوات", "سنةً"),
        }
    }

    pub fn interval_button(&self, unit: IntervalUnit) -> &'static str {
        match (self.lang, unit) {
            (Language::En, IntervalUnit::Seconds) => "Seconds",
            (Language::Ru, IntervalUnit::Seconds) => "Секунды",
            (Language::Zh, IntervalUnit::Seconds) => "秒",
            (Language::Ar, IntervalUnit::Seconds) => "ثوانٍ",
            (Language::En, IntervalUnit::Minutes) => "Minutes",
            (Language::Ru, IntervalUnit::Minutes) => "Минуты",
            (Language::Zh, IntervalUnit::Minutes) => "分钟",
            (Language::Ar, IntervalUnit::Minutes) => "دقائق",
            (Language::En, IntervalUnit::Hours) => "Hours",
            (Language::Ru, IntervalUnit::Hours) => "Часы",
            (Language::Zh, IntervalUnit::Hours) => "小时",
            (Language::Ar, IntervalUnit::Hours) => "ساعات",
            (Language::En, IntervalUnit::Days) => "Days",
            (Language::Ru, IntervalUnit::Days) => "Дни",
            (Language::Zh, IntervalUnit::Days) => "天",
            (Language::Ar, IntervalUnit::Days) => "أيام",
            (Language::En, IntervalUnit::Weeks) => "Weeks",
            (Language::Ru, IntervalUnit::Weeks) => "Недели",
            (Language::Zh, IntervalUnit::Weeks) => "周数",
            (Language::Ar, IntervalUnit::Weeks) => "أسابيع",
            (Language::En, IntervalUnit::Months) => "Months",
            (Language::Ru, IntervalUnit::Months) => "Месяцы",
            (Language::Zh, IntervalUnit::Months) => "几个月",
            (Language::Ar, IntervalUnit::Months) => "شهور",
            (Language::En, IntervalUnit::Years) => "Years",
            (Language::Ru, IntervalUnit::Years) => "Годы",
            (Language::Zh, IntervalUnit::Years) => "年",
            (Language::Ar, IntervalUnit::Years) => "سنين",
            (Language::PtBr, IntervalUnit::Seconds) => "Segundos",
            (Language::PtBr, IntervalUnit::Minutes) => "Minutos",
            (Language::PtBr, IntervalUnit::Hours) => "Horas",
            (Language::PtBr, IntervalUnit::Days) => "Dias",
            (Language::PtBr, IntervalUnit::Weeks) => "Semanas",
            (Language::PtBr, IntervalUnit::Months) => "Meses",
            (Language::PtBr, IntervalUnit::Years) => "Anos",
            (Language::Es, IntervalUnit::Seconds) => "Segundos",
            (Language::Es, IntervalUnit::Minutes) => "Minutos",
            (Language::Es, IntervalUnit::Hours) => "Horas",
            (Language::Es, IntervalUnit::Days) => "Días",
            (Language::Es, IntervalUnit::Weeks) => "Semanas",
            (Language::Es, IntervalUnit::Months) => "Meses",
            (Language::Es, IntervalUnit::Years) => "Años",
        }
    }

    pub fn interval_phrase(&self, n: u32, unit: IntervalUnit) -> String {
        let n = n.max(1);
        match self.lang {
            Language::Ru if n == 1 => match unit {
                IntervalUnit::Seconds => "каждую секунду".to_string(),
                IntervalUnit::Minutes => "каждую минуту".to_string(),
                IntervalUnit::Hours => "каждый час".to_string(),
                IntervalUnit::Days => "каждый день".to_string(),
                IntervalUnit::Weeks => "каждую неделю".to_string(),
                IntervalUnit::Months => "каждый месяц".to_string(),
                IntervalUnit::Years => "каждый год".to_string(),
            },
            Language::Ru => format!("каждые {n} {}", self.interval_word(unit, n)),
            Language::Ar if n == 1 => match unit {
                IntervalUnit::Seconds => "كل ثانية".to_string(),
                IntervalUnit::Minutes => "كل دقيقة".to_string(),
                IntervalUnit::Hours => "كل ساعة".to_string(),
                IntervalUnit::Days => "كل يوم".to_string(),
                IntervalUnit::Weeks => "كل أسبوع".to_string(),
                IntervalUnit::Months => "كل شهر".to_string(),
                IntervalUnit::Years => "كل سنة".to_string(),
            },
            Language::Ar if n == 2 => match unit {
                IntervalUnit::Seconds => "كل ثانيتين".to_string(),
                IntervalUnit::Minutes => "كل دقيقتين".to_string(),
                IntervalUnit::Hours => "كل ساعتين".to_string(),
                IntervalUnit::Days => "كل يومين".to_string(),
                IntervalUnit::Weeks => "كل أسبوعين".to_string(),
                IntervalUnit::Months => "كل شهرين".to_string(),
                IntervalUnit::Years => "كل سنتين".to_string(),
            },
            Language::Ar => format!("كل {n} {}", self.interval_word(unit, n)),
            _ => format!("{} {n} {}", self.every_prefix, self.interval_word(unit, n)),
        }
    }

    // ----- Tempo relativo ---------------------------------------------------

    pub fn humanize_minutes(&self, total_minutes: u32) -> String {
        let minutes = total_minutes.max(1);
        let hours = minutes / 60;
        let mins = minutes % 60;
        match (hours, mins) {
            (0, m) => self.plural(m, TimeUnit::Minute),
            (h, 0) => self.plural(h, TimeUnit::Hour),
            (h, m) => format!(
                "{} {} {}",
                self.plural(h, TimeUnit::Hour),
                self.and_word,
                self.plural(m, TimeUnit::Minute)
            ),
        }
    }

    /// Diferença legível entre duas datas (`to` deve ser posterior a `from`).
    /// Ex.: "5 months and 12 days", "3 days and 4 hours".
    pub fn humanize_span(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> String {
        let diff = to - from;
        if diff.num_seconds() <= 0 {
            return self.less_than_minute.to_string();
        }
        if diff.num_minutes() < 1 {
            return self.plural(diff.num_seconds() as u32, TimeUnit::Second);
        }

        let mut months = 0u32;
        if diff.num_days() >= 28 {
            let mut guess = ((diff.num_days() / 30) as u32).saturating_add(1).min(1200);
            while guess > 0 {
                match from.checked_add_months(Months::new(guess)) {
                    Some(candidate) if candidate <= to => break,
                    _ => guess -= 1,
                }
            }
            months = guess;
        }

        let after_months = from.checked_add_months(Months::new(months)).unwrap_or(from);
        let rem = to - after_months;
        let days = rem.num_days();
        let hours = rem.num_hours() - days * 24;
        let minutes = rem.num_minutes() - rem.num_hours() * 60;

        if months > 0 {
            if days > 0 {
                format!(
                    "{} {} {}",
                    self.plural(months, TimeUnit::Month),
                    self.and_word,
                    self.plural(days as u32, TimeUnit::Day)
                )
            } else {
                self.plural(months, TimeUnit::Month)
            }
        } else if days > 0 {
            if hours > 0 {
                format!(
                    "{} {} {}",
                    self.plural(days as u32, TimeUnit::Day),
                    self.and_word,
                    self.plural(hours as u32, TimeUnit::Hour)
                )
            } else {
                self.plural(days as u32, TimeUnit::Day)
            }
        } else if hours > 0 {
            if minutes > 0 {
                format!(
                    "{} {} {}",
                    self.plural(hours as u32, TimeUnit::Hour),
                    self.and_word,
                    self.plural(minutes as u32, TimeUnit::Minute)
                )
            } else {
                self.plural(hours as u32, TimeUnit::Hour)
            }
        } else {
            self.plural(minutes.max(1) as u32, TimeUnit::Minute)
        }
    }

    /// Versão compacta para o pill de status: "5 months", "12 days".
    pub fn compact_span(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> String {
        let diff = to - from;
        let days = diff.num_days();
        if days >= 28 {
            let mut guess = ((days / 30) as u32).saturating_add(1).min(1200);
            while guess > 1 {
                match from.checked_add_months(Months::new(guess)) {
                    Some(candidate) if candidate <= to => break,
                    _ => guess -= 1,
                }
            }
            if guess <= 1 && days < 45 {
                return self.plural(days as u32, TimeUnit::Day);
            }
            return self.plural(guess, TimeUnit::Month);
        }
        if days >= 1 {
            return self.plural(days as u32, TimeUnit::Day);
        }
        let hours = diff.num_hours();
        if hours >= 1 {
            self.plural(hours as u32, TimeUnit::Hour)
        } else {
            let minutes = diff.num_minutes();
            if minutes >= 1 {
                self.plural(minutes as u32, TimeUnit::Minute)
            } else {
                self.plural(diff.num_seconds().max(1) as u32, TimeUnit::Second)
            }
        }
    }

    pub fn countdown_due(&self, span: &str) -> String {
        match self.lang {
            Language::En => format!("Overdue by {span}"),
            Language::Ru => format!("Просрочено на {span}"),
            Language::Zh => format!("已逾期 {span}"),
            Language::Ar => format!("متأخر منذ {span}"),
            Language::PtBr => format!("Vencido há {span}"),
            Language::Es => format!("Vencido hace {span}"),
        }
    }

    pub fn countdown_in(&self, span: &str) -> String {
        match self.lang {
            Language::Zh => format!("{span}后"),
            Language::Ar => format!("بعد {span}"),
            _ => format!("{} {span}", self.in_lower),
        }
    }

    pub fn status_in_days(&self, days: i64) -> String {
        let days = days.max(1) as u32;
        match self.lang {
            Language::Ar if days == 2 => format!("{} يومين", self.in_cap),
            _ => format!("{} {}", self.in_cap, self.plural(days, TimeUnit::Day)),
        }
    }

    pub fn status_in_hours(&self, hours: i64) -> String {
        let hours = hours.max(1) as u32;
        match self.lang {
            Language::En | Language::PtBr | Language::Es => {
                format!("{} {hours} h", self.in_cap)
            }
            Language::Ru => format!(
                "{} {hours} {}",
                self.in_cap,
                ru_plural(hours, "час", "часа", "часов")
            ),
            Language::Zh => format!("{} {hours} 小时", self.in_cap),
            Language::Ar if hours == 2 => format!("{} ساعتين", self.in_cap),
            Language::Ar => format!(
                "{} {hours} {}",
                self.in_cap,
                ar_plural(hours, "ساعة", "ساعتان", "ساعات", "ساعة")
            ),
        }
    }

    pub fn status_in_seconds(&self, seconds: i64) -> String {
        let seconds = seconds.max(1) as u32;
        match self.lang {
            Language::En | Language::PtBr | Language::Es => {
                format!("{} {seconds} s", self.in_cap)
            }
            Language::Ru => format!(
                "{} {seconds} {}",
                self.in_cap,
                ru_plural(seconds, "секунда", "секунды", "секунд")
            ),
            Language::Zh => format!("{} {seconds} 秒", self.in_cap),
            Language::Ar if seconds == 2 => format!("{} ثانيتين", self.in_cap),
            Language::Ar => format!(
                "{} {seconds} {}",
                self.in_cap,
                ar_plural(seconds, "ثانية", "ثانيتين", "ثوانٍ", "ثانية")
            ),
        }
    }

    pub fn status_in_compact(&self, span: &str) -> String {
        format!("{} {span}", self.in_cap)
    }

    // ----- Datas ------------------------------------------------------------

    /// Resolve `Auto` para a ordem usada tradicionalmente pelo idioma.
    #[allow(dead_code)]
    pub fn resolve_date_format(&self, format: DateFormat) -> DateFormat {
        match format {
            DateFormat::Auto => match self.lang {
                Language::En => DateFormat::Mdy,
                Language::Zh => DateFormat::Ymd,
                Language::PtBr | Language::Es | Language::Ru | Language::Ar => DateFormat::Dmy,
            },
            other => other,
        }
    }

    /// Resolve `Auto` para 12h em inglês e 24h em português/espanhol.
    pub fn resolve_time_format(&self, format: TimeFormat) -> TimeFormat {
        match format {
            TimeFormat::Auto => match self.lang {
                Language::En => TimeFormat::TwelveHour,
                Language::PtBr | Language::Es | Language::Ru | Language::Zh | Language::Ar => {
                    TimeFormat::TwentyFourHour
                }
            },
            other => other,
        }
    }

    fn time_connector(&self) -> &'static str {
        match self.lang {
            Language::En => "at",
            Language::PtBr => "às",
            Language::Es => "a las",
            Language::Ru => "в",
            Language::Zh => "",
            Language::Ar => "الساعة",
        }
    }

    pub fn format_time_with(&self, hour: u32, minute: u32, format: TimeFormat) -> String {
        let hour = hour.min(23);
        let minute = minute.min(59);
        match self.resolve_time_format(format) {
            TimeFormat::TwelveHour => {
                let (h12, suffix) = match hour {
                    0 => (12, self.time_am),
                    1..=11 => (hour, self.time_am),
                    12 => (12, self.time_pm),
                    _ => (hour - 12, self.time_pm),
                };
                format!("{h12}:{minute:02} {suffix}")
            }
            TimeFormat::TwentyFourHour | TimeFormat::Auto => format!("{hour:02}:{minute:02}"),
        }
    }

    pub fn format_naive_full_with(
        &self,
        local: NaiveDateTime,
        date_format: DateFormat,
        time_format: TimeFormat,
    ) -> String {
        let date = local.date();
        let date_text = match date_format {
            DateFormat::Auto => match self.lang {
                Language::En => format!(
                    "{} {}, {}",
                    self.month_short(date.month()),
                    date.day(),
                    date.year()
                ),
                Language::PtBr | Language::Es => {
                    format!("{:02}/{:02}/{}", date.day(), date.month(), date.year())
                }
                Language::Ru => format!("{:02}.{:02}.{}", date.day(), date.month(), date.year()),
                Language::Zh => format!("{}年{}月{}日", date.year(), date.month(), date.day()),
                Language::Ar => format!("{:02}/{:02}/{}", date.day(), date.month(), date.year()),
            },
            other => self.format_date_short_with(date, other),
        };
        let time_text = self.format_time_with(local.hour(), local.minute(), time_format);
        if self.lang == Language::Zh {
            format!("{date_text} {time_text}")
        } else {
            format!("{date_text} {} {time_text}", self.time_connector())
        }
    }

    #[allow(dead_code)]
    pub fn format_naive_full(&self, local: NaiveDateTime) -> String {
        self.format_naive_full_with(local, DateFormat::Auto, TimeFormat::Auto)
    }

    pub fn format_local_full_with(
        &self,
        dt: DateTime<Utc>,
        date_format: DateFormat,
        time_format: TimeFormat,
    ) -> String {
        self.format_naive_full_with(
            dt.with_timezone(&Local).naive_local(),
            date_format,
            time_format,
        )
    }

    #[allow(dead_code)]
    pub fn format_local_full(&self, dt: DateTime<Utc>) -> String {
        self.format_local_full_with(dt, DateFormat::Auto, TimeFormat::Auto)
    }

    pub fn today_label_with(&self, format: DateFormat) -> String {
        if format == DateFormat::Auto {
            return self.today_label();
        }
        let today = Local::now().date_naive();
        let weekday = self.weekday_name(today.weekday().num_days_from_monday() as usize);
        format!("{weekday}, {}", self.format_date_short_with(today, format))
    }

    pub fn today_label(&self) -> String {
        let today = Local::now().date_naive();
        let weekday = self.weekday_name(today.weekday().num_days_from_monday() as usize);
        let month = self.month_name_genitive(today.month());
        match self.lang {
            Language::En => format!("{weekday}, {month} {}", today.day()),
            Language::PtBr | Language::Es => format!("{weekday}, {} de {month}", today.day()),
            Language::Ru => format!("{weekday}, {} {month}", today.day()),
            Language::Zh => format!("{}月{}日 {weekday}", today.month(), today.day()),
            Language::Ar => format!("{weekday}، {} {month}", today.day()),
        }
    }

    // ----- Contagens e frases dinâmicas ------------------------------------

    pub fn reminders_count(&self, n: usize) -> String {
        let word = match self.lang {
            Language::En => {
                if n == 1 {
                    "reminder"
                } else {
                    "reminders"
                }
            }
            Language::Ru => ru_plural(n as u32, "напоминание", "напоминания", "напоминаний"),
            Language::Zh => "条提醒",
            Language::Ar => ar_plural(n as u32, "تذكير", "تذكيران", "تذكيرات", "تذكيراً"),
            Language::PtBr => {
                if n == 1 {
                    "lembrete"
                } else {
                    "lembretes"
                }
            }
            Language::Es => {
                if n == 1 {
                    "recordatorio"
                } else {
                    "recordatorios"
                }
            }
        };
        if self.lang == Language::Ar && n == 2 {
            word.to_string()
        } else {
            format!("{n} {word}")
        }
    }

    pub fn needs_attention(&self, n: usize) -> String {
        let text = self.reminders_count(n);
        match (self.lang, n == 1) {
            (Language::En, true) => format!("{text} needs your attention"),
            (Language::Ru, true) => format!("{text} требует вашего внимания"),
            (Language::Zh, true) => format!("{text}需要您的关注"),
            (Language::Ar, true) => format!("{text} يحتاج إلى اهتمامكم"),
            (Language::En, false) => format!("{text} need your attention"),
            (Language::Ru, false) => format!("{text} требует вашего внимания"),
            (Language::Zh, false) => format!("{text}需要您的关注"),
            (Language::Ar, false) => format!("{text} بحاجة إلى اهتمامكم"),
            (Language::PtBr, true) => format!("{text} precisa da sua atenção"),
            (Language::PtBr, false) => format!("{text} precisam da sua atenção"),
            (Language::Es, true) => format!("{text} necesita tu atención"),
            (Language::Es, false) => format!("{text} necesitan tu atención"),
        }
    }

    pub fn total_with_due(&self, total_text: &str, due_text: &str) -> String {
        format!("{total_text} {}  •  {due_text}", self.in_total)
    }

    pub fn all_caught_up_sub(&self, total_text: &str) -> String {
        format!("{total_text}  •  {}", self.all_caught_up_suffix)
    }

    pub fn waiting_check(&self, n: usize) -> String {
        format!("{} {}", self.reminders_count(n), self.waiting_check_suffix)
    }

    pub fn active_sub(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, _) => format!("{n} active, {}", self.active_suffix),
            (Language::Ru, _) => format!("{n} активен, {}", self.active_suffix),
            (Language::Zh, _) => format!("{n} 有源，{}", self.active_suffix),
            (Language::Ar, _) => format!("{n} نشط، {}", self.active_suffix),
            (Language::PtBr, true) => format!("1 ativo, {}", self.active_suffix),
            (Language::PtBr, false) => format!("{n} ativos, {}", self.active_suffix),
            (Language::Es, true) => format!("1 activo, {}", self.active_suffix),
            (Language::Es, false) => format!("{n} activos, {}", self.active_suffix),
        }
    }

    pub fn paused_sub(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, true) => format!("1 paused — {}", self.paused_suffix),
            (Language::Ru, true) => format!("1 приостановлено — {}", self.paused_suffix),
            (Language::Zh, true) => format!("1 暂停 — {}", self.paused_suffix),
            (Language::Ar, true) => format!("1 متوقف مؤقتًا - {}", self.paused_suffix),
            (Language::En, false) => format!("{n} paused — {}", self.paused_suffix),
            (Language::Ru, false) => format!("{n} приостановлен — {}", self.paused_suffix),
            (Language::Zh, false) => format!("{n} 已暂停 — {}", self.paused_suffix),
            (Language::Ar, false) => format!("تم إيقاف {n} مؤقتًا — {}", self.paused_suffix),
            (Language::PtBr, true) => format!("1 pausado — {}", self.paused_suffix),
            (Language::PtBr, false) => format!("{n} pausados — {}", self.paused_suffix),
            (Language::Es, true) => format!("1 pausado — {}", self.paused_suffix),
            (Language::Es, false) => format!("{n} pausados — {}", self.paused_suffix),
        }
    }

    pub fn search_empty_body(&self, query: &str) -> String {
        match self.lang {
            Language::En => format!("No reminder matches the search “{query}”."),
            Language::Ru => format!("Ни одно напоминание не соответствует запросу «{query}»."),
            Language::Zh => format!("没有与搜索“{query}”匹配的提醒。"),
            Language::Ar => format!("لا يوجد تذكير يطابق البحث \"{query}\"."),
            Language::PtBr => format!("Nenhum lembrete corresponde à busca “{query}”."),
            Language::Es => format!("Ningún recordatorio coincide con la búsqueda “{query}”."),
        }
    }

    pub fn times_word(&self, n: u32) -> String {
        match self.lang {
            Language::En => format!("{n} {}", if n == 1 { "time" } else { "times" }),
            Language::Ru => format!("{n} {}", ru_plural(n, "раз", "раза", "раз")),
            Language::Zh => format!("{n} 次"),
            Language::Ar if n == 1 => "مرة واحدة".to_string(),
            Language::Ar if n == 2 => "مرتان".to_string(),
            Language::Ar => format!("{n} {}", ar_plural(n, "مرة", "مرتان", "مرات", "مرة")),
            Language::PtBr => format!("{n} {}", if n == 1 { "vez" } else { "vezes" }),
            Language::Es => format!("{n} {}", if n == 1 { "vez" } else { "veces" }),
        }
    }

    pub fn extra_times(&self, n: u32) -> String {
        match self.lang {
            Language::En if n == 1 => "1 more time".to_string(),
            Language::Ru if n == 1 => "ещё 1 раз".to_string(),
            Language::Zh if n == 1 => "再 1 次".to_string(),
            Language::Ar if n == 1 => "مرة أخرى".to_string(),
            Language::En => format!("{n} more times"),
            Language::Ru => format!("ещё {n} {}", ru_plural(n, "раз", "раза", "раз")),
            Language::Zh => format!("再 {n} 次"),
            Language::Ar if n == 2 => "مرتان إضافيتان".to_string(),
            Language::Ar => format!(
                "{n} {}",
                ar_plural(
                    n,
                    "مرة إضافية",
                    "مرتان إضافيتان",
                    "مرات إضافية",
                    "مرة إضافية"
                )
            ),
            Language::PtBr | Language::Es => self.times_word(n),
        }
    }

    pub fn alerts_count(&self, n: u32) -> String {
        let word = match self.lang {
            Language::En => {
                if n == 1 {
                    "alert"
                } else {
                    "alerts"
                }
            }
            Language::Ru => ru_plural(n, "оповещение", "оповещения", "оповещений"),
            Language::Zh => "条提醒",
            Language::Ar => ar_plural(n, "تنبيه", "تنبيهان", "تنبيهات", "تنبيهًا"),
            Language::PtBr => {
                if n == 1 {
                    "aviso"
                } else {
                    "avisos"
                }
            }
            Language::Es => {
                if n == 1 {
                    "aviso"
                } else {
                    "avisos"
                }
            }
        };
        if self.lang == Language::Ar && n == 2 {
            word.to_string()
        } else {
            format!("{n} {word}")
        }
    }

    pub fn repeat_phrase(&self, n: u32, every: &str) -> String {
        match self.lang {
            Language::En if n == 1 => format!("repeats 1 more time every {every}"),
            Language::Ru if n == 1 => format!("повторяется ещё 1 раз, интервал: {every}"),
            Language::Zh if n == 1 => format!("每 {every} 重复 1 次"),
            Language::Ar if n == 1 => format!("يتكرر مرة أخرى كل {every}"),
            Language::En => format!("repeats {n} more times every {every}"),
            Language::Ru => format!(
                "повторяется ещё {n} {}, интервал: {every}",
                ru_plural(n, "раз", "раза", "раз")
            ),
            Language::Zh => format!("每 {every} 重复 {n} 次"),
            Language::Ar => format!("يتكرر {n} مرات إضافية كل {every}"),
            Language::PtBr => format!("repete mais {} a cada {every}", self.times_word(n)),
            Language::Es => format!("se repite {} más cada {every}", self.times_word(n)),
        }
    }

    pub fn repeat_more_suffix(&self, n: u32) -> String {
        match self.lang {
            Language::En => format!("{}, in addition to the first alert", self.times_word(n)),
            Language::Ru => format!("{}, помимо первого оповещения", self.times_word(n)),
            Language::Zh => format!("{}，不含第一次提醒", self.times_word(n)),
            Language::Ar => format!("{} بالإضافة إلى التنبيه الأول", self.times_word(n)),
            Language::PtBr => format!("{}, além do primeiro aviso", self.times_word(n)),
            Language::Es => format!("{}, además del primer aviso", self.times_word(n)),
        }
    }

    pub fn repeat_total(&self, total: u32, extra: u32, every_human: &str) -> String {
        let total_text = self.alerts_count(total);
        let extra_text = self.extra_times(extra);
        match self.lang {
            Language::En => format!(
                "Total: up to {total_text} per cycle — the first when due and {extra_text} every {every_human}."
            ),
            Language::Ru => format!(
                "Итого: до {total_text} за цикл — первое в срок и {extra_text}, интервал: {every_human}."
            ),
            Language::Zh => format!(
                "总计：每周期最多 {total_text} — 到期时 1 次，之后每 {every_human} 再提醒 {extra_text}。"
            ),
            Language::Ar => format!(
                "الإجمالي: حتى {total_text} لكل دورة — الأولى عند الاستحقاق و{extra_text} كل {every_human}."
            ),
            Language::PtBr => format!(
                "Total: até {total_text} por ciclo — o primeiro ao vencer e mais {extra_text} a cada {every_human}."
            ),
            Language::Es => format!(
                "Total: hasta {total_text} por ciclo — el primero al vencer y {extra_text} más cada {every_human}."
            ),
        }
    }

    pub fn next_reminder_label(&self, dt: &str) -> String {
        match self.lang {
            Language::En => format!("Next reminder: {dt}"),
            Language::Ru => format!("Следующее напоминание: {dt}"),
            Language::Zh => format!("下一个提醒：{dt}"),
            Language::Ar => format!("التذكير التالي: {dt}"),
            Language::PtBr => format!("Próximo lembrete: {dt}"),
            Language::Es => format!("Próximo recordatorio: {dt}"),
        }
    }

    pub fn next_preview_sub(&self, span: &str, n: u32, unit: IntervalUnit) -> String {
        let unit_word = self.interval_word(unit, n);
        match self.lang {
            Language::En => format!("in {span}  •  every {n} {unit_word}"),
            Language::Ru => format!("через {span}  •  {}", self.interval_phrase(n, unit)),
            Language::Zh => format!("{span}后  •  每 {n} {unit_word}"),
            Language::Ar => format!("خلال {span}  •  {}", self.interval_phrase(n, unit)),
            Language::PtBr => format!("em {span}  •  a cada {n} {unit_word}"),
            Language::Es => format!("en {span}  •  cada {n} {unit_word}"),
        }
    }

    pub fn alert_progress(&self, seq: u32, total: u32) -> String {
        match self.lang {
            Language::En => format!("Alert {seq} of {total} in this cycle"),
            Language::Ru => format!("Оповещение {seq} из {total} в этом цикле"),
            Language::Zh => format!("本周期第 {seq} 次提醒（共 {total} 次）"),
            Language::Ar => format!("التنبيه {seq} من {total} في هذه الدورة"),
            Language::PtBr => format!("Aviso {seq} de {total} neste ciclo"),
            Language::Es => format!("Aviso {seq} de {total} en este ciclo"),
        }
    }

    pub fn due_body(&self, due_text: &str, seq: u32, total: u32) -> String {
        match self.lang {
            Language::En => {
                if total > 1 {
                    format!(
                        "Due on {due_text} (alert {seq} of {total}).
Mark as done when resolved."
                    )
                } else {
                    format!(
                        "Due on {due_text}.
Mark as done when resolved."
                    )
                }
            }
            Language::Ru => {
                if total > 1 {
                    format!(
                        "Срок: {due_text} (оповещение {seq} из {total}).
Отметьте как выполненное после решения."
                    )
                } else {
                    format!(
                        "Срок: {due_text}.
Отметьте как выполненное после решения."
                    )
                }
            }
            Language::Zh => {
                if total > 1 {
                    format!(
                        "到期时间：{due_text}（第 {seq} 次提醒，共 {total} 次）。
解决后标记为完成。"
                    )
                } else {
                    format!(
                        "到期时间：{due_text}。
解决后标记为完成。"
                    )
                }
            }
            Language::Ar => {
                if total > 1 {
                    format!(
                        "الاستحقاق: {due_text} (تنبيه {seq} من {total}).
ضع علامة \"تم\" عند الانتهاء."
                    )
                } else {
                    format!(
                        "الاستحقاق: {due_text}.
ضع علامة \"تم\" عند الانتهاء."
                    )
                }
            }
            Language::PtBr => {
                if total > 1 {
                    format!(
                        "Venceu em {due_text} (aviso {seq} de {total}).
Marque como conferido quando resolver."
                    )
                } else {
                    format!(
                        "Venceu em {due_text}.
Marque como conferido quando resolver."
                    )
                }
            }
            Language::Es => {
                if total > 1 {
                    format!(
                        "Venció el {due_text} (aviso {seq} de {total}).
Márcalo como hecho cuando lo resuelvas."
                    )
                } else {
                    format!(
                        "Venció el {due_text}.
Márcalo como hecho cuando lo resuelvas."
                    )
                }
            }
        }
    }

    // ----- Modais e mensagens ----------------------------------------------

    pub fn delete_body(&self, title: &str) -> String {
        match self.lang {
            Language::En => {
                format!("“{title}” will be removed from your list. This action cannot be undone.")
            }
            Language::Ru => {
                format!(
                    "«{title}» будет удален из вашего списка. Это действие невозможно отменить."
                )
            }
            Language::Zh => {
                format!("“{title}”将从您的列表中删除。此操作无法撤消。")
            }
            Language::Ar => {
                format!("ستتم إزالة \"{title}\" من قائمتك. لا يمكن التراجع عن هذا الإجراء.")
            }
            Language::PtBr => {
                format!("“{title}” será removido da sua lista. Essa ação não pode ser desfeita.")
            }
            Language::Es => {
                format!("“{title}” se eliminará de tu lista. Esta acción no se puede deshacer.")
            }
        }
    }

    pub fn merge_button(&self, new_count: usize) -> String {
        if new_count == 0 {
            self.merge_button_none.to_string()
        } else {
            match self.lang {
                Language::En => format!("Merge with current  (+{new_count})"),
                Language::Ru => format!("Объединить с текущими (+{new_count})"),
                Language::Zh => format!("与当前列表合并 (+{new_count})"),
                Language::Ar => format!("دمج مع الحالي (+{new_count})"),
                Language::PtBr => format!("Mesclar com os atuais  (+{new_count})"),
                Language::Es => format!("Combinar con los actuales  (+{new_count})"),
            }
        }
    }

    pub fn merge_note_none(&self, incoming_count: usize) -> String {
        match self.lang {
            Language::En => format!(
                "No new items: all {incoming_count} in the file are already in your list (by identifier)."
            ),
            Language::Ru => format!(
                "Новых элементов нет: все {incoming_count} в файле уже есть в вашем списке (по идентификатору)."
            ),
            Language::Zh => format!(
                "无新项目：文件中的所有 {incoming_count} 均已在您的列表中（按标识符）。"
            ),
            Language::Ar => format!(
                "لا توجد عناصر جديدة: جميع {incoming_count} الموجودة في الملف موجودة بالفعل في قائمتك (حسب المعرف)."
            ),
            Language::PtBr => format!(
                "Nenhum item novo: todos os {incoming_count} do arquivo já estão na sua lista (pelo identificador)."
            ),
            Language::Es => format!(
                "Ningún elemento nuevo: todos los {incoming_count} del archivo ya están en tu lista (por identificador)."
            ),
        }
    }

    pub fn merge_note_some(&self, duplicates: usize) -> String {
        match self.lang {
            Language::En => format!(
                "Adds the new items (by identifier). Already in your list: {duplicates}."
            ),
            Language::Ru => format!(
                "Добавляет новые элементы (по идентификатору). Уже в вашем списке: {duplicates}."
            ),
            Language::Zh => format!(
                "添加新项目（按标识符）。已在您的列表中：{duplicates}。"
            ),
            Language::Ar => format!(
                "يضيف العناصر الجديدة (حسب المعرف). موجود بالفعل في قائمتك: {duplicates}."
            ),
            Language::PtBr => format!(
                "Adiciona os itens novos (pelo identificador). Já presentes na sua lista: {duplicates}."
            ),
            Language::Es => format!(
                "Añade los elementos nuevos (por identificador). Ya están en tu lista: {duplicates}."
            ),
        }
    }

    pub fn replace_note(&self, current_text: &str) -> String {
        match self.lang {
            Language::En => format!(
                "Deletes {current_text} from your list and uses only the backup content."
            ),
            Language::Ru => format!(
                "Удаляет {current_text} из вашего списка и использует только резервную копию."
            ),
            Language::Zh => format!(
                "从列表中删除 {current_text} 并仅使用备份内容。"
            ),
            Language::Ar => format!(
                "يحذف {current_text} من قائمتك ويستخدم محتوى النسخة الاحتياطية فقط."
            ),
            Language::PtBr => format!(
                "Apaga {current_text} da sua lista e usa apenas o conteúdo do backup."
            ),
            Language::Es => format!(
                "Elimina {current_text} de tu lista y usa solo el contenido de la copia de seguridad."
            ),
        }
    }

    pub fn import_counts(&self, incoming_text: &str, current_text: &str) -> String {
        match self.lang {
            Language::En => {
                format!("{incoming_text} found in the file  •  {current_text} in your current list")
            }
            Language::Ru => {
                format!("{incoming_text} найден в файле  •  {current_text} в вашем текущем списке")
            }
            Language::Zh => {
                format!("文件中找到 {incoming_text}  •  当前列表中的 {current_text}")
            }
            Language::Ar => {
                format!(
                    "تم العثور على {incoming_text} في الملف  •  {current_text} في قائمتك الحالية"
                )
            }
            Language::PtBr => format!(
                "{incoming_text} encontrados no arquivo  •  {current_text} na sua lista atual"
            ),
            Language::Es => format!(
                "{incoming_text} encontrados en el archivo  •  {current_text} en tu lista actual"
            ),
        }
    }

    pub fn checked_toast(&self, title: &str, dt: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” checked! Next reminder on {dt}."),
            Language::Ru => format!("«{title}» отмечено! Следующее напоминание: {dt}."),
            Language::Zh => format!("“{title}”已确认！下次提醒：{dt}。"),
            Language::Ar => format!("تم تأكيد \"{title}\"! التذكير التالي: {dt}."),
            Language::PtBr => format!("“{title}” conferido! Próximo lembrete em {dt}."),
            Language::Es => format!("“{title}” hecho. Próximo recordatorio: {dt}."),
        }
    }

    pub fn completed_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” completed."),
            Language::Ru => format!("«{title}» выполнено."),
            Language::Zh => format!("“{title}”已完成。"),
            Language::Ar => format!("اكتمل \"{title}\"."),
            Language::PtBr => format!("“{title}” concluído."),
            Language::Es => format!("“{title}” completado."),
        }
    }

    pub fn resumed_due(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” resumed — it is already overdue."),
            Language::Ru => format!("«{title}» возобновлено — срок уже истёк."),
            Language::Zh => format!("“{title}”已恢复——已经逾期。"),
            Language::Ar => format!("تم استئناف \"{title}\" — الموعد فائت بالفعل."),
            Language::PtBr => format!("“{title}” retomado — ele já está vencido."),
            Language::Es => format!("“{title}” reanudado — ya está vencido."),
        }
    }

    pub fn resumed(&self, title: &str, dt: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” resumed. Next reminder on {dt}."),
            Language::Ru => format!("«{title}» возобновлено. Следующее напоминание: {dt}."),
            Language::Zh => format!("“{title}”已恢复。下次提醒：{dt}。"),
            Language::Ar => format!("تم استئناف \"{title}\". التذكير التالي: {dt}."),
            Language::PtBr => format!("“{title}” retomado. Próximo lembrete em {dt}."),
            Language::Es => format!("“{title}” reanudado. Próximo recordatorio: {dt}."),
        }
    }

    pub fn paused_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” paused. Alerts are suspended until you resume it."),
            Language::Ru => format!("«{title}» приостановлено. Оповещения не будут приходить, пока вы не возобновите его."),
            Language::Zh => format!("“{title}”已暂停。恢复之前不会发送提醒。"),
            Language::Ar => format!("تم إيقاف \"{title}\" مؤقتاً. يتم تعليق التنبيهات حتى تستأنفه."),
            Language::PtBr => {
                format!("“{title}” pausado. Os avisos ficam suspensos até você retomar.")
            }
            Language::Es => {
                format!("“{title}” pausado. Los avisos quedan suspendidos hasta que lo reanudes.")
            }
        }
    }

    pub fn deleted_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Reminder “{title}” deleted."),
            Language::Ru => format!("Напоминание «{title}» удалено."),
            Language::Zh => format!("提醒“{title}”已删除。"),
            Language::Ar => format!("تم حذف التذكير \"{title}\"."),
            Language::PtBr => format!("Lembrete “{title}” excluído."),
            Language::Es => format!("Recordatorio “{title}” eliminado."),
        }
    }

    pub fn created_toast(&self, title: &str, dt: &str) -> String {
        match self.lang {
            Language::En => format!("Reminder “{title}” created. Next alert on {dt}."),
            Language::Ru => format!("Напоминание «{title}» создано. Следующее оповещение: {dt}."),
            Language::Zh => format!("提醒“{title}”已创建。下次提醒：{dt}。"),
            Language::Ar => format!("تم إنشاء التذكير \"{title}\". التنبيه التالي: {dt}."),
            Language::PtBr => format!("Lembrete “{title}” criado. Próximo aviso em {dt}."),
            Language::Es => format!("Recordatorio “{title}” creado. Próximo aviso: {dt}."),
        }
    }

    pub fn updated_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Reminder “{title}” updated."),
            Language::Ru => format!("Напоминание «{title}» обновлено."),
            Language::Zh => format!("提醒“{title}”已更新。"),
            Language::Ar => format!("تم تحديث التذكير \"{title}\"."),
            Language::PtBr => format!("Lembrete “{title}” atualizado."),
            Language::Es => format!("Recordatorio “{title}” actualizado."),
        }
    }

    pub fn export_done(&self, count_text: &str, path: &str) -> String {
        match self.lang {
            Language::En => format!("Backup exported: {count_text} saved to {path}."),
            Language::Ru => format!("Резервная копия экспортирована: {count_text}. Файл: {path}."),
            Language::Zh => format!("备份已导出：{count_text}，保存至 {path}。"),
            Language::Ar => format!("تم تصدير النسخة الاحتياطية: {count_text} في {path}."),
            Language::PtBr => format!("Backup exportado com {count_text} em {path}."),
            Language::Es => format!("Copia de seguridad exportada: {count_text} en {path}."),
        }
    }

    pub fn import_merged(&self, added_text: &str, skipped_text: Option<&str>) -> String {
        match (self.lang, skipped_text) {
            (Language::En, Some(skipped)) => {
                format!("Backup imported: {added_text}, {skipped} already existed.")
            }
            (Language::Ru, Some(skipped)) => {
                format!("Резервная копия импортирована: {added_text}, {skipped} уже существовали.")
            }
            (Language::Zh, Some(skipped)) => {
                format!("导入备份：{added_text}、{skipped} 已存在。")
            }
            (Language::Ar, Some(skipped)) => {
                format!("تم استيراد النسخة الاحتياطية: {added_text}، {skipped} موجود بالفعل.")
            }
            (Language::En, None) => format!("Backup imported: {added_text}."),
            (Language::Ru, None) => format!("Резервная копия импортирована: {added_text}."),
            (Language::Zh, None) => format!("导入备份：{added_text}。"),
            (Language::Ar, None) => format!("تم استيراد النسخة الاحتياطية: {added_text}."),
            (Language::PtBr, Some(skipped)) => {
                format!("Backup importado: {added_text}, {skipped} já existiam.")
            }
            (Language::PtBr, None) => format!("Backup importado: {added_text}."),
            (Language::Es, Some(skipped)) => {
                format!("Copia importada: {added_text}, {skipped} ya existían.")
            }
            (Language::Es, None) => format!("Copia importada: {added_text}."),
        }
    }

    pub fn import_replaced(&self, count_text: &str) -> String {
        match self.lang {
            Language::En => format!("Backup restored: {count_text} are now part of your list."),
            Language::Ru => format!(
                "Резервная копия восстановлена: {count_text} теперь является частью вашего списка."
            ),
            Language::Zh => format!("备份已恢复：{count_text} 现在已成为您列表的一部分。"),
            Language::Ar => {
                format!("تمت استعادة النسخة الاحتياطية: أصبحت {count_text} الآن جزءًا من قائمتك.")
            }
            Language::PtBr => {
                format!("Backup restaurado: {count_text} agora fazem parte da sua lista.")
            }
            Language::Es => {
                format!("Copia restaurada: {count_text} ahora forman parte de tu lista.")
            }
        }
    }

    pub fn save_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not save data: {err}"),
            Language::Ru => format!("Не удалось сохранить данные: {err}."),
            Language::Zh => format!("无法保存数据：{err}"),
            Language::Ar => format!("تعذر حفظ البيانات: {err}"),
            Language::PtBr => format!("Não foi possível salvar os dados: {err}"),
            Language::Es => format!("No se pudieron guardar los datos: {err}"),
        }
    }

    pub fn open_link_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not open the link: {err}"),
            Language::Ru => format!("Не удалось открыть ссылку: {err}"),
            Language::Zh => format!("无法打开链接：{err}"),
            Language::Ar => format!("تعذر فتح الرابط: {err}"),
            Language::PtBr => format!("Não foi possível abrir o link: {err}"),
            Language::Es => format!("No se pudo abrir el enlace: {err}"),
        }
    }

    pub fn notify_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not show the system notification: {err}"),
            Language::Ru => format!("Не удалось отобразить системное уведомление: {err}."),
            Language::Zh => format!("无法显示系统通知：{err}"),
            Language::Ar => format!("تعذر إظهار إشعار النظام: {err}"),
            Language::PtBr => format!("Não foi possível mostrar a notificação do sistema: {err}"),
            Language::Es => format!("No se pudo mostrar la notificación del sistema: {err}"),
        }
    }

    pub fn export_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not export the backup: {err}"),
            Language::Ru => format!("Не удалось экспортировать резервную копию: {err}."),
            Language::Zh => format!("无法导出备份：{err}"),
            Language::Ar => format!("تعذر تصدير النسخة الاحتياطية: {err}"),
            Language::PtBr => format!("Não foi possível exportar o backup: {err}"),
            Language::Es => format!("No se pudo exportar la copia de seguridad: {err}"),
        }
    }

    pub fn import_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not import the backup: {err}"),
            Language::Ru => format!("Не удалось импортировать резервную копию: {err}."),
            Language::Zh => format!("无法导入备份：{err}"),
            Language::Ar => format!("تعذر استيراد النسخة الاحتياطية: {err}"),
            Language::PtBr => format!("Não foi possível importar o backup: {err}"),
            Language::Es => format!("No se pudo importar la copia de seguridad: {err}"),
        }
    }

    pub fn autostart_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not change automatic startup: {err}"),
            Language::Ru => format!("Не удалось изменить автоматический запуск: {err}."),
            Language::Zh => format!("无法更改自动启动：{err}"),
            Language::Ar => format!("لا يمكن تغيير بدء التشغيل التلقائي: {err}"),
            Language::PtBr => format!("Não foi possível alterar a inicialização automática: {err}"),
            Language::Es => format!("No se pudo cambiar el inicio automático: {err}"),
        }
    }

    pub fn status_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Failed: {err}"),
            Language::Ru => format!("Не удалось: {err}"),
            Language::Zh => format!("失败：{err}"),
            Language::Ar => format!("فشل: {err}"),
            Language::PtBr => format!("Falha: {err}"),
            Language::Es => format!("Error: {err}"),
        }
    }

    pub fn remote_delivery_failed(&self, channel: &str, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not send to {channel}: {err}"),
            Language::Ru => format!("Не удалось отправить на {channel}: {err}."),
            Language::Zh => format!("无法发送至 {channel}：{err}"),
            Language::Ar => format!("تعذر الإرسال إلى {channel}: {err}"),
            Language::PtBr => format!("Não foi possível enviar para {channel}: {err}"),
            Language::Es => format!("No se pudo enviar a {channel}: {err}"),
        }
    }

    pub fn about_version(&self, version: &str) -> String {
        match self.lang {
            Language::En => format!("Version {version}  •  Licensed under GNU GPL v3.0"),
            Language::Ru => format!("Версия {version}  •  Лицензия GNU GPL v3.0."),
            Language::Zh => format!("版本 {version}  •  根据 GNU GPL v3.0 许可"),
            Language::Ar => format!("الإصدار {version}  •  مرخص بموجب GNU GPL v3.0"),
            Language::PtBr => format!("Versão {version}  •  Licenciado sob GNU GPL v3.0"),
            Language::Es => format!("Versión {version}  •  Licenciado bajo GNU GPL v3.0"),
        }
    }

    pub fn warning_corrupt(&self, err: &str, backup: &str) -> String {
        match self.lang {
            Language::En => format!(
                "The data file was corrupted ({err}). A copy was saved to {backup} and the app started empty."
            ),
            Language::Ru => format!(
                "Файл данных повреждён ({err}). Копия сохранена в {backup}, приложение запущено с пустыми данными."
            ),
            Language::Zh => format!(
                "数据文件已损坏（{err}）。已保存副本到 {backup}，应用以空数据启动。"
            ),
            Language::Ar => format!(
                "ملف البيانات تالف ({err}). تم حفظ نسخة في {backup} وبدأ التطبيق فارغًا."
            ),
            Language::PtBr => format!(
                "O arquivo de dados estava corrompido ({err}). Uma cópia foi guardada em {backup} e o app começou vazio."
            ),
            Language::Es => format!(
                "El archivo de datos estaba dañado ({err}). Se guardó una copia en {backup} y la app se inició vacía."
            ),
        }
    }

    pub fn warning_read(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not read the saved data: {err}"),
            Language::Ru => format!("Не удалось прочитать сохраненные данные: {err}."),
            Language::Zh => format!("无法读取保存的数据：{err}"),
            Language::Ar => format!("تعذرت قراءة البيانات المحفوظة: {err}"),
            Language::PtBr => format!("Não foi possível ler os dados salvos: {err}"),
            Language::Es => format!("No se pudieron leer los datos guardados: {err}"),
        }
    }

    pub fn import_read_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not read the file: {err}"),
            Language::Ru => format!("Не удалось прочитать файл: {err}."),
            Language::Zh => format!("无法读取文件：{err}"),
            Language::Ar => format!("تعذرت قراءة الملف: {err}"),
            Language::PtBr => format!("Não foi possível ler o arquivo: {err}"),
            Language::Es => format!("No se pudo leer el archivo: {err}"),
        }
    }

    pub fn import_invalid_reminders(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("The file does not contain valid reminders: {err}"),
            Language::Ru => format!("Файл не содержит действительных напоминаний: {err}."),
            Language::Zh => format!("文件不包含有效提醒：{err}"),
            Language::Ar => format!("لا يحتوي الملف على تذكيرات صالحة: {err}"),
            Language::PtBr => format!("O arquivo não contém lembretes válidos: {err}"),
            Language::Es => format!("El archivo no contiene recordatorios válidos: {err}"),
        }
    }

    pub fn import_invalid_events(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("The file does not contain valid calendar events: {err}"),
            Language::Ru => format!("Файл не содержит действительных событий календаря: {err}."),
            Language::Zh => format!("该文件不包含有效的日历事件：{err}"),
            Language::Ar => format!("لا يحتوي الملف على أحداث تقويم صالحة: {err}"),
            Language::PtBr => format!("O arquivo não contém eventos de calendário válidos: {err}"),
            Language::Es => format!("El archivo no contiene eventos de calendario válidos: {err}"),
        }
    }

    // ----- Calendário --------------------------------------------------------

    pub fn events_count(&self, n: usize) -> String {
        let word = match self.lang {
            Language::En => {
                if n == 1 {
                    "event"
                } else {
                    "events"
                }
            }
            Language::Ru => ru_plural(n as u32, "событие", "события", "событий"),
            Language::Zh => "个日程",
            Language::Ar => ar_plural(n as u32, "حدث", "حدثان", "أحداث", "حدثاً"),
            Language::PtBr => {
                if n == 1 {
                    "evento"
                } else {
                    "eventos"
                }
            }
            Language::Es => {
                if n == 1 {
                    "evento"
                } else {
                    "eventos"
                }
            }
        };
        if self.lang == Language::Ar && n == 2 {
            word.to_string()
        } else {
            format!("{n} {word}")
        }
    }

    pub fn counts_pair(&self, reminders: usize, events: usize) -> String {
        format!(
            "{} {} {}",
            self.reminders_count(reminders),
            self.and_word,
            self.events_count(events)
        )
    }

    /// Resumo dos itens ignorados por já existirem (omite a categoria zerada).
    pub fn skipped_summary(&self, reminders: usize, events: usize) -> String {
        match (reminders > 0, events > 0) {
            (true, true) => self.counts_pair(reminders, events),
            (true, false) => self.reminders_count(reminders),
            (false, true) => self.events_count(events),
            (false, false) => self.counts_pair(0, 0),
        }
    }

    pub fn calendar_sub(&self, n: usize) -> String {
        let events = self.events_count(n);
        match self.lang {
            Language::En => {
                format!("{events}  •  annual dates that open a popup at the scheduled time")
            }
            Language::Ru => {
                format!("{events}  •  годовые даты, при которых всплывающее окно открывается в запланированное время.")
            }
            Language::Zh => {
                format!("{events}  •  在预定时间打开弹出窗口的年度日期")
            }
            Language::Ar => {
                format!("{events}  •  التواريخ السنوية التي تفتح نافذة منبثقة في الوقت المحدد")
            }
            Language::PtBr => {
                format!("{events}  •  datas anuais que abrem um popup no horário programado")
            }
            Language::Es => {
                format!("{events}  •  fechas anuales que abren un popup a la hora programada")
            }
        }
    }

    pub fn month_name(&self, month: u32) -> &'static str {
        let index = (month.clamp(1, 12) - 1) as usize;
        const EN: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        const PT: [&str; 12] = [
            "janeiro",
            "fevereiro",
            "março",
            "abril",
            "maio",
            "junho",
            "julho",
            "agosto",
            "setembro",
            "outubro",
            "novembro",
            "dezembro",
        ];
        const ES: [&str; 12] = [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ];
        const RU: [&str; 12] = [
            "январь",
            "февраль",
            "март",
            "апрель",
            "май",
            "июнь",
            "июль",
            "август",
            "сентябрь",
            "октябрь",
            "ноябрь",
            "декабрь",
        ];
        const ZH: [&str; 12] = [
            "一月",
            "二月",
            "三月",
            "四月",
            "五月",
            "六月",
            "七月",
            "八月",
            "九月",
            "十月",
            "十一月",
            "十二月",
        ];
        const AR: [&str; 12] = [
            "يناير",
            "فبراير",
            "مارس",
            "أبريل",
            "مايو",
            "يونيو",
            "يوليو",
            "أغسطس",
            "سبتمبر",
            "أكتوبر",
            "نوفمبر",
            "ديسمبر",
        ];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
            Language::Ru => RU[index],
            Language::Zh => ZH[index],
            Language::Ar => AR[index],
        }
    }

    fn month_name_genitive(&self, month: u32) -> &'static str {
        let index = (month.clamp(1, 12) - 1) as usize;
        const RU_GEN: [&str; 12] = [
            "января",
            "февраля",
            "марта",
            "апреля",
            "мая",
            "июня",
            "июля",
            "августа",
            "сентября",
            "октября",
            "ноября",
            "декабря",
        ];
        if self.lang == Language::Ru {
            RU_GEN[index]
        } else {
            self.month_name(month)
        }
    }

    /// Nome do mês com inicial maiúscula (para seletores).
    pub fn month_name_cap(&self, month: u32) -> String {
        let name = self.month_name(month);
        let mut chars = name.chars();
        match chars.next() {
            Some(first) => {
                let mut out: String = first.to_uppercase().collect();
                out.push_str(chars.as_str());
                out
            }
            None => String::new(),
        }
    }

    /// Nome do mês no calendário islâmico Hijri (1 = Muharram ... 12 = Dhu al-Hijjah).
    pub fn hijri_month_name(&self, month: u32) -> &'static str {
        let index = (month.clamp(1, 12) - 1) as usize;
        const EN: [&str; 12] = [
            "Muharram",
            "Safar",
            "Rabi' al-Awwal",
            "Rabi' al-Thani",
            "Jumada al-Awwal",
            "Jumada al-Thani",
            "Rajab",
            "Sha'ban",
            "Ramadan",
            "Shawwal",
            "Dhu al-Qi'dah",
            "Dhu al-Hijjah",
        ];
        const PT: [&str; 12] = [
            "Muharram",
            "Safar",
            "Rabi' al-Awwal",
            "Rabi' al-Thani",
            "Jumada al-Awwal",
            "Jumada al-Thani",
            "Rajab",
            "Sha'ban",
            "Ramadã",
            "Shawwal",
            "Dhu al-Qi'dah",
            "Dhu al-Hijjah",
        ];
        const ES: [&str; 12] = [
            "Muharram",
            "Safar",
            "Rabi' al-Awwal",
            "Rabi' al-Thani",
            "Jumada al-Awwal",
            "Jumada al-Thani",
            "Rajab",
            "Sha'ban",
            "Ramadán",
            "Shawwal",
            "Dhu al-Qi'dah",
            "Dhu al-Hijjah",
        ];
        const RU: [&str; 12] = [
            "Мухаррам",
            "Сафар",
            "Раби аль-авваль",
            "Раби ас-сани",
            "Джумада аль-авваль",
            "Джумада ас-сани",
            "Раджаб",
            "Шаабан",
            "Рамадан",
            "Шавваль",
            "Зуль-Каада",
            "Зуль-Хиджа",
        ];
        const ZH: [&str; 12] = [
            "穆哈兰姆月",
            "萨法尔月",
            "赖比尔·敖外鲁月",
            "赖比尔·阿色尼月",
            "主马达·敖外鲁月",
            "主马达·阿色尼月",
            "赖哲卜月",
            "舍尔邦月",
            "斋月",
            "闪瓦鲁月",
            "都尔喀尔德月",
            "都尔黑哲月",
        ];
        const AR: [&str; 12] = [
            "محرم",
            "صفر",
            "ربيع الأول",
            "ربيع الآخر",
            "جمادى الأولى",
            "جمادى الآخرة",
            "رجب",
            "شعبان",
            "رمضان",
            "شوال",
            "ذو القعدة",
            "ذو الحجة",
        ];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
            Language::Ru => RU[index],
            Language::Zh => ZH[index],
            Language::Ar => AR[index],
        }
    }

    /// Nome do mês no calendário lunar chinês (1 = primeiro mês ... 12 = décimo segundo).
    pub fn chinese_month_name(&self, month: u32) -> String {
        let month = month.clamp(1, 12);
        match self.lang {
            Language::En => format!("Month {month}"),
            Language::PtBr => format!("Mês {month}"),
            Language::Es => format!("Mes {month}"),
            Language::Ru => format!("Месяц {month}"),
            Language::Zh => format!("{month}月"),
            Language::Ar => format!("الشهر {month}"),
        }
    }

    pub fn month_short(&self, month: u32) -> &'static str {
        let index = (month.clamp(1, 12) - 1) as usize;
        const EN: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        const PT: [&str; 12] = [
            "Jan", "Fev", "Mar", "Abr", "Mai", "Jun", "Jul", "Ago", "Set", "Out", "Nov", "Dez",
        ];
        const ES: [&str; 12] = [
            "Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic",
        ];
        const RU: [&str; 12] = [
            "Янв", "Фев", "Мар", "Апр", "Май", "Июн", "Июл", "Авг", "Сен", "Окт", "Ноя", "Дек",
        ];
        const ZH: [&str; 12] = [
            "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
        ];
        const AR: [&str; 12] = [
            "ينا", "فبر", "مار", "أبر", "ماي", "يون", "يول", "أغس", "سبت", "أكت", "نوف", "ديس",
        ];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
            Language::Ru => RU[index],
            Language::Zh => ZH[index],
            Language::Ar => AR[index],
        }
    }

    /// Dia da semana abreviado, com índice 0 = segunda-feira.
    pub fn weekday_short(&self, index_from_monday: usize) -> &'static str {
        let index = index_from_monday % 7;
        const EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        const PT: [&str; 7] = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];
        const ES: [&str; 7] = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];
        const RU: [&str; 7] = ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"];
        const ZH: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
        const AR: [&str; 7] = ["اثن", "ثلا", "أرب", "خمي", "جمع", "سبت", "أحد"];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
            Language::Ru => RU[index],
            Language::Zh => ZH[index],
            Language::Ar => AR[index],
        }
    }

    /// Dia da semana por extenso, com índice 0 = segunda-feira.
    pub fn weekday_name(&self, index_from_monday: usize) -> &'static str {
        let index = index_from_monday % 7;
        const EN: [&str; 7] = [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ];
        const PT: [&str; 7] = [
            "segunda-feira",
            "terça-feira",
            "quarta-feira",
            "quinta-feira",
            "sexta-feira",
            "sábado",
            "domingo",
        ];
        const ES: [&str; 7] = [
            "lunes",
            "martes",
            "miércoles",
            "jueves",
            "viernes",
            "sábado",
            "domingo",
        ];
        const RU: [&str; 7] = [
            "понедельник",
            "вторник",
            "среда",
            "четверг",
            "пятница",
            "суббота",
            "воскресенье",
        ];
        const ZH: [&str; 7] = [
            "星期一",
            "星期二",
            "星期三",
            "星期四",
            "星期五",
            "星期六",
            "星期日",
        ];
        const AR: [&str; 7] = [
            "الاثنين",
            "الثلاثاء",
            "الأربعاء",
            "الخميس",
            "الجمعة",
            "السبت",
            "الأحد",
        ];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
            Language::Ru => RU[index],
            Language::Zh => ZH[index],
            Language::Ar => AR[index],
        }
    }

    /// Ex.: "Friday, December 25, 2026" / "sexta-feira, 25 de dezembro de 2026".
    pub fn format_date_long_with(&self, date: NaiveDate, format: DateFormat) -> String {
        let weekday = self.weekday_name(date.weekday().num_days_from_monday() as usize);
        if format == DateFormat::Auto {
            let month = self.month_name_genitive(date.month());
            match self.lang {
                Language::En => format!("{weekday}, {month} {}, {}", date.day(), date.year()),
                Language::PtBr | Language::Es => {
                    format!("{weekday}, {} de {month} de {}", date.day(), date.year())
                }
                Language::Ru => format!("{weekday}, {} {month} {}", date.day(), date.year()),
                Language::Zh => format!(
                    "{}年{}月{}日 {weekday}",
                    date.year(),
                    date.month(),
                    date.day()
                ),
                Language::Ar => format!("{weekday}، {} {month} {}", date.day(), date.year()),
            }
        } else {
            format!("{weekday}, {}", self.format_date_short_with(date, format))
        }
    }

    #[allow(dead_code)]
    pub fn format_date_long(&self, date: NaiveDate) -> String {
        self.format_date_long_with(date, DateFormat::Auto)
    }

    /// Ex.: "Dec 25, 2026" (EN) / "25/12/2026" (PT/ES).
    pub fn format_date_short_with(&self, date: NaiveDate, format: DateFormat) -> String {
        match format {
            DateFormat::Auto => match self.lang {
                Language::En => format!(
                    "{} {}, {}",
                    self.month_short(date.month()),
                    date.day(),
                    date.year()
                ),
                Language::PtBr | Language::Es => {
                    format!("{:02}/{:02}/{}", date.day(), date.month(), date.year())
                }
                Language::Ru => format!("{:02}.{:02}.{}", date.day(), date.month(), date.year()),
                Language::Zh => format!("{}年{}月{}日", date.year(), date.month(), date.day()),
                Language::Ar => format!("{:02}/{:02}/{}", date.day(), date.month(), date.year()),
            },
            DateFormat::Mdy => format!("{:02}/{:02}/{}", date.month(), date.day(), date.year()),
            DateFormat::Dmy => format!("{:02}/{:02}/{}", date.day(), date.month(), date.year()),
            DateFormat::Ymd => format!("{}-{:02}-{:02}", date.year(), date.month(), date.day()),
        }
    }

    #[allow(dead_code)]
    pub fn format_date_short(&self, date: NaiveDate) -> String {
        self.format_date_short_with(date, DateFormat::Auto)
    }

    /// Horário em formato 24h: "09:30".
    #[allow(dead_code)]
    pub fn format_time(&self, hour: u32, minute: u32) -> String {
        format!("{:02}:{:02}", hour.min(23), minute.min(59))
    }

    /// Rótulo da ocorrência de um dia da semana no mês (1..=5 ou -1 = último).
    pub fn event_nth_label(&self, nth: i32) -> &'static str {
        match nth {
            1 => self.event_nth_first,
            2 => self.event_nth_second,
            3 => self.event_nth_third,
            4 => self.event_nth_fourth,
            5 => self.event_nth_fifth,
            -1 => self.event_nth_last,
            _ => self.event_nth_first,
        }
    }

    /// Ex.: "Next date: 10/05/2026".
    pub fn event_next_date(&self, date: &str) -> String {
        match self.lang {
            Language::En => format!("Next date: {date}"),
            Language::Ru => format!("Следующая дата: {date}"),
            Language::Zh => format!("下一个日期：{date}"),
            Language::Ar => format!("التاريخ التالي: {date}"),
            Language::PtBr => format!("Próxima data: {date}"),
            Language::Es => format!("Próxima fecha: {date}"),
        }
    }

    pub fn event_created_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Event “{title}” added to your calendar."),
            Language::Ru => format!("Событие «{title}» добавлено в ваш календарь."),
            Language::Zh => format!("事件“{title}”已添加到您的日历中。"),
            Language::Ar => format!("تمت إضافة الحدث \"{title}\" إلى التقويم الخاص بك."),
            Language::PtBr => format!("Evento “{title}” adicionado ao seu calendário."),
            Language::Es => format!("Evento “{title}” añadido a tu calendario."),
        }
    }

    pub fn event_updated_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Event “{title}” updated."),
            Language::Ru => format!("Событие «{title}» обновлено."),
            Language::Zh => format!("日程“{title}”已更新。"),
            Language::Ar => format!("تم تحديث الحدث \"{title}\"."),
            Language::PtBr => format!("Evento “{title}” atualizado."),
            Language::Es => format!("Evento “{title}” actualizado."),
        }
    }

    pub fn event_deleted_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Event “{title}” deleted."),
            Language::Ru => format!("Событие «{title}» удалено."),
            Language::Zh => format!("日程“{title}”已删除。"),
            Language::Ar => format!("تم حذف الحدث \"{title}\"."),
            Language::PtBr => format!("Evento “{title}” excluído."),
            Language::Es => format!("Evento “{title}” eliminado."),
        }
    }

    pub fn delete_event_body(&self, title: &str) -> String {
        match self.lang {
            Language::En => {
                format!(
                    "“{title}” will be removed from your calendar. This action cannot be undone."
                )
            }
            Language::Ru => {
                format!(
                    "«{title}» будет удалено из вашего календаря. Это действие невозможно отменить."
                )
            }
            Language::Zh => {
                format!("“{title}”将从您的日历中删除。此操作无法撤销。")
            }
            Language::Ar => {
                format!("ستتم إزالة \"{title}\" من التقويم. لا يمكن التراجع عن هذا الإجراء.")
            }
            Language::PtBr => {
                format!(
                    "“{title}” será removido do seu calendário. Essa ação não pode ser desfeita."
                )
            }
            Language::Es => {
                format!(
                    "“{title}” se eliminará de tu calendario. Esta acción no se puede deshacer."
                )
            }
        }
    }

    pub fn pack_activated_toast(&self, name: &str, count_text: &str) -> String {
        match self.lang {
            Language::En => format!("“{name}” activated: {count_text} added to your calendar."),
            Language::Ru => format!("«{name}» активирован: в календарь добавлено {count_text}."),
            Language::Zh => format!("“{name}”已激活：已将 {count_text} 添加到您的日历。"),
            Language::Ar => {
                format!("تم تفعيل \"{name}\": تمت إضافة {count_text} إلى التقويم الخاص بك.")
            }
            Language::PtBr => {
                format!("“{name}” ativado: {count_text} adicionados ao seu calendário.")
            }
            Language::Es => format!("“{name}” activado: {count_text} añadidos a tu calendario."),
        }
    }

    pub fn pack_deactivated_toast(&self, name: &str, count_text: &str) -> String {
        match self.lang {
            Language::En => format!(
                "“{name}” deactivated: {count_text} removed from your calendar. You can activate it again later."
            ),
            Language::Ru => format!(
                "«{name}» деактивирован: из календаря удалено {count_text}. Вы сможете активировать его снова позже."
            ),
            Language::Zh => format!(
                "“{name}”已停用：已从您的日历中移除 {count_text}。您可以稍后再次激活它。"
            ),
            Language::Ar => format!(
                "تم إلغاء تنشيط \"{name}\": تمت إزالة {count_text} من التقويم الخاص بك. يمكنك تفعيله مرة أخرى لاحقًا."
            ),
            Language::PtBr => format!(
                "“{name}” desativado: {count_text} removidos do seu calendário. Você pode ativá-lo de novo depois."
            ),
            Language::Es => format!(
                "“{name}” desactivado: {count_text} eliminados de tu calendario. Puedes activarlo de nuevo más tarde."
            ),
        }
    }

    pub fn pack_removed_toast(&self, name: &str, count_text: &str) -> String {
        match self.lang {
            Language::En => {
                format!("“{name}” permanently removed: {count_text} deleted from your calendar.")
            }
            Language::Ru => {
                format!("«{name}» удалён навсегда: из календаря удалено {count_text}.")
            }
            Language::Zh => {
                format!("“{name}”已永久移除：已从您的日历中删除 {count_text}。")
            }
            Language::Ar => {
                format!("تمت إزالة \"{name}\" نهائيًا: تم حذف {count_text} من التقويم الخاص بك.")
            }
            Language::PtBr => {
                format!(
                    "“{name}” removido definitivamente: {count_text} excluídos do seu calendário."
                )
            }
            Language::Es => format!(
                "“{name}” eliminado definitivamente: {count_text} eliminados de tu calendario."
            ),
        }
    }

    pub fn remove_pack_body(&self, name: &str, count_text: &str) -> String {
        match self.lang {
            Language::En => format!(
                "This permanently removes {count_text} from “{name}” and hides this calendar from the ready-made list. You will not be able to activate it again here."
            ),
            Language::Ru => format!(
                "Это навсегда удалит {count_text} из «{name}» и скроет этот календарь из готового списка. Вы не сможете активировать его снова здесь."
            ),
            Language::Zh => format!(
                "这会将 {count_text} 从“{name}”中永久删除，并从现成的列表中隐藏此日历。您将无法在此处再次激活它。"
            ),
            Language::Ar => format!(
                "يؤدي هذا إلى إزالة {count_text} نهائيًا من \"{name}\" وإخفاء هذا التقويم من القائمة الجاهزة. لن تتمكن من تفعيله مرة أخرى هنا."
            ),
            Language::PtBr => format!(
                "Isso remove definitivamente {count_text} de “{name}” e oculta este calendário da lista de calendários prontos. Você não poderá ativá-lo de novo aqui."
            ),
            Language::Es => format!(
                "Esto elimina definitivamente {count_text} de “{name}” y oculta este calendario de la lista de calendarios listos. No podrás activarlo de nuevo aquí."
            ),
        }
    }

    pub fn remote_status_tooltip(&self, channel: &str, active: bool) -> String {
        match (self.lang, active) {
            (Language::En, true) => {
                format!("{channel}: remote notifications active. Click to configure.")
            }
            (Language::Ru, true) => {
                format!("{channel}: удалённые уведомления активны. Нажмите, чтобы настроить.")
            }
            (Language::Zh, true) => {
                format!("{channel}：远程通知已启用。点击配置。")
            }
            (Language::Ar, true) => {
                format!("{channel}: الإشعارات عن بُعد مفعّلة. انقر للتهيئة.")
            }
            (Language::En, false) => {
                format!("{channel}: remote notifications inactive. Click to configure.")
            }
            (Language::Ru, false) => {
                format!("{channel}: удалённые уведомления неактивны. Нажмите, чтобы настроить.")
            }
            (Language::Zh, false) => {
                format!("{channel}：远程通知已停用。点击配置。")
            }
            (Language::Ar, false) => {
                format!("{channel}: الإشعارات عن بُعد غير مفعّلة. انقر للتهيئة.")
            }
            (Language::PtBr, true) => {
                format!("{channel}: notificações remotas ativas. Clique para configurar.")
            }
            (Language::PtBr, false) => {
                format!("{channel}: notificações remotas inativas. Clique para configurar.")
            }
            (Language::Es, true) => {
                format!("{channel}: notificaciones remotas activas. Haz clic para configurar.")
            }
            (Language::Es, false) => {
                format!("{channel}: notificaciones remotas inactivas. Haz clic para configurar.")
            }
        }
    }

    pub fn calendar_imported_toast(&self, count_text: &str, source: &str) -> String {
        match self.lang {
            Language::En => format!("Calendar imported from {source}: {count_text} added."),
            Language::Ru => format!("Календарь импортирован из {source}: добавлено {count_text}."),
            Language::Zh => format!("已从 {source} 导入日历：添加了 {count_text}。"),
            Language::Ar => format!("تم استيراد التقويم من {source}: تمت إضافة {count_text}."),
            Language::PtBr => {
                format!("Calendário importado de {source}: {count_text} adicionados.")
            }
            Language::Es => format!("Calendario importado desde {source}: {count_text} añadidos."),
        }
    }

    pub fn calendar_exported_toast(&self, count_text: &str, path: &str) -> String {
        match self.lang {
            Language::En => format!("Calendar exported: {count_text} saved to {path}."),
            Language::Ru => format!("Календарь экспортирован: {count_text}, файл: {path}."),
            Language::Zh => format!("日历已导出：{count_text}，保存至 {path}。"),
            Language::Ar => format!("تم تصدير التقويم: {count_text} في {path}."),
            Language::PtBr => format!("Calendário exportado: {count_text} salvos em {path}."),
            Language::Es => format!("Calendario exportado: {count_text} guardados en {path}."),
        }
    }

    pub fn calendar_import_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not import the calendar: {err}"),
            Language::Ru => format!("Не удалось импортировать календарь: {err}."),
            Language::Zh => format!("无法导入日历：{err}"),
            Language::Ar => format!("تعذر استيراد التقويم: {err}"),
            Language::PtBr => format!("Não foi possível importar o calendário: {err}"),
            Language::Es => format!("No se pudo importar el calendario: {err}"),
        }
    }

    pub fn calendar_export_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not export the calendar: {err}"),
            Language::Ru => format!("Не удалось экспортировать календарь: {err}."),
            Language::Zh => format!("无法导出日历：{err}"),
            Language::Ar => format!("تعذر تصدير التقويم: {err}"),
            Language::PtBr => format!("Não foi possível exportar o calendário: {err}"),
            Language::Es => format!("No se pudo exportar el calendario: {err}"),
        }
    }

    pub fn event_image_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not load the image: {err}"),
            Language::Ru => format!("Не удалось загрузить изображение: {err}."),
            Language::Zh => format!("无法加载图像：{err}"),
            Language::Ar => format!("تعذر تحميل الصورة: {err}"),
            Language::PtBr => format!("Não foi possível carregar a imagem: {err}"),
            Language::Es => format!("No se pudo cargar la imagen: {err}"),
        }
    }

    pub fn calendar_merge_note_none(&self, incoming_count: usize) -> String {
        match self.lang {
            Language::En => format!(
                "No new events: all {incoming_count} in this calendar are already in yours (by identifier)."
            ),
            Language::Ru => format!(
                "Новых событий нет: все {incoming_count} в этом календаре уже есть в вашем (по идентификатору)."
            ),
            Language::Zh => format!(
                "没有新事件：此日历中的所有 {incoming_count} 都已在您的日历中（通过标识符）。"
            ),
            Language::Ar => format!(
                "لا توجد أحداث جديدة: جميع {incoming_count} الموجودة في هذا التقويم موجودة بالفعل في تقويمك (حسب المعرف)."
            ),
            Language::PtBr => format!(
                "Nenhum evento novo: todos os {incoming_count} deste calendário já estão no seu (pelo identificador)."
            ),
            Language::Es => format!(
                "Ningún evento nuevo: todos los {incoming_count} de este calendario ya están en el tuyo (por identificador)."
            ),
        }
    }

    pub fn calendar_merge_note_all_new(&self) -> String {
        match self.lang {
            Language::En => "Adds only the new events (by identifier).".to_string(),
            Language::Ru => "Добавляет только новые события (по идентификатору).".to_string(),
            Language::Zh => "仅添加新事件（按标识符）。".to_string(),
            Language::Ar => "يضيف الأحداث الجديدة فقط (حسب المعرف).".to_string(),
            Language::PtBr => "Adiciona apenas os eventos novos (pelo identificador).".to_string(),
            Language::Es => "Añade solo los eventos nuevos (por identificador).".to_string(),
        }
    }

    pub fn calendar_merge_note_some(&self, duplicates: usize) -> String {
        match self.lang {
            Language::En => format!(
                "Adds only the new events (by identifier). Already in your calendar: {duplicates}."
            ),
            Language::Ru => format!(
                "Добавляет только новые события (по идентификатору). Уже в вашем календаре: {duplicates}."
            ),
            Language::Zh => format!(
                "仅添加新事件（按标识符）。已在您的日历中：{duplicates}。"
            ),
            Language::Ar => format!(
                "يضيف الأحداث الجديدة فقط (حسب المعرف). موجود بالفعل في التقويم الخاص بك: {duplicates}."
            ),
            Language::PtBr => format!(
                "Adiciona apenas os eventos novos (pelo identificador). Já presentes no seu calendário: {duplicates}."
            ),
            Language::Es => format!(
                "Añade solo los eventos nuevos (por identificador). Ya están en tu calendario: {duplicates}."
            ),
        }
    }

    pub fn calendar_replace_note(&self, current_text: &str) -> String {
        match self.lang {
            Language::En => format!(
                "Deletes {current_text} from your calendar and uses only the imported events."
            ),
            Language::Ru => format!(
                "Удаляет {current_text} из вашего календаря и использует только импортированные события."
            ),
            Language::Zh => format!(
                "从日历中删除 {current_text} 并仅使用导入的事件。"
            ),
            Language::Ar => format!(
                "يحذف {current_text} من التقويم الخاص بك ويستخدم الأحداث المستوردة فقط."
            ),
            Language::PtBr => format!(
                "Apaga {current_text} do seu calendário e usa apenas os eventos importados."
            ),
            Language::Es => format!(
                "Elimina {current_text} de tu calendario y usa solo los eventos importados."
            ),
        }
    }

    pub fn free_games_active_count(&self, n: usize) -> String {
        let word = match self.lang {
            Language::En => {
                if n == 1 {
                    "offer"
                } else {
                    "offers"
                }
            }
            Language::Ru => ru_plural(n as u32, "предложение", "предложения", "предложений"),
            Language::Zh => "项优惠",
            Language::Ar => ar_plural(n as u32, "عرض", "عرضان", "عروض", "عرضاً"),
            Language::PtBr => {
                if n == 1 {
                    "oferta"
                } else {
                    "ofertas"
                }
            }
            Language::Es => {
                if n == 1 {
                    "oferta"
                } else {
                    "ofertas"
                }
            }
        };
        if self.lang == Language::Ar && n == 2 {
            word.to_string()
        } else {
            format!("{n} {word}")
        }
    }

    pub fn popup_more_waiting(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, true) => "1 more notification waiting".to_string(),
            (Language::Ru, true) => "Ещё 1 уведомление в очереди".to_string(),
            (Language::Zh, true) => "还有 1 条通知等待处理".to_string(),
            (Language::Ar, true) => "هناك إشعار واحد آخر في الانتظار".to_string(),
            (Language::En, false) => format!("{n} more notifications waiting"),
            (Language::Ru, false) => format!(
                "Ещё {n} {} в очереди",
                ru_plural(n as u32, "уведомление", "уведомления", "уведомлений")
            ),
            (Language::Zh, false) => format!("还有 {n} 条通知等待处理"),
            (Language::Ar, false) => format!("هناك {n} إشعارات أخرى في الانتظار"),
            (Language::PtBr, true) => "Mais 1 notificação aguardando".to_string(),
            (Language::PtBr, false) => format!("Mais {n} notificações aguardando"),
            (Language::Es, true) => "1 notificación más esperando".to_string(),
            (Language::Es, false) => format!("{n} notificaciones más esperando"),
        }
    }

    pub fn popup_notifications_count(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, true) => "1 notification".to_string(),
            (Language::Ru, _) => format!(
                "{n} {}",
                ru_plural(n as u32, "уведомление", "уведомления", "уведомлений")
            ),
            (Language::Zh, true) => "1 条通知".to_string(),
            (Language::Ar, true) => "إشعار واحد".to_string(),
            (Language::En, false) => format!("{n} notifications"),
            (Language::Zh, false) => format!("{n} 条通知"),
            (Language::Ar, false) => format!("{n} إشعارات"),
            (Language::PtBr, true) => "1 notificação".to_string(),
            (Language::PtBr, false) => format!("{n} notificações"),
            (Language::Es, true) => "1 notificación".to_string(),
            (Language::Es, false) => format!("{n} notificaciones"),
        }
    }

    /// Título da janela com a contagem de notificações pendentes.
    pub fn app_title(&self, pending: usize) -> String {
        if pending == 0 {
            "Memori".to_string()
        } else {
            format!("Memori ({pending})")
        }
    }

    /// Tooltip do ícone da bandeja com a contagem de notificações pendentes.
    pub fn tray_tooltip(&self, pending: usize) -> String {
        if pending == 0 {
            return "Memori".to_string();
        }
        match (self.lang, pending == 1) {
            (Language::En, true) => "Memori — 1 pending notification".to_string(),
            (Language::Ru, true) => "Memori — 1 ожидающее уведомление".to_string(),
            (Language::Zh, true) => "Memori — 1 条待处理通知".to_string(),
            (Language::Ar, true) => "Memori — إشعار واحد معلق".to_string(),
            (Language::En, false) => format!("Memori — {pending} pending notifications"),
            (Language::Ru, false) => format!(
                "Memori — {pending} {}",
                ru_plural(
                    pending as u32,
                    "ожидающее уведомление",
                    "ожидающих уведомления",
                    "ожидающих уведомлений"
                )
            ),
            (Language::Zh, false) => format!("Memori — {pending} 条待处理通知"),
            (Language::Ar, false) => format!("Memori — {pending} إشعارات معلقة"),
            (Language::PtBr, true) => "Memori — 1 notificação pendente".to_string(),
            (Language::PtBr, false) => format!("Memori — {pending} notificações pendentes"),
            (Language::Es, true) => "Memori — 1 notificación pendiente".to_string(),
            (Language::Es, false) => format!("Memori — {pending} notificaciones pendientes"),
        }
    }

    fn minute_phrase(&self, minutes: u32) -> String {
        let minutes = minutes.max(1);
        match self.lang {
            Language::En if minutes == 1 => "1 minute".to_string(),
            Language::Ru => format!(
                "{minutes} {}",
                ru_plural(minutes, "минута", "минуты", "минут")
            ),
            Language::En => format!("{minutes} minutes"),
            Language::Zh if minutes == 1 => "1 分钟".to_string(),
            Language::Zh => format!("{minutes} 分钟"),
            Language::Ar if minutes == 1 => "دقيقة واحدة".to_string(),
            Language::Ar if minutes == 2 => "دقيقتان".to_string(),
            Language::Ar => format!(
                "{minutes} {}",
                ar_plural(minutes, "دقيقة", "دقيقتان", "دقائق", "دقيقة")
            ),
            Language::PtBr if minutes == 1 => "1 minuto".to_string(),
            Language::PtBr => format!("{minutes} minutos"),
            Language::Es if minutes == 1 => "1 minuto".to_string(),
            Language::Es => format!("{minutes} minutos"),
        }
    }

    pub fn free_games_auto_note_for(&self, minutes: u32) -> String {
        let span = self.minute_phrase(minutes);
        match self.lang {
            Language::En => format!(
                "Offers are checked automatically every {span} while the app is running, including in the background."
            ),
            Language::Ru => format!(
                "Предложения проверяются автоматически с интервалом {span}, пока приложение работает, в том числе в фоновом режиме."
            ),
            Language::Zh => format!(
                "应用运行时（包括在后台），每 {span} 自动检查一次优惠。"
            ),
            Language::Ar => format!(
                "يتم فحص العروض تلقائياً بفاصل {span} أثناء تشغيل التطبيق، بما في ذلك في الخلفية."
            ),
            Language::PtBr => format!(
                "As ofertas são verificadas automaticamente a cada {span} enquanto o app estiver rodando, inclusive em segundo plano."
            ),
            Language::Es => format!(
                "Las ofertas se comprueban automáticamente cada {span} mientras la app esté abierta, incluso en segundo plano."
            ),
        }
    }

    pub fn free_games_alerts_desc_for(&self, minutes: u32) -> String {
        let span = self.minute_phrase(minutes);
        match self.lang {
            Language::En => format!(
                "When enabled, the app checks for new offers every {span} and alerts you here, through system notifications and through the remote channels you configured."
            ),
            Language::Ru => format!(
                "Если функция включена, приложение проверяет новые предложения с интервалом {span} и сообщает вам здесь, через системные уведомления и настроенные удалённые каналы."
            ),
            Language::Zh => format!(
                "启用后，应用每 {span} 检查一次新优惠，并通过系统通知和您配置的远程渠道在此处通知您。"
            ),
            Language::Ar => format!(
                "عند التفعيل، يبحث التطبيق عن العروض الجديدة بفاصل {span} وينبهك هنا، عبر إشعارات النظام والقنوات عن بُعد التي هيأتها."
            ),
            Language::PtBr => format!(
                "Quando ativado, o app verifica novas ofertas a cada {span} e avisa você aqui, nas notificações do sistema e nos canais remotos que você configurou."
            ),
            Language::Es => format!(
                "Cuando está activado, la app comprueba nuevas ofertas cada {span} y te avisa aquí, en las notificaciones del sistema y en los canales remotos que configuraste."
            ),
        }
    }

    /// Título da oferta: apenas o nome do jogo. Os presentes ficam no
    /// título/categoria "FREE GAME".
    pub fn free_game_alert_title(&self, title: &str) -> String {
        title.to_string()
    }

    /// Categoria da oferta com os presentes ao redor de "FREE GAME".
    pub fn free_game_category_title(&self) -> String {
        format!("🎁  {}  🎁", self.notify_category_free_game)
    }

    pub fn sound_label(&self, sound: NotificationSound) -> &'static str {
        match sound {
            NotificationSound::Reminder1
            | NotificationSound::Calendar1
            | NotificationSound::FreeGame1 => self.sound_audio_1,
            NotificationSound::Reminder2
            | NotificationSound::Calendar2
            | NotificationSound::FreeGame2 => self.sound_audio_2,
            NotificationSound::Reminder3
            | NotificationSound::Calendar3
            | NotificationSound::FreeGame3 => self.sound_audio_3,
            NotificationSound::Reminder4
            | NotificationSound::Calendar4
            | NotificationSound::FreeGame4 => self.sound_audio_4,
            NotificationSound::FreeGame5 => self.sound_audio_5,
            NotificationSound::Silent => self.sound_silent,
        }
    }

    pub fn notification_kind_label(&self, kind: NotificationKind) -> &'static str {
        match kind {
            NotificationKind::Reminder => self.history_kind_reminder,
            NotificationKind::Calendar => self.history_kind_calendar,
            NotificationKind::FreeGame => self.history_kind_free_game,
        }
    }

    pub fn history_count(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, true) => "1 notification".to_string(),
            (Language::Ru, _) => format!(
                "{n} {}",
                ru_plural(n as u32, "уведомление", "уведомления", "уведомлений")
            ),
            (Language::Zh, true) => "1 条通知".to_string(),
            (Language::Ar, true) => "إشعار واحد".to_string(),
            (Language::En, false) => format!("{n} notifications"),
            (Language::Zh, false) => format!("{n} 条通知"),
            (Language::Ar, false) => format!("{n} إشعارات"),
            (Language::PtBr, true) => "1 notificação".to_string(),
            (Language::PtBr, false) => format!("{n} notificações"),
            (Language::Es, true) => "1 notificación".to_string(),
            (Language::Es, false) => format!("{n} notificaciones"),
        }
    }

    pub fn free_game_details_line(
        &self,
        store: &str,
        worth: Option<&str>,
        ends: Option<&str>,
    ) -> String {
        let mut parts = vec![store.to_string()];
        if let Some(worth) = worth {
            parts.push(worth.to_string());
        }
        if let Some(ends) = ends {
            parts.push(format!("{} {ends}", self.free_games_ends_label));
        }
        parts.join(" · ")
    }

    pub fn free_game_remote_text(
        &self,
        title: &str,
        store: &str,
        worth: Option<&str>,
        ends: Option<&str>,
        url: &str,
    ) -> String {
        let category = self.free_game_category_title();
        let header = self.free_game_alert_title(title);
        let details = self.free_game_details_line(store, worth, ends);
        format!("{category}\n{header}\n{details}\n\n🔗 {url}")
    }

    pub fn event_source(&self, source: Option<&str>) -> Option<String> {
        match source {
            Some("western") => Some(self.builtin_western_name.to_string()),
            Some("brazil") => Some(self.builtin_brazil_name.to_string()),
            Some("islamic") => Some(self.builtin_islamic_name.to_string()),
            Some("chinese") => Some(self.builtin_chinese_name.to_string()),
            Some("catholic") => Some(self.builtin_catholic_name.to_string()),
            Some("orthodox") => Some(self.builtin_orthodox_name.to_string()),
            Some("us") => Some(self.builtin_us_name.to_string()),
            Some("import") => Some(self.event_source_imported.to_string()),
            Some(other) if !other.is_empty() => Some(other.to_string()),
            _ => None,
        }
    }
}

define_tr! {
    // ----- Barra lateral / navegação -----
    app_tagline: "Never miss what matters.", "Nunca perca o que importa.", "Nunca dejes pasar lo que importa.", "Никогда не пропустите то, что важно.", "永远不要错过重要的事情。", "لا تفوت أبدا ما يهم.";
    new_reminder: "New reminder", "Novo lembrete", "Nuevo recordatorio", "Новое напоминание", "新建提醒", "تذكير جديد";
    new_event: "New event", "Novo evento", "Nuevo evento", "Новое событие", "新建日程", "حدث جديد";
    section_calendar: "CALENDAR", "CALENDÁRIO", "CALENDARIO", "КАЛЕНДАРЬ", "日历", "تقويم";
    section_reminders: "REMINDERS", "LEMBRETES", "RECORDATORIOS", "НАПОМИНАНИЯ", "提醒", "تذكيرات";
    section_free_games: "FREE GAMES", "JOGOS GRÁTIS", "JUEGOS GRATIS", "БЕСПЛАТНЫЕ ИГРЫ", "免费游戏", "ألعاب مجانية";
    nav_free_games: "Offers", "Ofertas", "Ofertas", "Предложения", "优惠", "العروض";
    nav_month: "Month", "Mês", "Mes", "Месяц", "月", "شهر";
    nav_events: "Events", "Eventos", "Eventos", "События", "日程", "الأحداث";
    nav_calendars: "Calendars", "Calendários", "Calendarios", "Календари", "日历", "التقاويم";
    every_year: "Every year", "Todo ano", "Cada año", "Каждый год", "每年", "كل عام";
    search_hint: "Search reminders...", "Buscar lembretes...", "Buscar recordatorios...", "Поиск напоминаний...", "搜索提醒...", "البحث عن تذكيرات...";
    settings: "Settings", "Configurações", "Configuración", "Настройки", "设置", "إعدادات";
    import_backup: "Import backup", "Importar backup", "Importar copia de seguridad", "Импортировать резервную копию", "导入备份", "استيراد نسخة احتياطية";
    export_backup: "Export backup", "Exportar backup", "Exportar copia de seguridad", "Экспортировать резервную копию", "导出备份", "تصدير النسخة الاحتياطية";
    filter_all: "All", "Todos", "Todos", "Все", "全部", "الجميع";
    filter_due: "Overdue", "Vencidos", "Vencidos", "Просрочено", "已逾期", "متأخر";
    filter_active: "Active", "Ativos", "Activos", "Активные", "活跃", "نشط";
    filter_paused: "Paused", "Pausados", "Pausados", "Приостановлено", "已暂停", "متوقف مؤقتاً";
    filter_title_all: "All reminders", "Todos os lembretes", "Todos los recordatorios", "Все напоминания", "所有提醒", "جميع التذكيرات";
    filter_title_due: "Overdue", "Vencidos", "Vencidos", "Просрочено", "已逾期", "متأخر";
    filter_title_active: "Active", "Ativos", "Activos", "Активные", "活跃", "نشط";
    filter_title_paused: "Paused", "Pausados", "Pausados", "Приостановлено", "已暂停", "متوقف مؤقتاً";
    section_history: "HISTORY", "HISTÓRICO", "HISTORIAL", "ИСТОРИЯ", "历史", "السجل";
    nav_history: "Notifications", "Notificações", "Notificaciones", "Уведомления", "通知", "الإشعارات";
    history_title: "Notification history", "Histórico de notificações", "Historial de notificaciones", "История уведомлений", "通知历史记录", "سجل الإشعارات";
    history_subtitle: "Notifications that already appeared, so you can review anything you may have missed.", "Notificações que já apareceram, para você rever algo que possa ter perdido.", "Notificaciones que ya aparecieron, para que revises algo que hayas podido perder.", "Уведомления, которые уже появились, поэтому вы можете просмотреть все, что, возможно, пропустили.", "已出现的通知，以便您可以查看可能错过的任何内容。", "الإخطارات التي ظهرت بالفعل، حتى تتمكن من مراجعة أي شيء قد فاتك.";
    history_clear: "Clear history", "Limpar histórico", "Limpiar historial", "Очистить историю", "清除历史记录", "مسح السجل";
    history_remove: "Remove", "Remover", "Quitar", "Удалить", "移除", "إزالة";
    history_removed_toast: "Notification removed from history.", "Notificação removida do histórico.", "Notificación eliminada del historial.", "Уведомление удалено из истории.", "通知已从历史记录中删除。", "تمت إزالة الإشعار من السجل.";
    history_clear_title: "Clear history?", "Limpar histórico?", "¿Limpiar historial?", "Очистить историю?", "清除历史记录？", "مسح السجل؟";
    history_clear_body: "This removes all stored notifications from the history. Your reminders and calendar events are not affected.", "Isso remove todas as notificações salvas do histórico. Seus lembretes e eventos do calendário não são afetados.", "Esto elimina todas las notificaciones guardadas del historial. Tus recordatorios y eventos del calendario no se ven afectados.", "Это удалит все сохраненные уведомления из истории. Ваши напоминания и события календаря не будут затронуты.", "这将从历史记录中删除所有存储的通知。您的提醒和日历事件不受影响。", "يؤدي هذا إلى إزالة جميع الإشعارات المخزنة من السجل. لن تتأثر التذكيرات وأحداث التقويم الخاصة بك.";
    history_cleared_toast: "Notification history cleared.", "Histórico de notificações limpo.", "Historial de notificaciones borrado.", "История уведомлений очищена.", "通知历史记录已清除。", "تم مسح سجل الإشعارات.";
    history_empty_title: "No notifications yet", "Nenhuma notificação ainda", "Aún no hay notificaciones", "Уведомлений пока нет", "还没有通知", "لا توجد إشعارات بعد";
    history_empty_body: "When a reminder, calendar event or free game alert appears, it will be recorded here.", "Quando um lembrete, evento do calendário ou alerta de jogo grátis aparecer, ele será registrado aqui.", "Cuando aparezca un recordatorio, un evento del calendario o una alerta de juego gratis, quedará registrado aquí.", "Когда появится напоминание, событие календаря или оповещение о бесплатной игре, оно будет записано здесь.", "当出现提醒、日历事件或免费游戏提醒时，都会记录在这里。", "عند ظهور تذكير أو حدث تقويم أو تنبيه لعبة مجانية، سيتم تسجيله هنا.";
    history_no_match: "No notifications match these filters.", "Nenhuma notificação corresponde a estes filtros.", "Ninguna notificación coincide con estos filtros.", "Ни одно уведомление не соответствует этим фильтрам.", "没有通知与这些过滤器匹配。", "لا توجد إشعارات تتطابق مع هذه المرشحات.";
    history_filter_kind: "Type", "Tipo", "Tipo", "Тип", "类型", "النوع";
    history_filter_date: "Date", "Data", "Fecha", "Дата", "日期", "تاريخ";
    history_kind_all: "All", "Todos", "Todos", "Все", "全部", "الجميع";
    history_kind_reminder: "Reminders", "Lembretes", "Recordatorios", "Напоминания", "提醒事项", "تذكيرات";
    history_kind_calendar: "Calendar", "Calendário", "Calendario", "Календарь", "日历", "تقويم";
    history_kind_free_game: "Free games", "Jogos grátis", "Juegos gratis", "Бесплатные игры", "免费游戏", "ألعاب مجانية";
    history_date_all: "All dates", "Todas as datas", "Todas las fechas", "Все даты", "所有日期", "جميع التواريخ";
    history_date_today: "Today", "Hoje", "Hoy", "Сегодня", "今天", "اليوم";
    history_date_7d: "Last 7 days", "Últimos 7 dias", "Últimos 7 días", "Последние 7 дней", "过去 7 天", "آخر 7 أيام";
    history_date_30d: "Last 30 days", "Últimos 30 dias", "Últimos 30 días", "Последние 30 дней", "过去 30 天", "آخر 30 يومًا";
    history_date_year: "This year", "Este ano", "Este año", "В этом году", "今年", "هذا العام";

    // ----- Cabeçalho / lista -----
    first_reminder_hint: "Start by creating your first recurring reminder.", "Comece criando seu primeiro lembrete recorrente.", "Empieza creando tu primer recordatorio recurrente.", "Начните с создания первого повторяющегося напоминания.", "首先创建您的第一个定期提醒。", "ابدأ بإنشاء أول تذكير متكرر لك.";
    none_due: "No overdue reminders. All caught up!", "Nenhum lembrete vencido. Tudo em dia!", "No hay recordatorios vencidos. ¡Todo al día!", "Никаких просроченных напоминаний. Все схвачено!", "没有逾期提醒。都追上了！", "لا توجد تذكيرات متأخرة. جميع المحاصرين!";
    view_due: "View overdue", "Ver vencidos", "Ver vencidos", "Посмотреть просрочку", "查看逾期", "عرض متأخر";
    hero_title: "Take care of what matters, without having to remember", "Cuide do que importa, sem precisar lembrar", "Cuida lo que importa, sin tener que recordarlo", "Позаботьтесь о том, что важно, не вспоминая", "处理重要的事情，无需记住", "اهتم بما يهم، دون الحاجة إلى التذكر";
    hero_body: "Create recurring reminders for tasks that need to be done from time to time — like signing in to your email account every 6 months. When the time comes, Memori lets you know. Once you are done, click Done and the count starts over.", "Crie lembretes recorrentes para tarefas que precisam ser feitas de tempos em tempos — como entrar na sua conta de e-mail a cada 6 meses. Quando o prazo chegar, o Memori avisa. Depois de fazer, clique em Conferido e a contagem recomeça.", "Crea recordatorios recurrentes para tareas que hay que hacer cada cierto tiempo, como iniciar sesión en tu correo cada 6 meses. Cuando llegue el momento, Memori te avisa. Cuando lo hagas, haz clic en Hecho y la cuenta vuelve a empezar.", "Создавайте повторяющиеся напоминания о задачах, которые нужно выполнять время от времени, — например, о входе в учётную запись почты каждые 6 месяцев. Когда придёт время, Memori сообщит вам об этом. Когда вы закончите, нажмите «Готово», и отсчёт начнётся заново.", "创建定期提醒来记录需要不时完成的任务，例如每 6 个月登录一次电子邮箱。时间到了，Memori 会通知您。完成后点击“完成”，计时会重新开始。", "أنشئ تذكيرات متكررة للمهام التي يجب إنجازها من وقت لآخر — مثل تسجيل الدخول إلى بريدك الإلكتروني كل 6 أشهر. عندما يحين الوقت، تخبرك Memori بذلك. بعد الانتهاء، اضغط على تم ويبدأ العد من جديد.";
    hero_cta: "Create my first reminder", "Criar meu primeiro lembrete", "Crear mi primer recordatorio", "Создать мое первое напоминание", "创建我的第一个提醒", "إنشاء تذكيري الأول";
    search_empty_title: "Nothing found", "Nada encontrado", "Nada encontrado", "Ничего не найдено", "没有找到任何内容", "لم يتم العثور على شيء";
    clear_search: "Clear search", "Limpar busca", "Limpiar búsqueda", "Очистить поиск", "清除搜索", "مسح البحث";
    empty_due_title: "All caught up!", "Tudo em dia!", "¡Todo al día!", "Всё под контролем!", "全部处理完毕！", "كل شيء محدث!";
    empty_due_body: "No overdue reminders here. When a due date arrives, it shows up in this list and you get a notification.", "Nenhum lembrete vencido por aqui. Quando algum prazo chegar, ele aparece nesta lista e você recebe uma notificação.", "No hay recordatorios vencidos por aquí. Cuando llegue una fecha límite, aparecerá en esta lista y recibirás una notificación.", "Здесь нет просроченных напоминаний. Когда наступает срок, он отображается в этом списке, и вы получаете уведомление.", "这里没有逾期提醒。当截止日期到来时，它会显示在此列表中，并且您会收到通知。", "لا توجد تذكيرات متأخرة هنا. عندما يصل تاريخ التسليم، يظهر في هذه القائمة وتحصل على إشعار.";
    empty_active_title: "No active reminders", "Nenhum lembrete ativo", "Ningún recordatorio activo", "Нет активных напоминаний", "没有活跃的提醒", "لا توجد تذكيرات نشطة";
    empty_active_body: "Resume a paused reminder or create a new one to start getting alerts again.", "Retome um lembrete pausado ou crie um novo para voltar a receber avisos.", "Reanuda un recordatorio pausado o crea uno nuevo para volver a recibir avisos.", "Возобновите приостановленное напоминание или создайте новое, чтобы снова начать получать оповещения.", "恢复暂停的提醒或创建新提醒以再次开始接收提醒。", "استأنف التذكير المتوقف مؤقتًا أو أنشئ تذكيرًا جديدًا لبدء تلقي التنبيهات مرة أخرى.";
    empty_paused_title: "No paused reminders", "Nenhum lembrete pausado", "Ningún recordatorio pausado", "Нет приостановленных напоминаний", "没有已暂停的提醒", "لا توجد تذكيرات متوقفة مؤقتاً";
    empty_paused_body: "All your reminders are active. Use the pause button on one of them if you want to suspend alerts temporarily.", "Todos os seus lembretes estão ativos. Use o botão de pausar em um deles se quiser suspender os avisos temporariamente.", "Todos tus recordatorios están activos. Usa el botón de pausa en uno de ellos si quieres suspender los avisos temporalmente.", "Все ваши напоминания активны. Используйте кнопку паузы на одном из них, если вы хотите временно приостановить оповещения.", "您的所有提醒均处于活动状态。如果您想暂时暂停警报，请使用其中之一的暂停按钮。", "جميع تذكيراتك نشطة. استخدم زر الإيقاف المؤقت في أحدها إذا كنت تريد تعليق التنبيهات مؤقتًا.";
    empty_all_title: "Nothing here", "Nada por aqui", "Nada por aquí", "Здесь ничего", "这里什么都没有", "لا شيء هنا";
    empty_all_body: "Create a new reminder to get started.", "Crie um novo lembrete para começar.", "Crea un nuevo recordatorio para empezar.", "Создайте новое напоминание, чтобы начать.", "创建新的提醒以开始。", "قم بإنشاء تذكير جديد للبدء.";
    view_all: "View all reminders", "Ver todos os lembretes", "Ver todos los recordatorios", "Просмотреть все напоминания", "查看所有提醒", "عرض جميع التذكيرات";

    // ----- Cartão de lembrete -----
    status_paused: "Paused", "Pausado", "Pausado", "Приостановлено", "已暂停", "متوقف مؤقتاً";
    status_completed: "Completed", "Concluído", "Completado", "Завершено", "已完成", "مكتمل";
    one_time_chip: "One-time", "Único", "Único", "Один раз", "单次", "مرة واحدة";
    status_due: "Overdue", "Vencido", "Vencido", "Просрочено", "已逾期", "متأخر";
    status_soon: "Soon", "Em breve", "Pronto", "Скоро", "即将", "قريباً";
    open_link_hint: "Open link in browser", "Abrir link no navegador", "Abrir enlace en el navegador", "Открыть ссылку в браузере", "在浏览器中打开链接", "فتح الرابط في المتصفح";
    edit: "Edit", "Editar", "Editar", "Изменить", "编辑", "تعديل";
    checked: "Done", "Conferido", "Hecho", "Готово", "完成", "تم";
    checked_hint: "I have done this — restart the count from now", "Já fiz isso — reiniciar a contagem a partir de agora", "Ya lo hice — reiniciar la cuenta desde ahora", "Я сделал это — перезапустите отсчет с этого момента", "我已经做到了——从现在开始重新计数", "لقد فعلت هذا – أعد تشغيل العد من الآن";
    delete_hint: "Delete reminder", "Excluir lembrete", "Eliminar recordatorio", "Удалить напоминание", "删除提醒", "حذف التذكير";
    pause_hint: "Pause reminder", "Pausar lembrete", "Pausar recordatorio", "Приостановить напоминание", "暂停提醒", "إيقاف التذكير مؤقتاً";
    resume_hint: "Resume reminder", "Retomar lembrete", "Reanudar recordatorio", "Возобновить напоминание", "恢复提醒", "استئناف التذكير";

    // ----- Editor -----
    editor_new_title: "New reminder", "Novo lembrete", "Nuevo recordatorio", "Новое напоминание", "新建提醒", "تذكير جديد";
    editor_new_subtitle: "Give it a name, choose how often, and the app will take care of alerting you.", "Dê um nome, escolha a frequência e o app cuida de avisar você.", "Ponle un nombre, elige la frecuencia y la app se encargará de avisarte.", "Дайте ему имя, выберите частоту, и приложение позаботится об оповещении вас.", "给它一个名称，选择频率，应用程序就会提醒您。", "أعطه اسمًا، واختر عدد المرات، وسيتولى التطبيق تنبيهك.";
    editor_edit_title: "Edit reminder", "Editar lembrete", "Editar recordatorio", "Изменить напоминание", "编辑提醒", "تحرير التذكير";
    editor_edit_subtitle: "Adjust the details or frequency. The current cycle is kept.", "Ajuste os dados ou a frequência. O ciclo atual é mantido.", "Ajusta los datos o la frecuencia. El ciclo actual se mantiene.", "Отрегулируйте детали или частоту. Текущий цикл сохраняется.", "调整细节或频率。当前周期被保留。", "ضبط التفاصيل أو التردد. يتم الاحتفاظ بالدورة الحالية.";
    label_title: "Title", "Título", "Título", "Заголовок", "标题", "عنوان";
    title_hint: "E.g.: Sign in to email account", "Ex.: Entrar na conta de e-mail", "Ej.: Iniciar sesión en el correo", "Например: Войдите в учетную запись электронной почты.", "例如：登录电子邮件帐户", "على سبيل المثال: قم بتسجيل الدخول إلى حساب البريد الإلكتروني";
    label_notes: "Notes (optional)", "Notas (opcional)", "Notas (opcional)", "Примечания (необязательно)", "注释（可选）", "ملاحظات (اختياري)";
    notes_hint: "Something to remember later...", "Alguma observação para lembrar depois...", "Alguna observación para recordar después...", "Будет что вспомнить позже...", "以后要记住的事...", "شيء يجب تذكره لاحقًا ...";
    label_link: "Link (optional)", "Link (opcional)", "Enlace (opcional)", "Ссылка (необязательно)", "链接（可选）", "الرابط (اختياري)";
    link_hint: "https://... (opens in the browser with one click)", "https://... (abre no navegador com um clique)", "https://... (se abre en el navegador con un clic)", "https://... (открывается в браузере одним кликом)", "https://...（在浏览器中一键打开）", "https://... (يفتح في المتصفح بنقرة واحدة)";
    label_frequency: "Frequency", "Frequência", "Frecuencia", "Частота", "频率", "تكرار";
    every_prefix: "every", "a cada", "cada", "каждый", "每", "كل";
    one_time_toggle_title: "Remind me only once", "Avisar apenas uma vez", "Avisarme solo una vez", "Напомни мне только один раз", "仅提醒我一次", "ذكرني مرة واحدة فقط";
    one_time_toggle_desc: "Sends a single alert at the scheduled time. When you mark it as done, the reminder is completed and does not start a new cycle.", "Envia um único aviso no horário programado. Ao marcar como conferido, o lembrete é concluído e não inicia um novo ciclo.", "Envía un solo aviso a la hora programada. Al marcarlo como hecho, el recordatorio se completa y no inicia un nuevo ciclo.", "Отправляет одно оповещение в запланированное время. Когда вы отметите его как выполненное, напоминание будет завершено и не начнет новый цикл.", "在预定时间发送单个警报。当您将其标记为完成时，提醒已完成并且不会开始新的周期。", "يرسل تنبيهًا واحدًا في الوقت المحدد. عند وضع علامة \"تم\" عليه، يكتمل التذكير ولا يبدأ دورة جديدة.";
    repeat_toggle_title: "Repeat alert until I check it", "Repetir o aviso até eu conferir", "Repetir el aviso hasta que lo marque", "Повторять оповещение, пока я не подтвержу", "重复提醒直到我确认", "كرر التنبيه حتى أؤكده";
    repeat_toggle_desc: "If you have not marked it as done yet, the app alerts you again.", "Se você ainda não tiver marcado como conferido, o app avisa de novo.", "Si aún no lo has marcado como hecho, la app te avisa de nuevo.", "Если вы еще не отметили задачу как выполненную, приложение снова предупредит вас.", "如果您尚未将其标记为已完成，应用程序会再次提醒您。", "إذا لم تقم بوضع علامة \"تم\" عليه بعد، فسيقوم التطبيق بتنبيهك مرة أخرى.";
    minutes_word: "minutes", "minutos", "minutos", "минуты", "分钟", "دقائق";
    repeat_more_label: "Repeat", "Repetir mais", "Repetir", "Повтор", "重复", "تكرار";
    save_new: "Save reminder", "Salvar lembrete", "Guardar recordatorio", "Сохранить напоминание", "保存提醒", "حفظ التذكير";
    save_edit: "Save changes", "Salvar alterações", "Guardar cambios", "Сохранить изменения", "保存更改", "حفظ التغييرات";
    cancel: "Cancel", "Cancelar", "Cancelar", "Отмена", "取消", "إلغاء";
    esc_cancel: "Esc to cancel", "Esc para cancelar", "Esc para cancelar", "Esc для отмены", "Esc 取消", "Esc للإلغاء";
    error_title_required: "Give the reminder a name.", "Dê um nome ao lembrete.", "Ponle un nombre al recordatorio.", "Введите название напоминания.", "请填写提醒名称。", "أدخل اسماً للتذكير.";
    error_link_spaces: "The link cannot contain spaces.", "O link não pode conter espaços.", "El enlace no puede contener espacios.", "Ссылка не может содержать пробелов.", "链接不能包含空格。", "لا يمكن أن يحتوي الرابط على مسافات.";

    // ----- Excluir / importar -----
    delete_title: "Delete reminder?", "Excluir lembrete?", "¿Eliminar recordatorio?", "Удалить напоминание?", "删除提醒？", "حذف التذكير؟";
    delete_confirm: "Delete", "Excluir", "Eliminar", "Удалить", "删除", "حذف";
    import_title: "Import backup", "Importar backup", "Importar copia de seguridad", "Импортировать резервную копию", "导入备份", "استيراد نسخة احتياطية";
    import_subtitle: "Choose how the reminders and calendar events from the file should enter your list.", "Escolha como os lembretes e eventos do calendário do arquivo devem entrar na sua lista.", "Elige cómo deben entrar los recordatorios y eventos del calendario del archivo en tu lista.", "Выберите, как напоминания и события календаря из файла будут попадать в ваш список.", "选择文件中的提醒和日历事件应如何进入您的列表。", "اختر كيفية إدخال التذكيرات وأحداث التقويم من الملف إلى قائمتك.";
    merge_button_none: "Merge with current  (none new)", "Mesclar com os atuais  (nenhum novo)", "Combinar con los actuales  (ninguno nuevo)", "Объединить с текущими (нет новых)", "与当前合并（无新内容）", "دمج مع الحالي (لا يوجد جديد)";
    merge_note_all_new: "Adds only items that are not yet in your list (by identifier).", "Adiciona apenas itens que ainda não existem na sua lista (pelo identificador).", "Añade solo elementos que aún no están en tu lista (por identificador).", "Добавляет только элементы, которых еще нет в вашем списке (по идентификатору).", "仅添加列表中尚未存在的项目（按标识符）。", "يضيف فقط العناصر التي لم يتم إدراجها في قائمتك بعد (حسب المعرف).";
    replace_button: "Replace all reminders and events", "Substituir todos os lembretes e eventos", "Reemplazar todos los recordatorios y eventos", "Заменить все напоминания и события", "替换所有提醒和事件", "استبدال كافة التذكيرات والأحداث";

    // ----- Configurações -----
    settings_title: "Settings", "Configurações", "Configuración", "Настройки", "设置", "إعدادات";
    settings_subtitle: "Adjust appearance, language, calendar date and time formats, startup, notification delivery, free game alerts, remote notifications, and where your data is stored.", "Ajuste aparência, idioma, formatos de data e horário do calendário, inicialização, entrega das notificações, alertas de jogos grátis, notificações remotas e onde seus dados ficam salvos.", "Ajusta apariencia, idioma, formatos de fecha y hora del calendario, inicio, entrega de notificaciones, alertas de juegos gratis, notificaciones remotas y dónde se guardan tus datos.", "Настройте внешний вид, язык, форматы даты и времени календаря, запуск, доставку уведомлений, бесплатные игровые оповещения, удаленные уведомления и место хранения ваших данных.", "调整外观、语言、日历日期和时间格式、启动、通知传递、免费游戏警报、远程通知以及数据存储位置。", "اضبط المظهر واللغة وتاريخ التقويم وتنسيقات الوقت وبدء التشغيل وتسليم الإشعارات وتنبيهات الألعاب المجانية والإشعارات عن بعد ومكان تخزين بياناتك.";
    settings_tab_all: "All", "Todos", "Todos", "Все", "全部", "الجميع";
    settings_tab_app: "App", "App", "App", "Приложение", "应用程序", "برنامج";
    settings_tab_calendar: "Calendar", "Calendário", "Calendario", "Календарь", "日历", "تقويم";
    settings_tab_reminders: "Reminders", "Lembretes", "Recordatorios", "Напоминания", "提醒事项", "تذكيرات";
    settings_tab_free_games: "Free games", "Jogos grátis", "Juegos gratis", "Бесплатные игры", "免费游戏", "ألعاب مجانية";
    menu_import: "Import", "Importar", "Importar", "Импорт", "导入", "استيراد";
    menu_export: "Export", "Exportar", "Exportar", "Экспорт", "导出", "تصدير";
    menu_more_actions: "Import / Export", "Importar / Exportar", "Importar / Exportar", "Импорт / Экспорт", "导入 / 导出", "استيراد / تصدير";
    section_calendar_settings: "CALENDAR", "CALENDÁRIO", "CALENDARIO", "КАЛЕНДАРЬ", "日历", "تقويم";
    date_format_title: "Date format", "Formato da data", "Formato de fecha", "Формат даты", "日期格式", "تنسيق التاريخ";
    date_format_desc: "Choose the order in which dates are shown.", "Escolha a ordem em que as datas são exibidas.", "Elige el orden en que se muestran las fechas.", "Выберите порядок отображения дат.", "选择日期的显示顺序。", "اختر الترتيب الذي تظهر به التواريخ.";
    date_format_auto: "Automatic", "Automático", "Automático", "Автоматически", "自动", "تلقائي";
    date_format_mdy: "Month / Day / Year", "Mês / Dia / Ano", "Mes / Día / Año", "Месяц/День/Год", "月/日/年", "شهر / يوم / سنة";
    date_format_dmy: "Day / Month / Year", "Dia / Mês / Ano", "Día / Mes / Año", "День/Месяц/Год", "日/月/年", "يوم / شهر / سنة";
    date_format_ymd: "Year / Month / Day", "Ano / Mês / Dia", "Año / Mes / Día", "Год/Месяц/День", "年/月/日", "سنة / شهر / يوم";
    time_format_title: "Time format", "Formato do horário", "Formato de hora", "Формат времени", "时间格式", "تنسيق الوقت";
    time_format_desc: "Choose between 12-hour (1 PM) and 24-hour (13:00) time.", "Escolha entre horário de 12 horas (1 PM) e 24 horas (13:00).", "Elige entre formato de 12 horas (1 PM) y 24 horas (13:00).", "Выберите между 12-часовым (13:00) и 24-часовым (13:00) временем.", "选择 12 小时 (1 PM) 和 24 小时 (13:00) 时间。", "اختر بين 12 ساعة (1 ظهرًا) و24 ساعة (13:00).";
    time_format_auto: "Automatic", "Automático", "Automático", "Автоматически", "自动", "تلقائي";
    time_format_12h: "12-hour (1 PM)", "12 horas (1 PM)", "12 horas (1 PM)", "12-часовой (1 PM)", "12 小时制（下午 1 点）", "12 ساعة (1 PM)";
    time_format_24h: "24-hour (13:00)", "24 horas (13:00)", "24 horas (13:00)", "24-часовой (13:00)", "24 小时制（13:00）", "24 ساعة (13:00)";
    time_format_12h_short: "12h", "12h", "12h", "12 ч", "12小时", "12 ساعة";
    time_format_24h_short: "24h", "24h", "24h", "24 ч", "24小时", "24 ساعة";
    time_am: "AM", "AM", "AM", "AM", "上午", "ص";
    time_pm: "PM", "PM", "PM", "PM", "下午", "م";
    date_format_preview: "Preview", "Prévia", "Vista previa", "Предварительный просмотр", "预览", "معاينة";
    section_startup: "STARTUP & BACKGROUND", "INICIALIZAÇÃO E SEGUNDO PLANO", "INICIO Y SEGUNDO PLANO", "ЗАПУСК И ФОН", "启动与后台", "بدء التشغيل والخلفية";
    autostart_title: "Start with the computer", "Iniciar com o computador", "Iniciar con el equipo", "Запускать вместе с компьютером", "随系统启动", "التشغيل مع الكمبيوتر";
    autostart_desc: "Opens Memori minimized in the tray when you turn on the computer.", "Abre o Memori minimizado na bandeja ao ligar o computador.", "Abre Memori minimizado en la bandeja al encender el equipo.", "Открывает Memori свёрнутым в трее при включении компьютера.", "打开电脑时，Memori 会以最小化方式在托盘中启动。", "يفتح Memori مصغراً في منطقة الإشعارات عند تشغيل الكمبيوتر.";
    close_to_tray_title: "Keep running in the background when closed", "Continuar em segundo plano ao fechar", "Seguir en segundo plano al cerrar", "Продолжайте работать в фоновом режиме, когда закрыто", "关闭时继续在后台运行", "استمر في العمل في الخلفية عند إغلاقه";
    close_to_tray_desc: "When you close the window, the app stays active in the tray to alert you about reminders. To exit, use “Quit” in the tray menu.", "Ao fechar a janela, o app segue ativo na bandeja para avisar dos lembretes. Para encerrar, use “Sair” no menu da bandeja.", "Al cerrar la ventana, la app sigue activa en la bandeja para avisarte de los recordatorios. Para salir, usa “Salir” en el menú de la bandeja.", "Когда вы закрываете окно, приложение остается активным на панели задач, предупреждая вас о напоминаниях. Для выхода используйте «Выход» в меню трея.", "当您关闭窗口时，该应用程序会在托盘中保持活动状态，以提醒您有提醒。要退出，请使用托盘菜单中的“退出”。", "عند إغلاق النافذة، يظل التطبيق نشطًا في الدرج لتنبيهك بشأن التذكيرات. للخروج، استخدم \"إنهاء\" في قائمة الدرج.";
    close_to_tray_desc_no_tray: "The system tray is not available in this environment, so the app will need to exit when the window is closed.", "A bandeja do sistema não está disponível neste ambiente, então o app precisará ser encerrado ao fechar a janela.", "La bandeja del sistema no está disponible en este entorno, así que la app tendrá que cerrarse al cerrar la ventana.", "Панель задач в этой среде недоступна, поэтому приложению придется закрыться при закрытии окна.", "系统托盘在此环境中不可用，因此应用程序需要在窗口关闭时退出。", "علبة النظام غير متوفرة في هذه البيئة، لذلك سيحتاج التطبيق إلى الخروج عند إغلاق النافذة.";
    tray_unavailable_tip: "System tray unavailable", "Bandeja do sistema indisponível", "Bandeja del sistema no disponible", "Системный трей недоступен", "系统托盘不可用", "علبة النظام غير متوفرة";
    startup_badge_recommended: "Recommended", "Recomendado", "Recomendado", "Рекомендуется", "推荐", "موصى به";
    startup_badge_extremely_recommended: "Extremely recommended", "Extremamente recomendado", "Extremadamente recomendado", "Настоятельно рекомендуется", "强烈推荐", "موصى به بشدة";
    section_notification_delivery: "NOTIFICATIONS", "NOTIFICAÇÕES", "NOTIFICACIONES", "УВЕДОМЛЕНИЯ", "通知", "إشعارات";
    notification_delivery_title: "How notifications are shown", "Como as notificações são exibidas", "Cómo se muestran las notificaciones", "Как отображаются уведомления", "通知的显示方式", "كيف تظهر الإخطارات";
    notification_delivery_desc: "Choose whether local alerts appear as Windows notifications, in-app popups, or both. Free game alerts use the same delivery choice.", "Escolha se os avisos locais aparecem como notificações do Windows, popups no app ou ambos. Os alertas de jogos grátis usam a mesma escolha.", "Elige si los avisos locales aparecen como notificaciones de Windows, ventanas emergentes en la app o ambos. Los avisos de juegos gratis usan la misma elección.", "Выберите, будут ли локальные оповещения отображаться в виде уведомлений Windows, всплывающих окон в приложении или и того, и другого. Бесплатные игровые оповещения используют тот же вариант доставки.", "选择本地警报是否显示为 Windows 通知、应用内弹出窗口或两者。免费游戏提醒使用相同的传送选择。", "اختر ما إذا كانت التنبيهات المحلية ستظهر كإشعارات Windows أو نوافذ منبثقة داخل التطبيق أو كليهما. تستخدم تنبيهات الألعاب المجانية نفس خيار التسليم.";
    notification_delivery_both: "Both", "Ambos", "Ambos", "Оба", "两者", "كلاهما";
    notification_delivery_system: "Windows only", "Somente Windows", "Solo Windows", "Только Windows", "仅限 Windows", "Windows فقط";
    notification_delivery_app: "App only", "Somente app", "Solo app", "Только приложение", "仅应用内", "التطبيق فقط";
    notification_open_title: "Open Memori when notified", "Abrir o Memori ao notificar", "Abrir Memori al notificar", "Открыть Memori при получении уведомления", "收到通知后打开 Memori", "فتح Memori عند تلقي إشعار";
    notification_open_desc: "Bring the Memori window to the front when a local notification arrives. Off by default so alerts do not interrupt what you are doing.", "Trazer a janela do Memori para a frente quando uma notificação local chegar. Desligado por padrão para os avisos não interromperem o que você está fazendo.", "Traer la ventana de Memori al frente cuando llegue una notificación local. Desactivado de forma predeterminada para que los avisos no interrumpan lo que estás haciendo.", "Когда приходит локальное уведомление, выведите окно Memori на передний план. По умолчанию отключено, поэтому оповещения не прерывают ваши действия.", "当本地通知到达时，将 Memori 窗口置于最前面。默认关闭，这样警报就不会打断您正在做的事情。", "قم بإحضار نافذة Memori إلى المقدمة عند وصول إشعار محلي. يتم إيقافه بشكل افتراضي حتى لا تقاطع التنبيهات ما تفعله.";
    notification_open_unavailable: "Available only when app popups are included in notification delivery.", "Disponível apenas quando os popups do app estão incluídos na entrega das notificações.", "Disponible solo cuando las ventanas emergentes de la app están incluidas en la entrega de notificaciones.", "Доступно только в том случае, если всплывающие окна приложений включены в доставку уведомлений.", "仅当应用程序弹出窗口包含在通知传递中时才可用。", "متاح فقط عندما يتم تضمين النوافذ المنبثقة للتطبيق في تسليم الإشعارات.";
    section_appearance: "APPEARANCE", "APARÊNCIA", "APARIENCIA", "ВНЕШНИЙ ВИД", "外观", "المظهر";
    theme_title: "App theme", "Tema do app", "Tema de la app", "Тема приложения", "应用主题", "سمة التطبيق";
    theme_desc: "Switch between the dark (Epic-inspired) and light themes right away.", "Alterne entre o tema escuro (inspirado na Epic) e o tema claro na hora.", "Cambia entre el tema oscuro (inspirado en Epic) y el tema claro al instante.", "Сразу переключайтесь между темной (в стиле Epic) и светлой темой.", "立即在深色（史诗风格）和浅色主题之间切换。", "قم بالتبديل بين السمات الداكنة (المستوحاة من الملحمة) والسمات الفاتحة على الفور.";
    theme_dark: "Dark", "Escuro", "Oscuro", "Тёмная", "深色", "داكن";
    theme_light: "Light", "Claro", "Claro", "Светлая", "浅色", "فاتح";
    section_language: "LANGUAGE", "IDIOMA", "IDIOMA", "ЯЗЫК", "语言", "لغة";
    language_title: "Interface language", "Idioma da interface", "Idioma de la interfaz", "Язык интерфейса", "界面语言", "لغة الواجهة";
    language_desc: "Changes the app, tray menu, notifications and dialogs right away.", "Muda o app, o menu da bandeja, as notificações e os diálogos na hora.", "Cambia la app, el menú de la bandeja, las notificaciones y los diálogos al instante.", "Сразу меняет приложение, меню в трее, уведомления и диалоги.", "立即更改应用程序、托盘菜单、通知和对话框。", "يغير التطبيق وقائمة الدرج والإشعارات ومربعات الحوار على الفور.";
    language_en: "English", "English", "English", "English", "English", "English";
    language_pt: "Português (Brasil)", "Português (Brasil)", "Português (Brasil)", "Português (Brasil)", "Português (Brasil)", "Português (Brasil)";
    language_es: "Español", "Español", "Español", "Español", "Español", "Español";
    language_ru: "Русский", "Русский", "Русский", "Русский", "Русский", "Русский";
    language_zh: "简体中文", "简体中文", "简体中文", "简体中文", "简体中文", "简体中文";
    language_ar: "العربية", "العربية", "العربية", "العربية", "العربية", "العربية";
    section_sounds: "NOTIFICATION SOUNDS", "SONS DAS NOTIFICAÇÕES", "SONIDOS DE LAS NOTIFICACIONES", "ЗВУКИ УВЕДОМЛЕНИЙ", "通知声音", "أصوات الإخطار";
    sounds_desc: "Choose the sound played for each notification type. Click an option to hear it right away; changes are saved automatically.", "Escolha o som tocado para cada tipo de notificação. Clique em uma opção para ouvir na hora; as alterações são salvas automaticamente.", "Elige el sonido que se reproduce para cada tipo de notificación. Haz clic en una opción para escucharlo al instante; los cambios se guardan automáticamente.", "Выберите звук, воспроизводимый для каждого типа уведомлений. Нажмите на опцию, чтобы услышать ее прямо сейчас; изменения сохраняются автоматически.", "选择为每种通知类型播放的声音。单击一个选项即可立即收听；更改会自动保存。", "اختر الصوت الذي يتم تشغيله لكل نوع من أنواع الإشعارات. انقر فوق أحد الخيارات لسماعه على الفور؛ يتم حفظ التغييرات تلقائيا.";
    sound_reminder_title: "Reminder sound", "Som do lembrete", "Sonido del recordatorio", "Звук напоминания", "提醒声音", "صوت تذكير";
    sound_calendar_title: "Calendar event sound", "Som do evento do calendário", "Sonido del evento del calendario", "Звук события календаря", "日历事件声音", "صوت حدث التقويم";
    sound_free_game_title: "Free game sound", "Som do jogo grátis", "Sonido del juego gratis", "Звук бесплатной игры", "免费游戏音效", "صوت الألعاب المجانية";
    sound_audio_1: "Audio 1", "Áudio 1", "Audio 1", "Аудио 1", "音频1", "الصوت 1";
    sound_audio_2: "Audio 2", "Áudio 2", "Audio 2", "Аудио 2", "音频2", "الصوت 2";
    sound_audio_3: "Audio 3", "Áudio 3", "Audio 3", "Аудио 3", "音频3", "الصوت 3";
    sound_audio_4: "Audio 4", "Áudio 4", "Audio 4", "Аудио 4", "音频4", "الصوت 4";
    sound_audio_5: "Audio 5", "Áudio 5", "Audio 5", "Аудио 5", "音频5", "الصوت 5";
    sound_silent: "Silent", "Silencioso", "Silencioso", "Без звука", "静音", "صامت";
    sound_custom_file: "Custom audio file", "Arquivo de áudio próprio", "Archivo de audio propio", "Пользовательский аудиофайл", "自定义音频文件", "ملف صوتي مخصص";
    sound_choose_file: "Choose audio file...", "Escolher arquivo de áudio...", "Elegir archivo de audio...", "Выбрать аудиофайл...", "选择音频文件...", "اختر ملف صوتي...";
    sound_remove_custom: "Remove custom file", "Remover arquivo próprio", "Quitar archivo propio", "Удалить пользовательский файл", "删除自定义文件", "إزالة الملف المخصص";
    sound_file_dialog_title: "Choose notification sound", "Escolher som da notificação", "Elegir sonido de la notificación", "Выберите звук уведомления", "选择通知声音", "اختر صوت الإخطار";
    sound_file_filter: "Audio files", "Arquivos de áudio", "Archivos de audio", "Аудио файлы", "音频文件", "الملفات الصوتية";
    sound_file_hint: "Pick an audio file from your computer (WAV, MP3 and other formats supported by your system). It replaces the built-in sound for this notification type. Built-in notification sounds were generated with Eleven Labs Sound Effects.", "Escolha um arquivo de áudio do seu computador (WAV, MP3 e outros formatos compatíveis com o sistema). Ele substitui o som padrão deste tipo de notificação. Os sons padrão das notificações foram gerados com Eleven Labs Sound Effects.", "Elige un archivo de audio de tu equipo (WAV, MP3 y otros formatos compatibles con tu sistema). Reemplaza el sonido predeterminado de este tipo de notificación. Los sonidos predeterminados de las notificaciones se generaron con Eleven Labs Sound Effects.", "Выберите аудиофайл со своего компьютера (WAV, MP3 и другие форматы, поддерживаемые вашей системой). Он заменяет встроенный звук для этого типа уведомлений. Встроенные звуки уведомлений были созданы с помощью звуковых эффектов Eleven Labs.", "从计算机中选择一个音频文件（WAV、MP3 和系统支持的其他格式）。它取代了此通知类型的内置声音。内置通知声音是通过 11 Labs Sound Effects 生成的。", "اختر ملفًا صوتيًا من جهاز الكمبيوتر الخاص بك (WAV وMP3 والتنسيقات الأخرى التي يدعمها نظامك). فهو يستبدل الصوت المدمج لهذا النوع من الإشعارات. تم إنشاء أصوات الإشعارات المضمنة باستخدام تأثيرات صوتية من Eleven Labs.";
    sound_custom_missing: "The selected audio file could not be found; using the built-in sound instead.", "O arquivo de áudio escolhido não foi encontrado; usando o som padrão.", "No se encontró el archivo de audio elegido; se usará el sonido predeterminado.", "Выбранный аудиофайл не найден; вместо этого используйте встроенный звук.", "找不到所选的音频文件；使用内置声音代替。", "تعذر العثور على الملف الصوتي المحدد؛ باستخدام الصوت المدمج بدلا من ذلك.";
    sound_custom_too_large: "The selected audio file is too large (maximum 16 MB).", "O arquivo de áudio escolhido é grande demais (máximo de 16 MB).", "El archivo de audio elegido es demasiado grande (máximo 16 MB).", "Выбранный аудиофайл слишком велик (максимум 16 МБ).", "所选音频文件太大（最大 16 MB）。", "الملف الصوتي المحدد كبير جدًا (بحد أقصى 16 ميجابايت).";
    sound_custom_unreadable: "Could not save the selected audio file.", "Não foi possível salvar o arquivo de áudio escolhido.", "No se pudo guardar el archivo de audio elegido.", "Не удалось сохранить выбранный аудиофайл.", "无法保存选定的音频文件。", "لا يمكن حفظ الملف الصوتي المحدد.";
    sound_custom_saved: "Custom sound saved.", "Som próprio salvo.", "Sonido propio guardado.", "Пользовательский звук сохранен.", "已保存自定义声音。", "تم حفظ الصوت المخصص.";
    notification_volume_title: "Notification volume", "Volume das notificações", "Volumen de las notificaciones", "Громкость уведомлений", "通知音量", "حجم الإخطار";
    notification_volume_desc: "Applies to all local notification sounds, including reminders, calendar events, free games and event previews. 0% silences them.", "Vale para todos os sons locais de notificação, incluindo lembretes, eventos do calendário, jogos grátis e prévias de eventos. 0% deixa tudo em silêncio.", "Se aplica a todos los sonidos locales de notificación, incluidos recordatorios, eventos del calendario, juegos gratis y vistas previas. 0% los silencia.", "Применяется ко всем локальным звукам уведомлений, включая напоминания, события календаря, бесплатные игры и предварительный просмотр событий. 0% заставляет их замолчать.", "适用于所有本地通知声音，包括提醒、日历事件、免费游戏和事件预览。 0%让他们沉默。", "ينطبق على جميع أصوات الإشعارات المحلية، بما في ذلك التذكيرات وأحداث التقويم والألعاب المجانية ومعاينات الأحداث. 0% يسكتهم.";
    remote_indicators_label: "Remote alerts", "Avisos remotos", "Avisos remotos", "Удалённые оповещения", "远程提醒", "تنبيهات عن بُعد";
    section_notifications: "REMOTE NOTIFICATIONS", "NOTIFICAÇÕES REMOTAS", "NOTIFICACIONES REMOTAS", "УДАЛЁННЫЕ УВЕДОМЛЕНИЯ", "远程通知", "الإشعارات عن بُعد";
    notifications_intro: "Get alerts on your phone or another device when a reminder is due or a new free game appears (if Free Games alerts are enabled). Messages are sent only when something fires.", "Receba avisos no celular ou em outro dispositivo quando um lembrete vencer ou um novo jogo grátis aparecer (se os alertas de Jogos Grátis estiverem ativados). As mensagens são enviadas só quando algo dispara.", "Recibe avisos en tu teléfono u otro dispositivo cuando venza un recordatorio o aparezca un nuevo juego gratis (si los alertas de Juegos Gratis están activados). Los mensajes se envían solo cuando algo se dispara.", "Получайте оповещения на свой телефон или другое устройство, когда наступает напоминание или появляется новая бесплатная игра (если оповещения о бесплатных играх включены). Сообщения отправляются только тогда, когда что-то срабатывает.", "当提醒到期或出现新的免费游戏时，您的手机或其他设备上会收到提醒（如果免费游戏提醒已启用）。仅当有事件发生时才会发送消息。", "احصل على تنبيهات على هاتفك أو أي جهاز آخر عندما يحين موعد التذكير أو عندما تظهر لعبة مجانية جديدة (إذا تم تمكين تنبيهات الألعاب المجانية). يتم إرسال الرسائل فقط عند حدوث شيء ما.";
    telegram_title: "Telegram", "Telegram", "Telegram", "Telegram", "Telegram", "Telegram";
    telegram_desc: "Create a bot with @BotFather and send messages to your chat.", "Crie um bot com o @BotFather e envie mensagens para o seu chat.", "Crea un bot con @BotFather y envía mensajes a tu chat.", "Создайте бота с помощью @BotFather и отправляйте сообщения в свой чат.", "使用 @BotFather 创建机器人并向您的聊天室发送消息。", "أنشئ روبوتًا باستخدام @BotFather وأرسل رسائل إلى الدردشة الخاصة بك.";
    telegram_token_label: "Bot token", "Token do bot", "Token del bot", "Токен бота", "机器人代币", "رمز بوت";
    telegram_token_hint: "123456:ABC-DEF...", "123456:ABC-DEF...", "123456:ABC-DEF...", "123456:ABC-DEF...", "123456：ABC-DEF...", "123456: ABC-DEF...";
    telegram_chat_label: "Chat ID", "ID do chat", "ID del chat", "Идентификатор чата", "聊天ID", "معرف الدردشة";
    telegram_chat_hint: "e.g. 123456789", "ex.: 123456789", "p. ej. 123456789", "например 123456789", "例如123456789", "على سبيل المثال 123456789";
    tutorial_show: "📖 How to set up", "📖 Como configurar", "📖 Cómo configurar", "📖 Как настроить", "📖 如何设置", "📖 كيفية الإعداد";
    tutorial_hide: "Hide instructions", "Ocultar instruções", "Ocultar instrucciones", "Скрыть инструкции", "隐藏说明", "إخفاء التعليمات";
    telegram_help_create_title: "Create the bot", "Criar o bot", "Crear el bot", "Создать бота", "创建机器人", "قم بإنشاء البوت";
    telegram_help_step_1: "In the Telegram chat, search for “BotFather” and click the verified one — it is an official Telegram bot used to create bots.", "No chat do Telegram, pesquise por “BotFather” e clique no verificado — ele é um bot oficial do Telegram que serve para usuários criarem bots.", "En el chat de Telegram, busca “BotFather” y haz clic en el verificado: es un bot oficial de Telegram para crear bots.", "В чате Telegram найдите «BotFather» и нажмите проверенный — это официальный бот Telegram, используемый для создания ботов.", "在 Telegram 聊天中，搜索“BotFather”并单击经过验证的——它是用于创建机器人的官方 Telegram 机器人。", "في دردشة Telegram، ابحث عن \"BotFather\" وانقر على الروبوت الذي تم التحقق منه - وهو روبوت Telegram رسمي يستخدم لإنشاء الروبوتات.";
    telegram_help_step_2: "Click “Start Bot”, then send /newbot and type a name for your bot.", "Clique em “Start Bot”, depois digite /newbot e digite um nome para o seu bot.", "Haz clic en “Start Bot”, luego envía /newbot y escribe un nombre para tu bot.", "Нажмите «Запустить бота», затем отправьте команду /newbot и введите имя для своего бота.", "单击“启动机器人”，然后发送 /newbot 并输入机器人的名称。", "انقر فوق \"Start Bot\"، ثم أرسل /newbot واكتب اسمًا للبوت الخاص بك.";
    telegram_help_step_3: "Choose your bot's username. It must end in “bot” — for example tetris_bot, archivedbot or WipedBot. With Telegram Premium you can also use “agent”, “ai”, “app” or “game”.", "Escolha o username do seu bot. Ele deve terminar em “bot” — por exemplo tetris_bot, archivedbot ou WipedBot. Com Telegram Premium você também pode usar “agent”, “ai”, “app” ou “game”.", "Elige el nombre de usuario de tu bot. Debe terminar en “bot”, por ejemplo tetris_bot, archivedbot o WipedBot. Con Telegram Premium también puedes usar “agent”, “ai”, “app” o “game”.", "Выберите имя пользователя вашего бота. Оно должно заканчиваться на «bot» — например, tetris_bot, archivedbot или WipedBot. С Telegram Premium вы также можете использовать «агент», «ai», «приложение» или «игру».", "选择您的机器人的用户名。它必须以“bot”结尾——例如 tetris_bot、archivedbot 或 WipedBot。使用 Telegram Premium，您还可以使用“agent”、“ai”、“app”或“game”。", "اختر اسم مستخدم الروبوت الخاص بك. ويجب أن ينتهي بـ \"bot\" — على سبيل المثال tetris_bot أو archivedbot أو WipedBot. مع Telegram Premium، يمكنك أيضًا استخدام \"agent\" أو \"ai\" أو \"app\" أو \"game\".";
    telegram_help_step_4: "Copy the token that was generated.", "Agora copie o token que foi gerado.", "Ahora copia el token que se generó.", "Скопируйте созданный токен.", "复制生成的令牌。", "انسخ الرمز المميز الذي تم إنشاؤه.";
    telegram_help_chat_title: "Get the Chat ID", "Pegar o Chat ID", "Obtener el Chat ID", "Получить идентификатор чата", "获取聊天ID", "الحصول على معرف الدردشة";
    telegram_help_chat_step_1: "Message the bot privately, or add it to a group and send /start@your_bot_name (using your bot's username).", "Converse com o bot no privado, ou adicione-o a um grupo e digite /start@nome_do_seu_bot.", "Habla con el bot en privado, o añádelo a un grupo y envía /start@nombre_de_tu_bot.", "Отправьте сообщение боту лично или добавьте его в группу и отправьте /start@имя_вашего_бота (используя имя пользователя вашего бота).", "私下向机器人发送消息，或将其添加到群组并发送 /start@your_bot_name（使用您的机器人的用户名）。", "قم بمراسلة الروبوت بشكل خاص، أو أضفه إلى مجموعة وأرسل /start@your_bot_name (باستخدام اسم مستخدم الروبوت الخاص بك).";
    telegram_help_chat_step_2: "Open this address in your browser (replacing YOUR_TOKEN_HERE with your bot token):", "Abra o navegador e digite (trocando SEU_TOKEN_AQUI pelo token do seu bot):", "Abre el navegador e ingresa (cambiando TU_TOKEN_AQUI por el token de tu bot):", "Откройте этот адрес в своем браузере (заменив YOUR_TOKEN_HERE на ваш токен бота):", "在浏览器中打开此地址（将 YOUR_TOKEN_HERE 替换为您的机器人令牌）：", "افتح هذا العنوان في متصفحك (مع استبدال YOUR_TOKEN_HERE برمز الروبوت الخاص بك):";
    telegram_get_updates_url: "https://api.telegram.org/botYOUR_TOKEN_HERE/getUpdates", "https://api.telegram.org/botSEU_TOKEN_AQUI/getUpdates", "https://api.telegram.org/botTU_TOKEN_AQUI/getUpdates", "https://api.telegram.org/botВАШ_ТОКЕН_ЗДЕСЬ/getUpdates", "https://api.telegram.org/botYOUR_TOKEN_HERE/getUpdates", "https://api.telegram.org/botYOUR_TOKEN_HERE/getUpdates";
    telegram_help_chat_step_3: "Look for \"chat\":{\"id\": — that number is the Chat ID.", "Procure por \"chat\":{\"id\": — esse número é o Chat ID.", "Busca \"chat\":{\"id\": — ese número es el Chat ID.", "Найдите «chat»:{»id»: — это число является идентификатором чата.", "查找 \"chat\":{\"id\": — 该数字是聊天 ID。", "ابحث عن \"chat\":{\"id\": — هذا الرقم هو معرف الدردشة.";
    telegram_chat_formats_title: "Chat ID formats", "Formatos dos Chat IDs", "Formatos de los Chat IDs", "Форматы идентификаторов чата", "聊天 ID 格式", "تنسيقات معرف الدردشة";
    chat_id_type: "Chat type", "Tipo de chat", "Tipo de chat", "Тип чата", "聊天类型", "نوع الدردشة";
    chat_id_format: "ID format", "Formato do ID", "Formato del ID", "Формат идентификатора", "ID 格式", "تنسيق المعرف";
    chat_id_example: "Example", "Exemplo", "Ejemplo", "Пример", "例子", "مثال";
    chat_id_private: "Private chat", "Chat privado", "Chat privado", "Приватный чат", "私人聊天", "دردشة خاصة";
    chat_id_private_format: "Positive number", "Número positivo", "Número positivo", "Положительное число", "正数", "رقم إيجابي";
    chat_id_group: "Common group", "Grupo comum", "Grupo común", "Общая группа", "普通组", "مجموعة مشتركة";
    chat_id_group_format: "Negative number", "Número negativo", "Número negativo", "Отрицательное число", "负数", "رقم سلبي";
    chat_id_supergroup: "Supergroup / Channel", "Supergrupo / Canal", "Supergrupo / Canal", "Супергруппа/Канал", "超群/频道", "المجموعة الفائقة / القناة";
    chat_id_supergroup_format: "Starts with -100", "Começa com -100", "Empieza con -100", "Начинается с -100", "以-100 开头", "يبدأ بـ -100";
    discord_title: "Discord", "Discord", "Discord", "Discord", "Discord", "Discord";
    discord_desc: "Send messages to a channel through a webhook.", "Envie mensagens para um canal através de um webhook.", "Envía mensajes a un canal mediante un webhook.", "Отправляйте сообщения в канал через вебхук.", "通过 Webhook 将消息发送到频道。", "إرسال رسائل إلى قناة عبر خطاف ويب.";
    discord_webhook_label: "Webhook URL", "URL do webhook", "URL del webhook", "URL вебхука", "Webhook URL", "عنوان URL للـ Webhook";
    discord_webhook_hint: "https://discord.com/api/webhooks/...", "https://discord.com/api/webhooks/...", "https://discord.com/api/webhooks/...", "https://discord.com/api/webhooks/...", "https://discord.com/api/webhooks/...", "https://discord.com/api/webhooks/...";
    discord_help_title: "How to create the webhook", "Como criar o webhook", "Cómo crear el webhook", "Как создать вебхук", "如何创建 Webhook", "كيفية إنشاء Webhook";
    discord_help_step_1: "Open Server Settings → Integrations → Create Webhook (in some versions, “New Webhook”).", "Abra Server Settings → Integrations → Create Webhook (em algumas versões, “New Webhook”).", "Abre Server Settings → Integrations → Create Webhook (en algunas versiones, “New Webhook”).", "Откройте «Настройки сервера» → «Интеграции» → «Создать вебхук» (в некоторых версиях «Новый вебхук»).", "打开服务器设置 → 集成 → 创建 Webhook（在某些版本中，“新 Webhook”）。", "افتح إعدادات الخادم ← عمليات التكامل ← إنشاء خطاف ويب (في بعض الإصدارات، \"خطاف ويب جديد\").";
    discord_help_step_2: "Click “Copy Webhook URL”.", "Clique em “Copy Webhook URL”.", "Haz clic en “Copy Webhook URL”.", "Нажмите «Копировать URL вебхука».", "单击“复制 Webhook URL”。", "انقر فوق \"نسخ URL Webhook\".";
    discord_help_step_3: "Paste the URL in the field above and click Send test.", "Cole a URL no campo acima e clique em Enviar teste.", "Pega la URL en el campo de arriba y haz clic en Enviar prueba.", "Вставьте URL-адрес в поле выше и нажмите «Отправить тест».", "将 URL 粘贴到上面的字段中，然后单击发送测试。", "الصق عنوان URL في الحقل أعلاه وانقر فوق \"إرسال اختبار\".";
    enabled_label: "Enabled", "Ativado", "Activado", "Включено", "启用", "ممكّن";
    send_test: "Send test", "Enviar teste", "Enviar prueba", "Отправить тест", "发送测试", "إرسال الاختبار";
    sending: "Sending...", "Enviando...", "Enviando...", "Отправка...", "正在发送...", "إرسال...";
    test_message: "✅ Memori test message — remote notifications are working!", "✅ Mensagem de teste do Memori — as notificações remotas estão funcionando!", "✅ Mensaje de prueba de Memori — ¡las notificaciones remotas funcionan!", "✅ Тестовое сообщение Memori — удалённые уведомления работают!", "✅ Memori 测试消息 — 远程通知工作正常！", "✅ رسالة Memori التجريبية — الإشعارات عن بُعد تعمل!";
    status_ok: "Sent successfully.", "Enviado com sucesso.", "Enviado correctamente.", "Отправлено успешно.", "发送成功。", "تم الإرسال بنجاح.";
    test_missing_fields: "Fill in the fields to send a test.", "Preencha os campos para enviar um teste.", "Completa los campos para enviar una prueba.", "Заполните поля, чтобы отправить тест.", "填写字段以发送测试。", "املأ الحقول لإرسال الاختبار.";
    credentials_note: "Credentials are stored locally in reminders.json and are not included in backups.", "As credenciais ficam salvas localmente em reminders.json e não entram nos backups.", "Las credenciales se guardan localmente en reminders.json y no se incluyen en las copias de seguridad.", "Учетные данные хранятся локально в файле напоминания.json и не включаются в резервные копии.", "凭证本地存储在reminments.json 中，并且不包含在备份中。", "يتم تخزين بيانات الاعتماد محليًا في Reminders.json ولا يتم تضمينها في النسخ الاحتياطية.";
    unsupported_title: "Why WhatsApp and Signal are not supported", "Por que WhatsApp e Signal não têm suporte", "Por qué WhatsApp y Signal no son compatibles", "Почему WhatsApp и Signal не поддерживаются", "为什么不支持 WhatsApp 和 Signal", "لماذا لا يتم دعم WhatsApp وSignal";
    unsupported_intro: "Memori only includes channels with an official, free and safe way to send automated messages.", "O Memori só inclui canais com um meio oficial, gratuito e seguro de enviar mensagens automáticas.", "Memori solo incluye canales con una forma oficial, gratuita y segura de enviar mensajes automáticos.", "Memori включает только каналы с официальным, бесплатным и безопасным способом отправки автоматических сообщений.", "Memori 仅包含具有官方、免费且安全的自动消息发送方式的频道。", "تتضمن Memori فقط القنوات ذات الطريقة الرسمية والمجانية والآمنة لإرسال الرسائل الآلية.";
    whatsapp_unsupported_title: "WhatsApp — not supported", "WhatsApp — sem suporte", "WhatsApp — no compatible", "WhatsApp — не поддерживается", "WhatsApp — 不支持", "WhatsApp — غير مدعوم";
    whatsapp_unsupported_body: "WhatsApp does not offer a free, open API for personal accounts. Official automated messages require the WhatsApp Business Platform (Meta), with a verified business account and paid message templates. Unofficial libraries that connect a personal number violate WhatsApp's terms and can get the number banned. For these reasons, Memori does not include WhatsApp.", "O WhatsApp não oferece uma API gratuita e aberta para contas pessoais. Mensagens automáticas oficiais exigem a Plataforma WhatsApp Business (Meta), com conta comercial verificada e modelos de mensagem pagos. Bibliotecas não oficiais que conectam um número pessoal violam os termos do WhatsApp e podem levar ao banimento do número. Por isso, o Memori não inclui o WhatsApp.", "WhatsApp no ofrece una API gratuita y abierta para cuentas personales. Los mensajes automáticos oficiales requieren la Plataforma WhatsApp Business (Meta), con una cuenta comercial verificada y plantillas de mensaje pagadas. Las bibliotecas no oficiales que conectan un número personal violan los términos de WhatsApp y pueden provocar el bloqueo del número. Por eso, Memori no incluye WhatsApp.", "WhatsApp не предоставляет бесплатный открытый API для личных аккаунтов. Для официальных автоматических сообщений требуется платформа WhatsApp Business (Meta), подтверждённый бизнес-аккаунт и платные шаблоны сообщений. Неофициальные библиотеки, подключающие личный номер, нарушают условия WhatsApp и могут привести к блокировке номера. По этим причинам Memori не поддерживает WhatsApp.", "WhatsApp 不为个人账号提供免费、开放的 API。官方自动消息需要使用 WhatsApp Business Platform (Meta)、经过验证的企业账号以及付费消息模板。连接个人号码的非官方库违反 WhatsApp 条款，可能导致号码被封禁。因此，Memori 不支持 WhatsApp。", "لا يوفر WhatsApp واجهة برمجة تطبيقات مجانية ومفتوحة للحسابات الشخصية. تتطلب الرسائل الآلية الرسمية استخدام منصة WhatsApp Business (Meta)، مع حساب أعمال تم التحقق منه وقوالب رسائل مدفوعة. المكتبات غير الرسمية التي تربط رقماً شخصياً تنتهك شروط WhatsApp ويمكن أن تؤدي إلى حظر الرقم. لهذه الأسباب، لا تتضمن Memori تطبيق WhatsApp.";
    signal_unsupported_title: "Signal — not supported", "Signal — sem suporte", "Signal — no compatible", "Signal — не поддерживается", "Signal — 不支持", "Signal — غير مدعوم";
    signal_unsupported_body: "Signal has no official bot API for sending automated messages. The only way to automate a Signal account is to self-host a bridge such as signal-cli linked to a phone number, which needs a computer or server running all the time and constant maintenance. For this reason, Memori does not include Signal.", "O Signal não tem uma API oficial de bots para enviar mensagens automáticas. A única forma de automatizar uma conta do Signal é hospedar por conta própria uma ponte como o signal-cli vinculada a um número de telefone, o que exige um computador ou servidor ligado o tempo todo e manutenção constante. Por isso, o Memori não inclui o Signal.", "Signal no tiene una API oficial de bots para enviar mensajes automáticos. La única forma de automatizar una cuenta de Signal es alojar por cuenta propia un puente como signal-cli vinculado a un número de teléfono, lo que exige un equipo o servidor encendido todo el tiempo y mantenimiento constante. Por eso, Memori no incluye Signal.", "У Signal нет официального API для ботов, отправляющих автоматические сообщения. Единственный способ автоматизировать аккаунт Signal — самостоятельно разместить мост вроде signal-cli, привязанный к номеру телефона, для чего нужен постоянно работающий компьютер или сервер и постоянное обслуживание. По этой причине Memori не поддерживает Signal.", "Signal 没有用于发送自动消息的官方机器人 API。自动化 Signal 账号的唯一方法是自行托管连接到电话号码的桥接程序（如 signal-cli），这需要一台始终运行的电脑或服务器，并需要持续维护。因此，Memori 不支持 Signal。", "لا يحتوي Signal على واجهة برمجة تطبيقات رسمية للبوتات لإرسال الرسائل الآلية. الطريقة الوحيدة لأتمتة حساب Signal هي الاستضافة الذاتية لجسر مثل signal-cli مرتبط برقم هاتف، وهو يحتاج إلى جهاز كمبيوتر أو خادم يعمل طوال الوقت وصيانة مستمرة. لهذا السبب، لا تتضمن Memori تطبيق Signal.";
    unsupported_use_instead: "To receive alerts on your phone, use Telegram or Discord above.", "Para receber avisos no celular, use o Telegram ou o Discord acima.", "Para recibir avisos en tu teléfono, usa Telegram o Discord arriba.", "Чтобы получать оповещения на свой телефон, используйте Telegram или Discord выше.", "要在手机上接收提醒，请使用上面的 Telegram 或 Discord。", "لتلقي التنبيهات على هاتفك، استخدم Telegram أو Discord أعلاه.";
    section_data: "YOUR DATA", "SEUS DADOS", "TUS DATOS", "ВАШИ ДАННЫЕ", "您的数据", "بياناتك";
    data_location: "Your reminders and calendar events are saved on this computer at:", "Seus lembretes e eventos do calendário ficam salvos neste computador em:", "Tus recordatorios y eventos del calendario se guardan en este equipo en:", "Ваши напоминания и события календаря сохраняются на этом компьютере по адресу:", "您的提醒和日历事件保存在此计算机上，位置为：", "يتم حفظ التذكيرات وأحداث التقويم على هذا الكمبيوتر على:";
    backup_hint: "The backup includes reminders and calendar events (credentials are never included). Use it to move your data to another computer or recover after formatting your PC.", "O backup inclui lembretes e eventos do calendário (as credenciais nunca entram). Use para levar seus dados para outro computador ou recuperar depois de formatar o PC.", "La copia de seguridad incluye recordatorios y eventos del calendario (las credenciales nunca se incluyen). Úsala para llevar tus datos a otro equipo o recuperarlos después de formatear el PC.", "Резервная копия включает напоминания и события календаря (учетные данные никогда не включаются). Используйте его для перемещения данных на другой компьютер или восстановления после форматирования компьютера.", "备份包括提醒和日历事件（从不包括凭据）。使用它将您的数据移动到另一台计算机或在格式化您的电脑后恢复。", "تتضمن النسخة الاحتياطية تذكيرات وأحداث تقويم (لا يتم تضمين بيانات الاعتماد مطلقًا). استخدمه لنقل بياناتك إلى كمبيوتر آخر أو استعادتها بعد تهيئة جهاز الكمبيوتر الخاص بك.";
    section_about: "ABOUT", "SOBRE", "ACERCA DE", "О", "关于", "عن";
    about_tagline: "Never miss what matters. Recurring reminders, calendar events and free games — open source and free.", "Nunca perca o que importa. Lembretes recorrentes, eventos do calendário e jogos grátis — código aberto e gratuito.", "Nunca dejes pasar lo que importa. Recordatorios recurrentes, eventos del calendario y juegos gratis — código abierto y gratuito.", "Никогда не пропустите то, что важно. Повторяющиеся напоминания, события календаря и бесплатные игры — с открытым исходным кодом и бесплатно.", "永远不要错过重要的事情。重复提醒、日历活动和免费游戏——开源且免费。", "لا تفوت أبدا ما يهم. تذكيرات متكررة وأحداث تقويمية وألعاب مجانية - مفتوحة المصدر ومجانية.";
    open_repo_hint: "Open the project page in the browser", "Abrir a página do projeto no navegador", "Abrir la página del proyecto en el navegador", "Откройте страницу проекта в браузере", "在浏览器中打开项目页面", "افتح صفحة المشروع في المتصفح";
    github_button: "GitHub", "GitHub", "GitHub", "GitHub", "GitHub", "GitHub";
    close: "Close", "Fechar", "Cerrar", "Закрыть", "关闭", "إغلاق";
    autosave_note: "Changes are saved automatically.", "As alterações são salvas automaticamente.", "Los cambios se guardan automáticamente.", "Изменения сохраняются автоматически.", "更改会自动保存。", "يتم حفظ التغييرات تلقائيا.";

    // ----- Textos auxiliares / datas -----
    in_total: "in total", "no total", "en total", "всего", "总共", "في المجموع";
    all_caught_up_suffix: "all caught up for now", "tudo em dia por enquanto", "todo al día por ahora", "пока всё под контролем", "目前已全部处理完毕", "كل شيء محدث حتى الآن";
    waiting_check_suffix: "waiting to be checked", "aguardando conferência", "esperando revisión", "жду проверки", "等待检查", "في انتظار التحقق";
    active_suffix: "sorted by soonest due date", "ordenados por proximidade do vencimento", "ordenados por proximidad del vencimiento", "сортировка по ближайшему сроку", "按最早到期日排序", "مرتبة حسب أقرب تاريخ استحقاق";
    paused_suffix: "no alerts until resumed", "sem avisos até ser retomado", "sin avisos hasta reanudarlo", "без оповещений до возобновления", "恢复前不会提醒", "لا تنبيهات حتى الاستئناف";
    in_lower: "in", "em", "en", "через", "在", "بعد";
    in_cap: "In", "Em", "En", "Через", "还有", "بعد";
    and_word: "and", "e", "y", "и", "和", "و";
    less_than_minute: "less than 1 minute", "menos de 1 minuto", "menos de 1 minuto", "менее 1 минуты", "不到1分钟", "أقل من 1 دقيقة";

    // ----- Notificações / bandeja / toasts -----
    tray_open: "Open Memori", "Abrir Memori", "Abrir Memori", "Открыть Memori", "打开 Memori", "فتح Memori";
    tray_new: "New reminder", "Novo lembrete", "Nuevo recordatorio", "Новое напоминание", "新建提醒", "تذكير جديد";
    tray_new_event: "New calendar event", "Novo evento do calendário", "Nuevo evento del calendario", "Новое событие календаря", "新日历事件", "حدث تقويم جديد";
    tray_quit: "Quit", "Sair", "Salir", "Выход", "退出", "خروج";
    toast_done: "Done", "Conferido", "Hecho", "Готово", "完成", "تم";
    toast_open: "Open", "Abrir", "Abrir", "Открыть", "打开", "فتح";
    notify_category_reminder: "REMINDER", "LEMBRETE", "RECORDATORIO", "НАПОМИНАНИЕ", "提醒", "تذكير";
    notify_category_calendar: "CALENDAR EVENT", "EVENTO DE CALENDÁRIO", "EVENTO DE CALENDARIO", "СОБЫТИЕ КАЛЕНДАРЯ", "日历日程", "حدث التقويم";
    notify_category_free_game: "FREE GAME", "JOGO GRÁTIS", "JUEGO GRATIS", "БЕСПЛАТНАЯ ИГРА", "免费游戏", "لعبة مجانية";
    notify_category_info: "INFORMATION", "INFORMAÇÃO", "INFORMACIÓN", "ИНФОРМАЦИЯ", "信息", "معلومة";
    popup_reminder_open: "Open reminder", "Abrir lembrete", "Abrir recordatorio", "Открыть напоминание", "打开提醒", "فتح التذكير";
    popup_notifications_title: "Notifications", "Notificações", "Notificaciones", "Уведомления", "通知", "الإشعارات";
    popup_close_all: "Close all notifications", "Fechar todas as notificações", "Cerrar todas las notificaciones", "Закрыть все уведомления", "关闭所有通知", "إغلاق كافة الإخطارات";
    popup_remove: "Remove", "Remover", "Quitar", "Удалить", "移除", "إزالة";
    nothing_to_export: "You do not have any reminders or calendar events to export yet.", "Você ainda não tem lembretes ou eventos de calendário para exportar.", "Aún no tienes recordatorios ni eventos de calendario para exportar.", "У вас пока нет напоминаний или событий календаря для экспорта.", "您还没有任何要导出的提醒或日历事件。", "ليس لديك أي تذكيرات أو أحداث تقويم لتصديرها حتى الآن.";
    nothing_to_export_reminders: "You do not have any reminders to export yet.", "Você ainda não tem lembretes para exportar.", "Aún no tienes recordatorios para exportar.", "У вас пока нет напоминаний об экспорте.", "您还没有任何要导出的提醒。", "ليس لديك أي تذكيرات للتصدير حتى الآن.";
    import_empty_file: "The file contains no reminders or calendar events.", "O arquivo não contém lembretes nem eventos de calendário.", "El archivo no contiene recordatorios ni eventos de calendario.", "Файл не содержит напоминаний или событий календаря.", "该文件不包含提醒或日历事件。", "لا يحتوي الملف على أي تذكيرات أو أحداث تقويم.";
    import_empty_scope: "The selected option found no items to import in this file.", "A opção selecionada não encontrou itens para importar neste arquivo.", "La opción seleccionada no encontró elementos para importar en este archivo.", "Выбранный вариант не обнаружил в этом файле элементов для импорта.", "所选选项在此文件中找不到要导入的项目。", "لم يعثر الخيار المحدد على أي عناصر لاستيرادها في هذا الملف.";
    backup_scope_everything: "Everything", "Tudo", "Todo", "Все", "一切", "كل شئ";
    backup_scope_calendar: "Calendar only", "Somente o calendário", "Solo el calendario", "Только календарь", "仅日历", "التقويم فقط";
    backup_scope_reminders: "Reminders only", "Somente os lembretes", "Solo los recordatorios", "Только напоминания", "仅提醒", "التذكيرات فقط";
    autostart_on: "Memori will start with your computer, minimized in the tray.", "O Memori vai iniciar junto com o computador, minimizado na bandeja.", "Memori se iniciará con tu equipo, minimizado en la bandeja.", "Memori запустится на вашем компьютере, свернутом в трее.", "Memori 将从您的计算机启动，并在托盘中最小化。", "سوف يبدأ تشغيل Memori مع جهاز الكمبيوتر الخاص بك، ويتم تصغيره في الدرج.";
    autostart_off: "Automatic startup disabled.", "Inicialização automática desativada.", "Inicio automático desactivado.", "Автоматический запуск отключен.", "自动启动已禁用。", "تم تعطيل بدء التشغيل التلقائي.";
    close_to_tray_on: "When you close the window, the app will keep running in the tray.", "Ao fechar a janela, o app continuará rodando na bandeja.", "Al cerrar la ventana, la app seguirá ejecutándose en la bandeja.", "Когда вы закроете окно, приложение продолжит работать в трее.", "当您关闭窗口时，该应用程序将继续在托盘中运行。", "عند إغلاق النافذة، سيستمر التطبيق في العمل في الدرج.";
    close_to_tray_off: "When you close the window, Memori will exit.", "Ao fechar a janela, o Memori será encerrado.", "Al cerrar la ventana, Memori se cerrará.", "Когда вы закроете окно, Memori завершит работу.", "关闭窗口后，Memori 将退出。", "عند إغلاق النافذة، سيتم إنهاء Memori.";
    tray_hint_title: "Memori keeps running", "O Memori continua rodando", "Memori sigue ejecutándose", "Memori продолжает работать", "Memori 继续运行", "يستمر تشغيل Memori";
    tray_hint_body: "Reminders stay active in the background. To open it again, click the tray icon. To exit, use “Quit” in the tray menu.", "Os lembretes seguem ativos em segundo plano. Para abrir de novo, clique no ícone da bandeja. Para encerrar, use “Sair” no menu da bandeja.", "Los recordatorios siguen activos en segundo plano. Para abrirla de nuevo, haz clic en el icono de la bandeja. Para salir, usa “Salir” en el menú de la bandeja.", "Напоминания остаются активными в фоновом режиме. Чтобы открыть его снова, щелкните значок на панели задач. Для выхода используйте «Выход» в меню трея.", "提醒在后台保持活动状态。要再次打开它，请单击托盘图标。要退出，请使用托盘菜单中的“退出”。", "تظل التذكيرات نشطة في الخلفية. لفتحه مرة أخرى، انقر فوق أيقونة الدرج. للخروج، استخدم \"إنهاء\" في قائمة الدرج.";
    autostart_disable_title: "Turn off automatic startup?", "Desativar a inicialização automática?", "¿Desactivar el inicio automático?", "Отключить автоматический запуск?", "关闭自动启动？", "هل تريد إيقاف تشغيل التشغيل التلقائي؟";
    autostart_disable_body: "If you turn this off, you will need to open Memori manually every time you turn on the computer to receive reminders and calendar alerts.", "Se desativar, será preciso abrir o Memori manualmente todo início do computador para receber lembretes e avisos do calendário.", "Si lo desactivas, tendrás que abrir Memori manualmente cada vez que enciendas el equipo para recibir recordatorios y avisos del calendario.", "Если вы отключите эту функцию, вам придется открывать Memori вручную каждый раз при включении компьютера, чтобы получать напоминания и оповещения календаря.", "如果您关闭此功能，则每次打开计算机时都需要手动打开 Memori 以接收提醒和日历警报。", "إذا قمت بإيقاف تشغيل هذا، فستحتاج إلى فتح Memori يدويًا في كل مرة تقوم فيها بتشغيل الكمبيوتر لتلقي التذكيرات وتنبيهات التقويم.";
    close_to_tray_disable_title: "Turn off background mode?", "Desativar o modo em segundo plano?", "¿Desactivar el modo en segundo plano?", "Выключить фоновый режим?", "关闭后台模式？", "هل تريد إيقاف وضع الخلفية؟";
    close_to_tray_disable_body: "Without running in the background, you will not receive notifications after closing the window — you will need to keep Memori open in the foreground to be alerted.", "Sem continuar em segundo plano, você não receberá notificações depois de fechar a janela — será preciso manter o Memori aberto em primeiro plano para ser avisado.", "Sin seguir en segundo plano, no recibirás notificaciones después de cerrar la ventana: tendrás que mantener Memori abierto en primer plano para recibir avisos.", "Без работы в фоновом режиме вы не будете получать уведомления после закрытия окна — вам нужно будет держать Memori открытым на переднем плане, чтобы получать оповещения.", "如果不在后台运行，关闭窗口后您将不会收到通知 - 您需要在前台保持 Memori 打开才能收到警报。", "بدون التشغيل في الخلفية، لن تتلقى إشعارات بعد إغلاق النافذة - ستحتاج إلى إبقاء Memori مفتوحًا في المقدمة ليتم تنبيهك.";
    startup_disable_confirm: "Turn off", "Desativar", "Desactivar", "Выключить", "关闭", "إيقاف";

    // ----- Armazenamento / backups -----
    untitled_reminder: "Untitled", "Sem título", "Sin título", "Без названия", "无题", "بدون عنوان";
    local_backup: "a local backup", "backup local", "una copia local", "локальная резервная копия", "本地备份", "نسخة احتياطية محلية";
    import_invalid_json: "The file is not valid JSON.", "O arquivo não é um JSON válido.", "El archivo no es un JSON válido.", "Файл недействителен в формате JSON.", "该文件不是有效的 JSON。", "الملف غير صالح JSON.";
    import_too_many: "The file contains too many reminders.", "O arquivo contém lembretes demais.", "El archivo contiene demasiados recordatorios.", "В файле слишком много напоминаний.", "该文件包含太多提醒。", "يحتوي الملف على عدد كبير جدًا من التذكيرات.";
    import_not_backup: "This file does not look like a Memori backup.", "Este arquivo não parece ser um backup do Memori.", "Este archivo no parece ser una copia de seguridad de Memori.", "Этот файл не похож на резервную копию Memori.", "该文件看起来不像 Memori 备份。", "لا يبدو هذا الملف كنسخة احتياطية من Memori.";
    export_dialog_title: "Export backup", "Exportar backup", "Exportar copia de seguridad", "Экспортировать резервную копию", "导出备份", "تصدير النسخة الاحتياطية";
    import_dialog_title: "Import backup", "Importar backup", "Importar copia de seguridad", "Импортировать резервную копию", "导入备份", "استيراد نسخة احتياطية";
    backup_filter_name: "Memori backup", "Backup do Memori", "Copia de seguridad de Memori", "Резервная копия Memori", "Memori 备份", "نسخة Memori الاحتياطية";
    json_file_type: "JSON file", "Arquivo JSON", "Archivo JSON", "JSON-файл", "JSON 文件", "ملف JSON";

    // ----- Calendário / eventos -----
    calendar_title: "Calendar", "Calendário", "Calendario", "Календарь", "日历", "تقويم";
    calendar_today: "Today", "Hoje", "Hoy", "Сегодня", "今天", "اليوم";
    prev_month_hint: "Previous month", "Mês anterior", "Mes anterior", "Предыдущий месяц", "上个月", "الشهر السابق";
    next_month_hint: "Next month", "Próximo mês", "Mes siguiente", "Следующий месяц", "下个月", "الشهر المقبل";
    month_picker_hint: "Choose month and year", "Escolher mês e ano", "Elegir mes y año", "Выберите месяц и год", "选择月份和年份", "اختر الشهر والسنة";
    prev_year_hint: "Previous year", "Ano anterior", "Año anterior", "Предыдущий год", "上一年", "العام السابق";
    next_year_hint: "Next year", "Próximo ano", "Año siguiente", "Следующий год", "明年", "العام القادم";
    calendar_empty_title: "No events this month", "Nenhum evento neste mês", "Ningún evento este mes", "Нет событий в этом месяце", "本月没有日程", "لا توجد أحداث هذا الشهر";
    calendar_empty_body: "Create an event or activate a ready-made calendar in Calendars to see dates with events here.", "Crie um evento ou ative um calendário pronto em Calendários para ver as datas com eventos aqui.", "Crea un evento o activa un calendario listo en Calendarios para ver aquí las fechas con eventos.", "Создайте событие или активируйте готовый календарь в Календарях, чтобы видеть здесь даты с событиями.", "创建事件或在日历中激活现成的日历，以在此处查看事件的日期。", "أنشئ حدثًا أو قم بتنشيط تقويم جاهز في التقويمات لمعرفة التواريخ مع الأحداث هنا.";
    selected_day_empty: "No events on this day.", "Nenhum evento neste dia.", "Ningún evento este día.", "В этот день событий нет.", "这一天没有日程。", "لا توجد أحداث في هذا اليوم.";
    new_event_on_day: "New event on this day", "Novo evento neste dia", "Nuevo evento este día", "Новое событие в этот день", "在这一天新建日程", "حدث جديد في هذا اليوم";
    event_editor_new_title: "New calendar event", "Novo evento do calendário", "Nuevo evento del calendario", "Новое событие календаря", "新建日历事件", "حدث تقويم جديد";
    event_editor_new_subtitle: "It will open a popup every year on this date and time.", "Um popup será exibido todo ano nesta data e horário.", "Se mostrará un popup cada año en esta fecha y hora.", "Каждый год в эту дату и время будет открываться всплывающее окно.", "它会在每年的这个日期和时间打开一个弹出窗口。", "سيتم فتح نافذة منبثقة كل عام في هذا التاريخ والوقت.";
    event_editor_edit_title: "Edit calendar event", "Editar evento do calendário", "Editar evento del calendario", "Изменить событие календаря", "编辑日历事件", "تعديل حدث التقويم";
    event_editor_edit_subtitle: "Changes apply to this year and the next ones.", "As alterações valem para este ano e os próximos.", "Los cambios se aplican a este año y los siguientes.", "Изменения коснутся этого и следующего года.", "更改适用于今年和明年。", "تنطبق التغييرات على هذا العام والعام المقبل.";
    label_event_description: "Description (optional)", "Descrição (opcional)", "Descripción (opcional)", "Описание (необязательно)", "说明（可选）", "الوصف (اختياري)";
    label_event_calendar: "Calendar / tag (optional)", "Calend?rio / tag (opcional)", "Calendario / etiqueta (opcional)", "????????? / ??? (?????????????)", "?? / ??????", "??????? / ??????? (???????)";
    label_event_calendar_none: "No calendar", "Sem calend?rio", "Sin calendario", "??? ?????????", "???", "???? ?????";
    event_calendar_hint: "calendar name", "nome do calendário", "nombre del calendario", "название календаря", "日历名称", "اسم التقويم";
    event_title_hint: "E.g.: Mom's birthday", "Ex.: Aniversário da mãe", "Ej.: Cumpleaños de mamá", "Например: день рождения мамы.", "例如：妈妈的生日", "على سبيل المثال: عيد ميلاد أمي";
    event_description_hint: "E.g.: Today is Christmas. Merry Christmas!", "Ex.: Hoje é Natal. Feliz Natal!", "Ej.: Hoy es Navidad. ¡Feliz Navidad!", "Например: Сегодня Рождество. С Рождеством!", "例如：今天是圣诞节。圣诞快乐！", "على سبيل المثال: اليوم هو عيد الميلاد. عيد ميلاد مجيد!";
    label_event_date: "Date (repeats every year)", "Data (repete todo ano)", "Fecha (se repite cada año)", "Дата (повторяется каждый год)", "日期（每年重复）", "التاريخ (يتكرر كل عام)";
    label_month: "Month", "Mês", "Mes", "Месяц", "月", "شهر";
    label_day: "Day", "Dia", "Día", "День", "天", "يوم";
    label_time: "Time", "Horário", "Hora", "Время", "时间", "وقت";
    event_repeats_note: "A popup opens every year on this date and time.", "Um popup abre todo ano nesta data e horário.", "Se abre un popup cada año en esta fecha y hora.", "Всплывающее окно открывается каждый год в эту дату и время.", "每年的这个日期和时间都会打开一个弹出窗口。", "يتم فتح نافذة منبثقة كل عام في هذا التاريخ والوقت.";
    label_event_sound: "Sound (optional)", "Som (opcional)", "Sonido (opcional)", "Звук (опционально)", "声音（可选）", "الصوت (اختياري)";
    event_sound_default: "Default", "Padrão", "Predeterminado", "По умолчанию", "默认", "افتراضي";
    event_sound_hint: "Leave on Default to use the calendar notification sound from Settings, or choose a specific sound for this event.", "Deixe em Padrão para usar o som de notificação de calendário das Configurações, ou escolha um som específico para este evento.", "Déjalo en Predeterminado para usar el sonido de notificación del calendario de Configuración, o elige un sonido específico para este evento.", "Оставьте значение «По умолчанию», чтобы использовать звук уведомлений календаря в настройках, или выберите конкретный звук для этого события.", "保留为“默认”以使用“设置”中的日历通知声音，或为此事件选择特定声音。", "اتركه على الوضع الافتراضي لاستخدام صوت إشعارات التقويم من الإعدادات، أو اختر صوتًا محددًا لهذا الحدث.";
    label_event_image: "Image (optional)", "Imagem (opcional)", "Imagen (opcional)", "Изображение (необязательно)", "图片（可选）", "الصورة (اختياري)";
    event_image_choose: "Choose image...", "Escolher imagem...", "Elegir imagen...", "Выберите изображение...", "选择图像...", "اختر الصورة...";
    event_image_remove: "Remove image", "Remover imagem", "Quitar imagen", "Удалить изображение", "删除图像", "إزالة الصورة";
    event_image_hint: "PNG or JPEG. Large images are resized automatically.", "PNG ou JPEG. Imagens grandes são redimensionadas automaticamente.", "PNG o JPEG. Las imágenes grandes se redimensionan automáticamente.", "PNG или JPEG. Размер больших изображений изменяется автоматически.", "PNG 或 JPEG。大图像会自动调整大小。", "PNG أو JPEG. يتم تغيير حجم الصور الكبيرة تلقائيًا.";
    event_date_mode_fixed_default: "Fixed date (default)", "Data fixa (padrão)", "Fecha fija (predeterminada)", "Фиксированная дата (по умолчанию)", "固定日期（默认）", "تاريخ ثابت (افتراضي)";
    event_date_mode_easter: "Based on Easter", "Baseada na Páscoa", "Basada en Pascua", "На основе Пасхи", "以复活节为基础", "على أساس عيد الفصح";
    event_date_mode_orthodox_easter: "Based on Orthodox Easter", "Baseada na Páscoa ortodoxa", "Basada en la Pascua ortodoxa", "На основе православной Пасхи", "以东正教复活节为基础", "على أساس عيد الفصح الأرثوذكسي";
    event_date_mode_julian: "Julian calendar (fixed)", "Calendário juliano (fixa)", "Calendario juliano (fija)", "Юлианский календарь (фиксированный)", "儒略历（固定）", "التقويم اليولياني (ثابت)";
    event_date_mode_weekday: "Weekday of month", "Dia da semana do mês", "Día de la semana del mes", "День недели месяца", "每月第几个星期几", "يوم الأسبوع من الشهر";
    event_date_mode_hijri: "Islamic (Hijri) calendar", "Calendário islâmico (Hijri)", "Calendario islámico (Hijri)", "Исламский календарь (хиджра)", "伊斯兰（回历）日历", "التقويم الإسلامي (الهجري)";
    event_date_mode_chinese: "Chinese lunar calendar", "Calendário lunar chinês", "Calendario lunar chino", "Китайский лунный календарь", "中国农历", "التقويم القمري الصيني";
    event_date_mode_qingming: "Qingming (solar term)", "Qingming (termo solar)", "Qingming (término solar)", "Цинмин (солнечный термин)", "清明（节气）", "تشينغمينغ (المصطلح الشمسي)";
    event_movable_badge: "Movable date", "Data móvel", "Fecha móvil", "Переходящая дата", "移动日期", "تاريخ متغير";
    event_movable_desc: "Movable dates change every year according to Easter or Orthodox Easter, the weekday of the month, the Islamic calendar or the Chinese lunar calendar.", "Datas móveis mudam a cada ano conforme a Páscoa ou a Páscoa ortodoxa, o dia da semana do mês, o calendário islâmico ou o calendário lunar chinês.", "Las fechas móviles cambian cada año según la Pascua o la Pascua ortodoxa, el día de la semana del mes, el calendario islámico o el calendario lunar chino.", "Перемещаемые даты меняются каждый год в зависимости от Пасхи или православной Пасхи, дня недели, исламского календаря или китайского лунного календаря.", "可移动的日期每年都会根据复活节或东正教复活节、每月的工作日、伊斯兰历或中国农历而变化。", "تتغير التواريخ المنقولة كل عام وفقًا لعيد الفصح أو عيد الفصح الأرثوذكسي أو أيام الأسبوع من الشهر أو التقويم الإسلامي أو التقويم القمري الصيني.";
    event_orthodox_easter_days_label: "Days from Orthodox Easter", "Dias em relação à Páscoa ortodoxa", "Días respecto a la Pascua ortodoxa", "Дни от православной Пасхи", "距东正教复活节的天数", "الأيام من عيد الفصح الأرثوذكسي";
    event_orthodox_easter_note: "Movable date calculated from Orthodox Easter (Pascha), which follows the Julian computus and may differ from Western Easter by one or more weeks.", "Data móvel calculada a partir da Páscoa ortodoxa, que segue o computus juliano e pode diferir da Páscoa ocidental em uma ou mais semanas.", "Fecha móvil calculada a partir de la Pascua ortodoxa, que sigue el cómputo juliano y puede diferir de la Pascua occidental en una o más semanas.", "Перемещаемая дата рассчитывается от православной Пасхи (Pascha), которая соответствует юлианскому исчислению и может отличаться от западной Пасхи на одну или несколько недель.", "根据东正教复活节 (Pascha) 计算的可移动日期，遵循儒略计算法，可能与西方复活节相差一周或多周。", "التاريخ المتحرك يُحسب من عيد الفصح الأرثوذكسي (الفصح)، والذي يتبع الحساب اليولياني وقد يختلف عن عيد الفصح الغربي بأسبوع واحد أو أكثر.";
    event_julian_note: "Fixed date in the Julian calendar, converted to the Gregorian calendar (currently 13 days later). Churches on the Revised Julian calendar celebrate it on the same date as the Gregorian calendar.", "Data fixa no calendário juliano, convertida para o calendário gregoriano (atualmente 13 dias depois). Igrejas no calendário juliano revisado celebram na mesma data do calendário gregoriano.", "Fecha fija en el calendario juliano, convertida al calendario gregoriano (actualmente 13 días después). Las iglesias del calendario juliano revisado la celebran en la misma fecha del calendario gregoriano.", "Фиксированная дата в юлианском календаре, преобразованная в григорианский календарь (сейчас на 13 дней позже). Церкви по пересмотренному юлианскому календарю отмечают его в тот же день, что и по григорианскому календарю.", "儒略历中的固定日期，转换为公历（当前为 13 天后）。采用修订儒略历的教堂在与公历相同的日期庆祝这一节日。", "تاريخ ثابت في التقويم اليولياني، تم تحويله إلى التقويم الغريغوري (حاليًا بعد 13 يومًا). تحتفل الكنائس وفقًا للتقويم اليولياني المنقح به في نفس تاريخ التقويم الغريغوري.";
    event_hijri_note: "Based on the Umm al-Qura lunar calendar. The Hijri year is about 11 days shorter, so the Gregorian date changes every year.", "Baseado no calendário lunar Umm al-Qura. O ano Hijri é cerca de 11 dias mais curto, por isso a data gregoriana muda a cada ano.", "Basado en el calendario lunar Umm al-Qura. El año Hijri es unos 11 días más corto, por eso la fecha gregoriana cambia cada año.", "На основе лунного календаря Умм аль-Кура. Год Хиджры примерно на 11 дней короче, поэтому дата по григорианскому календарю меняется каждый год.", "基于乌姆古拉农历。回历年大约短 11 天，因此公历日期每年都会变化。", "بناءً على تقويم أم القرى القمري. السنة الهجرية أقصر بنحو 11 يوما، لذلك يتغير التاريخ الميلادي كل عام.";
    event_chinese_note: "Based on the Chinese lunisolar calendar (UTC+8). Some years have a leap month. Day 30 is adjusted to the last day when the month has 29 days.", "Baseado no calendário lunissolar chinês (UTC+8). Alguns anos têm mês intercalar. O dia 30 é ajustado ao último dia quando o mês tem 29 dias.", "Basado en el calendario lunisolar chino (UTC+8). Algunos años tienen mes intercalar. El día 30 se ajusta al último día cuando el mes tiene 29 días.", "На основе китайского лунно-солнечного календаря (UTC+8). В некоторые годы есть високосный месяц. День 30 соответствует последнему дню, когда в месяце 29 дней.", "基于中国阴阳历 (UTC+8)。有些年份有闰月。当该月有 29 天时，第 30 天调整为最后一天。", "استنادًا إلى التقويم القمري الشمسي الصيني (UTC+8). بعض السنوات لديها شهر كبيس. يتم تعديل اليوم 30 إلى اليوم الأخير عندما يكون الشهر 29 يومًا.";
    event_qingming_note: "Qingming is a solar term and falls on April 4 or 5, depending on the year.", "Qingming é um termo solar e ocorre em 4 ou 5 de abril, conforme o ano.", "Qingming es un término solar y cae el 4 o 5 de abril, según el año.", "Цинмин — солнечный термин, выпадающий на 4 или 5 апреля, в зависимости от года.", "清明是一个节气，根据年份的不同，是在4月4日或5日。", "تشينغمينغ هو مصطلح شمسي ويصادف يوم 4 أو 5 أبريل، حسب السنة.";
    event_easter_days_label: "Days from Easter Sunday", "Dias em relação ao Domingo de Páscoa", "Días respecto al Domingo de Pascua", "Дни после Пасхального воскресенья", "距复活节周日的天数", "الأيام من أحد عيد الفصح";
    event_easter_before: "Before", "Antes", "Antes", "До", "前", "قبل";
    event_easter_after: "After", "Depois", "Después", "После", "后", "بعد";
    event_easter_preset_easter: "Easter (0)", "Páscoa (0)", "Pascua (0)", "Пасха (0)", "复活节 (0)", "عيد الفصح (0)";
    event_easter_preset_good_friday: "Good Friday (-2)", "Sexta-feira Santa (-2)", "Viernes Santo (-2)", "Страстная пятница (-2)", "耶稣受难日 (-2)", "الجمعة العظيمة (-2)";
    event_easter_preset_carnival: "Carnival (-47)", "Carnaval (-47)", "Carnaval (-47)", "Карнавал (-47)", "嘉年华 (-47)", "الكرنفال (-47)";
    event_nth_label: "Occurrence", "Ocorrência", "Ocurrencia", "Очередность", "第几个", "التكرار";
    event_weekday_label: "Weekday", "Dia da semana", "Día de la semana", "День недели", "星期", "يوم الأسبوع";
    event_nth_first: "First", "Primeiro", "Primero", "Первый", "第一的", "أولاً";
    event_nth_second: "Second", "Segundo", "Segundo", "Второй", "第二", "ثانية";
    event_nth_third: "Third", "Terceiro", "Tercero", "Третий", "第三", "ثالث";
    event_nth_fourth: "Fourth", "Quarto", "Cuarto", "Четвертый", "第四", "الرابع";
    event_nth_fifth: "Fifth", "Quinto", "Quinto", "Пятый", "第五", "الخامس";
    event_nth_last: "Last", "Último", "Último", "Последний", "最后的", "آخر";
    save_event_new: "Save event", "Salvar evento", "Guardar evento", "Сохранить событие", "保存事件", "حفظ الحدث";
    error_event_title_required: "Give the event a title.", "Dê um título ao evento.", "Ponle un título al evento.", "Введите название события.", "请填写日程标题。", "أدخل عنواناً للحدث.";
    delete_event_title: "Delete event?", "Excluir evento?", "¿Eliminar evento?", "Удалить событие?", "删除日程？", "حذف الحدث؟";
    event_source_imported: "Imported", "Importado", "Importado", "Импортировано", "已导入", "مستورد";
    popup_open_calendar: "Open in calendar", "Abrir no calendário", "Abrir en el calendario", "Открыть в календаре", "在日历中打开", "فتح في التقويم";
    popup_calendar_badge: "Calendar event", "Evento do calendário", "Evento del calendario", "Событие календаря", "日历日程", "حدث التقويم";
    calendars_title: "Calendars", "Calendários", "Calendarios", "Календари", "日历", "التقاويم";
    calendars_subtitle: "Activate ready-made calendars and import or export events from the internet or a file.", "Ative calendários prontos e importe ou exporte eventos da internet ou de um arquivo.", "Activa calendarios listos e importa o exporta eventos de internet o de un archivo.", "Активируйте готовые календари и импортируйте или экспортируйте события из Интернета или файла.", "激活现成的日历并从互联网或文件导入或导出事件。", "تفعيل التقويمات الجاهزة واستيراد أو تصدير الأحداث من الإنترنت أو من ملف.";
    events_title: "Events", "Eventos", "Eventos", "События", "日程", "الأحداث";
    events_subtitle: "Manage your own calendar events. Each one opens a popup every year at the scheduled time.", "Gerencie seus próprios eventos do calendário. Cada um abre um popup todo ano no horário programado.", "Gestiona tus propios eventos del calendario. Cada uno abre un popup cada año a la hora programada.", "Управляйте собственными событиями календаря. Каждый из них открывает всплывающее окно каждый год в запланированное время.", "管理您自己的日历事件。每个人每年都会在预定时间打开一个弹出窗口。", "إدارة أحداث التقويم الخاصة بك. يفتح كل واحد نافذة منبثقة كل عام في الوقت المحدد.";
    events_sort_label: "Order by date", "Ordenar por data", "Ordenar por fecha", "Сортировать по дате", "按日期排序", "ترتيب حسب التاريخ";
    events_sort_upcoming: "Upcoming (default)", "Próximos (padrão)", "Próximos (predeterminado)", "Предстоящие (по умолчанию)", "即将到来（默认）", "القادمة (افتراضي)";
    events_sort_month_asc: "Ascending (Jan → Dec)", "Crescente (Jan → Dez)", "Ascendente (Ene → Dic)", "По возрастанию (январь → декабрь)", "升序（一月 → 十二月）", "تصاعدي (يناير → ديسمبر)";
    section_builtin_calendars: "READY-MADE CALENDARS", "CALENDÁRIOS PRONTOS", "CALENDARIOS LISTOS", "ГОТОВЫЕ КАЛЕНДАРИ", "现成的日历", "التقويمات الجاهزة";
    section_import_calendar: "IMPORT A CALENDAR", "IMPORTAR UM CALENDÁRIO", "IMPORTAR UN CALENDARIO", "ИМПОРТ КАЛЕНДАРЯ", "导入日历", "استيراد التقويم";
    section_my_events: "MY EVENTS", "MEUS EVENTOS", "MIS EVENTOS", "МОИ СОБЫТИЯ", "我的活动", "الأحداث الخاصة بي";
    builtin_active: "Active", "Ativo", "Activo", "Активные", "活跃", "نشط";
    builtin_activate: "Activate", "Ativar", "Activar", "Активировать", "激活", "تفعيل";
    builtin_deactivate: "Deactivate", "Desativar", "Desactivar", "Деактивировать", "停用", "إلغاء التنشيط";
    builtin_remove: "Remove", "Remover", "Quitar", "Удалить", "移除", "إزالة";
    builtin_western_name: "Western Calendar", "Calendário Ocidental", "Calendario Occidental", "Западный календарь", "西历", "التقويم الغربي";
    builtin_western_desc: "New Year, Valentine's Day, Easter, Halloween and Christmas, with illustrations.", "Ano Novo, Dia de São Valentim, Páscoa, Halloween e Natal, com ilustrações.", "Año Nuevo, Día de San Valentín, Pascua, Halloween y Navidad, con ilustraciones.", "Новый год, День святого Валентина, Пасха, Хэллоуин и Рождество с иллюстрациями.", "新年、情人节、复活节、万圣节和圣诞节，附有插图。", "رأس السنة، عيد الحب، عيد الفصح، عيد الهالوين وعيد الميلاد، مع الرسوم التوضيحية.";
    builtin_brazil_name: "Brazilian Holidays", "Feriados Brasileiros", "Feriados de Brasil", "Бразильские праздники", "巴西节日", "الأعياد البرازيلية";
    builtin_brazil_desc: "Brazilian national holidays, including movable dates such as Carnival, Good Friday and Easter, plus Christmas.", "Feriados nacionais do Brasil, incluindo datas móveis como Carnaval, Paixão de Cristo e Páscoa, além do Natal.", "Feriados nacionales de Brasil, incluidas fechas móviles como Carnaval, Viernes Santo y Pascua, además de Navidad.", "Национальные праздники Бразилии, включая передвижные даты, такие как Карнавал, Страстная пятница и Пасха, а также Рождество.", "巴西国家法定节假日，包括嘉年华、耶稣受难日、复活节等可变日期，以及圣诞节。", "الأعياد الوطنية البرازيلية، بما في ذلك التواريخ المتحركة مثل الكرنفال والجمعة العظيمة وعيد الفصح، بالإضافة إلى عيد الميلاد.";
    builtin_islamic_name: "Islamic Calendar (Hijri)", "Calendário Islâmico (Hijri)", "Calendario Islámico (Hijri)", "Исламский календарь (хиджра)", "伊斯兰历（回历）", "التقويم الإسلامي (الهجري)";
    builtin_islamic_desc: "Hijri lunar calendar (Umm al-Qura) with Ramadan, Eid al-Fitr, Eid al-Adha, Ashura, Mawlid and other dates. Dates move earlier each year.", "Calendário lunar Hijri (Umm al-Qura) com Ramadã, Eid al-Fitr, Eid al-Adha, Ashura, Mawlid e outras datas. As datas mudam de ano a ano.", "Calendario lunar Hijri (Umm al-Qura) con Ramadán, Eid al-Fitr, Eid al-Adha, Ashura, Mawlid y otras fechas. Las fechas se adelantan cada año.", "Лунный календарь Хиджры (Умм аль-Кура) с Рамаданом, Ид аль-Фитр, Ид аль-Адха, Ашура, Мавлид и другие даты. Даты каждый год сдвигаются раньше.", "回历农历（Umm al-Qura）有斋月、开斋节、古尔邦节、阿舒拉节、圣祭等日期。日期每年都会提前。", "التقويم القمري الهجري (أم القرى) مع شهر رمضان وعيد الفطر وعيد الأضحى وعاشوراء والمولد النبوي وغيرها من التواريخ. تتحرك التواريخ مبكرًا كل عام.";
    builtin_chinese_name: "Chinese Holidays", "Feriados Chineses", "Feriados Chinos", "Китайские праздники", "中国节日", "الأعياد الصينية";
    builtin_chinese_desc: "Chinese public holidays and traditional festivals, including Spring Festival, Qingming, Dragon Boat, Mid-Autumn, National Day and Double Ninth. Includes 2027 official days off; most dates follow the lunisolar calendar and change every year.", "Feriados públicos e festivais tradicionais da China, incluindo Ano Novo Chinês, Qingming, Barco-Dragão, Meio-Outono, Dia Nacional e Duplo Nove. Inclui as folgas oficiais de 2027; a maioria das datas segue o calendário lunissolar e muda a cada ano.", "Fiestas públicas y festivales tradicionales de China, incluidos Año Nuevo Chino, Qingming, Barco Dragón, Medio Otoño, Día Nacional y Doble Nueve. Incluye los días libres oficiales de 2027; la mayoría de las fechas siguen el calendario lunisolar y cambian cada año.", "Китайские государственные праздники и традиционные фестивали, в том числе Праздник Весны, Цинмин, Лодка-Дракон, Середина осени, Национальный день и Двойная девятка. Включает 2027 официальных выходных; большинство дат соответствуют лунно-солнечному календарю и меняются каждый год.", "中国公共假期和传统节日，包括春节、清明节、端午节、中秋节、国庆节和重阳节。包括 2027 年法定休假日；大多数日期遵循阴阳历并且每年都会变化。", "العطلات الرسمية الصينية والمهرجانات التقليدية، بما في ذلك عيد الربيع، وتشينغمينغ، وقارب التنين، ومنتصف الخريف، واليوم الوطني، والتاسع المزدوج. يشمل 2027 يوم عطلة رسمية؛ تتبع معظم التواريخ التقويم القمري الشمسي وتتغير كل عام.";
    builtin_catholic_name: "Catholic Liturgical Calendar", "Calendário Litúrgico Católico", "Calendario Litúrgico Católico", "Католический литургический календарь", "天主教礼仪日历", "التقويم الليتورجي الكاثوليكي";
    builtin_catholic_desc: "Catholic liturgical calendar with fixed solemnities and movable feasts calculated from Easter: Ash Wednesday, Holy Week, Easter, Divine Mercy Sunday, Ascension, Pentecost, Trinity Sunday and Corpus Christi.", "Calendário litúrgico católico com solenidades fixas e festas móveis calculadas a partir da Páscoa: Quarta-feira de Cinzas, Semana Santa, Páscoa, Domingo da Divina Misericórdia, Ascensão, Pentecostes, Santíssima Trindade e Corpus Christi.", "Calendario litúrgico católico con solemnidades fijas y fiestas móviles calculadas a partir de la Pascua: Miércoles de Ceniza, Semana Santa, Pascua, Domingo de la Divina Misericordia, Ascensión, Pentecostés, Santísima Trinidad y Corpus Christi.", "Католический литургический календарь с фиксированными торжествами и переносными праздниками, отсчитываемыми от Пасхи: Пепельная среда, Страстная неделя, Пасха, Воскресенье Божьего Милосердия, Вознесение, Пятидесятница, Троицкое воскресенье и Тело Христово.", "天主教礼拜日历有固定的庄严仪式和可移动的节日，从复活节开始计算：圣灰星期三、圣周、复活节、神圣慈悲星期日、升天节、五旬节、三一星期日和基督圣体节。", "التقويم الليتورجي الكاثوليكي بأعياد ثابتة وأعياد متحركة محسوبة من عيد الفصح: أربعاء الرماد، أسبوع الآلام، عيد الفصح، أحد الرحمة الإلهية، الصعود، عيد العنصرة، أحد الثالوث وجسد الرب.";
    builtin_orthodox_name: "Orthodox Church Calendar", "Calendário da Igreja Ortodoxa", "Calendario de la Iglesia Ortodoxa", "Православный церковный календарь", "东正教日历", "تقويم الكنيسة الأرثوذكسية";
    builtin_orthodox_desc: "Orthodox Christian liturgical calendar. Fixed feasts follow the Julian (Old) calendar and are shown with their Gregorian equivalent dates (for example, Christmas on January 7). Movable feasts are calculated from Orthodox Easter (Pascha), which follows the Julian computus.", "Calendário litúrgico cristão ortodoxo. As festas fixas seguem o calendário juliano (antigo) e são exibidas nas datas equivalentes do calendário gregoriano (por exemplo, o Natal em 7 de janeiro). As festas móveis são calculadas a partir da Páscoa ortodoxa, que segue o computus juliano.", "Calendario litúrgico cristiano ortodoxo. Las fiestas fijas siguen el calendario juliano (antiguo) y se muestran en sus fechas equivalentes del calendario gregoriano (por ejemplo, la Navidad el 7 de enero). Las fiestas móviles se calculan a partir de la Pascua ortodoxa, que sigue el cómputo juliano.", "Православный богослужебный календарь. Фиксированные праздники соответствуют юлианскому (старому) календарю и показаны с соответствующими датами по григорианскому календарю (например, Рождество 7 января). Передвижные праздники отсчитываются от православной Пасхи (Pascha), которая следует за юлианским исчислением.", "东正教基督教礼拜日历。固定节日遵循儒略历（旧），并显示相应的公历相应日期（例如 1 月 7 日的圣诞节）。可移动的节日是根据东正教复活节（Pascha）计算的，遵循朱利安计算法。", "التقويم الليتورجي المسيحي الأرثوذكسي. الأعياد الثابتة تتبع التقويم اليولياني (القديم) وتظهر مع تواريخها الغريغورية المكافئة (على سبيل المثال، عيد الميلاد في 7 يناير). يتم حساب الأعياد المنقولة من عيد الفصح الأرثوذكسي (الفصح)، الذي يتبع الحساب اليولياني.";
    builtin_us_name: "US Federal Holidays", "Feriados Federais dos EUA", "Días Festivos Federales de EE. UU.", "Федеральные праздники США", "美国联邦节假日", "العطلات الفيدرالية الأمريكية";
    builtin_us_desc: "United States federal holidays: New Year's Day, Martin Luther King Jr. Day, Presidents' Day, Memorial Day, Juneteenth, Independence Day, Labor Day, Columbus Day, Veterans Day, Thanksgiving and Christmas. Text-only.", "Feriados federais dos Estados Unidos: Ano Novo, Dia de Martin Luther King Jr., Dia dos Presidentes, Memorial Day, Juneteenth, Dia da Independência, Dia do Trabalho, Dia de Colombo, Dia dos Veteranos, Ação de Graças e Natal. Somente texto.", "Días festivos federales de Estados Unidos: Año Nuevo, Día de Martin Luther King Jr., Día de los Presidentes, Memorial Day, Juneteenth, Día de la Independencia, Día del Trabajo, Día de la Raza, Día de los Veteranos, Acción de Gracias y Navidad. Solo texto.", "Федеральные праздники США: Новый год, День Мартина Лютера Кинга-младшего, День президентов, День поминовения, Джунтинс, День независимости, День труда, День Колумба, День ветеранов, День благодарения и Рождество. Только текст.", "美国联邦节假日：元旦、马丁·路德·金纪念日、总统日、阵亡将士纪念日、六月节、独立日、劳动节、哥伦布日、退伍军人节、感恩节和圣诞节。仅文字。", "العطلات الفيدرالية في الولايات المتحدة: رأس السنة، يوم مارتن لوثر كينغ جونيور، يوم الرؤساء، يوم الذكرى، جونتينث، يوم الاستقلال، عيد العمال، يوم كولومبوس، يوم المحاربين القدامى، عيد الشكر وعيد الميلاد. نص فقط.";
    import_url_label: "Calendar address (JSON or ICS)", "Endereço do calendário (JSON ou ICS)", "Dirección del calendario (JSON o ICS)", "Адрес календаря (JSON или ICS)", "日历地址（JSON 或 ICS）", "عنوان التقويم (JSON أو ICS)";
    import_url_hint: "https://example.com/calendar.ics", "https://exemplo.com/calendario.ics", "https://ejemplo.com/calendario.ics", "https://example.com/calendar.ics", "https://example.com/calendar.ics", "https://example.com/calendar.ics";
    import_url_button: "Import from URL", "Importar da internet", "Importar desde URL", "Импортировать из URL-адреса", "从 URL 导入", "استيراد من URL";
    import_file_button: "Import file...", "Importar arquivo...", "Importar archivo...", "Импортировать файл...", "导入文件...", "استيراد ملف...";
    export_events_button: "Export my events", "Exportar meus eventos", "Exportar mis eventos", "Экспортировать мои события", "导出我的活动", "تصدير الأحداث الخاصة بي";
    import_fetching: "Downloading calendar...", "Baixando calendário...", "Descargando calendario...", "Скачивание календаря...", "正在下载日历...", "جارٍ تنزيل التقويم...";
    import_url_empty: "Enter the address of a calendar to import.", "Digite o endereço de um calendário para importar.", "Ingresa la dirección de un calendario para importar.", "Введите адрес календаря для импорта.", "输入要导入的日历的地址。", "أدخل عنوان التقويم المراد استيراده.";
    import_url_invalid: "Enter a valid http:// or https:// address.", "Digite um endereço http:// ou https:// válido.", "Ingresa una dirección http:// o https:// válida.", "Введите действительный адрес http:// или https://.", "输入有效的 http:// 或 https:// 地址。", "أدخل عنوان http:// أو https:// صالحًا.";
    import_fetch_failed: "Could not download the calendar. Check your connection and try again.", "Não foi possível baixar o calendário. Verifique a conexão e tente de novo.", "No se pudo descargar el calendario. Comprueba la conexión e inténtalo de nuevo.", "Не удалось скачать календарь. Проверьте подключение и повторите попытку.", "无法下载日历。检查您的连接并重试。", "تعذر تنزيل التقويم. تحقق من اتصالك وحاول مرة أخرى.";
    import_fetch_too_large: "The calendar file is too large.", "O arquivo do calendário é grande demais.", "El archivo del calendario es demasiado grande.", "Файл календаря слишком велик.", "日历文件太大。", "ملف التقويم كبير جدًا.";
    import_fetch_empty: "The address returned an empty calendar.", "O endereço retornou um calendário vazio.", "La dirección devolvió un calendario vacío.", "Адрес вернул пустой календарь.", "该地址返回一个空日历。", "أعاد العنوان تقويمًا فارغًا.";
    calendar_invalid: "The file does not contain valid calendar events.", "O arquivo não contém eventos de calendário válidos.", "El archivo no contiene eventos de calendario válidos.", "Файл не содержит действительных событий календаря.", "该文件不包含有效的日历事件。", "لا يحتوي الملف على أحداث تقويم صالحة.";
    calendar_too_many: "The calendar contains too many events.", "O calendário contém eventos demais.", "El calendario contiene demasiados eventos.", "Календарь содержит слишком много событий.", "日历包含太多事件。", "يحتوي التقويم على عدد كبير جدًا من الأحداث.";
    calendar_too_large: "The calendar file is too large.", "O arquivo do calendário é grande demais.", "El archivo del calendario es demasiado grande.", "Файл календаря слишком велик.", "日历文件太大。", "ملف التقويم كبير جدًا.";
    calendar_import_title: "Import calendar", "Importar calendário", "Importar calendario", "Импортировать календарь", "导入日历", "استيراد التقويم";
    calendar_import_subtitle: "Choose how the events from this calendar should enter your calendar.", "Escolha como os eventos deste calendário devem entrar no seu calendário.", "Elige cómo deben entrar los eventos de este calendario en tu calendario.", "Выберите, как события из этого календаря должны входить в ваш календарь.", "选择此日历中的事件应如何进入您的日历。", "اختر كيفية إدخال الأحداث من هذا التقويم إلى تقويمك.";
    calendar_import_hint: "Imported events repeat every year on their month and day, at the scheduled time.", "Os eventos importados repetem todo ano no mês e dia deles, no horário programado.", "Los eventos importados se repiten cada año en su mes y día, a la hora programada.", "Импортированные события повторяются каждый год в соответствующий месяц и день в запланированное время.", "导入的事件每年都会在其月份和日期的预定时间重复。", "تتكرر الأحداث المستوردة كل عام في شهرها ويومها، في الوقت المحدد.";
    calendar_replace_button: "Replace all events", "Substituir todos os eventos", "Reemplazar todos los eventos", "Заменить все события", "替换所有事件", "استبدال كافة الأحداث";
    no_events_yet: "You have no calendar events yet.", "Você ainda não tem eventos no calendário.", "Aún no tienes eventos en el calendario.", "У вас пока нет мероприятий в календаре.", "您还没有日历事件。", "ليس لديك أي أحداث في التقويم حتى الآن.";
    no_events_to_export: "You have no calendar events to export yet.", "Você ainda não tem eventos do calendário para exportar.", "Aún no tienes eventos del calendario para exportar.", "У вас пока нет событий календаря для экспорта.", "您还没有要导出的日历事件。", "ليس لديك أي أحداث تقويم لتصديرها حتى الآن.";
    calendar_export_dialog_title: "Export calendar events", "Exportar eventos do calendário", "Exportar eventos del calendario", "Экспортировать события календаря", "导出日历事件", "تصدير أحداث التقويم";
    calendar_export_picker_title: "Export calendar", "Exportar calend?rio", "Exportar calendario", "??????? ?????????", "????", "????? ???????";
    calendar_export_picker_subtitle: "Choose all events or one specific calendar.", "Escolha todos os eventos ou um calend?rio espec?fico.", "Elige todos los eventos o un calendario espec?fico.", "???????? ??? ??????? ??? ???? ?????????? ?????????.", "??????????????", "???? ???? ??????? ?? ??????? ??????.";
    calendar_export_all: "All events", "Todos os eventos", "Todos los eventos", "??? ???????", "????", "???? ???????";
    calendar_import_dialog_title: "Import calendar", "Importar calendário", "Importar calendario", "Импортировать календарь", "导入日历", "استيراد التقويم";
    calendar_file_filter: "Calendar files (JSON, ICS)", "Arquivos de calendário (JSON, ICS)", "Archivos de calendario (JSON, ICS)", "Файлы календаря (JSON, ICS)", "日历文件（JSON、ICS）", "ملفات التقويم (JSON، ICS)";
    image_dialog_title: "Choose an image", "Escolher uma imagem", "Elegir una imagen", "Выберите изображение", "选择图像", "اختر صورة";
    image_filter_name: "Images (PNG, JPEG)", "Imagens (PNG, JPEG)", "Imágenes (PNG, JPEG)", "Изображения (PNG, JPEG)", "图片（PNG、JPEG）", "الصور (PNG، JPEG)";
    remove_pack_title: "Remove calendar permanently?", "Remover calendário definitivamente?", "¿Quitar calendario definitivamente?", "Удалить календарь навсегда?", "永久删除日历？", "هل تريد إزالة التقويم نهائيًا؟";
    untitled_event: "Untitled event", "Evento sem título", "Evento sin título", "Событие без названия", "未命名日程", "حدث بلا عنوان";
    import_too_many_events: "The file contains too many calendar events.", "O arquivo contém eventos de calendário demais.", "El archivo contiene demasiados eventos de calendario.", "Файл содержит слишком много событий календаря.", "该文件包含太多日历事件。", "يحتوي الملف على عدد كبير جدًا من أحداث التقويم.";
    pack_newyear_title: "New Year", "Ano Novo", "Año Nuevo", "Новый год", "新年", "رأس السنة";
    pack_newyear_desc: "Happy New Year! A fresh year begins today.", "Feliz Ano Novo! Um novo ano começa hoje.", "¡Feliz Año Nuevo! Hoy comienza un año nuevo.", "С Новым Годом! Сегодня начинается новый год.", "新年快乐！新的一年从今天开始。", "سنة جديدة سعيدة! عام جديد يبدأ اليوم.";
    pack_valentine_title: "Valentine's Day", "Dia de São Valentim", "Día de San Valentín", "День святого Валентина", "情人节", "عيد الحب";
    pack_valentine_desc: "Happy Valentine's Day! Celebrate the people you love.", "Feliz Dia de São Valentim! Celebre quem você ama.", "¡Feliz Día de San Valentín! Celebra a quienes quieres.", "С Днем Святого Валентина! Прославляйте людей, которых вы любите.", "情人节快乐！庆祝你爱的人。", "عيد حب سعيد! احتفل بالأشخاص الذين تحبهم.";
    pack_easter_title: "Easter Sunday", "Páscoa", "Domingo de Pascua", "Пасхальное воскресенье", "复活节", "عيد الفصح";
    pack_easter_desc: "Happy Easter! Enjoy this special Sunday.", "Feliz Páscoa! Aproveite este domingo especial.", "¡Feliz Pascua! Disfruta de este domingo especial.", "Христос воскрес! Наслаждайтесь этим особенным воскресеньем.", "复活节快乐！享受这个特别的周日。", "عيد فصح سعيد! استمتع بهذا الأحد المميز.";
    pack_halloween_title: "Halloween", "Halloween", "Halloween", "Хэллоуин", "万圣节", "عيد الهالوين";
    pack_halloween_desc: "Happy Halloween! Trick or treat!", "Feliz Halloween! Doces ou travessuras!", "¡Feliz Halloween! ¡Truco o trato!", "Счастливого Хэллоуина! Кошелек или жизнь!", "万圣节快乐！不给糖就捣蛋！", "عيد الهالوين سعيد! خدعة أو علاج!";
    pack_christmas_title: "Christmas", "Natal", "Navidad", "Рождество", "圣诞节", "عيد الميلاد";
    pack_christmas_desc: "Today is Christmas. Merry Christmas!", "Hoje é Natal. Feliz Natal!", "Hoy es Navidad. ¡Feliz Navidad!", "Сегодня Рождество. С Рождеством!", "今天是圣诞节。圣诞快乐！", "اليوم هو عيد الميلاد. عيد ميلاد مجيد!";
    pack_tiradentes_title: "Tiradentes' Day", "Tiradentes", "Día de Tiradentes", "День Тирадентиса", "蒂拉登特斯日", "يوم تيرادينتيس";
    pack_tiradentes_desc: "National holiday in honor of Tiradentes, a symbol of Brazilian independence.", "Feriado nacional em homenagem a Tiradentes, símbolo da independência do Brasil.", "Feriado nacional en homenaje a Tiradentes, símbolo de la independencia de Brasil.", "Национальный праздник в честь Тирадентиса, символа независимости Бразилии.", "纪念巴西独立象征蒂拉登特斯的国定假日。", "عطلة وطنية تكريما لتيرادينتيس، رمز استقلال البرازيل.";
    pack_independence_title: "Independence Day", "Independência do Brasil", "Día de la Independencia", "День независимости", "独立日", "يوم الاستقلال";
    pack_independence_desc: "Brazil's Independence Day. Viva o Brasil!", "Dia da Independência do Brasil. Viva o Brasil!", "Día de la Independencia de Brasil. ¡Viva Brasil!", "День независимости Бразилии. Вива о Бразилия!", "巴西独立日。巴西万岁！", "عيد استقلال البرازيل. تحيا البرازيل!";
    pack_aparecida_title: "Our Lady of Aparecida", "Nossa Senhora Aparecida", "Nuestra Señora de Aparecida", "Богоматерь Апаресида", "阿帕雷西达圣母", "سيدة أباريسيدا";
    pack_aparecida_desc: "Patroness of Brazil — a national holiday.", "Padroeira do Brasil — feriado nacional.", "Patrona de Brasil — feriado nacional.", "Покровительница Бразилии — национальный праздник.", "巴西的守护神——国定假日。", "شفيعة البرازيل — عطلة وطنية.";
    pack_finados_title: "All Souls' Day", "Dia dos Finados", "Día de los Difuntos", "День всех душ", "万灵节", "يوم كل النفوس";
    pack_finados_desc: "A day to remember and honor those who have passed away.", "Dia para lembrar e homenagear quem já partiu.", "Día para recordar y honrar a quienes ya partieron.", "День памяти и почитания тех, кто ушел из жизни.", "这是一个纪念和纪念那些逝去的人的日子。", "يوم لتذكر وتكريم أولئك الذين رحلوا.";
    pack_republic_title: "Republic Proclamation Day", "Proclamação da República", "Día de la Proclamación de la República", "День провозглашения республики", "共和国宣告日", "يوم إعلان الجمهورية";
    pack_republic_desc: "National holiday celebrating the proclamation of the Brazilian Republic.", "Feriado nacional que celebra a proclamação da República no Brasil.", "Feriado nacional que celebra la proclamación de la República en Brasil.", "Национальный праздник в честь провозглашения Бразильской Республики.", "庆祝巴西共和国成立的国庆节。", "العيد الوطني للاحتفال بإعلان الجمهورية البرازيلية.";
    pack_carnival_title: "Carnival", "Carnaval", "Carnaval", "Карнавал", "狂欢节", "الكرنفال";
    pack_carnival_desc: "Movable date: Tuesday before Ash Wednesday, 47 days before Easter.", "Data móvel: terça-feira antes da Quarta-feira de Cinzas, 47 dias antes da Páscoa.", "Fecha móvil: martes antes del Miércoles de Ceniza, 47 días antes de Pascua.", "Перемещаемая дата: вторник перед Пепельной средой, за 47 дней до Пасхи.", "移动日期：圣灰星期三之前的星期二，复活节前 47 天。", "تاريخ النقل: الثلاثاء قبل أربعاء الرماد، أي قبل 47 يومًا من عيد الفصح.";
    pack_good_friday_title: "Good Friday", "Paixão de Cristo", "Viernes Santo", "Страстная пятница", "耶稣受难日", "الجمعة العظيمة";
    pack_good_friday_desc: "Movable date: Friday before Easter Sunday, 2 days before Easter.", "Data móvel: sexta-feira santa, 2 dias antes da Páscoa.", "Fecha móvil: viernes antes del Domingo de Pascua, 2 días antes.", "Перемещаемая дата: пятница перед Пасхой, воскресенье, за 2 дня до Пасхи.", "活动日期：复活节前的周五、周日、复活节前2天。", "تاريخ النقل: الجمعة قبل عيد الفصح، قبل يومين من عيد الفصح.";
    pack_labor_title: "Labor Day", "Dia Mundial do Trabalho", "Día del Trabajador", "День труда", "劳动节", "عيد العمال";
    pack_labor_desc: "International Workers' Day.", "Dia Mundial do Trabalho.", "Día Internacional de los Trabajadores.", "Международный день трудящихся.", "国际劳动节。", "يوم العمال العالمي.";
    pack_islamic_isra_title: "Isra and Mi'raj", "Isra e Miraj", "Isra y Miraj", "Исра и Мирадж", "伊斯拉和米拉吉", "الإسراء والمعراج";
    pack_islamic_isra_desc: "The Night Journey and Ascension of the Prophet — 27 Rajab.", "A Noite da Ascensão do Profeta — 27 Rajab.", "La Noche de la Ascensión del Profeta — 27 Rajab.", "Ночное путешествие и Вознесение Пророка — 27 раджаба.", "先知的夜间旅程和升天 — 27 Rajab。", "الإسراء والمعراج - 27 رجب.";
    pack_islamic_shaban_title: "Mid-Sha'ban", "Meio de Sha'ban", "Mitad de Sha'ban", "Мид-Шаабан", "中沙班", "منتصف شعبان";
    pack_islamic_shaban_desc: "Laylat al-Bara'ah (Middle of Sha'ban) — 15 Sha'ban.", "Laylat al-Bara'ah (Meio de Sha'ban) — 15 Sha'ban.", "Laylat al-Bara'ah (Mitad de Sha'ban) — 15 Sha'ban.", "Лейлат аль-Бараа (Середина Шабана) — 15 Шабана.", "Laylat al-Bara'ah（沙班中部）— 15 沙班。", "ليلة البراءة (النصف من شعبان) — 15 شعبان.";
    pack_islamic_ramadan_title: "Start of Ramadan", "Início do Ramadã", "Inicio del Ramadán", "Начало Рамадана", "斋月开始", "بداية شهر رمضان";
    pack_islamic_ramadan_desc: "First day of the holy month of fasting — 1 Ramadan.", "Primeiro dia do mês sagrado de jejum — 1 Ramadã.", "Primer día del mes sagrado de ayuno — 1 Ramadán.", "Первый день священного месяца поста — 1 Рамадан.", "斋戒月的第一天——斋月。", "أول يوم من شهر الصيام المبارك - 1 رمضان.";
    pack_islamic_qadr_title: "Laylat al-Qadr", "Laylat al-Qadr", "Laylat al-Qadr", "Лейлат аль-Кадр", "莱拉特盖德尔", "ليلة القدر";
    pack_islamic_qadr_desc: "The Night of Decree, on the 27th night of Ramadan.", "A Noite do Destino, na 27ª noite do Ramadã.", "La Noche del Destino, en la 27.ª noche del Ramadán.", "Ночь предопределения, 27-я ночь Рамадана.", "法令之夜，斋月二十七日晚上。", "ليلة القدر، ليلة 27 من رمضان.";
    pack_islamic_fitr_title: "Eid al-Fitr", "Eid al-Fitr", "Eid al-Fitr", "Ид аль-Фитр", "开斋节", "عيد الفطر";
    pack_islamic_fitr_desc: "Festival of Breaking the Fast, marking the end of Ramadan — 1 Shawwal.", "Festa do Fim do Jejum, que marca o fim do Ramadã — 1 Shawwal.", "Fiesta del Fin del Ayuno, que marca el final del Ramadán — 1 Shawwal.", "Праздник разговения, знаменующий окончание Рамадана — 1 Шавваль.", "开斋节，标志着斋月的结束 — 1 Shawwal。", "عيد الفطر بمناسبة انتهاء شهر رمضان - 1 شوال.";
    pack_islamic_arafah_title: "Day of Arafah", "Dia de Arafah", "Día de Arafah", "День Арафа", "阿拉法日", "يوم عرفة";
    pack_islamic_arafah_desc: "The day of standing at Arafah during the Hajj pilgrimage — 9 Dhu al-Hijjah.", "O dia de permanência em Arafah durante a peregrinação do Hajj — 9 Dhu al-Hijjah.", "El día de la permanencia en Arafah durante la peregrinación del Hajj — 9 Dhu al-Hijjah.", "День стояния на Арафате во время паломничества хаджа — 9 зу аль-хиджа.", "朝觐期间站在阿拉法赫的日子 — 9 Dhu al-Hijjah。", "يوم الوقوف بعرفة في الحج – 9 ذي الحجة.";
    pack_islamic_adha_title: "Eid al-Adha", "Eid al-Adha", "Eid al-Adha", "Ид аль-Адха", "古尔邦节", "عيد الأضحى";
    pack_islamic_adha_desc: "Festival of Sacrifice — 10 Dhu al-Hijjah.", "Festa do Sacrifício — 10 Dhu al-Hijjah.", "Fiesta del Sacrificio — 10 Dhu al-Hijjah.", "Праздник жертвоприношения — 10 зу аль-хиджа.", "祭祀节 — 10 Dhu al-Hijjah。", "- عيد الأضحى - 10 ذي الحجة.";
    pack_islamic_newyear_title: "Islamic New Year", "Ano Novo Islâmico", "Año Nuevo Islámico", "Исламский Новый год", "伊斯兰新年", "السنة الإسلامية الجديدة";
    pack_islamic_newyear_desc: "First day of Muharram, the start of the Hijri year — 1 Muharram.", "Primeiro dia de Muharram, início do ano Hijri — 1 Muharram.", "Primer día de Muharram, inicio del año Hijri — 1 Muharram.", "Первый день Мухаррама, начало года Хиджры — 1 Мухаррам.", "穆哈拉姆 (Muharram) 的第一天，回历年的开始 — 穆哈拉姆 (1 Muharram)。", "أول يوم من شهر محرم، بداية السنة الهجرية - 1 محرم.";
    pack_islamic_ashura_title: "Ashura", "Ashura", "Ashura", "Ашура", "阿舒拉节", "عاشوراء";
    pack_islamic_ashura_desc: "Tenth day of Muharram.", "Décimo dia de Muharram.", "Décimo día de Muharram.", "Десятый день Мухаррама.", "穆哈拉姆月第十天。", "اليوم العاشر من محرم.";
    pack_islamic_mawlid_title: "Mawlid", "Mawlid", "Mawlid", "Мавлид", "圣纪节", "المولد";
    pack_islamic_mawlid_desc: "Birthday of the Prophet Muhammad — 12 Rabi' al-Awwal.", "Nascimento do Profeta Muhammad — 12 Rabi' al-Awwal.", "Nacimiento del Profeta Mahoma — 12 Rabi' al-Awwal.", "День рождения Пророка Мухаммеда — 12 раби аль-авваля.", "先知穆罕默德诞辰 — 12 Rabi' al-Awwal。", "المولد النبوي الشريف - 12 ربيع الأول.";
    pack_chinese_newyear_title: "New Year's Day", "Ano Novo (1º de janeiro)", "Año Nuevo (1 de enero)", "Новый год", "元旦", "يوم رأس السنة";
    pack_chinese_newyear_desc: "Official public holiday in China. In 2027, days off from January 1 to 3 (3 days), with no compensatory workdays.", "Feriado público oficial na China. Em 2027, folga de 1 a 3 de janeiro (3 dias), sem dias de trabalho compensatório.", "Día festivo oficial en China. En 2027, descanso del 1 al 3 de enero (3 días), sin días de trabajo compensatorio.", "Официальный государственный праздник в Китае. В 2027 году выходные дни с 1 по 3 января (3 дня) без отгулов.", "中国的法定公共假期。 2027年，1月1日至3日放假（3天），无补休工作日。", "عطلة رسمية في الصين. في عام 2027، أيام الإجازة من 1 إلى 3 يناير (3 أيام)، بدون أيام عمل تعويضية.";
    pack_chinese_eve_title: "Chinese New Year's Eve", "Véspera do Ano Novo Chinês", "Víspera del Año Nuevo Chino", "Канун китайского Нового года", "中国除夕", "ليلة رأس السنة الصينية";
    pack_chinese_eve_desc: "Last day of the lunar year. In 2027, the official Spring Festival holiday runs from February 5 to 13 (9 days), with compensatory workdays on January 31 and February 14.", "Último dia do ano lunar. Em 2027, o feriado oficial do Ano Novo Chinês vai de 5 a 13 de fevereiro (9 dias), com dias de trabalho compensatório em 31 de janeiro e 14 de fevereiro.", "Último día del año lunar. En 2027, el festivo oficial del Año Nuevo Chino va del 5 al 13 de febrero (9 días), con días de trabajo compensatorio el 31 de enero y el 14 de febrero.", "Последний день лунного года. В 2027 году официальный праздник Праздника Весны продлится с 5 по 13 февраля (9 дней), с отгулами 31 января и 14 февраля.", "农历年的最后一天。 2027年，法定春节假期为2月5日至13日（9天），1月31日和2月14日补休。", "آخر يوم في السنة القمرية. وفي عام 2027، تمتد عطلة عيد الربيع الرسمية من 5 إلى 13 فبراير (9 أيام)، مع أيام عمل تعويضية في 31 يناير و14 فبراير.";
    pack_chinese_cny_title: "Chinese New Year (Spring Festival)", "Ano Novo Chinês (Festival da Primavera)", "Año Nuevo Chino (Festival de la Primavera)", "Китайский Новый год (Весенний фестиваль)", "中国新年（春节）", "السنة الصينية الجديدة (عيد الربيع)";
    pack_chinese_cny_desc: "First day of the first lunar month. In 2027, the official holiday runs from February 5 to 13 (9 days), with compensatory workdays on January 31 and February 14.", "Primeiro dia do primeiro mês lunar. Em 2027, o feriado oficial vai de 5 a 13 de fevereiro (9 dias), com dias de trabalho compensatório em 31 de janeiro e 14 de fevereiro.", "Primer día del primer mes lunar. En 2027, el festivo oficial va del 5 al 13 de febrero (9 días), con días de trabajo compensatorio el 31 de enero y el 14 de febrero.", "Первый день первого лунного месяца. В 2027 году официальный праздник продлится с 5 по 13 февраля (9 дней), с отработочными рабочими днями 31 января и 14 февраля.", "农历正月初一。 2027年，法定节假日为2月5日至13日（9天），1月31日和2月14日为补休工作日。", "اليوم الأول من الشهر القمري الأول. وفي عام 2027، تمتد العطلة الرسمية من 5 إلى 13 فبراير (9 أيام)، مع أيام عمل تعويضية في 31 يناير و14 فبراير.";
    pack_chinese_qingming_title: "Qingming Festival", "Festival Qingming", "Festival Qingming", "Фестиваль Цинмин", "清明节", "مهرجان تشينغمينغ";
    pack_chinese_qingming_desc: "Tomb-Sweeping Day, a solar-term festival. In 2027, days off from April 3 to 5 (3 days), with no compensatory workdays.", "Dia da Varredura de Túmulos, festival ligado ao termo solar. Em 2027, folga de 3 a 5 de abril (3 dias), sem dias de trabalho compensatório.", "Día de la Limpieza de Tumbas, festival ligado al término solar. En 2027, descanso del 3 al 5 de abril (3 días), sin días de trabajo compensatorio.", "День подметания гробниц, фестиваль солнечного срока. В 2027 году выходные дни с 3 по 5 апреля (3 дня) без отгулов.", "清明节，一个节气。 2027年，4月3日至5日（3天）放假，无补休工作日。", "يوم كنس المقابر، وهو مهرجان خاص بالطاقة الشمسية. في عام 2027، أيام الإجازة من 3 إلى 5 أبريل (3 أيام)، بدون أيام عمل تعويضية.";
    pack_chinese_labor_title: "Labor Day", "Dia do Trabalho", "Día del Trabajo", "День труда", "劳动节", "عيد العمال";
    pack_chinese_labor_desc: "International Workers' Day. In 2027, days off from May 1 to 5 (5 days), with a compensatory workday on May 8.", "Dia Internacional dos Trabalhadores. Em 2027, folga de 1 a 5 de maio (5 dias), com dia de trabalho compensatório em 8 de maio.", "Día Internacional de los Trabajadores. En 2027, descanso del 1 al 5 de mayo (5 días), con día de trabajo compensatorio el 8 de mayo.", "Международный день трудящихся. В 2027 году выходные дни с 1 по 5 мая (5 дней) с отгульным рабочим днем \u{200B}\u{200B}8 мая.", "国际劳动节。 2027年，5月1日至5日放假（5天），5月8日补工作日。", "يوم العمال العالمي. في عام 2027، أيام الإجازة من 1 إلى 5 مايو (5 أيام)، مع يوم عمل تعويضي في 8 مايو.";
    pack_chinese_dragon_title: "Dragon Boat Festival", "Festival do Barco-Dragão", "Festival del Barco Dragón", "Фестиваль лодок-драконов", "端午节", "مهرجان قوارب التنين";
    pack_chinese_dragon_desc: "Fifth day of the fifth lunar month. In 2027, a single day off on June 9.", "Quinto dia do quinto mês lunar. Em 2027, folga em 9 de junho (1 dia).", "Quinto día del quinto mes lunar. En 2027, descanso el 9 de junio (1 día).", "Пятый день пятого лунного месяца. В 2027 году один выходной 9 июня.", "农历五月初五。 2027 年，6 月 9 日休息一天。", "اليوم الخامس من الشهر القمري الخامس. في عام 2027، يوم عطلة واحد في 9 يونيو.";
    pack_chinese_autumn_title: "Mid-Autumn Festival", "Festival do Meio-Outono", "Festival del Medio Otoño", "Праздник середины осени", "中秋节", "مهرجان منتصف الخريف";
    pack_chinese_autumn_desc: "Fifteenth day of the eighth lunar month. In 2027, a single day off on September 15.", "Décimo quinto dia do oitavo mês lunar. Em 2027, folga em 15 de setembro (1 dia).", "Decimoquinto día del octavo mes lunar. En 2027, descanso el 15 de septiembre (1 día).", "Пятнадцатый день восьмого лунного месяца. В 2027 году один выходной 15 сентября.", "农历八月十五。 2027 年，9 月 15 日休息一天。", "اليوم الخامس عشر من الشهر القمري الثامن. في عام 2027، يوم عطلة واحد في 15 سبتمبر.";
    pack_chinese_national_title: "National Day (Golden Week)", "Dia Nacional (Semana Dourada)", "Día Nacional (Semana Dorada)", "Национальный день (Золотая неделя)", "国庆节（黄金周）", "اليوم الوطني (الأسبوع الذهبي)";
    pack_chinese_national_desc: "Founding of the People's Republic of China. In 2027, days off from October 1 to 7 (7 days), with compensatory workdays on September 26 and October 9.", "Fundação da República Popular da China. Em 2027, folga de 1 a 7 de outubro (7 dias), com dias de trabalho compensatório em 26 de setembro e 9 de outubro.", "Fundación de la República Popular China. En 2027, descanso del 1 al 7 de octubre (7 días), con días de trabajo compensatorio el 26 de septiembre y el 9 de octubre.", "Основание Китайской Народной Республики. В 2027 году выходные дни с 1 по 7 октября (7 дней) с отгулами 26 сентября и 9 октября.", "中华人民共和国成立。 2027年，10月1日至7日放假（7天），9月26日和10月9日补上班。", "تأسيس جمهورية الصين الشعبية. في عام 2027، أيام الإجازة من 1 إلى 7 أكتوبر (7 أيام)، مع أيام عمل تعويضية في 26 سبتمبر و9 أكتوبر.";
    pack_chinese_double_ninth_title: "Double Ninth Festival (Chongyang)", "Festival Chongyang (Duplo Nove)", "Festival del Doble Nueve (Chongyang)", "Фестиваль двойной девятки (Чунъян)", "重阳节（重阳节）", "المهرجان التاسع المزدوج (تشونغيانغ)";
    pack_chinese_double_ninth_desc: "Ninth day of the ninth lunar month. Traditional festival; not a public holiday in mainland China.", "Nono dia do nono mês lunar. Festival tradicional; não é feriado público na China continental.", "Noveno día del noveno mes lunar. Festival tradicional; no es festivo público en China continental.", "Девятый день девятого лунного месяца. Традиционный фестиваль; не государственный праздник в материковом Китае.", "农历九月初九。传统节日；不是中国大陆的公众假期。", "اليوم التاسع من الشهر القمري التاسع. مهرجان تقليدي؛ ليست عطلة رسمية في الصين القارية.";
    pack_catholic_mary_title: "Mary, Mother of God", "Santa Maria, Mãe de Deus", "Santa María, Madre de Dios", "Мария, Богородица", "玛丽，上帝之母", "مريم والدة الله";
    pack_catholic_mary_desc: "Solemnity of Mary, Mother of God. Fixed date on January 1.", "Solenidade de Santa Maria, Mãe de Deus. Data fixa em 1º de janeiro.", "Solemnidad de Santa María, Madre de Dios. Fecha fija el 1 de enero.", "Торжество Марии, Богородицы. Фиксированная дата 1 января.", "圣母玛利亚庄严。固定日期为 1 月 1 日。", "عيد مريم والدة الإله. تاريخ محدد في 1 يناير.";
    pack_catholic_epiphany_title: "Epiphany of the Lord", "Epifania do Senhor", "Epifanía del Señor", "Богоявление Господне", "主显节", "ظهور الرب";
    pack_catholic_epiphany_desc: "Epiphany of the Lord. Fixed on January 6; in Brazil and many countries it is transferred to the nearest Sunday (January 3 in 2027).", "Epifania do Senhor. Fixa em 6 de janeiro; no Brasil e em muitos países é transferida para o domingo mais próximo (3 de janeiro em 2027).", "Epifanía del Señor. Fija el 6 de enero; en Brasil y muchos países se traslada al domingo más cercano (3 de enero en 2027).", "Богоявление Господне. Исправлено 6 января; в Бразилии и многих странах его переносят на ближайшее воскресенье (3 января 2027 года).", "主显节。 1月6日修复；在巴西和许多国家，它被转移到最近的星期日（2027 年 1 月 3 日）。", "ظهور الرب. تم التثبيت في 6 يناير؛ في البرازيل والعديد من البلدان يتم نقله إلى أقرب يوم أحد (3 يناير عام 2027).";
    pack_catholic_assumption_title: "Assumption of Our Lady", "Assunção de Nossa Senhora", "Asunción de la Virgen", "Успение Богоматери", "圣母升天", "انتقال السيدة العذراء";
    pack_catholic_assumption_desc: "Assumption of Our Lady. Fixed date on August 15.", "Assunção de Nossa Senhora. Data fixa em 15 de agosto.", "Asunción de la Virgen. Fecha fija el 15 de agosto.", "Успение Богородицы. Фиксированная дата 15 августа.", "圣母升天。确定日期为8月15日。", "افتراض السيدة العذراء. تاريخ محدد في 15 أغسطس.";
    pack_catholic_all_saints_title: "All Saints' Day", "Todos os Santos", "Todos los Santos", "День всех святых", "诸圣节", "عيد جميع القديسين";
    pack_catholic_all_saints_desc: "All Saints' Day. Fixed date on November 1.", "Todos os Santos. Data fixa em 1º de novembro.", "Todos los Santos. Fecha fija el 1 de noviembre.", "День всех святых. Фиксированная дата 1 ноября.", "诸圣节。固定日期为 11 月 1 日。", "عيد جميع القديسين. تاريخ محدد في 1 نوفمبر.";
    pack_catholic_all_souls_title: "All Souls' Day", "Finados", "Fieles Difuntos", "День всех душ", "万灵节", "يوم كل النفوس";
    pack_catholic_all_souls_desc: "All Souls' Day, commemoration of the faithful departed. Fixed date on November 2.", "Finados, comemoração dos fiéis defuntos. Data fixa em 2 de novembro.", "Fieles Difuntos, conmemoración de los fieles difuntos. Fecha fija el 2 de noviembre.", "День поминовения усопших верующих. Фиксированная дата 2 ноября.", "万灵节，纪念逝去的信徒。固定日期为 11 月 2 日。", "عيد جميع النفوس، تذكار الموتى المؤمنين. تاريخ محدد في 2 نوفمبر.";
    pack_catholic_immaculate_title: "Immaculate Conception", "Imaculada Conceição", "Inmaculada Concepción", "Непорочное зачатие", "圣母无染原罪", "الحبل بلا دنس";
    pack_catholic_immaculate_desc: "Immaculate Conception of Our Lady. Fixed date on December 8.", "Imaculada Conceição de Nossa Senhora. Data fixa em 8 de dezembro.", "Inmaculada Concepción de la Virgen. Fecha fija el 8 de diciembre.", "Непорочное зачатие Богоматери. Фиксированная дата 8 декабря.", "圣母无染原罪。确定日期为12月8日。", "الحبل بلا دنس للسيدة العذراء. الموعد المحدد هو 8 ديسمبر.";
    pack_catholic_christmas_title: "Christmas", "Natal", "Navidad", "Рождество", "圣诞节", "عيد الميلاد";
    pack_catholic_christmas_desc: "Nativity of the Lord. Fixed date on December 25.", "Natal do Senhor. Data fixa em 25 de dezembro.", "Natividad del Señor. Fecha fija el 25 de diciembre.", "Рождество Господне. Фиксированная дата 25 декабря.", "主的诞生。确定日期为12月25日。", "ميلاد الرب. الموعد المحدد هو 25 ديسمبر.";
    pack_catholic_ash_wednesday_title: "Ash Wednesday", "Quarta-feira de Cinzas", "Miércoles de Ceniza", "Пепельная среда", "圣灰星期三", "أربعاء الرماد";
    pack_catholic_ash_wednesday_desc: "Ash Wednesday, 46 days before Easter. In 2027: February 10.", "Quarta-feira de Cinzas, 46 dias antes da Páscoa. Em 2027: 10 de fevereiro.", "Miércoles de Ceniza, 46 días antes de la Pascua. En 2027: 10 de febrero.", "Пепельная среда, 46 дней до Пасхи. В 2027 году: 10 февраля.", "圣灰星期三，复活节前 46 天。 2027 年：2 月 10 日。", "أربعاء الرماد، أي قبل 46 يومًا من عيد الفصح. في عام 2027: 10 فبراير.";
    pack_catholic_palm_sunday_title: "Palm Sunday", "Domingo de Ramos", "Domingo de Ramos", "Вербное воскресенье", "棕枝主日", "أحد الشعانين";
    pack_catholic_palm_sunday_desc: "Palm Sunday, the Sunday before Easter. In 2027: March 21.", "Domingo de Ramos, o domingo antes da Páscoa. Em 2027: 21 de março.", "Domingo de Ramos, el domingo antes de la Pascua. En 2027: 21 de marzo.", "Вербное воскресенье, воскресенье перед Пасхой. В 2027 году: 21 марта.", "圣枝主日，复活节前的星期日。 2027 年：3 月 21 日。", "أحد الشعانين، الأحد الذي يسبق عيد الفصح. في عام 2027: 21 مارس.";
    pack_catholic_holy_thursday_title: "Holy Thursday", "Quinta-feira Santa", "Jueves Santo", "Великий Четверг", "圣周四", "الخميس المقدس";
    pack_catholic_holy_thursday_desc: "Holy Thursday, 3 days before Easter. In 2027: March 25.", "Quinta-feira Santa, 3 dias antes da Páscoa. Em 2027: 25 de março.", "Jueves Santo, 3 días antes de la Pascua. En 2027: 25 de marzo.", "Великий четверг, за 3 дня до Пасхи. В 2027 году: 25 марта.", "圣周四，复活节前三天。 2027 年：3 月 25 日。", "الخميس العظيم، قبل 3 أيام من عيد الفصح. في عام 2027: 25 مارس.";
    pack_catholic_good_friday_title: "Good Friday", "Sexta-feira Santa", "Viernes Santo", "Страстная пятница", "耶稣受难日", "الجمعة العظيمة";
    pack_catholic_good_friday_desc: "Good Friday, 2 days before Easter. In 2027: March 26.", "Sexta-feira Santa, 2 dias antes da Páscoa. Em 2027: 26 de março.", "Viernes Santo, 2 días antes de la Pascua. En 2027: 26 de marzo.", "Страстная пятница, за 2 дня до Пасхи. В 2027 году: 26 марта.", "耶稣受难日，复活节前 2 天。 2027 年：3 月 26 日。", "الجمعة العظيمة، قبل يومين من عيد الفصح. في عام 2027: 26 مارس.";
    pack_catholic_easter_title: "Easter Sunday", "Páscoa da Ressurreição", "Pascua de Resurrección", "Пасхальное воскресенье", "复活节", "عيد الفصح";
    pack_catholic_easter_desc: "Resurrection of the Lord, the movable center of the liturgical year. In 2027: March 28.", "Páscoa da Ressurreição do Senhor, centro móvel do ano litúrgico. Em 2027: 28 de março.", "Pascua de Resurrección del Señor, centro móvil del año litúrgico. En 2027: 28 de marzo.", "Воскресение Господне, подвижный центр литургического года. В 2027 году: 28 марта.", "主的复活，礼仪年的可移动中心。 2027 年：3 月 28 日。", "قيامة الرب، المركز المتحرك للسنة الليتورجية. في عام 2027: 28 مارس.";
    pack_catholic_divine_mercy_title: "Divine Mercy Sunday", "Domingo da Divina Misericórdia", "Domingo de la Divina Misericordia", "Воскресенье Божественного Милосердия", "神圣慈悲周日", "الأحد الرحمة الإلهية";
    pack_catholic_divine_mercy_desc: "Divine Mercy Sunday, 7 days after Easter. In 2027: April 4.", "Domingo da Divina Misericórdia, 7 dias após a Páscoa. Em 2027: 4 de abril.", "Domingo de la Divina Misericordia, 7 días después de la Pascua. En 2027: 4 de abril.", "Воскресенье Божьего Милосердия, 7-й день после Пасхи. В 2027 году: 4 апреля.", "神圣慈悲星期日，复活节后 7 天。 2027 年：4 月 4 日。", "أحد الرحمة الإلهية، بعد 7 أيام من عيد الفصح. في عام 2027: 4 أبريل.";
    pack_catholic_ascension_title: "Ascension of the Lord", "Ascensão do Senhor", "Ascensión del Señor", "Вознесение Господне", "主的升天", "صعود الرب";
    pack_catholic_ascension_desc: "Ascension of the Lord. Traditionally 39 days after Easter (Thursday, May 6 in 2027); in Brazil and several countries it is transferred to the following Sunday (May 9 in 2027).", "Ascensão do Senhor. Tradicionalmente 39 dias após a Páscoa (quinta-feira, 6 de maio em 2027); no Brasil e em vários países é transferida para o domingo seguinte (9 de maio em 2027).", "Ascensión del Señor. Tradicionalmente 39 días después de la Pascua (jueves, 6 de mayo en 2027); en Brasil y varios países se traslada al domingo siguiente (9 de mayo en 2027).", "Вознесение Господне. Традиционно через 39 дней после Пасхи (четверг, 6 мая 2027 года); в Бразилии и ряде стран его переносят на следующее воскресенье (9 мая 2027 года).", "主的升天。传统上是复活节后 39 天（2027 年为 5 月 6 日星期四）；在巴西和一些国家，则转移到下周日（2027 年为 5 月 9 日）。", "صعود الرب. تقليديا، بعد 39 يوما من عيد الفصح (الخميس 6 مايو عام 2027)؛ في البرازيل والعديد من البلدان يتم نقله إلى يوم الأحد التالي (9 مايو 2027).";
    pack_catholic_pentecost_title: "Pentecost", "Pentecostes", "Pentecostés", "Пятидесятница", "五旬节", "عيد العنصرة";
    pack_catholic_pentecost_desc: "Pentecost, 49 days after Easter. In 2027: May 16.", "Pentecostes, 49 dias após a Páscoa. Em 2027: 16 de maio.", "Pentecostés, 49 días después de la Pascua. En 2027: 16 de mayo.", "Пятидесятница, 49 дней после Пасхи. В 2027 году: 16 мая.", "五旬节，复活节后 49 天。 2027 年：5 月 16 日。", "عيد العنصرة، بعد 49 يومًا من عيد الفصح. في عام 2027: 16 مايو.";
    pack_catholic_trinity_title: "Trinity Sunday", "Santíssima Trindade", "Santísima Trinidad", "Троицкое воскресенье", "三一主日", "الثالوث الأحد";
    pack_catholic_trinity_desc: "Trinity Sunday, 56 days after Easter. In 2027: May 23.", "Santíssima Trindade, 56 dias após a Páscoa. Em 2027: 23 de maio.", "Santísima Trinidad, 56 días después de la Pascua. En 2027: 23 de mayo.", "Троица, 56-й день после Пасхи. В 2027 году: 23 мая.", "圣三一主日，复活节后 56 天。 2027 年：5 月 23 日。", "أحد الثالوث، بعد 56 يومًا من عيد الفصح. في عام 2027: 23 مايو.";
    pack_catholic_corpus_christi_title: "Corpus Christi", "Corpus Christi", "Corpus Christi", "Корпус-Кристи", "科珀斯克里斯蒂", "كوربوس كريستي";
    pack_catholic_corpus_christi_desc: "Corpus Christi, 60 days after Easter. In 2027: May 27.", "Corpus Christi, 60 dias após a Páscoa. Em 2027: 27 de maio.", "Corpus Christi, 60 días después de la Pascua. En 2027: 27 de mayo.", "Корпус-Кристи, 60 дней после Пасхи. В 2027 году: 27 мая.", "科珀斯克里斯蒂，复活节后 60 天。 2027 年：5 月 27 日。", "عيد القربان، بعد 60 يومًا من عيد الفصح. في عام 2027: 27 مايو.";
    pack_orthodox_circumcision_title: "Circumcision of Christ and St. Basil the Great", "Circuncisão de Cristo e São Basílio Magno", "Circuncisión de Cristo y San Basilio el Grande", "Обрезание Христа и святителя Василия Великого", "基督和圣巴西尔大帝的割礼", "ختان المسيح والقديس باسيليوس الكبير";
    pack_orthodox_circumcision_desc: "Fixed feast in the Julian calendar (January 1). Gregorian date: January 14; in 2027: January 14.", "Festa fixa no calendário juliano (1º de janeiro). Data gregoriana: 14 de janeiro; em 2027: 14 de janeiro.", "Fiesta fija en el calendario juliano (1 de enero). Fecha gregoriana: 14 de enero; en 2027: 14 de enero.", "Исправлен праздник по юлианскому календарю (1 января). Григорианская дата: 14 января; в 2027 году: 14 января.", "固定的儒略历节日（1 月 1 日）。公历日期：1月14日； 2027 年：1 月 14 日。", "عيد ثابت في التقويم اليولياني (1 يناير). التاريخ الميلادي: 14 يناير؛ في عام 2027: 14 يناير.";
    pack_orthodox_theophany_title: "Theophany (Baptism of the Lord)", "Teofania (Batismo do Senhor)", "Teofanía (Bautismo del Señor)", "Богоявление (Крещение Господне)", "神显（主的洗礼）", "ظهور الغطاس (معمودية الرب)";
    pack_orthodox_theophany_desc: "Fixed feast in the Julian calendar (January 6), celebrating the Baptism of Christ. Gregorian date: January 19; in 2027: January 19.", "Festa fixa no calendário juliano (6 de janeiro), que celebra o Batismo de Cristo. Data gregoriana: 19 de janeiro; em 2027: 19 de janeiro.", "Fiesta fija en el calendario juliano (6 de enero), que celebra el Bautismo de Cristo. Fecha gregoriana: 19 de enero; en 2027: 19 de enero.", "Исправлен праздник по юлианскому календарю (6 января), посвященный Крещению Христову. Дата по григорианскому календарю: 19 января; в 2027 году: 19 января.", "在儒略历（1 月 6 日）固定节日，庆祝基督的洗礼。公历日期：1月19日； 2027 年：1 月 19 日。", "عيد ثابت في التقويم اليولياني (6 يناير)، يحتفل فيه بمعمودية المسيح. التاريخ الميلادي: 19 يناير؛ في عام 2027: 19 يناير.";
    pack_orthodox_meeting_title: "Meeting of the Lord in the Temple", "Apresentação do Senhor no Templo", "Presentación del Señor en el Templo", "Встреча Господа в Храме", "在圣殿里与主相会", "لقاء الرب في الهيكل";
    pack_orthodox_meeting_desc: "Fixed feast in the Julian calendar (February 2). Gregorian date: February 15; in 2027: February 15.", "Festa fixa no calendário juliano (2 de fevereiro). Data gregoriana: 15 de fevereiro; em 2027: 15 de fevereiro.", "Fiesta fija en el calendario juliano (2 de febrero). Fecha gregoriana: 15 de febrero; en 2027: 15 de febrero.", "Исправлен праздник по юлианскому календарю (2 февраля). Григорианская дата: 15 февраля; в 2027 году: 15 февраля.", "固定的儒略历节日（2 月 2 日）。公历日期：2月15日； 2027 年：2 月 15 日。", "عيد ثابت في التقويم اليولياني (2 فبراير). التاريخ الميلادي: 15 فبراير؛ في عام 2027: 15 فبراير.";
    pack_orthodox_annunciation_title: "Annunciation of the Most Holy Theotokos", "Anunciação da Santíssima Mãe de Deus", "Anunciación de la Santísima Madre de Dios", "Благовещение Пресвятой Богородицы", "至圣圣母报喜", "بشارة والدة الإله المقدسة";
    pack_orthodox_annunciation_desc: "Fixed feast in the Julian calendar (March 25). Gregorian date: April 7; in 2027: April 7.", "Festa fixa no calendário juliano (25 de março). Data gregoriana: 7 de abril; em 2027: 7 de abril.", "Fiesta fija en el calendario juliano (25 de marzo). Fecha gregoriana: 7 de abril; en 2027: 7 de abril.", "Исправлен праздник по юлианскому календарю (25 марта). Григорианская дата: 7 апреля; в 2027 году: 7 апреля.", "固定的儒略历节日（3 月 25 日）。公历日期：4月7日； 2027 年：4 月 7 日。", "العيد الثابت في التقويم اليولياني (25 مارس). التاريخ الميلادي: 7 أبريل؛ في عام 2027: 7 أبريل.";
    pack_orthodox_john_baptist_title: "Nativity of St. John the Baptist", "Natividade de São João Batista", "Natividad de San Juan Bautista", "Рождество Иоанна Предтечи", "施洗者圣约翰的诞生", "ميلاد القديس يوحنا المعمدان";
    pack_orthodox_john_baptist_desc: "Fixed feast in the Julian calendar (June 24). Gregorian date: July 7; in 2027: July 7.", "Festa fixa no calendário juliano (24 de junho). Data gregoriana: 7 de julho; em 2027: 7 de julho.", "Fiesta fija en el calendario juliano (24 de junio). Fecha gregoriana: 7 de julio; en 2027: 7 de julio.", "Исправлен праздник по юлианскому календарю (24 июня). Григорианская дата: 7 июля; в 2027 году: 7 июля.", "固定的儒略历节日（6 月 24 日）。公历日期：7 月 7 日； 2027 年：7 月 7 日。", "العيد الثابت في التقويم اليولياني (24 يونيو). التاريخ الميلادي: 7 يوليو؛ في عام 2027: 7 يوليو.";
    pack_orthodox_peter_paul_title: "Saints Peter and Paul", "São Pedro e São Paulo", "Santos Pedro y Pablo", "Святые Петр и Павел", "圣徒彼得和保罗", "القديسين بطرس وبولس";
    pack_orthodox_peter_paul_desc: "Fixed feast in the Julian calendar (June 29). Gregorian date: July 12; in 2027: July 12.", "Festa fixa no calendário juliano (29 de junho). Data gregoriana: 12 de julho; em 2027: 12 de julho.", "Fiesta fija en el calendario juliano (29 de junio). Fecha gregoriana: 12 de julio; en 2027: 12 de julio.", "Исправлен праздник по юлианскому календарю (29 июня). Григорианская дата: 12 июля; в 2027 году: 12 июля.", "固定的儒略历节日（6 月 29 日）。公历日期：7月12日； 2027 年：7 月 12 日。", "العيد الثابت في التقويم اليولياني (29 يونيو). التاريخ الميلادي: 12 يوليو؛ في عام 2027: 12 يوليو.";
    pack_orthodox_transfiguration_title: "Transfiguration of the Lord", "Transfiguração do Senhor", "Transfiguración del Señor", "Преображение Господне", "主的变化", "تجلي الرب";
    pack_orthodox_transfiguration_desc: "Fixed feast in the Julian calendar (August 6). Gregorian date: August 19; in 2027: August 19.", "Festa fixa no calendário juliano (6 de agosto). Data gregoriana: 19 de agosto; em 2027: 19 de agosto.", "Fiesta fija en el calendario juliano (6 de agosto). Fecha gregoriana: 19 de agosto; en 2027: 19 de agosto.", "Исправлен праздник по юлианскому календарю (6 августа). Григорианская дата: 19 августа; в 2027 году: 19 августа.", "固定的儒略历节日（8 月 6 日）。公历日期：8 月 19 日； 2027 年：8 月 19 日。", "العيد الثابت في التقويم اليولياني (6 أغسطس). التاريخ الميلادي: 19 أغسطس؛ في عام 2027: 19 أغسطس.";
    pack_orthodox_dormition_title: "Dormition of the Most Holy Theotokos", "Dormição da Santíssima Mãe de Deus", "Dormición de la Santísima Madre de Dios", "Успение Пресвятой Богородицы", "最神圣的圣母安息", "رقاد والدة الإله المقدسة";
    pack_orthodox_dormition_desc: "Fixed feast in the Julian calendar (August 15). Gregorian date: August 28; in 2027: August 28.", "Festa fixa no calendário juliano (15 de agosto). Data gregoriana: 28 de agosto; em 2027: 28 de agosto.", "Fiesta fija en el calendario juliano (15 de agosto). Fecha gregoriana: 28 de agosto; en 2027: 28 de agosto.", "Исправлен праздник по юлианскому календарю (15 августа). Григорианская дата: 28 августа; в 2027 году: 28 августа.", "固定的儒略历节日（8 月 15 日）。公历日期：8月28日； 2027 年：8 月 28 日。", "العيد الثابت في التقويم اليولياني (15 أغسطس). التاريخ الميلادي: 28 أغسطس؛ في عام 2027: 28 أغسطس.";
    pack_orthodox_nativity_theotokos_title: "Nativity of the Most Holy Theotokos", "Natividade da Santíssima Mãe de Deus", "Natividad de la Santísima Madre de Dios", "Рождество Пресвятой Богородицы", "最神圣的圣母的诞生", "ميلاد والدة الإله المقدسة";
    pack_orthodox_nativity_theotokos_desc: "Fixed feast in the Julian calendar (September 8). Gregorian date: September 21; in 2027: September 21.", "Festa fixa no calendário juliano (8 de setembro). Data gregoriana: 21 de setembro; em 2027: 21 de setembro.", "Fiesta fija en el calendario juliano (8 de septiembre). Fecha gregoriana: 21 de septiembre; en 2027: 21 de septiembre.", "Исправлен праздник по юлианскому календарю (8 сентября). Григорианская дата: 21 сентября; в 2027 году: 21 сентября.", "固定的儒略历节日（9 月 8 日）。公历日期：9月21日； 2027 年：9 月 21 日。", "العيد الثابت في التقويم اليولياني (8 سبتمبر). التاريخ الميلادي: 21 سبتمبر؛ في عام 2027: 21 سبتمبر.";
    pack_orthodox_cross_title: "Exaltation of the Holy Cross", "Exaltação da Santa Cruz", "Exaltación de la Santa Cruz", "Воздвижение Святого Креста", "崇高圣十字", "تمجيد الصليب المقدس";
    pack_orthodox_cross_desc: "Fixed feast in the Julian calendar (September 14). Gregorian date: September 27; in 2027: September 27.", "Festa fixa no calendário juliano (14 de setembro). Data gregoriana: 27 de setembro; em 2027: 27 de setembro.", "Fiesta fija en el calendario juliano (14 de septiembre). Fecha gregoriana: 27 de septiembre; en 2027: 27 de septiembre.", "Исправлен праздник по юлианскому календарю (14 сентября). Григорианская дата: 27 сентября; в 2027 году: 27 сентября.", "固定的儒略历节日（9 月 14 日）。公历日期：9月27日； 2027 年：9 月 27 日。", "العيد الثابت في التقويم اليولياني (14 سبتمبر). التاريخ الميلادي: 27 سبتمبر؛ في عام 2027: 27 سبتمبر.";
    pack_orthodox_entry_theotokos_title: "Entry of the Most Holy Theotokos into the Temple", "Entrada da Santíssima Mãe de Deus no Templo", "Entrada de la Santísima Madre de Dios en el Templo", "Введение во храм Пресвятой Богородицы", "最神圣的圣母进入圣殿", "دخول والدة الإله المقدسة إلى الهيكل";
    pack_orthodox_entry_theotokos_desc: "Fixed feast in the Julian calendar (November 21). Gregorian date: December 4; in 2027: December 4.", "Festa fixa no calendário juliano (21 de novembro). Data gregoriana: 4 de dezembro; em 2027: 4 de dezembro.", "Fiesta fija en el calendario juliano (21 de noviembre). Fecha gregoriana: 4 de diciembre; en 2027: 4 de diciembre.", "Исправлен праздник по юлианскому календарю (21 ноября). Григорианская дата: 4 декабря; в 2027 году: 4 декабря.", "固定的儒略历节日（11 月 21 日）。公历日期：12月4日； 2027 年：12 月 4 日。", "عيد ثابت في التقويم اليولياني (21 نوفمبر). التاريخ الميلادي: 4 ديسمبر؛ في عام 2027: 4 ديسمبر.";
    pack_orthodox_christmas_title: "Nativity of Christ (Christmas)", "Natividade de Cristo (Natal)", "Natividad de Cristo (Navidad)", "Рождество Христово (Рождество)", "基督诞生（圣诞节）", "ميلاد المسيح (عيد الميلاد)";
    pack_orthodox_christmas_desc: "Fixed feast in the Julian calendar (December 25). Gregorian date: January 7; in 2027: January 7.", "Festa fixa no calendário juliano (25 de dezembro). Data gregoriana: 7 de janeiro; em 2027: 7 de janeiro.", "Fiesta fija en el calendario juliano (25 de diciembre). Fecha gregoriana: 7 de enero; en 2027: 7 de enero.", "Исправлен праздник по юлианскому календарю (25 декабря). Григорианская дата: 7 января; в 2027 году: 7 января.", "固定的儒略历节日（12 月 25 日）。公历日期：1月7日； 2027 年：1 月 7 日。", "العيد الثابت في التقويم اليولياني (25 ديسمبر). التاريخ الميلادي: 7 يناير؛ في عام 2027: 7 يناير.";
    pack_us_newyear_title: "New Year's Day", "Ano Novo", "Año Nuevo", "Новый год", "元旦", "يوم رأس السنة";
    pack_us_newyear_desc: "Federal holiday on January 1.", "Feriado federal em 1º de janeiro.", "Día festivo federal el 1 de enero.", "Федеральный праздник 1 января.", "1 月 1 日的联邦假日。", "عطلة فيدرالية في 1 يناير.";
    pack_us_mlk_title: "Martin Luther King Jr. Day", "Dia de Martin Luther King Jr.", "Día de Martin Luther King Jr.", "День Мартина Лютера Кинга-младшего", "马丁·路德·金纪念日", "يوم مارتن لوثر كينغ جونيور";
    pack_us_mlk_desc: "Federal holiday on the third Monday of January.", "Feriado federal na terceira segunda-feira de janeiro.", "Día festivo federal el tercer lunes de enero.", "Федеральный праздник в третий понедельник января.", "1 月第三个星期一的联邦假日。", "عطلة فيدرالية في يوم الاثنين الثالث من يناير.";
    pack_us_presidents_title: "Presidents' Day (Washington's Birthday)", "Dia dos Presidentes (Aniversário de Washington)", "Día de los Presidentes (Cumpleaños de Washington)", "День президентов (день рождения Вашингтона)", "总统日（华盛顿诞辰）", "يوم الرؤساء (عيد ميلاد واشنطن)";
    pack_us_presidents_desc: "Federal holiday on the third Monday of February, honoring George Washington.", "Feriado federal na terceira segunda-feira de fevereiro, em homenagem a George Washington.", "Día festivo federal el tercer lunes de febrero, en honor a George Washington.", "Федеральный праздник в третий понедельник февраля в честь Джорджа Вашингтона.", "2 月第三个星期一，纪念乔治·华盛顿的联邦假日。", "عطلة فيدرالية في يوم الاثنين الثالث من فبراير تكريماً لجورج واشنطن.";
    pack_us_memorial_title: "Memorial Day", "Memorial Day", "Memorial Day", "День поминовения", "阵亡将士纪念日", "يوم الذكرى";
    pack_us_memorial_desc: "Federal holiday on the last Monday of May, honoring fallen U.S. military personnel.", "Feriado federal na última segunda-feira de maio, em homenagem aos militares norte-americanos mortos em serviço.", "Día festivo federal el último lunes de mayo, en honor a los militares estadounidenses caídos.", "Федеральный праздник в последний понедельник мая в память о погибших военнослужащих США.", "5 月最后一个星期一，纪念阵亡美国军人的联邦假日。", "عطلة فيدرالية في يوم الاثنين الأخير من مايو تكريماً للعسكريين الأمريكيين الذين سقطوا.";
    pack_us_juneteenth_title: "Juneteenth National Independence Day", "Juneteenth (Dia Nacional da Independência)", "Juneteenth (Día Nacional de la Independencia)", "Джунтинс (Национальный день независимости)", "六月节（国家独立日）", "جونتينث (يوم الاستقلال الوطني)";
    pack_us_juneteenth_desc: "Federal holiday on June 19, commemorating the end of slavery in the United States.", "Feriado federal em 19 de junho, em memória do fim da escravidão nos Estados Unidos.", "Día festivo federal el 19 de junio, en conmemoración del fin de la esclavitud en Estados Unidos.", "Федеральный праздник 19 июня в память об отмене рабства в США.", "6 月 19 日的联邦假日，纪念美国废除奴隶制。", "عطلة فيدرالية في 19 يونيو إحياءً لذكرى إنهاء العبودية في الولايات المتحدة.";
    pack_us_independence_title: "Independence Day", "Dia da Independência", "Día de la Independencia", "День независимости", "独立日", "يوم الاستقلال";
    pack_us_independence_desc: "Federal holiday on July 4.", "Feriado federal em 4 de julho.", "Día festivo federal el 4 de julio.", "Федеральный праздник 4 июля.", "7 月 4 日的联邦假日。", "عطلة فيدرالية في 4 يوليو.";
    pack_us_labor_title: "Labor Day", "Dia do Trabalho", "Día del Trabajo", "День труда", "劳动节", "عيد العمال";
    pack_us_labor_desc: "Federal holiday on the first Monday of September.", "Feriado federal na primeira segunda-feira de setembro.", "Día festivo federal el primer lunes de septiembre.", "Федеральный праздник в первый понедельник сентября.", "9 月第一个星期一的联邦假日。", "عطلة فيدرالية في يوم الاثنين الأول من سبتمبر.";
    pack_us_columbus_title: "Columbus Day", "Dia de Colombo", "Día de la Raza", "День Колумба", "哥伦布日", "يوم كولومبوس";
    pack_us_columbus_desc: "Federal holiday on the second Monday of October.", "Feriado federal na segunda segunda-feira de outubro.", "Día festivo federal el segundo lunes de octubre.", "Федеральный праздник во второй понедельник октября.", "10 月第二个星期一的联邦假日。", "عطلة فيدرالية في يوم الاثنين الثاني من أكتوبر.";
    pack_us_veterans_title: "Veterans Day", "Dia dos Veteranos", "Día de los Veteranos", "День ветеранов", "退伍军人节", "يوم المحاربين القدامى";
    pack_us_veterans_desc: "Federal holiday on November 11, honoring U.S. military veterans.", "Feriado federal em 11 de novembro, em homenagem aos veteranos militares dos Estados Unidos.", "Día festivo federal el 11 de noviembre, en honor a los veteranos militares de Estados Unidos.", "Федеральный праздник 11 ноября в честь ветеранов вооружённых сил США.", "11 月 11 日，向美国退伍军人致敬的联邦假日。", "عطلة فيدرالية في 11 نوفمبر تكريماً للمحاربين القدامى الأمريكيين.";
    pack_us_thanksgiving_title: "Thanksgiving Day", "Dia de Ação de Graças", "Día de Acción de Gracias", "День благодарения", "感恩节", "عيد الشكر";
    pack_us_thanksgiving_desc: "Federal holiday on the fourth Thursday of November.", "Feriado federal na quarta quinta-feira de novembro.", "Día festivo federal el cuarto jueves de noviembre.", "Федеральный праздник в четвёртый четверг ноября.", "11 月第四个星期四的联邦假日。", "عطلة فيدرالية في يوم الخميس الرابع من نوفمبر.";
    pack_us_christmas_title: "Christmas Day", "Natal", "Navidad", "Рождество", "圣诞节", "عيد الميلاد";
    pack_us_christmas_desc: "Federal holiday on December 25.", "Feriado federal em 25 de dezembro.", "Día festivo federal el 25 de diciembre.", "Федеральный праздник 25 декабря.", "12 月 25 日的联邦假日。", "عطلة فيدرالية في 25 ديسمبر.";
    pack_orthodox_forgiveness_title: "Forgiveness Sunday (Cheesefare Sunday)", "Domingo do Perdão", "Domingo del Perdón", "Прощеное воскресенье (Сырное воскресенье)", "宽恕周日（奶酪周日）", "يوم الغفران (أحد الجبن)";
    pack_orthodox_forgiveness_desc: "Movable feast calculated from Orthodox Easter: 49 days before Pascha. In 2027: March 14.", "Festa móvel calculada a partir da Páscoa ortodoxa: 49 dias antes da Páscoa. Em 2027: 14 de março.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 49 días antes de la Pascua. En 2027: 14 de marzo.", "Передвижной праздник отсчитывается от православной Пасхи: за 49 дней до Пасхи. В 2027 году: 14 марта.", "移动节日从东正教复活节计算：逾越节前 49 天。 2027 年：3 月 14 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: 49 يومًا قبل الفصح. في عام 2027: 14 مارس.";
    pack_orthodox_clean_monday_title: "Clean Monday (Start of Great Lent)", "Segunda-feira Limpa (Início da Grande Quaresma)", "Lunes Limpio (Inicio de la Gran Cuaresma)", "Чистый понедельник (начало Великого поста)", "清洁星期一（大斋节开始）", "الاثنين النظيف (بداية الصوم الكبير)";
    pack_orthodox_clean_monday_desc: "Movable feast calculated from Orthodox Easter: 48 days before Pascha. In 2027: March 15.", "Festa móvel calculada a partir da Páscoa ortodoxa: 48 dias antes da Páscoa. Em 2027: 15 de março.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 48 días antes de la Pascua. En 2027: 15 de marzo.", "Передвижной праздник отсчитывается от православной Пасхи: за 48 дней до Пасхи. В 2027 году: 15 марта.", "移动节日从东正教复活节计算：逾越节前48天。 2027 年：3 月 15 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: 48 يومًا قبل الفصح. في عام 2027: 15 مارس.";
    pack_orthodox_orthodoxy_title: "Sunday of Orthodoxy", "Domingo da Ortodoxia", "Domingo de la Ortodoxia", "Воскресенье православия", "东正教星期日", "أحد الأرثوذكسية";
    pack_orthodox_orthodoxy_desc: "Movable feast calculated from Orthodox Easter: 42 days before Pascha. In 2027: March 21.", "Festa móvel calculada a partir da Páscoa ortodoxa: 42 dias antes da Páscoa. Em 2027: 21 de março.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 42 días antes de la Pascua. En 2027: 21 de marzo.", "Передвижной праздник отсчитывается от православной Пасхи: за 42 дня до Пасхи. В 2027 году: 21 марта.", "移动节日从东正教复活节计算：逾越节前 42 天。 2027 年：3 月 21 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: 42 يومًا قبل الفصح. في عام 2027: 21 مارس.";
    pack_orthodox_palm_title: "Palm Sunday (Entry into Jerusalem)", "Domingo de Ramos (Entrada em Jerusalém)", "Domingo de Ramos (Entrada en Jerusalén)", "Вербное воскресенье (Вход в Иерусалим)", "棕枝主日（进入耶路撒冷）", "أحد الشعانين (الدخول إلى القدس)";
    pack_orthodox_palm_desc: "Movable feast calculated from Orthodox Easter: 7 days before Pascha. In 2027: April 25.", "Festa móvel calculada a partir da Páscoa ortodoxa: 7 dias antes da Páscoa. Em 2027: 25 de abril.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 7 días antes de la Pascua. En 2027: 25 de abril.", "Передвижной праздник отсчитывается от православной Пасхи: за 7 дней до Пасхи. В 2027 году: 25 апреля.", "移动节日从东正教复活节计算：逾越节前7天。 2027 年：4 月 25 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: 7 أيام قبل الفصح. في عام 2027: 25 أبريل.";
    pack_orthodox_holy_thursday_title: "Holy Thursday (Mystical Supper)", "Quinta-feira Santa (Santa Ceia Mística)", "Jueves Santo (Cena Mística)", "Великий четверг (Таинственная вечеря)", "圣周四（神秘晚餐）", "خميس الأسرار (العشاء السري)";
    pack_orthodox_holy_thursday_desc: "Movable feast calculated from Orthodox Easter: 3 days before Pascha. In 2027: April 29.", "Festa móvel calculada a partir da Páscoa ortodoxa: 3 dias antes da Páscoa. Em 2027: 29 de abril.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 3 días antes de la Pascua. En 2027: 29 de abril.", "Передвижной праздник отсчитывается от православной Пасхи: за 3 дня до Пасхи. В 2027 году: 29 апреля.", "移动节日从东正教复活节计算：逾越节前3天。 2027 年：4 月 29 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: قبل الفصح بثلاثة أيام. في عام 2027: 29 أبريل.";
    pack_orthodox_great_friday_title: "Great Friday", "Sexta-feira da Paixão (Grande Sexta)", "Viernes Santo (Gran Viernes)", "Великая пятница", "圣周五", "الجمعة العظيمة";
    pack_orthodox_great_friday_desc: "Movable feast calculated from Orthodox Easter: 2 days before Pascha. In 2027: April 30.", "Festa móvel calculada a partir da Páscoa ortodoxa: 2 dias antes da Páscoa. Em 2027: 30 de abril.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 2 días antes de la Pascua. En 2027: 30 de abril.", "Передвижной праздник отсчитывается от православной Пасхи: за 2 дня до Пасхи. В 2027 году: 30 апреля.", "移动节日从东正教复活节计算：逾越节前 2 天。 2027 年：4 月 30 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: قبل الفصح بيومين. في عام 2027: 30 أبريل.";
    pack_orthodox_great_saturday_title: "Great Saturday", "Sábado Santo (Grande Sábado)", "Sábado Santo (Gran Sábado)", "Великая суббота", "圣周六", "السبت العظيم";
    pack_orthodox_great_saturday_desc: "Movable feast calculated from Orthodox Easter: 1 day before Pascha. In 2027: May 1.", "Festa móvel calculada a partir da Páscoa ortodoxa: 1 dia antes da Páscoa. Em 2027: 1º de maio.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 1 día antes de la Pascua. En 2027: 1 de mayo.", "Передвижной праздник отсчитывается от православной Пасхи: за 1 день до Пасхи. В 2027 году: 1 мая.", "移动节日从东正教复活节计算：逾越节前 1 天。 2027 年：5 月 1 日。", "العيد المتنقل يحسب من عيد الفصح الأرثوذكسي: قبل يوم واحد من عيد الفصح. في عام 2027: 1 مايو.";
    pack_orthodox_pascha_title: "Pascha (Resurrection of Christ)", "Páscoa Ortodoxa (Ressurreição de Cristo)", "Pascua Ortodoxa (Resurrección de Cristo)", "Пасха (Воскресение Христово)", "逾越节（基督复活）", "الفصح (قيامة المسيح)";
    pack_orthodox_pascha_desc: "Resurrection of the Lord, the movable center of the Orthodox liturgical year, calculated by the Julian computus. In 2027: May 2.", "Ressurreição do Senhor, centro móvel do ano litúrgico ortodoxo, calculado pelo computus juliano. Em 2027: 2 de maio.", "Resurrección del Señor, centro móvil del año litúrgico ortodoxo, calculado por el cómputo juliano. En 2027: 2 de mayo.", "Воскресение Господне, подвижный центр православного литургического года, исчисляемый по юлианскому исчислению. В 2027 году: 2 мая.", "主的复活，东正教礼拜年的可移动中心，由朱利安计算法计算。 2027 年：5 月 2 日。", "قيامة الرب، المركز المتحرك للسنة الليتورجية الأرثوذكسية، المحسوبة بالحساب اليولياني. في عام 2027: 2 مايو.";
    pack_orthodox_thomas_title: "St. Thomas Sunday (Antipascha)", "Domingo de São Tomé (Antipascha)", "Domingo de Santo Tomás (Antipascha)", "Фоминое воскресенье (Антипасха)", "圣托马斯周日（Antipascha）", "سانت توماس الأحد (أنتيباشا)";
    pack_orthodox_thomas_desc: "Movable feast calculated from Orthodox Easter: 7 days after Pascha. In 2027: May 9.", "Festa móvel calculada a partir da Páscoa ortodoxa: 7 dias após a Páscoa. Em 2027: 9 de maio.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 7 días después de la Pascua. En 2027: 9 de mayo.", "Передвижной праздник отсчитывается от православной Пасхи: через 7 дней после Пасхи. В 2027 году: 9 мая.", "活动节日从东正教复活节计算：逾越节后 7 天。 2027 年：5 月 9 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: 7 أيام بعد الفصح. في عام 2027: 9 مايو.";
    pack_orthodox_ascension_title: "Ascension of the Lord", "Ascensão do Senhor", "Ascensión del Señor", "Вознесение Господне", "主的升天", "صعود الرب";
    pack_orthodox_ascension_desc: "Movable feast calculated from Orthodox Easter: 39 days after Pascha (always a Thursday). In 2027: June 10.", "Festa móvel calculada a partir da Páscoa ortodoxa: 39 dias após a Páscoa (sempre em uma quinta-feira). Em 2027: 10 de junho.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 39 días después de la Pascua (siempre en jueves). En 2027: 10 de junio.", "Передвижной праздник отсчитывается от православной Пасхи: через 39 дней после Пасхи (всегда четверг). В 2027 году: 10 июня.", "活动节日从东正教复活节计算：逾越节后 39 天（始终是星期四）。 2027 年：6 月 10 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: 39 يومًا بعد الفصح (دائمًا يوم خميس). في عام 2027: 10 يونيو.";
    pack_orthodox_pentecost_title: "Pentecost (Holy Trinity)", "Pentecostes (Santíssima Trindade)", "Pentecostés (Santísima Trinidad)", "Пятидесятница (Святая Троица)", "五旬节（圣三一）", "العنصرة (الثالوث الأقدس)";
    pack_orthodox_pentecost_desc: "Movable feast calculated from Orthodox Easter: 49 days after Pascha. In 2027: June 20.", "Festa móvel calculada a partir da Páscoa ortodoxa: 49 dias após a Páscoa. Em 2027: 20 de junho.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 49 días después de la Pascua. En 2027: 20 de junio.", "Передвижной праздник отсчитывается от православной Пасхи: 49 дней после Пасхи. В 2027 году: 20 июня.", "移动节日从东正教复活节计算：逾越节后 49 天。 2027 年：6 月 20 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: 49 يومًا بعد الفصح. في عام 2027: 20 يونيو.";
    pack_orthodox_all_saints_title: "All Saints Sunday", "Domingo de Todos os Santos", "Domingo de Todos los Santos", "Всехсвятское воскресенье", "诸圣周日", "جميع القديسين الأحد";
    pack_orthodox_all_saints_desc: "Movable feast calculated from Orthodox Easter: 56 days after Pascha. In 2027: June 27.", "Festa móvel calculada a partir da Páscoa ortodoxa: 56 dias após a Páscoa. Em 2027: 27 de junho.", "Fiesta móvil calculada a partir de la Pascua ortodoxa: 56 días después de la Pascua. En 2027: 27 de junio.", "Передвижной праздник отсчитывается от православной Пасхи: 56 дней после Пасхи. В 2027 году: 27 июня.", "移动节日从东正教复活节计算：逾越节后 56 天。 2027 年：6 月 27 日。", "العيد المنقول المحسوب من عيد الفصح الأرثوذكسي: 56 يومًا بعد الفصح. في عام 2027: 27 يونيو.";

    // ----- Free Games -----
    free_games_title: "Free Games", "Jogos Grátis", "Juegos Gratis", "Бесплатные игры", "免费游戏", "ألعاب مجانية";
    free_games_subtitle: "Free games, early access and key giveaways from Epic Games, Steam, GOG and other stores.", "Jogos grátis, acesso antecipado e sorteios de chaves da Epic Games, Steam, GOG e outras lojas.", "Juegos gratis, acceso anticipado y sorteos de claves de Epic Games, Steam, GOG y otras tiendas.", "Бесплатные игры, ранний доступ и раздача ключей от Epic Games, Steam, GOG и других магазинов.", "来自 Epic Games、Steam、GOG 和其他商店的免费游戏、抢先体验和关键赠品。", "ألعاب مجانية ووصول مبكر وهدايا رئيسية من Epic Games وSteam وGOG ومتاجر أخرى.";
    free_games_alerts_title: "Free game alerts", "Alertas de jogos grátis", "Alertas de juegos gratis", "Оповещения о бесплатных играх", "免费游戏提醒", "تنبيهات الألعاب المجانية";
    free_games_alerts_on: "Free game alerts enabled. Current offers were recorded and you will be alerted when a new one appears.", "Alertas de jogos grátis ativados. As ofertas atuais foram registradas e você será avisado quando uma nova aparecer.", "Alertas de juegos gratis activados. Las ofertas actuales quedaron registradas y te avisaremos cuando aparezca una nueva.", "Оповещения о бесплатных играх включены. Текущие предложения сохранены, и вы получите уведомление, когда появится новое.", "免费游戏提醒已开启。当前优惠已记录，出现新优惠时会通知您。", "تم تمكين تنبيهات الألعاب المجانية. تم تسجيل العروض الحالية وسيتم تنبيهك عند ظهور عرض جديد.";
    free_games_alerts_off: "Free game alerts disabled.", "Alertas de jogos grátis desativados.", "Alertas de juegos gratis desactivados.", "Оповещения о бесплатных играх отключены.", "免费游戏提醒已关闭。", "تم تعطيل تنبيهات الألعاب المجانية.";
    free_games_last_checked_info: "Offers are checked automatically every 15 minutes while the app is running, including in the background.\n\nSources: GamerPower, the official Epic Games Store feed and Lenovo Game Key Drops. Claiming may require a free account on the store.", "As ofertas são verificadas automaticamente a cada 15 minutos enquanto o app estiver rodando, inclusive em segundo plano.\n\nFontes: GamerPower, o feed oficial da Epic Games Store e os Game Key Drops da Lenovo. Resgatar pode exigir uma conta gratuita na loja.", "Las ofertas se comprueban automáticamente cada 15 minutos mientras la app esté abierta, incluso en segundo plano.\n\nFuentes: GamerPower, el feed oficial de Epic Games Store y los Game Key Drops de Lenovo. Canjear puede requerir una cuenta gratuita en la tienda.", "Предложения проверяются автоматически каждые 15 минут, пока приложение работает, в том числе в фоновом режиме.\n\nИсточники: GamerPower, официальный канал Epic Games Store и Lenovo Game Key Drops. Для получения может потребоваться бесплатный аккаунт в магазине.", "应用运行时（包括在后台），每 15 分钟自动检查一次优惠。\n\n来源：GamerPower、官方 Epic Games Store 源和 Lenovo Game Key Drops。领取可能需要商店的免费帐户。", "يتم فحص العروض تلقائياً كل 15 دقيقة أثناء تشغيل التطبيق، بما في ذلك في الخلفية.\n\nالمصادر: GamerPower، وموجز Epic Games Store الرسمي وLenovo Game Key Drops. قد تتطلب المطالبة حسابًا مجانيًا في المتجر.";
    free_games_refresh: "Refresh", "Atualizar", "Actualizar", "Обновить", "刷新", "ينعش";
    free_games_refreshing: "Checking...", "Verificando...", "Comprobando...", "Проверка...", "检查...", "جارٍ التحقق...";
    free_games_last_checked: "Last checked", "Última verificação", "Última comprobación", "Последняя проверка", "最后检查", "آخر فحص";
    free_games_never_checked: "Not checked yet", "Ainda não verificado", "Aún no comprobado", "Еще не проверено", "尚未检查", "لم يتم التحقق بعد";
    free_games_fetch_failed: "Could not check for free games right now. The app will try again automatically.", "Não foi possível verificar os jogos grátis agora. O app vai tentar de novo automaticamente.", "No se pudieron comprobar los juegos gratis ahora. La app lo intentará de nuevo automáticamente.", "Не удалось проверить наличие бесплатных игр. Приложение автоматически повторит попытку.", "目前无法检查免费游戏。该应用程序将自动重试。", "تعذر التحقق من وجود ألعاب مجانية في الوقت الحالي. سيحاول التطبيق مرة أخرى تلقائيًا.";
    free_games_active_section: "ACTIVE OFFERS", "OFERTAS ATIVAS", "OFERTAS ACTIVAS", "АКТИВНЫЕ ПРЕДЛОЖЕНИЯ", "进行中的优惠", "العروض النشطة";
    free_games_upcoming_section: "UPCOMING", "EM BREVE", "PRÓXIMAMENTE", "ПРЕДСТОЯЩИЕ", "即将到来", "القادمة";
    free_games_empty_title: "No free offers right now", "Nenhuma oferta grátis no momento", "No hay ofertas gratis ahora", "Сейчас бесплатных предложений нет.", "目前没有免费优惠", "لا توجد عروض مجانية في الوقت الحالي";
    free_games_empty_body: "When a store gives away a game, early access or key, it will show up here. You can also click Refresh to check again.", "Quando uma loja liberar um jogo, acesso antecipado ou chave, ele aparece aqui. Você também pode clicar em Atualizar para verificar de novo.", "Cuando una tienda regale un juego, acceso anticipado o clave, aparecerá aquí. También puedes hacer clic en Actualizar para comprobar de nuevo.", "Когда магазин раздает игру, ранний доступ или ключ, это отображается здесь. Вы также можете нажать «Обновить», чтобы проверить еще раз.", "当商店赠送游戏、抢先体验或密钥时，它会显示在此处。您也可以点击“刷新”再次查看。", "عندما يمنح أحد المتاجر لعبة أو وصولًا مبكرًا أو مفتاحًا، فسوف يظهر هنا. يمكنك أيضًا النقر فوق \"تحديث\" للتحقق مرة أخرى.";
    free_games_loading: "Checking offers...", "Verificando ofertas...", "Comprobando ofertas...", "Проверяю предложения...", "检查优惠...", "التحقق من العروض...";
    free_games_load_hint: "The first check may take a few seconds.", "A primeira verificação pode levar alguns segundos.", "La primera comprobación puede tardar unos segundos.", "Первая проверка может занять несколько секунд.", "第一次检查可能需要几秒钟。", "قد يستغرق الفحص الأول بضع ثوان.";
    free_games_open_offer: "Redeem", "Resgatar", "Canjear", "Получить", "领取", "استلام";
    free_games_free_label: "FREE", "GRÁTIS", "GRATIS", "БЕСПЛАТНО", "免费", "مجاني";
    free_games_ends_label: "Ends", "Termina", "Termina", "Заканчивается", "结束", "ينتهي";
    free_games_starts_label: "Starts", "Começa", "Empieza", "Начинается", "开始", "يبدأ";
    free_games_no_end: "No end date", "Sem data de término", "Sin fecha de fin", "Нет даты окончания", "无结束日期", "لا يوجد تاريخ انتهاء";
    free_games_kind_game: "Game", "Jogo", "Juego", "Игра", "游戏", "لعبة";
    free_games_kind_early_access: "Early Access", "Acesso Antecipado", "Acceso Anticipado", "Ранний доступ", "抢先体验", "الوصول المبكر";
    free_games_kind_key: "Key giveaway", "Sorteio de chave", "Sorteo de clave", "Раздача ключей", "激活码赠送", "توزيع مفاتيح";
    free_games_coming_soon: "Coming soon", "Em breve", "Próximamente", "Скоро", "即将推出", "قريباً";
    free_games_online_title: "Online feature", "Recurso online", "Función en línea", "Онлайн-функция", "在线功能", "ميزة عبر الإنترنت";
    free_games_online_body: "Free Games works online: it needs an internet connection to check the GamerPower, Epic Games Store and Lenovo Game Key Drops feeds and to load game images. While Memori is running, offers are checked automatically at the interval set in Settings, and new offers that match your platform and store filters appear here and can trigger notifications.", "Jogos Grátis funciona online: precisa de conexão com a internet para consultar as fontes do GamerPower, da Epic Games Store e dos Game Key Drops da Lenovo e carregar as imagens dos jogos. Enquanto o Memori estiver rodando, as ofertas são verificadas automaticamente no intervalo definido nas Configurações, e as novas ofertas que correspondem aos filtros de plataforma e loja aparecem aqui e podem gerar notificações.", "Juegos Gratis funciona en línea: necesita conexión a internet para consultar las fuentes de GamerPower, Epic Games Store y los Game Key Drops de Lenovo y cargar las imágenes de los juegos. Mientras Memori está abierto, las ofertas se comprueban automáticamente en el intervalo definido en Configuración, y las nuevas ofertas que coinciden con tus filtros de plataforma y tienda aparecen aquí y pueden generar notificaciones.", "Бесплатные игры работают онлайн: для проверки каналов GamerPower, Epic Games Store и Lenovo Game Key Drops, а также для загрузки изображений игры требуется подключение к Интернету. Пока Memori работает, предложения проверяются автоматически с интервалом, установленным в настройках, а новые предложения, соответствующие фильтрам вашей платформы и магазина, появляются здесь и могут вызывать уведомления.", "Free Games 在线运行：它需要互联网连接来检查 GamerPower、Epic Games Store 和 Lenovo Game Key Drops 源并加载游戏图像。当 Memori 运行时，会按照“设置”中设置的时间间隔自动检查优惠，并且与您的平台和商店过滤器相匹配的新优惠会出现在此处并可以触发通知。", "تعمل الألعاب المجانية عبر الإنترنت: فهي تحتاج إلى اتصال بالإنترنت للتحقق من خلاصات GamerPower وEpic Games Store وLenovo Game Key Drops ولتحميل صور اللعبة. أثناء تشغيل Memori، يتم فحص العروض تلقائيًا على فترات زمنية محددة في الإعدادات، وتظهر هنا العروض الجديدة التي تتوافق مع النظام الأساسي الخاص بك ومرشحات المتجر ويمكن أن تؤدي إلى تشغيل الإشعارات.";
    free_games_no_match_title: "No offers match your filters", "Nenhuma oferta corresponde aos seus filtros", "Ninguna oferta coincide con tus filtros", "Нет предложений, соответствующих вашим фильтрам.", "没有符合您筛选条件的优惠", "لا توجد عروض تتطابق مع عوامل التصفية الخاصة بك";
    free_games_no_match_body: "Change the platform or store filters in Settings to see more offers.", "Altere os filtros de plataforma ou loja nas Configurações para ver mais ofertas.", "Cambia los filtros de plataforma o tienda en Configuración para ver más ofertas.", "Измените фильтры платформы или магазина в настройках, чтобы увидеть больше предложений.", "在“设置”中更改平台或商店过滤器以查看更多优惠。", "قم بتغيير النظام الأساسي أو عوامل تصفية المتجر في الإعدادات لرؤية المزيد من العروض.";
    free_games_filters_active: "Filters active", "Filtros ativos", "Filtros activos", "Фильтры активны", "已启用筛选", "الفلاتر مفعّلة";
    free_games_check_interval_title: "Check interval", "Intervalo de verificação", "Intervalo de comprobación", "Интервал проверки", "检查间隔", "فترة الفحص";
    free_games_check_interval_desc: "How often the app checks for new offers while running (5 to 1440 minutes).", "Com que frequência o app verifica novas ofertas enquanto está rodando (5 a 1440 minutos).", "Con qué frecuencia la app comprueba nuevas ofertas mientras está abierta (5 a 1440 minutos).", "Как часто приложение проверяет наличие новых предложений во время работы (от 5 до 1440 минут).", "应用程序在运行时检查新优惠的频率（5 到 1440 分钟）。", "عدد المرات التي يبحث فيها التطبيق عن عروض جديدة أثناء التشغيل (من 5 إلى 1440 دقيقة).";
    free_games_interval_unit: "minutes", "minutos", "minutos", "минуты", "分钟", "دقائق";
    free_games_platform_title: "Platform", "Plataforma", "Plataforma", "Платформа", "平台", "منصة";
    free_games_platform_desc: "Show and alert only offers for the selected platform.", "Exiba e alerte apenas ofertas para a plataforma selecionada.", "Muestra y avisa solo las ofertas de la plataforma seleccionada.", "Показывать и оповещать только предложения для выбранной платформы.", "仅显示和提醒所选平台的优惠。", "إظهار وتنبيه العروض الخاصة بالمنصة المحددة فقط.";
    platform_all: "All", "Todas", "Todas", "Все", "全部", "الجميع";
    platform_pc: "PC", "PC", "PC", "ПК", "PC", "كمبيوتر";
    platform_console: "Console", "Console", "Consola", "Консоль", "主机", "أجهزة الألعاب";
    platform_mobile: "Mobile", "Celular", "Móvil", "Мобильные", "移动端", "الجوال";
    free_games_stores_title: "Stores", "Lojas", "Tiendas", "Магазины", "商店", "متاجر";
    free_games_stores_desc: "Choose which stores to include. Unchecked stores are hidden from the list and do not trigger alerts.", "Escolha quais lojas incluir. Lojas desmarcadas ficam ocultas na lista e não geram alertas.", "Elige qué tiendas incluir. Las tiendas desmarcadas se ocultan de la lista y no generan avisos.", "Выберите, какие магазины включить. Неотмеченные магазины скрыты из списка и не вызывают оповещений.", "选择要包含的商店。未选中的商店将从列表中隐藏，并且不会触发警报。", "اختر المتاجر التي تريد تضمينها. يتم إخفاء المتاجر التي لم يتم التحقق منها من القائمة ولا تؤدي إلى تشغيل التنبيهات.";

    // ----- Diálogos de arquivo -----
    fd_title_select_directory: "Select folder", "Selecionar pasta", "Seleccionar carpeta", "Выбрать папку", "选择文件夹", "حدد المجلد";
    fd_title_select_file: "Open backup", "Abrir backup", "Abrir copia de seguridad", "Открыть резервную копию", "打开备份", "فتح النسخة الاحتياطية";
    fd_title_select_multiple: "Select files", "Selecionar arquivos", "Seleccionar archivos", "Выберите файлы", "选择文件", "حدد الملفات";
    fd_title_save_file: "Save backup", "Salvar backup", "Guardar copia de seguridad", "Сохранить резервную копию", "保存备份", "حفظ النسخة الاحتياطية";
    fd_cancel: "Cancel", "Cancelar", "Cancelar", "Отмена", "取消", "إلغاء";
    fd_overwrite: "Overwrite", "Substituir", "Sobrescribir", "Перезаписать", "覆盖", "الكتابة فوق";
    fd_reload: "Reload", "Atualizar", "Actualizar", "Перезагрузить", "重新加载", "إعادة تحميل";
    fd_working_directory: "Go to working directory", "Ir para a pasta de trabalho", "Ir a la carpeta de trabajo", "Перейти в рабочий каталог", "转到工作目录", "انتقل إلى دليل العمل";
    fd_select_all: "Select all", "Selecionar tudo", "Seleccionar todo", "Выбрать все", "选择全部", "حدد الكل";
    fd_show_hidden: "Show hidden", "Mostrar ocultos", "Mostrar ocultos", "Показать скрытое", "显示隐藏", "إظهار مخفي";
    fd_show_system_files: "Show system files", "Mostrar arquivos do sistema", "Mostrar archivos del sistema", "Показать системные файлы", "显示系统文件", "إظهار ملفات النظام";
    fd_heading_pinned: "Pinned", "Fixados", "Fijados", "Закреплено", "已置顶", "مثبت";
    fd_heading_places: "Places", "Locais", "Lugares", "Места", "地点", "الأماكن";
    fd_heading_devices: "Devices", "Unidades", "Unidades", "Устройства", "设备", "الأجهزة";
    fd_heading_removable_devices: "Removable devices", "Dispositivos removíveis", "Dispositivos extraíbles", "Съемные устройства", "可移动设备", "الأجهزة القابلة للإزالة";
    fd_home_dir: "Home", "Início", "Inicio", "Главная", "主页", "الرئيسية";
    fd_desktop_dir: "Desktop", "Área de Trabalho", "Escritorio", "Компьютер", "桌面", "كمبيوتر";
    fd_documents_dir: "Documents", "Documentos", "Documentos", "Документы", "文件", "وثائق";
    fd_downloads_dir: "Downloads", "Downloads", "Descargas", "Загрузки", "下载", "التنزيلات";
    fd_audio_dir: "Music", "Músicas", "Música", "Музыка", "音乐", "موسيقى";
    fd_pictures_dir: "Pictures", "Imagens", "Imágenes", "Картинки", "图片", "الصور";
    fd_videos_dir: "Videos", "Vídeos", "Vídeos", "Видео", "视频", "فيديوهات";
    fd_pin_folder: "Pin", "Fixar", "Fijar", "Закрепить", "置顶", "تثبيت";
    fd_unpin_folder: "Unpin", "Desafixar", "Desfijar", "Открепить", "取消置顶", "إلغاء التثبيت";
    fd_rename_pinned_folder: "Rename", "Renomear", "Renombrar", "Переименовать", "重命名", "إعادة تسمية";
    fd_selected_directory: "Selected folder:", "Pasta selecionada:", "Carpeta seleccionada:", "Выбранная папка:", "选定的文件夹：", "المجلد المحدد:";
    fd_selected_file: "Selected file:", "Arquivo selecionado:", "Archivo seleccionado:", "Выбранный файл:", "所选文件：", "الملف المحدد:";
    fd_selected_items: "Selected items:", "Itens selecionados:", "Elementos seleccionados:", "Выбранные предметы:", "所选项目：", "العناصر المحددة:";
    fd_file_name: "File name:", "Nome do arquivo:", "Nombre del archivo:", "Имя файла:", "文件名：", "اسم الملف:";
    fd_file_filter_all_files: "All files", "Todos os arquivos", "Todos los archivos", "Все файлы", "所有文件", "جميع الملفات";
    fd_save_extension_any: "Any", "Qualquer", "Cualquiera", "Любой", "任何", "أي";
    fd_open_button: "Open", "Abrir", "Abrir", "Открыть", "打开", "فتح";
    fd_save_button: "Save", "Salvar", "Guardar", "Сохранить", "保存", "حفظ";
    fd_cancel_button: "Cancel", "Cancelar", "Cancelar", "Отмена", "取消", "إلغاء";
    fd_overwrite_file_modal_text: "already exists. Do you want to overwrite it?", "já existe. Deseja substituí-lo?", "ya existe. ¿Quieres sobrescribirlo?", "уже существует. Вы хотите перезаписать его?", "已经存在。您想覆盖它吗？", "موجود بالفعل. هل تريد الكتابة فوقه؟";
    fd_err_empty_folder_name: "Folder name cannot be empty", "O nome da pasta não pode ficar vazio", "El nombre de la carpeta no puede estar vacío", "Имя папки не может быть пустым", "文件夹名称不能为空", "لا يمكن أن يكون اسم المجلد فارغًا";
    fd_err_empty_file_name: "File name cannot be empty", "O nome do arquivo não pode ficar vazio", "El nombre del archivo no puede estar vacío", "Имя файла не может быть пустым", "文件名不能为空", "لا يمكن أن يكون اسم الملف فارغًا";
    fd_err_directory_exists: "A folder with that name already exists", "Já existe uma pasta com esse nome", "Ya existe una carpeta con ese nombre", "Папка с таким названием уже существует", "同名的文件夹已存在", "يوجد مجلد بهذا الاسم بالفعل";
    fd_err_file_exists: "A file with that name already exists", "Já existe um arquivo com esse nome", "Ya existe un archivo con ese nombre", "Файл с таким именем уже существует", "具有该名称的文件已存在", "يوجد ملف بهذا الاسم بالفعل";
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeZone};

    fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, mi, 0).unwrap()
    }

    #[test]
    fn language_defaults_to_english_and_serializes() {
        assert_eq!(Language::default(), Language::En);
        let json = serde_json::to_string(&Language::PtBr).unwrap();
        assert_eq!(json, "\"pt_br\"");
        let back: Language = serde_json::from_str("\"es\"").unwrap();
        assert_eq!(back, Language::Es);
    }

    #[test]
    fn language_names_stay_native_in_every_language() {
        for language in Language::ALL {
            let tr = language.tr();
            assert_eq!(tr.language_en, "English");
            assert_eq!(tr.language_pt, "Português (Brasil)");
            assert_eq!(tr.language_es, "Español");
            assert_eq!(tr.language_ru, "Русский");
            assert_eq!(tr.language_zh, "简体中文");
            assert_eq!(tr.language_ar, "العربية");
        }
        assert_eq!(
            Language::Ru.tr().event_source(Some("us")),
            Some("Федеральные праздники США".to_string())
        );
    }

    #[test]
    fn date_format_is_localized() {
        let local = NaiveDate::from_ymd_opt(2026, 12, 17)
            .unwrap()
            .and_hms_opt(14, 30, 0)
            .unwrap();
        assert_eq!(
            Language::En.tr().format_naive_full(local),
            "Dec 17, 2026 at 2:30 PM"
        );
        assert_eq!(
            Language::PtBr.tr().format_naive_full(local),
            "17/12/2026 às 14:30"
        );
        assert_eq!(
            Language::Es.tr().format_naive_full(local),
            "17/12/2026 a las 14:30"
        );
        let midnight = NaiveDate::from_ymd_opt(2026, 1, 5)
            .unwrap()
            .and_hms_opt(0, 5, 0)
            .unwrap();
        assert_eq!(
            Language::En.tr().format_naive_full(midnight),
            "Jan 5, 2026 at 12:05 AM"
        );
    }

    #[test]
    fn date_and_time_formats_follow_settings() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();
        let local = date.and_hms_opt(14, 30, 0).unwrap();
        let en = Language::En.tr();
        let pt = Language::PtBr.tr();

        assert_eq!(
            en.format_date_short_with(date, DateFormat::Mdy),
            "12/17/2026"
        );
        assert_eq!(
            en.format_date_short_with(date, DateFormat::Dmy),
            "17/12/2026"
        );
        assert_eq!(
            pt.format_date_short_with(date, DateFormat::Ymd),
            "2026-12-17"
        );
        assert_eq!(
            en.format_date_short_with(date, DateFormat::Auto),
            "Dec 17, 2026"
        );
        assert_eq!(
            pt.format_date_short_with(date, DateFormat::Auto),
            "17/12/2026"
        );
        assert_eq!(
            en.format_naive_full_with(local, DateFormat::Dmy, TimeFormat::TwentyFourHour),
            "17/12/2026 at 14:30"
        );
        assert_eq!(
            pt.format_naive_full_with(local, DateFormat::Mdy, TimeFormat::TwelveHour),
            "12/17/2026 às 2:30 PM"
        );
        assert_eq!(
            en.format_time_with(0, 5, TimeFormat::TwelveHour),
            "12:05 AM"
        );
        assert_eq!(
            en.format_time_with(13, 5, TimeFormat::TwentyFourHour),
            "13:05"
        );
        assert_eq!(
            en.format_date_long_with(date, DateFormat::Ymd),
            "Thursday, 2026-12-17"
        );
        assert_eq!(
            pt.format_date_long_with(date, DateFormat::Auto),
            "quinta-feira, 17 de dezembro de 2026"
        );
    }

    #[test]
    fn free_game_notification_text_keeps_gifts_in_category() {
        let en = Language::En.tr();
        assert_eq!(
            en.free_game_alert_title("Dungeon Clawler"),
            "Dungeon Clawler"
        );
        assert_eq!(en.free_game_category_title(), "🎁  FREE GAME  🎁");
        assert_eq!(
            en.free_game_details_line("Epic Games", None, Some("Dec 23, 2026 at 1:00 PM")),
            "Epic Games · Ends Dec 23, 2026 at 1:00 PM"
        );
        assert_eq!(
            en.free_game_details_line("Epic Games", None, Some("Dec 23, 2026")),
            "Epic Games · Ends Dec 23, 2026"
        );
    }

    #[test]
    fn free_games_interval_strings_are_dynamic() {
        assert_eq!(
            Language::En.tr().free_games_auto_note_for(30),
            "Offers are checked automatically every 30 minutes while the app is running, including in the background."
        );
        assert!(Language::PtBr
            .tr()
            .free_games_alerts_desc_for(60)
            .contains("a cada 60 minutos"));
        assert!(Language::Es
            .tr()
            .free_games_auto_note_for(5)
            .contains("cada 5 minutos"));
        assert_eq!(
            Language::En.tr().free_games_last_checked_info,
            "Offers are checked automatically every 15 minutes while the app is running, including in the background.\n\nSources: GamerPower, the official Epic Games Store feed and Lenovo Game Key Drops. Claiming may require a free account on the store."
        );
        assert_eq!(Language::En.tr().event_calendar_hint, "calendar name");
    }

    #[test]
    fn humanized_text_in_all_languages() {
        let a = dt(2026, 1, 15, 10, 0);
        assert_eq!(
            Language::En.tr().humanize_span(a, dt(2026, 6, 27, 10, 0)),
            "5 months and 12 days"
        );
        assert_eq!(
            Language::PtBr.tr().humanize_span(a, dt(2026, 6, 27, 10, 0)),
            "5 meses e 12 dias"
        );
        assert_eq!(
            Language::Es.tr().humanize_span(a, dt(2026, 1, 18, 14, 0)),
            "3 días y 4 horas"
        );
        assert_eq!(
            Language::En.tr().humanize_span(a, dt(2026, 1, 15, 10, 0)),
            "less than 1 minute"
        );
        assert_eq!(
            Language::En
                .tr()
                .humanize_span(a, a + chrono::Duration::seconds(30)),
            "30 seconds"
        );
        assert_eq!(
            Language::PtBr
                .tr()
                .humanize_span(a, a + chrono::Duration::seconds(30)),
            "30 segundos"
        );
        assert_eq!(
            Language::Es
                .tr()
                .humanize_span(a, a + chrono::Duration::seconds(1)),
            "1 segundo"
        );
        assert_eq!(
            Language::Ru
                .tr()
                .humanize_span(a, a + chrono::Duration::seconds(30)),
            "30 секунд"
        );
        assert_eq!(
            Language::Zh
                .tr()
                .humanize_span(a, a + chrono::Duration::seconds(30)),
            "30 秒"
        );
        assert_eq!(
            Language::Ar
                .tr()
                .humanize_span(a, a + chrono::Duration::seconds(30)),
            "30 ثانية"
        );
        assert_eq!(
            Language::En.tr().humanize_minutes(90),
            "1 hour and 30 minutes"
        );
        assert_eq!(
            Language::Es.tr().humanize_minutes(90),
            "1 hora y 30 minutos"
        );
        assert_eq!(
            Language::En.tr().interval_phrase(6, IntervalUnit::Months),
            "every 6 months"
        );
        assert_eq!(
            Language::PtBr.tr().interval_phrase(1, IntervalUnit::Days),
            "a cada 1 dia"
        );
        assert_eq!(
            Language::Es.tr().interval_phrase(2, IntervalUnit::Years),
            "cada 2 años"
        );
        assert_eq!(
            Language::En.tr().interval_phrase(5, IntervalUnit::Seconds),
            "every 5 seconds"
        );
        assert_eq!(
            Language::PtBr
                .tr()
                .interval_phrase(2, IntervalUnit::Minutes),
            "a cada 2 minutos"
        );
        assert_eq!(
            Language::Es.tr().interval_phrase(3, IntervalUnit::Hours),
            "cada 3 horas"
        );
        assert_eq!(
            Language::Ru.tr().interval_phrase(1, IntervalUnit::Seconds),
            "каждую секунду"
        );
        assert_eq!(
            Language::Ru.tr().interval_phrase(2, IntervalUnit::Minutes),
            "каждые 2 минуты"
        );
        assert_eq!(
            Language::Ru.tr().interval_phrase(1, IntervalUnit::Hours),
            "каждый час"
        );
        assert_eq!(
            Language::Ar.tr().interval_phrase(1, IntervalUnit::Seconds),
            "كل ثانية"
        );
        assert_eq!(
            Language::Ar.tr().interval_phrase(2, IntervalUnit::Seconds),
            "كل ثانيتين"
        );
        assert_eq!(
            Language::Ar.tr().interval_phrase(1, IntervalUnit::Minutes),
            "كل دقيقة"
        );
        assert_eq!(
            Language::Ar.tr().interval_phrase(2, IntervalUnit::Hours),
            "كل ساعتين"
        );
        assert_eq!(
            Language::En.tr().event_date_mode_fixed_default,
            "Fixed date (default)"
        );
        assert_eq!(
            Language::PtBr.tr().event_date_mode_fixed_default,
            "Data fixa (padrão)"
        );
        assert_eq!(Language::En.tr().status_in_seconds(30), "In 30 s");
        assert_eq!(Language::PtBr.tr().status_in_seconds(30), "Em 30 s");
        assert_eq!(Language::Ru.tr().status_in_seconds(2), "Через 2 секунды");
        assert_eq!(Language::Ar.tr().status_in_seconds(2), "بعد ثانيتين");
    }

    #[test]
    fn new_languages_serialize_and_have_translations() {
        assert_eq!(Language::ALL.len(), 6);
        for (lang, json) in [
            (Language::Ru, "\"ru\""),
            (Language::Zh, "\"zh\""),
            (Language::Ar, "\"ar\""),
        ] {
            assert_eq!(serde_json::to_string(&lang).unwrap(), json);
            assert_eq!(serde_json::from_str::<Language>(json).unwrap(), lang);
        }
        assert_eq!(Language::Ru.tr().settings, "Настройки");
        assert_eq!(Language::Zh.tr().settings, "设置");
        assert_eq!(Language::Ar.tr().settings, "إعدادات");
        assert_eq!(Language::Ar.tr().lang, Language::Ar);
    }

    #[test]
    fn dates_and_times_in_new_languages() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();
        let local = date.and_hms_opt(14, 30, 0).unwrap();
        let ru = Language::Ru.tr();
        let zh = Language::Zh.tr();
        let ar = Language::Ar.tr();

        assert_eq!(
            ru.format_naive_full_with(local, DateFormat::Auto, TimeFormat::TwentyFourHour),
            "17.12.2026 в 14:30"
        );
        assert_eq!(
            zh.format_naive_full_with(local, DateFormat::Auto, TimeFormat::TwentyFourHour),
            "2026年12月17日 14:30"
        );
        assert_eq!(
            ar.format_naive_full_with(local, DateFormat::Auto, TimeFormat::TwentyFourHour),
            "17/12/2026 الساعة 14:30"
        );
        assert_eq!(
            zh.format_time_with(13, 5, TimeFormat::TwelveHour),
            "1:05 下午"
        );
        assert_eq!(
            ru.format_time_with(13, 5, TimeFormat::TwelveHour),
            "1:05 PM"
        );
        assert_eq!(
            ru.format_date_long_with(date, DateFormat::Auto),
            "четверг, 17 декабря 2026"
        );
        assert_eq!(
            zh.format_date_long_with(date, DateFormat::Auto),
            "2026年12月17日 星期四"
        );
        assert_eq!(
            ar.format_date_long_with(date, DateFormat::Auto),
            "الخميس، 17 ديسمبر 2026"
        );
    }

    #[test]
    fn russian_and_arabic_plurals() {
        let ru = Language::Ru.tr();
        assert_eq!(ru.reminders_count(1), "1 напоминание");
        assert_eq!(ru.reminders_count(2), "2 напоминания");
        assert_eq!(ru.reminders_count(5), "5 напоминаний");
        assert_eq!(ru.reminders_count(21), "21 напоминание");
        assert_eq!(ru.reminders_count(11), "11 напоминаний");
        assert_eq!(ru.minute_phrase(2), "2 минуты");
        assert_eq!(ru.interval_phrase(1, IntervalUnit::Days), "каждый день");
        assert_eq!(ru.interval_phrase(1, IntervalUnit::Weeks), "каждую неделю");
        assert_eq!(ru.interval_phrase(2, IntervalUnit::Days), "каждые 2 дня");
        assert_eq!(
            ru.interval_phrase(5, IntervalUnit::Months),
            "каждые 5 месяцев"
        );

        let ar = Language::Ar.tr();
        assert_eq!(ar.interval_phrase(1, IntervalUnit::Days), "كل يوم");
        assert_eq!(ar.interval_phrase(2, IntervalUnit::Days), "كل يومين");
        assert_eq!(ar.interval_phrase(3, IntervalUnit::Days), "كل 3 أيام");
        assert_eq!(ar.interval_phrase(11, IntervalUnit::Days), "كل 11 يوماً");
        assert_eq!(ar.plural(5, TimeUnit::Day), "5 أيام");
        assert_eq!(ar.plural(2, TimeUnit::Day), "يومان");
        assert_eq!(ar.reminders_count(2), "تذكيران");
        assert_eq!(ar.reminders_count(3), "3 تذكيرات");

        let zh = Language::Zh.tr();
        assert_eq!(zh.alerts_count(2), "2 条提醒");
        assert_eq!(zh.times_word(1), "1 次");
    }

    #[test]
    fn dynamic_phrases_in_new_languages() {
        let ru = Language::Ru.tr();
        assert!(ru
            .due_body("17.12.2026", 1, 3)
            .contains("Срок: 17.12.2026 (оповещение 1 из 3)"));
        assert_eq!(ru.extra_times(2), "ещё 2 раза");
        assert!(ru
            .repeat_phrase(2, "30 минут")
            .contains("повторяется ещё 2 раза"));
        assert!(ru
            .free_games_auto_note_for(5)
            .contains("с интервалом 5 минут"));

        let zh = Language::Zh.tr();
        assert_eq!(zh.alert_progress(1, 3), "本周期第 1 次提醒（共 3 次）");
        assert_eq!(zh.extra_times(1), "再 1 次");

        let ar = Language::Ar.tr();
        assert_eq!(ar.alerts_count(1), "1 تنبيه");
        assert_eq!(ar.extra_times(1), "مرة أخرى");
        assert!(ar.free_games_auto_note_for(5).contains("بفاصل 5 دقائق"));
    }
}
