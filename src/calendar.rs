// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - calendário anual: calendários prontos, imagens, importação
// (JSON/ICS e URL) e exportação de eventos.

use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;
use std::time::Duration;

use base64::Engine;
use chrono::{DateTime, Local, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::i18n::{Language, Tr};
use crate::model::{CalendarEvent, CalendarRule, NotificationSound};
use crate::storage;

pub const WESTERN_PACK: &str = "western";
pub const BRAZIL_PACK: &str = "brazil";
pub const ISLAMIC_PACK: &str = "islamic";
pub const CHINESE_PACK: &str = "chinese";
pub const CATHOLIC_PACK: &str = "catholic";
pub const ORTHODOX_PACK: &str = "orthodox";
pub const US_PACK: &str = "us";
pub const IMPORTED_SOURCE: &str = "import";

pub const MAX_IMPORT_EVENTS: usize = 2000;
pub const MAX_FETCH_BYTES: usize = 2 * 1024 * 1024;
const MAX_CALENDAR_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_IMAGE_FILE_BYTES: u64 = 15 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 900;

const IMG_VALENTINE: &[u8] = include_bytes!("../assets/calendar/valentines-day.png");
const IMG_NEW_YEAR: &[u8] = include_bytes!("../assets/calendar/new-year.png");
const IMG_EASTER: &[u8] = include_bytes!("../assets/calendar/easter.png");
const IMG_HALLOWEEN: &[u8] = include_bytes!("../assets/calendar/halloween.png");
const IMG_CHRISTMAS: &[u8] = include_bytes!("../assets/calendar/christmas.png");
const IMG_LABOR_DAY: &[u8] = include_bytes!("../assets/calendar/labors-day.png");

const IMG_CATHOLIC_MARY: &[u8] = include_bytes!("../assets/calendar/mary-mother-of-god.png");
const IMG_CATHOLIC_EPIPHANY: &[u8] = include_bytes!("../assets/calendar/epiphany-of-the-lord.png");
const IMG_CATHOLIC_ASH_WEDNESDAY: &[u8] = include_bytes!("../assets/calendar/ash-wednesday.png");
const IMG_CATHOLIC_PALM_SUNDAY: &[u8] = include_bytes!("../assets/calendar/palm-sunday.png");
const IMG_CATHOLIC_HOLY_THURSDAY: &[u8] = include_bytes!("../assets/calendar/holy-thursday.png");
const IMG_CATHOLIC_GOOD_FRIDAY: &[u8] = include_bytes!("../assets/calendar/good-friday.png");
const IMG_CATHOLIC_DIVINE_MERCY: &[u8] =
    include_bytes!("../assets/calendar/divine-mercy-sunday.png");
const IMG_CATHOLIC_ASCENSION: &[u8] =
    include_bytes!("../assets/calendar/ascension-of-the-lord.png");
const IMG_CATHOLIC_PENTECOST: &[u8] = include_bytes!("../assets/calendar/pentecost.png");
const IMG_CATHOLIC_TRINITY: &[u8] = include_bytes!("../assets/calendar/trinity-sunday.png");
const IMG_CATHOLIC_CORPUS_CHRISTI: &[u8] = include_bytes!("../assets/calendar/corpus-christi.png");
const IMG_CATHOLIC_ASSUMPTION: &[u8] =
    include_bytes!("../assets/calendar/assumption-of-our-lady.png");
const IMG_CATHOLIC_ALL_SAINTS: &[u8] = include_bytes!("../assets/calendar/all-saints-day.png");
const IMG_CATHOLIC_IMMACULATE: &[u8] =
    include_bytes!("../assets/calendar/immaculate-conception.png");

const IMG_APARECIDA: &[u8] = include_bytes!("../assets/calendar/aparecida.png");
const IMG_FINADOS: &[u8] = include_bytes!("../assets/calendar/finados.png");
const IMG_REPUBLIC: &[u8] = include_bytes!("../assets/calendar/republic.png");
const IMG_BR_NEWYEAR: &[u8] = include_bytes!("../assets/calendar/brazil-newyear.png");
const IMG_BR_CARNIVAL: &[u8] = include_bytes!("../assets/calendar/brazil-carnival.png");
const IMG_BR_GOOD_FRIDAY: &[u8] = include_bytes!("../assets/calendar/brazil-good-friday.png");
const IMG_BR_LABOR: &[u8] = include_bytes!("../assets/calendar/brazil-labor.png");
const IMG_BR_EASTER: &[u8] = include_bytes!("../assets/calendar/brazil-easter.png");
const IMG_BR_TIRADENTES: &[u8] = include_bytes!("../assets/calendar/brazil-tiradentes.png");
const IMG_BR_INDEPENDENCE: &[u8] = include_bytes!("../assets/calendar/brazil-independence.png");
const IMG_BR_CHRISTMAS: &[u8] = include_bytes!("../assets/calendar/brazil-christmas.png");

const IMG_ORTHODOX_THEOPHANY: &[u8] =
    include_bytes!("../assets/calendar/theophany-baptism-of-the-Lord.png");
const IMG_ORTHODOX_MEETING: &[u8] =
    include_bytes!("../assets/calendar/meeting-of-the-Lord-in-the-temple.png");
const IMG_ORTHODOX_ANNUNCIATION: &[u8] =
    include_bytes!("../assets/calendar/annunciation-of-the-most-holy-theotokos.png");
const IMG_ORTHODOX_JOHN_BAPTIST: &[u8] =
    include_bytes!("../assets/calendar/nativity-of-st-john-the-baptist.png");
const IMG_ORTHODOX_PETER_PAUL: &[u8] =
    include_bytes!("../assets/calendar/saints-peter-and-paul.png");
const IMG_ORTHODOX_TRANSFIGURATION: &[u8] =
    include_bytes!("../assets/calendar/transfiguration-of-the-lord.png");
const IMG_ORTHODOX_DORMITION: &[u8] =
    include_bytes!("../assets/calendar/dormition-of-the-most-holy-theotokos.png");
const IMG_ORTHODOX_NATIVITY_THEOTOKOS: &[u8] =
    include_bytes!("../assets/calendar/nativity-of-the-most-holy-theotokos.png");
const IMG_ORTHODOX_CROSS: &[u8] =
    include_bytes!("../assets/calendar/exaltation-of-the-holy-cross.png");
const IMG_ORTHODOX_ENTRY_THEOTOKOS: &[u8] =
    include_bytes!("../assets/calendar/entry-of-the-most-holy-theotokos-into-the-temple.png");
const IMG_ORTHODOX_CHRISTMAS: &[u8] =
    include_bytes!("../assets/calendar/nativity-of-christ-christmas.png");
const IMG_ORTHODOX_FORGIVENESS: &[u8] =
    include_bytes!("../assets/calendar/forgiveness-sunday-cheesefare-sunday.png");
const IMG_ORTHODOX_CLEAN_MONDAY: &[u8] =
    include_bytes!("../assets/calendar/clean-monday-start-of-great-lent.png");
const IMG_ORTHODOX_ORTHODOXY: &[u8] = include_bytes!("../assets/calendar/sunday-of-orthodoxy.png");
const IMG_ORTHODOX_PALM: &[u8] =
    include_bytes!("../assets/calendar/palm-sunday-entry-into-jerusalem.png");
const IMG_ORTHODOX_HOLY_THURSDAY: &[u8] =
    include_bytes!("../assets/calendar/holy-thursday-mystical-supper.png");
const IMG_ORTHODOX_GREAT_FRIDAY: &[u8] = include_bytes!("../assets/calendar/great-friday.png");
const IMG_ORTHODOX_GREAT_SATURDAY: &[u8] = include_bytes!("../assets/calendar/great-saturday.png");
const IMG_ORTHODOX_PASCHA: &[u8] =
    include_bytes!("../assets/calendar/pascha-resurrection-of-Christ.png");
const IMG_ORTHODOX_THOMAS: &[u8] =
    include_bytes!("../assets/calendar/st-thomas-sunday-antipascha.png");
const IMG_ORTHODOX_PENTECOST: &[u8] =
    include_bytes!("../assets/calendar/pentecost-holy-trinity.png");
const IMG_ORTHODOX_ALL_SAINTS: &[u8] = include_bytes!("../assets/calendar/all-saints-sunday.png");

const IMG_ISLAMIC_ISRA: &[u8] = include_bytes!("../assets/calendar/isra-and-miraj.png");
const IMG_ISLAMIC_SHABAN: &[u8] = include_bytes!("../assets/calendar/mid-shaban.png");
const IMG_ISLAMIC_RAMADAN: &[u8] = include_bytes!("../assets/calendar/start-of-ramadan.png");
const IMG_ISLAMIC_QADR: &[u8] = include_bytes!("../assets/calendar/laylat-al-qadr.png");
const IMG_ISLAMIC_FITR: &[u8] = include_bytes!("../assets/calendar/eid-al-fitr.png");
const IMG_ISLAMIC_ARAFAT: &[u8] = include_bytes!("../assets/calendar/day-of-arafah.png");
const IMG_ISLAMIC_ADHA: &[u8] = include_bytes!("../assets/calendar/eid-al-adha.png");
const IMG_ISLAMIC_NEWYEAR: &[u8] = include_bytes!("../assets/calendar/islamic-new-year.png");
const IMG_ISLAMIC_ASHURA: &[u8] = include_bytes!("../assets/calendar/ashura.png");
const IMG_ISLAMIC_MAWLID: &[u8] = include_bytes!("../assets/calendar/mawlid.png");

const IMG_CHINESE_NEWYEARS_DAY: &[u8] = include_bytes!("../assets/calendar/new-years-day.png");
const IMG_CHINESE_EVE: &[u8] = include_bytes!("../assets/calendar/chinese-new-years-eve.png");
const IMG_CHINESE_CNY: &[u8] =
    include_bytes!("../assets/calendar/chinese-new-year-spring-festival.png");
const IMG_CHINESE_QINGMING: &[u8] = include_bytes!("../assets/calendar/qingming-festival.png");
const IMG_CHINESE_DRAGON: &[u8] = include_bytes!("../assets/calendar/dragon-boat-estival.png");
const IMG_CHINESE_AUTUMN: &[u8] = include_bytes!("../assets/calendar/mid-autumn-festival.png");
const IMG_CHINESE_NATIONAL: &[u8] =
    include_bytes!("../assets/calendar/national-day-golden-week.png");
const IMG_CHINESE_DOUBLE_NINTH: &[u8] =
    include_bytes!("../assets/calendar/double-ninth-festival-chongyang.png");

const IMG_US_MLK: &[u8] = include_bytes!("../assets/calendar/martin-luther-king-jr-day.png");
const IMG_US_PRESIDENTS: &[u8] =
    include_bytes!("../assets/calendar/presidents-day-washingtons-birthday.png");
const IMG_US_MEMORIAL: &[u8] = include_bytes!("../assets/calendar/memorial-day.png");
const IMG_US_JUNETEENTH: &[u8] =
    include_bytes!("../assets/calendar/juneteenth-national-independence-day.png");
const IMG_US_INDEPENDENCE: &[u8] = include_bytes!("../assets/calendar/independence-day.png");
const IMG_US_COLUMBUS: &[u8] = include_bytes!("../assets/calendar/columbus-day.png");
const IMG_US_VETERANS: &[u8] = include_bytes!("../assets/calendar/veterans-day.png");
const IMG_US_THANKSGIVING: &[u8] = include_bytes!("../assets/calendar/thanksgiving-day.png");

// ---------------------------------------------------------------------------
// Imagens (data URLs)
// ---------------------------------------------------------------------------

/// Converte bytes PNG em uma data URL embutível no evento.
pub fn png_data_url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(22 + bytes.len() * 4 / 3);
    out.push_str("data:image/png;base64,");
    out.push_str(&base64::engine::general_purpose::STANDARD.encode(bytes));
    out
}

/// Decodifica os bytes de uma data URL `data:image/...;base64,...`.
pub fn decode_data_url(url: &str) -> Option<Vec<u8>> {
    let rest = url.trim().strip_prefix("data:")?;
    let (_, b64) = rest.split_once(',')?;
    base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .ok()
}

/// Decodifica uma data URL em imagem pronta para textura do egui.
pub fn decode_image(url: &str) -> Option<egui::ColorImage> {
    let bytes = decode_data_url(url)?;
    let decoded = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(
        size,
        decoded.as_raw(),
    ))
}

/// Lê um arquivo de imagem (PNG/JPEG), redimensiona se necessário e devolve
/// uma data URL PNG compacta para guardar dentro do evento.
pub fn load_image_file(path: &Path) -> Result<String, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_IMAGE_FILE_BYTES {
        return Err("image file is too large".to_string());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let img =
        image::load_from_memory(&bytes).map_err(|_| "unsupported image format".to_string())?;
    let img = if img.width() > MAX_IMAGE_DIMENSION || img.height() > MAX_IMAGE_DIMENSION {
        img.resize(
            MAX_IMAGE_DIMENSION,
            MAX_IMAGE_DIMENSION,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img
    };
    let mut cursor = Cursor::new(Vec::new());
    img.write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let bytes = cursor.into_inner();
    if bytes.len() > storage::MAX_IMAGE_DATA_URL * 3 / 4 {
        return Err("image file is too large".to_string());
    }
    Ok(png_data_url(&bytes))
}

// ---------------------------------------------------------------------------
// Calendários prontos
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct CalendarPack {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub events: Vec<CalendarEvent>,
}

/// Calendários prontos, com textos no idioma escolhido.
pub fn builtin_packs(lang: Language) -> Vec<CalendarPack> {
    let tr = lang.tr();
    let now = Utc::now();
    let src_western = Some(WESTERN_PACK.to_string());
    let src_brazil = Some(BRAZIL_PACK.to_string());
    let src_islamic = Some(ISLAMIC_PACK.to_string());
    let src_chinese = Some(CHINESE_PACK.to_string());
    let src_catholic = Some(CATHOLIC_PACK.to_string());
    let src_orthodox = Some(ORTHODOX_PACK.to_string());
    let src_us = Some(US_PACK.to_string());

    let western = vec![
        CalendarEvent::new_annual(
            tr.pack_newyear_title,
            tr.pack_newyear_desc,
            1,
            1,
            0,
            0,
            Some(png_data_url(IMG_NEW_YEAR)),
            src_western.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_valentine_title,
            tr.pack_valentine_desc,
            2,
            14,
            9,
            0,
            Some(png_data_url(IMG_VALENTINE)),
            src_western.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_easter_title,
            tr.pack_easter_desc,
            0,
            9,
            0,
            Some(png_data_url(IMG_EASTER)),
            src_western.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_halloween_title,
            tr.pack_halloween_desc,
            10,
            31,
            9,
            0,
            Some(png_data_url(IMG_HALLOWEEN)),
            src_western.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_christmas_title,
            tr.pack_christmas_desc,
            12,
            25,
            9,
            0,
            Some(png_data_url(IMG_CHRISTMAS)),
            src_western.clone(),
            now,
        ),
    ];

    let brazil = vec![
        CalendarEvent::new_annual(
            tr.pack_newyear_title,
            tr.pack_newyear_desc,
            1,
            1,
            0,
            0,
            Some(png_data_url(IMG_BR_NEWYEAR)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_carnival_title,
            tr.pack_carnival_desc,
            -47,
            9,
            0,
            Some(png_data_url(IMG_BR_CARNIVAL)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_good_friday_title,
            tr.pack_good_friday_desc,
            -2,
            9,
            0,
            Some(png_data_url(IMG_BR_GOOD_FRIDAY)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_easter_title,
            tr.pack_easter_desc,
            0,
            9,
            0,
            Some(png_data_url(IMG_BR_EASTER)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_tiradentes_title,
            tr.pack_tiradentes_desc,
            4,
            21,
            9,
            0,
            Some(png_data_url(IMG_BR_TIRADENTES)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_labor_title,
            tr.pack_labor_desc,
            5,
            1,
            9,
            0,
            Some(png_data_url(IMG_BR_LABOR)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_independence_title,
            tr.pack_independence_desc,
            9,
            7,
            9,
            0,
            Some(png_data_url(IMG_BR_INDEPENDENCE)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_aparecida_title,
            tr.pack_aparecida_desc,
            10,
            12,
            9,
            0,
            Some(png_data_url(IMG_APARECIDA)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_finados_title,
            tr.pack_finados_desc,
            11,
            2,
            9,
            0,
            Some(png_data_url(IMG_FINADOS)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_republic_title,
            tr.pack_republic_desc,
            11,
            15,
            9,
            0,
            Some(png_data_url(IMG_REPUBLIC)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_christmas_title,
            tr.pack_christmas_desc,
            12,
            25,
            9,
            0,
            Some(png_data_url(IMG_BR_CHRISTMAS)),
            src_brazil.clone(),
            now,
        ),
    ];

    let islamic = vec![
        CalendarEvent::with_hijri(
            tr.pack_islamic_isra_title,
            tr.pack_islamic_isra_desc,
            7,
            27,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_ISRA)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_shaban_title,
            tr.pack_islamic_shaban_desc,
            8,
            15,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_SHABAN)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_ramadan_title,
            tr.pack_islamic_ramadan_desc,
            9,
            1,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_RAMADAN)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_qadr_title,
            tr.pack_islamic_qadr_desc,
            9,
            27,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_QADR)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_fitr_title,
            tr.pack_islamic_fitr_desc,
            10,
            1,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_FITR)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_arafah_title,
            tr.pack_islamic_arafah_desc,
            12,
            9,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_ARAFAT)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_adha_title,
            tr.pack_islamic_adha_desc,
            12,
            10,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_ADHA)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_newyear_title,
            tr.pack_islamic_newyear_desc,
            1,
            1,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_NEWYEAR)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_ashura_title,
            tr.pack_islamic_ashura_desc,
            1,
            10,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_ASHURA)),
            src_islamic.clone(),
            now,
        ),
        CalendarEvent::with_hijri(
            tr.pack_islamic_mawlid_title,
            tr.pack_islamic_mawlid_desc,
            3,
            12,
            9,
            0,
            Some(png_data_url(IMG_ISLAMIC_MAWLID)),
            src_islamic.clone(),
            now,
        ),
    ];

    let chinese = vec![
        CalendarEvent::new_annual(
            tr.pack_chinese_newyear_title,
            tr.pack_chinese_newyear_desc,
            1,
            1,
            0,
            0,
            Some(png_data_url(IMG_CHINESE_NEWYEARS_DAY)),
            src_chinese.clone(),
            now,
        ),
        CalendarEvent::with_chinese_lunar(
            tr.pack_chinese_eve_title,
            tr.pack_chinese_eve_desc,
            12,
            30,
            9,
            0,
            Some(png_data_url(IMG_CHINESE_EVE)),
            src_chinese.clone(),
            now,
        ),
        CalendarEvent::with_chinese_lunar(
            tr.pack_chinese_cny_title,
            tr.pack_chinese_cny_desc,
            1,
            1,
            9,
            0,
            Some(png_data_url(IMG_CHINESE_CNY)),
            src_chinese.clone(),
            now,
        ),
        CalendarEvent::with_qingming(
            tr.pack_chinese_qingming_title,
            tr.pack_chinese_qingming_desc,
            9,
            0,
            Some(png_data_url(IMG_CHINESE_QINGMING)),
            src_chinese.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_chinese_labor_title,
            tr.pack_chinese_labor_desc,
            5,
            1,
            9,
            0,
            Some(png_data_url(IMG_LABOR_DAY)),
            src_chinese.clone(),
            now,
        ),
        CalendarEvent::with_chinese_lunar(
            tr.pack_chinese_dragon_title,
            tr.pack_chinese_dragon_desc,
            5,
            5,
            9,
            0,
            Some(png_data_url(IMG_CHINESE_DRAGON)),
            src_chinese.clone(),
            now,
        ),
        CalendarEvent::with_chinese_lunar(
            tr.pack_chinese_autumn_title,
            tr.pack_chinese_autumn_desc,
            8,
            15,
            9,
            0,
            Some(png_data_url(IMG_CHINESE_AUTUMN)),
            src_chinese.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_chinese_national_title,
            tr.pack_chinese_national_desc,
            10,
            1,
            9,
            0,
            Some(png_data_url(IMG_CHINESE_NATIONAL)),
            src_chinese.clone(),
            now,
        ),
        CalendarEvent::with_chinese_lunar(
            tr.pack_chinese_double_ninth_title,
            tr.pack_chinese_double_ninth_desc,
            9,
            9,
            9,
            0,
            Some(png_data_url(IMG_CHINESE_DOUBLE_NINTH)),
            src_chinese.clone(),
            now,
        ),
    ];

    let catholic = vec![
        CalendarEvent::new_annual(
            tr.pack_catholic_mary_title,
            tr.pack_catholic_mary_desc,
            1,
            1,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_MARY)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_catholic_epiphany_title,
            tr.pack_catholic_epiphany_desc,
            1,
            6,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_EPIPHANY)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_ash_wednesday_title,
            tr.pack_catholic_ash_wednesday_desc,
            -46,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_ASH_WEDNESDAY)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_palm_sunday_title,
            tr.pack_catholic_palm_sunday_desc,
            -7,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_PALM_SUNDAY)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_holy_thursday_title,
            tr.pack_catholic_holy_thursday_desc,
            -3,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_HOLY_THURSDAY)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_good_friday_title,
            tr.pack_catholic_good_friday_desc,
            -2,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_GOOD_FRIDAY)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_easter_title,
            tr.pack_catholic_easter_desc,
            0,
            9,
            0,
            Some(png_data_url(IMG_EASTER)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_divine_mercy_title,
            tr.pack_catholic_divine_mercy_desc,
            7,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_DIVINE_MERCY)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_ascension_title,
            tr.pack_catholic_ascension_desc,
            42,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_ASCENSION)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_pentecost_title,
            tr.pack_catholic_pentecost_desc,
            49,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_PENTECOST)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_trinity_title,
            tr.pack_catholic_trinity_desc,
            56,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_TRINITY)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_catholic_corpus_christi_title,
            tr.pack_catholic_corpus_christi_desc,
            60,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_CORPUS_CHRISTI)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_catholic_assumption_title,
            tr.pack_catholic_assumption_desc,
            8,
            15,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_ASSUMPTION)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_catholic_all_saints_title,
            tr.pack_catholic_all_saints_desc,
            11,
            1,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_ALL_SAINTS)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_catholic_all_souls_title,
            tr.pack_catholic_all_souls_desc,
            11,
            2,
            9,
            0,
            Some(png_data_url(IMG_FINADOS)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_catholic_immaculate_title,
            tr.pack_catholic_immaculate_desc,
            12,
            8,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_IMMACULATE)),
            src_catholic.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_catholic_christmas_title,
            tr.pack_catholic_christmas_desc,
            12,
            25,
            9,
            0,
            Some(png_data_url(IMG_CHRISTMAS)),
            src_catholic.clone(),
            now,
        ),
    ];

    let orthodox = vec![
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_circumcision_title,
            tr.pack_orthodox_circumcision_desc,
            1,
            1,
            9,
            0,
            None,
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_theophany_title,
            tr.pack_orthodox_theophany_desc,
            1,
            6,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_THEOPHANY)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_meeting_title,
            tr.pack_orthodox_meeting_desc,
            2,
            2,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_MEETING)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_annunciation_title,
            tr.pack_orthodox_annunciation_desc,
            3,
            25,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_ANNUNCIATION)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_john_baptist_title,
            tr.pack_orthodox_john_baptist_desc,
            6,
            24,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_JOHN_BAPTIST)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_peter_paul_title,
            tr.pack_orthodox_peter_paul_desc,
            6,
            29,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_PETER_PAUL)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_transfiguration_title,
            tr.pack_orthodox_transfiguration_desc,
            8,
            6,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_TRANSFIGURATION)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_dormition_title,
            tr.pack_orthodox_dormition_desc,
            8,
            15,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_DORMITION)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_nativity_theotokos_title,
            tr.pack_orthodox_nativity_theotokos_desc,
            9,
            8,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_NATIVITY_THEOTOKOS)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_cross_title,
            tr.pack_orthodox_cross_desc,
            9,
            14,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_CROSS)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_entry_theotokos_title,
            tr.pack_orthodox_entry_theotokos_desc,
            11,
            21,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_ENTRY_THEOTOKOS)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_julian_annual(
            tr.pack_orthodox_christmas_title,
            tr.pack_orthodox_christmas_desc,
            12,
            25,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_CHRISTMAS)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_forgiveness_title,
            tr.pack_orthodox_forgiveness_desc,
            -49,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_FORGIVENESS)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_clean_monday_title,
            tr.pack_orthodox_clean_monday_desc,
            -48,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_CLEAN_MONDAY)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_orthodoxy_title,
            tr.pack_orthodox_orthodoxy_desc,
            -42,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_ORTHODOXY)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_palm_title,
            tr.pack_orthodox_palm_desc,
            -7,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_PALM)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_holy_thursday_title,
            tr.pack_orthodox_holy_thursday_desc,
            -3,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_HOLY_THURSDAY)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_great_friday_title,
            tr.pack_orthodox_great_friday_desc,
            -2,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_GREAT_FRIDAY)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_great_saturday_title,
            tr.pack_orthodox_great_saturday_desc,
            -1,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_GREAT_SATURDAY)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_pascha_title,
            tr.pack_orthodox_pascha_desc,
            0,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_PASCHA)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_thomas_title,
            tr.pack_orthodox_thomas_desc,
            7,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_THOMAS)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_ascension_title,
            tr.pack_orthodox_ascension_desc,
            39,
            9,
            0,
            Some(png_data_url(IMG_CATHOLIC_ASCENSION)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_pentecost_title,
            tr.pack_orthodox_pentecost_desc,
            49,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_PENTECOST)),
            src_orthodox.clone(),
            now,
        ),
        CalendarEvent::with_orthodox_easter(
            tr.pack_orthodox_all_saints_title,
            tr.pack_orthodox_all_saints_desc,
            56,
            9,
            0,
            Some(png_data_url(IMG_ORTHODOX_ALL_SAINTS)),
            src_orthodox.clone(),
            now,
        ),
    ];

    let us = vec![
        CalendarEvent::new_annual(
            tr.pack_us_newyear_title,
            tr.pack_us_newyear_desc,
            1,
            1,
            0,
            0,
            Some(png_data_url(IMG_NEW_YEAR)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::with_nth_weekday(
            tr.pack_us_mlk_title,
            tr.pack_us_mlk_desc,
            1,
            0,
            3,
            9,
            0,
            Some(png_data_url(IMG_US_MLK)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::with_nth_weekday(
            tr.pack_us_presidents_title,
            tr.pack_us_presidents_desc,
            2,
            0,
            3,
            9,
            0,
            Some(png_data_url(IMG_US_PRESIDENTS)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::with_nth_weekday(
            tr.pack_us_memorial_title,
            tr.pack_us_memorial_desc,
            5,
            0,
            -1,
            9,
            0,
            Some(png_data_url(IMG_US_MEMORIAL)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_us_juneteenth_title,
            tr.pack_us_juneteenth_desc,
            6,
            19,
            9,
            0,
            Some(png_data_url(IMG_US_JUNETEENTH)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_us_independence_title,
            tr.pack_us_independence_desc,
            7,
            4,
            9,
            0,
            Some(png_data_url(IMG_US_INDEPENDENCE)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::with_nth_weekday(
            tr.pack_us_labor_title,
            tr.pack_us_labor_desc,
            9,
            0,
            1,
            9,
            0,
            Some(png_data_url(IMG_LABOR_DAY)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::with_nth_weekday(
            tr.pack_us_columbus_title,
            tr.pack_us_columbus_desc,
            10,
            0,
            2,
            9,
            0,
            Some(png_data_url(IMG_US_COLUMBUS)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_us_veterans_title,
            tr.pack_us_veterans_desc,
            11,
            11,
            9,
            0,
            Some(png_data_url(IMG_US_VETERANS)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::with_nth_weekday(
            tr.pack_us_thanksgiving_title,
            tr.pack_us_thanksgiving_desc,
            11,
            3,
            4,
            9,
            0,
            Some(png_data_url(IMG_US_THANKSGIVING)),
            src_us.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_us_christmas_title,
            tr.pack_us_christmas_desc,
            12,
            25,
            9,
            0,
            Some(png_data_url(IMG_CHRISTMAS)),
            src_us.clone(),
            now,
        ),
    ];

    vec![
        CalendarPack {
            id: WESTERN_PACK,
            name: tr.builtin_western_name,
            description: tr.builtin_western_desc,
            events: western,
        },
        CalendarPack {
            id: BRAZIL_PACK,
            name: tr.builtin_brazil_name,
            description: tr.builtin_brazil_desc,
            events: brazil,
        },
        CalendarPack {
            id: ISLAMIC_PACK,
            name: tr.builtin_islamic_name,
            description: tr.builtin_islamic_desc,
            events: islamic,
        },
        CalendarPack {
            id: CHINESE_PACK,
            name: tr.builtin_chinese_name,
            description: tr.builtin_chinese_desc,
            events: chinese,
        },
        CalendarPack {
            id: CATHOLIC_PACK,
            name: tr.builtin_catholic_name,
            description: tr.builtin_catholic_desc,
            events: catholic,
        },
        CalendarPack {
            id: ORTHODOX_PACK,
            name: tr.builtin_orthodox_name,
            description: tr.builtin_orthodox_desc,
            events: orthodox,
        },
        CalendarPack {
            id: US_PACK,
            name: tr.builtin_us_name,
            description: tr.builtin_us_desc,
            events: us,
        },
    ]
}

/// O calendário pronto já está ativo (tem eventos com essa origem)?
pub fn pack_active(events: &[CalendarEvent], pack_id: &str) -> bool {
    events.iter().any(|e| e.source.as_deref() == Some(pack_id))
}

/// Adiciona os eventos do calendário pronto ao calendário do usuário.
pub fn activate_pack(
    events: &mut Vec<CalendarEvent>,
    pack: &CalendarPack,
    now: DateTime<Local>,
) -> usize {
    let mut added = 0;
    for mut event in pack.events.clone() {
        // Evita duplicar feriados que já existem no calendário (ex.: Natal nos
        // Evita duplicar apenas eventos do próprio pacote; calendários
        // diferentes podem ter a mesma data (ex.: Natal nos calendários
        // Ocidental e do Brasil) e ambos devem aparecer no calendário.
        let duplicate = events.iter().any(|e| {
            e.source == event.source
                && e.rule == event.rule
                && e.hour == event.hour
                && e.minute == event.minute
                && e.title == event.title
        });
        if duplicate {
            continue;
        }
        event.id = Uuid::new_v4();
        event.last_fired_year = None;
        event.last_fired_on = None;
        event.suppress_if_passed_today(now);
        events.push(event);
        added += 1;
    }
    added
}

/// Remove todos os eventos de um calendário pronto. Retorna quantos saíram.
pub fn remove_pack(events: &mut Vec<CalendarEvent>, pack_id: &str) -> usize {
    let before = events.len();
    events.retain(|e| e.source.as_deref() != Some(pack_id));
    before - events.len()
}

// ---------------------------------------------------------------------------
// Exportação e importação de arquivos JSON / ICS
// ---------------------------------------------------------------------------

pub struct ImportedCalendar {
    pub name: Option<String>,
    pub events: Vec<CalendarEvent>,
}

/// Exporta eventos do calendário em JSON legível (reimportável pelo app).
/// Áudios próprios dos eventos são embutidos como data URLs para que o
/// arquivo continue funcionando em outro computador.
pub fn export_events(
    path: &Path,
    events: &[CalendarEvent],
    name: Option<&str>,
) -> Result<usize, String> {
    let mut portable = events.to_vec();
    for event in &mut portable {
        if let Some(custom) = event.sound_custom.as_deref() {
            event.sound_custom_data = storage::sound_file_data_url(Path::new(custom.trim()));
        }
    }
    let payload = serde_json::json!({
        "app": storage::APP_NAME,
        "format": 2,
        "kind": "calendar",
        "exported_at": Utc::now(),
        "name": name.unwrap_or("My calendar"),
        "events": portable,
    });
    let mut json = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    json.push('\n');
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(events.len())
}

/// Lê e interpreta um arquivo de calendário local (JSON ou ICS).
pub fn import_calendar_file(path: &Path, tr: &Tr) -> Result<ImportedCalendar, String> {
    let meta = fs::metadata(path).map_err(|e| tr.import_read_failed(&e.to_string()))?;
    if meta.len() > MAX_CALENDAR_FILE_BYTES {
        return Err(tr.calendar_too_large.to_string());
    }
    let text = fs::read_to_string(path).map_err(|e| tr.import_read_failed(&e.to_string()))?;
    parse_calendar_text(&text, tr)
}

/// Interpreta o conteúdo de um calendário em JSON ou iCalendar (ICS).
pub fn parse_calendar_text(text: &str, tr: &Tr) -> Result<ImportedCalendar, String> {
    let cleaned = text.trim_start_matches('\u{feff}').trim();
    if cleaned.is_empty() {
        return Err(tr.calendar_invalid.to_string());
    }
    let upper = cleaned.to_ascii_uppercase();
    if cleaned.starts_with('{') || cleaned.starts_with('[') {
        parse_json_calendar(cleaned, tr)
    } else if upper.contains("BEGIN:VCALENDAR") || upper.contains("BEGIN:VEVENT") {
        parse_ics_calendar(cleaned, tr)
    } else {
        Err(tr.calendar_invalid.to_string())
    }
}

fn parse_json_calendar(text: &str, tr: &Tr) -> Result<ImportedCalendar, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|_| tr.import_invalid_json.to_string())?;
    let now = Utc::now();

    let (name, raw_events): (Option<String>, Vec<Value>) = if let Some(arr) = value.as_array() {
        (None, arr.clone())
    } else if let Some(obj) = value.as_object() {
        let name = obj
            .get("name")
            .or_else(|| obj.get("calendar"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if let Some(arr) = obj
            .get("events")
            .or_else(|| obj.get("calendar_events"))
            .and_then(|v| v.as_array())
        {
            (name, arr.clone())
        } else if obj.contains_key("title")
            || obj.contains_key("month")
            || obj.contains_key("date")
            || obj.contains_key("rule")
        {
            (name, vec![value.clone()])
        } else {
            return Err(tr.calendar_invalid.to_string());
        }
    } else {
        return Err(tr.calendar_invalid.to_string());
    };

    if raw_events.len() > MAX_IMPORT_EVENTS {
        return Err(tr.calendar_too_many.to_string());
    }

    let mut events = Vec::new();
    for raw in &raw_events {
        if let Some(event) = parse_event_value(raw, tr, now) {
            events.push(event);
        }
    }
    if events.is_empty() {
        return Err(tr.calendar_invalid.to_string());
    }
    storage::sanitize_calendar_events(&mut events, tr);
    storage::materialize_event_sounds(&mut events);
    Ok(ImportedCalendar { name, events })
}

fn parse_event_value(raw: &Value, tr: &Tr, now: DateTime<Utc>) -> Option<CalendarEvent> {
    let obj = raw.as_object()?;
    let title = obj
        .get("title")
        .or_else(|| obj.get("name"))
        .or_else(|| obj.get("summary"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if title.is_empty() {
        return None;
    }
    let description = obj
        .get("description")
        .or_else(|| obj.get("notes"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let image = obj
        .get("image")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| s.starts_with("data:image/") && s.len() <= storage::MAX_IMAGE_DATA_URL);

    let mut rule: Option<CalendarRule> = None;
    if let Some(r) = obj.get("rule") {
        if let Ok(parsed) = serde_json::from_value::<CalendarRule>(r.clone()) {
            rule = Some(parsed);
        }
    }
    if rule.is_none() {
        if let Some(offset) = obj.get("easter_offset").and_then(|v| v.as_i64()) {
            rule = Some(CalendarRule::Easter {
                offset_days: offset as i32,
            });
        }
    }
    if rule.is_none() {
        if let Some(offset) = obj.get("orthodox_easter_offset").and_then(|v| v.as_i64()) {
            rule = Some(CalendarRule::OrthodoxEaster {
                offset_days: offset as i32,
            });
        }
    }
    if rule.is_none() {
        let month = obj.get("julian_month").and_then(|v| v.as_u64());
        let day = obj.get("julian_day").and_then(|v| v.as_u64());
        if let (Some(m), Some(d)) = (month, day) {
            rule = Some(CalendarRule::JulianAnnual {
                month: m as u32,
                day: d as u32,
            });
        }
    }
    if rule.is_none() {
        let month = obj.get("hijri_month").and_then(|v| v.as_u64());
        let day = obj.get("hijri_day").and_then(|v| v.as_u64());
        if let (Some(m), Some(d)) = (month, day) {
            rule = Some(CalendarRule::Hijri {
                month: m as u32,
                day: d as u32,
            });
        }
    }
    if rule.is_none() {
        let month = obj.get("chinese_month").and_then(|v| v.as_u64());
        let day = obj.get("chinese_day").and_then(|v| v.as_u64());
        if let (Some(m), Some(d)) = (month, day) {
            rule = Some(CalendarRule::ChineseLunar {
                month: m as u32,
                day: d as u32,
            });
        }
    }
    if rule.is_none()
        && matches!(
            obj.get("solar_term").and_then(|v| v.as_str()),
            Some(value) if value.eq_ignore_ascii_case("qingming")
        )
    {
        rule = Some(CalendarRule::Qingming);
    }
    if rule.is_none() {
        let month = obj.get("month").and_then(|v| v.as_u64());
        let day = obj.get("day").and_then(|v| v.as_u64());
        if let (Some(m), Some(d)) = (month, day) {
            rule = Some(CalendarRule::Annual {
                month: m as u32,
                day: d as u32,
            });
        }
    }
    if rule.is_none() {
        if let Some(date) = obj.get("date").and_then(|v| v.as_str()) {
            if let Some((m, d)) = parse_month_day(date) {
                rule = Some(CalendarRule::Annual { month: m, day: d });
            }
        }
    }
    let rule = rule?;

    let has_hour = obj.get("hour").is_some();
    let mut hour = obj.get("hour").and_then(|v| v.as_u64()).unwrap_or(9) as u32;
    let mut minute = obj.get("minute").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    if !has_hour {
        if let Some(time) = obj.get("time").and_then(|v| v.as_str()) {
            if let Some((h, m)) = parse_time(time) {
                hour = h;
                minute = m;
            }
        }
    }

    let id = obj
        .get("id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or_else(Uuid::new_v4);
    let last_fired_year = obj
        .get("last_fired_year")
        .and_then(|v| v.as_i64())
        .map(|y| y as i32);
    let last_fired_on = obj
        .get("last_fired_on")
        .and_then(|v| serde_json::from_value::<chrono::NaiveDate>(v.clone()).ok());
    let source = obj
        .get("source")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| Some(IMPORTED_SOURCE.to_string()));
    let calendar = obj
        .get("calendar")
        .or_else(|| obj.get("calendar_name"))
        .or_else(|| obj.get("tag"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let created_at = obj
        .get("created_at")
        .and_then(|v| serde_json::from_value::<DateTime<Utc>>(v.clone()).ok())
        .unwrap_or(now);
    let sound = obj
        .get("sound")
        .and_then(|v| serde_json::from_value::<NotificationSound>(v.clone()).ok());
    let sound_custom = obj
        .get("sound_custom")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let sound_custom_data = obj
        .get("sound_custom_data")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| {
            !s.is_empty() && s.len() <= storage::MAX_SOUND_DATA_URL && s.starts_with("data:audio/")
        });

    let _ = tr;
    Some(CalendarEvent {
        id,
        title,
        description,
        rule,
        hour: hour.min(23),
        minute: minute.min(59),
        image,
        sound,
        sound_custom,
        sound_custom_data,
        last_fired_year,
        last_fired_on,
        source,
        calendar,
        created_at,
    })
}

fn parse_time(text: &str) -> Option<(u32, u32)> {
    let mut parts = text.trim().split(':');
    let hour = parts.next()?.trim().parse::<u32>().ok()?;
    let minute = parts.next().unwrap_or("0").trim().parse::<u32>().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some((hour, minute))
}

fn parse_month_day(text: &str) -> Option<(u32, u32)> {
    let trimmed = text.trim();
    let sep = if trimmed.contains('-') { '-' } else { '/' };
    let parts: Vec<&str> = trimmed.split(sep).collect();
    match parts.as_slice() {
        [a, b] => {
            let m = a.trim().parse::<u32>().ok()?;
            let d = b.trim().parse::<u32>().ok()?;
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                Some((m, d))
            } else {
                None
            }
        }
        [_y, m, d] if sep == '-' => {
            let m = m.trim().parse::<u32>().ok()?;
            let d = d.trim().parse::<u32>().ok()?;
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                Some((m, d))
            } else {
                None
            }
        }
        [d, m, _y] if sep == '/' => {
            let d = d.trim().parse::<u32>().ok()?;
            let m = m.trim().parse::<u32>().ok()?;
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                Some((m, d))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_ics_calendar(text: &str, tr: &Tr) -> Result<ImportedCalendar, String> {
    let now = Utc::now();
    let mut lines: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if (line.starts_with(' ') || line.starts_with('\t')) && !lines.is_empty() {
            if let Some(last) = lines.last_mut() {
                last.push_str(line.trim_start());
            }
        } else {
            lines.push(line.to_string());
        }
    }

    let mut events: Vec<CalendarEvent> = Vec::new();
    let mut calendar_name: Option<String> = None;
    let mut in_event = false;
    let mut summary = String::new();
    let mut description = String::new();
    let mut dtstart: Option<(u32, u32, u32, u32)> = None;
    let mut yearly_ok = true;
    let mut has_dtstart = false;

    for line in &lines {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:VEVENT") {
            in_event = true;
            summary.clear();
            description.clear();
            dtstart = None;
            yearly_ok = true;
            has_dtstart = false;
            continue;
        }
        if upper.starts_with("END:VEVENT") {
            if in_event {
                if let Some((month, day, hour, minute)) = dtstart {
                    if yearly_ok {
                        let title = if summary.trim().is_empty() {
                            tr.untitled_event.to_string()
                        } else {
                            summary.trim().to_string()
                        };
                        events.push(CalendarEvent {
                            id: Uuid::new_v4(),
                            title,
                            description: description.trim().to_string(),
                            rule: CalendarRule::Annual { month, day },
                            hour,
                            minute,
                            image: None,
                            sound: None,
                            sound_custom: None,
                            sound_custom_data: None,
                            last_fired_year: None,
                            last_fired_on: None,
                            source: Some(IMPORTED_SOURCE.to_string()),
                            calendar: None,
                            created_at: now,
                        });
                    }
                }
                let _ = has_dtstart;
            }
            in_event = false;
            continue;
        }
        if !in_event {
            if upper.starts_with("X-WR-CALNAME:") {
                if let Some((_, value)) = line.split_once(':') {
                    let trimmed = unescape_ics(value).trim().to_string();
                    if !trimmed.is_empty() {
                        calendar_name = Some(trimmed);
                    }
                }
            }
            continue;
        }
        let Some((left, value)) = line.split_once(':') else {
            continue;
        };
        let prop = left
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        match prop.as_str() {
            "SUMMARY" => summary = unescape_ics(value),
            "DESCRIPTION" => description = unescape_ics(value),
            "DTSTART" => {
                has_dtstart = true;
                if let Some((year, month, day, hour, minute)) = parse_ics_datetime(value) {
                    let _ = year;
                    dtstart = Some((month, day, hour, minute));
                }
            }
            "RRULE" => {
                let rule_upper = value.to_ascii_uppercase();
                if rule_upper.contains("FREQ=") && !rule_upper.contains("FREQ=YEARLY") {
                    yearly_ok = false;
                }
            }
            _ => {}
        }
    }

    if events.len() > MAX_IMPORT_EVENTS {
        return Err(tr.calendar_too_many.to_string());
    }
    if events.is_empty() {
        return Err(tr.calendar_invalid.to_string());
    }
    storage::sanitize_calendar_events(&mut events, tr);
    Ok(ImportedCalendar {
        name: calendar_name,
        events,
    })
}

/// Interpreta `20261225` ou `20261225T093000` (com ou sem `Z`).
/// Eventos de dia inteiro recebem 09:00 como horário padrão.
fn parse_ics_datetime(value: &str) -> Option<(i32, u32, u32, u32, u32)> {
    let trimmed = value.trim().trim_end_matches('Z');
    let (date_part, time_part) = match trimmed.split_once('T') {
        Some((d, t)) => (d, Some(t)),
        None => (trimmed, None),
    };
    let digits: String = date_part.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 {
        return None;
    }
    let year = digits[0..4].parse::<i32>().ok()?;
    let month = digits[4..6].parse::<u32>().ok()?;
    let day = digits[6..8].parse::<u32>().ok()?;
    let (hour, minute) = match time_part {
        Some(t) => {
            let tdigits: String = t.chars().filter(|c| c.is_ascii_digit()).collect();
            if tdigits.len() >= 4 {
                (
                    tdigits[0..2].parse::<u32>().ok()?,
                    tdigits[2..4].parse::<u32>().ok()?,
                )
            } else {
                (9, 0)
            }
        }
        None => (9, 0),
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    Some((year, month, day, hour, minute))
}

fn unescape_ics(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(',') => out.push(','),
                Some(';') => out.push(';'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Download pela internet
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchError {
    InvalidUrl,
    Network,
    TooLarge,
    Empty,
}

/// Baixa o conteúdo de um calendário (JSON ou ICS) com limites de tempo e
/// tamanho. Mensagens de erro nunca incluem a URL.
pub fn fetch_calendar(url: &str) -> Result<String, FetchError> {
    let url = url.trim();
    if url.is_empty() || url.chars().any(|c| c.is_whitespace()) {
        return Err(FetchError::InvalidUrl);
    }
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err(FetchError::InvalidUrl);
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(25))
        .user_agent(concat!("Memori/", env!("CARGO_PKG_VERSION")))
        .build();
    let response = agent.get(url).call().map_err(|_| FetchError::Network)?;
    let status = response.status();
    if !(200..300).contains(&status) {
        return Err(FetchError::Network);
    }
    if let Some(len) = response
        .header("Content-Length")
        .and_then(|v| v.trim().parse::<u64>().ok())
    {
        if len as usize > MAX_FETCH_BYTES {
            return Err(FetchError::TooLarge);
        }
    }
    let mut buf = Vec::new();
    response
        .into_reader()
        .take((MAX_FETCH_BYTES + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|_| FetchError::Network)?;
    if buf.len() > MAX_FETCH_BYTES {
        return Err(FetchError::TooLarge);
    }
    if buf.is_empty() {
        return Err(FetchError::Empty);
    }
    let text = String::from_utf8(buf).map_err(|_| FetchError::Empty)?;
    if text.trim().is_empty() {
        return Err(FetchError::Empty);
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easter_and_builtin_packs() {
        let packs_en = builtin_packs(Language::En);
        let packs_pt = builtin_packs(Language::PtBr);
        assert_eq!(packs_en.len(), 7);
        assert_eq!(packs_en[0].id, WESTERN_PACK);
        assert_eq!(packs_en[1].id, BRAZIL_PACK);
        assert_eq!(packs_en[2].id, ISLAMIC_PACK);
        assert_eq!(packs_en[3].id, CHINESE_PACK);
        assert_eq!(packs_en[4].id, CATHOLIC_PACK);
        assert_eq!(packs_en[5].id, ORTHODOX_PACK);
        assert_eq!(packs_en[6].id, US_PACK);
        assert_eq!(packs_en[0].events.len(), 5);
        assert_eq!(packs_en[1].events.len(), 11);
        assert_eq!(packs_en[2].events.len(), 10);
        assert_eq!(packs_en[3].events.len(), 9);
        assert_eq!(packs_en[4].events.len(), 17);
        assert_eq!(packs_en[5].events.len(), 24);
        assert_eq!(packs_en[6].events.len(), 11);
        assert_eq!(packs_pt[1].name, "Feriados Brasileiros");
        assert_ne!(packs_en[0].name, packs_pt[0].name);

        let easter = packs_en[0]
            .events
            .iter()
            .find(|e| matches!(e.rule, CalendarRule::Easter { offset_days: 0 }))
            .unwrap();
        assert_eq!(
            easter.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 4, 5)
        );
        assert!(packs_en[0].events.iter().all(|e| e.image.is_some()));

        let carnival = packs_en[1]
            .events
            .iter()
            .find(|e| matches!(e.rule, CalendarRule::Easter { offset_days: -47 }))
            .unwrap();
        assert_eq!(
            carnival.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 2, 17)
        );
        assert_eq!(
            carnival.date_in_year(2025),
            chrono::NaiveDate::from_ymd_opt(2025, 3, 4)
        );
        let good_friday = packs_en[1]
            .events
            .iter()
            .find(|e| matches!(e.rule, CalendarRule::Easter { offset_days: -2 }))
            .unwrap();
        assert_eq!(
            good_friday.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 4, 3)
        );
    }

    #[test]
    fn islamic_pack_dates_and_export_roundtrip() {
        let packs = builtin_packs(Language::PtBr);
        let islamic = &packs[2];
        assert_eq!(islamic.id, ISLAMIC_PACK);
        assert_eq!(islamic.name, "Calendário Islâmico (Hijri)");
        assert_eq!(islamic.events.len(), 10);
        assert!(islamic.events.iter().all(|event| event.image.is_some()
            && event.source.as_deref() == Some(ISLAMIC_PACK)
            && event.rule.is_movable()
            && (event.hour, event.minute) == (9, 0)));

        let expected = [
            ((7, 27), (2027, 1, 5)),
            ((8, 15), (2027, 1, 23)),
            ((9, 1), (2027, 2, 8)),
            ((9, 27), (2027, 3, 6)),
            ((10, 1), (2027, 3, 9)),
            ((12, 9), (2027, 5, 15)),
            ((12, 10), (2027, 5, 16)),
            ((1, 1), (2027, 6, 6)),
            ((1, 10), (2027, 6, 15)),
            ((3, 12), (2027, 8, 14)),
        ];
        let jan1 = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        for ((month, day), (year, month_g, day_g)) in expected {
            let rule = CalendarRule::Hijri { month, day };
            let event = islamic
                .events
                .iter()
                .find(|event| event.rule == rule)
                .unwrap();
            let date = chrono::NaiveDate::from_ymd_opt(year, month_g, day_g).unwrap();
            assert_eq!(event.date_in_year(year), Some(date));
            assert_eq!(event.next_occurrence(jan1), Some(date));
            assert!(event.occurs_on(date));
        }

        // 27 Rajab ocorre duas vezes no ano gregoriano de 2027.
        let isra = islamic
            .events
            .iter()
            .find(|event| event.rule == CalendarRule::Hijri { month: 7, day: 27 })
            .unwrap();
        let after_first = chrono::NaiveDate::from_ymd_opt(2027, 1, 6).unwrap();
        let second = chrono::NaiveDate::from_ymd_opt(2027, 12, 25).unwrap();
        assert_eq!(isra.next_occurrence(after_first), Some(second));
        assert!(isra.occurs_on(second));

        let tr = Language::PtBr.tr();
        let dir = std::env::temp_dir().join(format!("rc-cal-islamic-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("islamic.json");
        export_events(&path, &islamic.events, Some("Islâmico")).unwrap();
        let imported = import_calendar_file(&path, tr).unwrap();
        assert_eq!(imported.events.len(), 10);
        assert!(imported.events.iter().any(|event| event.rule
            == CalendarRule::Hijri { month: 9, day: 1 }
            && event.source.as_deref() == Some(ISLAMIC_PACK)));
        assert!(imported.events.iter().all(|event| event.image.is_some()));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn chinese_pack_dates_and_export_roundtrip() {
        let packs = builtin_packs(Language::PtBr);
        let chinese = &packs[3];
        assert_eq!(chinese.id, CHINESE_PACK);
        assert_eq!(chinese.name, "Feriados Chineses");
        assert_eq!(chinese.events.len(), 9);
        assert!(chinese
            .events
            .iter()
            .all(|event| event.image.is_some() && event.source.as_deref() == Some(CHINESE_PACK)));

        let expected = [
            (
                CalendarRule::Annual { month: 1, day: 1 },
                (0, 0),
                (2027, 1, 1),
            ),
            (
                CalendarRule::ChineseLunar { month: 12, day: 30 },
                (9, 0),
                (2027, 2, 5),
            ),
            (
                CalendarRule::ChineseLunar { month: 1, day: 1 },
                (9, 0),
                (2027, 2, 6),
            ),
            (CalendarRule::Qingming, (9, 0), (2027, 4, 5)),
            (
                CalendarRule::Annual { month: 5, day: 1 },
                (9, 0),
                (2027, 5, 1),
            ),
            (
                CalendarRule::ChineseLunar { month: 5, day: 5 },
                (9, 0),
                (2027, 6, 9),
            ),
            (
                CalendarRule::ChineseLunar { month: 8, day: 15 },
                (9, 0),
                (2027, 9, 15),
            ),
            (
                CalendarRule::Annual { month: 10, day: 1 },
                (9, 0),
                (2027, 10, 1),
            ),
            (
                CalendarRule::ChineseLunar { month: 9, day: 9 },
                (9, 0),
                (2027, 10, 8),
            ),
        ];
        let jan1 = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        for (rule, (hour, minute), (year, month, day)) in expected {
            let event = chinese
                .events
                .iter()
                .find(|event| event.rule == rule)
                .unwrap();
            assert_eq!((event.hour, event.minute), (hour, minute));
            let date = chrono::NaiveDate::from_ymd_opt(year, month, day).unwrap();
            assert_eq!(event.date_in_year(year), Some(date));
            assert_eq!(event.next_occurrence(jan1), Some(date));
            assert!(event.occurs_on(date));
        }
        let fixed = chinese
            .events
            .iter()
            .filter(|event| !event.rule.is_movable())
            .count();
        assert_eq!(fixed, 3);
        let movable = chinese
            .events
            .iter()
            .filter(|event| event.rule.is_movable())
            .count();
        assert_eq!(movable, 6);

        let tr = Language::PtBr.tr();
        let dir = std::env::temp_dir().join(format!("rc-cal-chinese-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("chinese.json");
        export_events(&path, &chinese.events, Some("Chinês")).unwrap();
        let imported = import_calendar_file(&path, tr).unwrap();
        assert_eq!(imported.events.len(), 9);
        assert!(imported.events.iter().any(|event| event.rule
            == CalendarRule::ChineseLunar { month: 12, day: 30 }
            && event.source.as_deref() == Some(CHINESE_PACK)));
        assert!(imported
            .events
            .iter()
            .any(|event| event.rule == CalendarRule::Qingming));
        assert!(imported.events.iter().all(|event| event.image.is_some()));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn catholic_pack_dates_and_export_roundtrip() {
        let packs = builtin_packs(Language::PtBr);
        let catholic = &packs[4];
        assert_eq!(catholic.id, CATHOLIC_PACK);
        assert_eq!(catholic.name, "Calendário Litúrgico Católico");
        assert_eq!(catholic.events.len(), 17);
        assert!(catholic
            .events
            .iter()
            .all(|event| event.source.as_deref() == Some(CATHOLIC_PACK)
                && (event.hour, event.minute) == (9, 0)));
        assert!(catholic.events.iter().all(|event| event.image.is_some()));

        let expected = [
            (CalendarRule::Annual { month: 1, day: 1 }, (2027, 1, 1)),
            (CalendarRule::Annual { month: 1, day: 6 }, (2027, 1, 6)),
            (CalendarRule::Easter { offset_days: -46 }, (2027, 2, 10)),
            (CalendarRule::Easter { offset_days: -7 }, (2027, 3, 21)),
            (CalendarRule::Easter { offset_days: -3 }, (2027, 3, 25)),
            (CalendarRule::Easter { offset_days: -2 }, (2027, 3, 26)),
            (CalendarRule::Easter { offset_days: 0 }, (2027, 3, 28)),
            (CalendarRule::Easter { offset_days: 7 }, (2027, 4, 4)),
            (CalendarRule::Easter { offset_days: 42 }, (2027, 5, 9)),
            (CalendarRule::Easter { offset_days: 49 }, (2027, 5, 16)),
            (CalendarRule::Easter { offset_days: 56 }, (2027, 5, 23)),
            (CalendarRule::Easter { offset_days: 60 }, (2027, 5, 27)),
            (CalendarRule::Annual { month: 8, day: 15 }, (2027, 8, 15)),
            (CalendarRule::Annual { month: 11, day: 1 }, (2027, 11, 1)),
            (CalendarRule::Annual { month: 11, day: 2 }, (2027, 11, 2)),
            (CalendarRule::Annual { month: 12, day: 8 }, (2027, 12, 8)),
            (CalendarRule::Annual { month: 12, day: 25 }, (2027, 12, 25)),
        ];
        let jan1 = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        for (rule, (year, month, day)) in expected {
            let event = catholic
                .events
                .iter()
                .find(|event| event.rule == rule)
                .unwrap();
            let date = chrono::NaiveDate::from_ymd_opt(year, month, day).unwrap();
            assert_eq!(event.date_in_year(year), Some(date));
            assert_eq!(event.next_occurrence(jan1), Some(date));
            assert!(event.occurs_on(date));
        }
        assert_eq!(
            catholic
                .events
                .iter()
                .filter(|event| !event.rule.is_movable())
                .count(),
            7
        );
        assert_eq!(
            catholic
                .events
                .iter()
                .filter(|event| event.rule.is_movable())
                .count(),
            10
        );

        // Datas móveis acompanham a Páscoa em outros anos.
        let ash = catholic
            .events
            .iter()
            .find(|event| event.rule == CalendarRule::Easter { offset_days: -46 })
            .unwrap();
        assert_eq!(
            ash.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 2, 18)
        );
        assert_eq!(
            ash.date_in_year(2025),
            chrono::NaiveDate::from_ymd_opt(2025, 3, 5)
        );
        let ascension = catholic
            .events
            .iter()
            .find(|event| event.rule == CalendarRule::Easter { offset_days: 42 })
            .unwrap();
        assert_eq!(
            ascension.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 5, 17)
        );

        let tr = Language::PtBr.tr();
        let dir = std::env::temp_dir().join(format!("rc-cal-catholic-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("catholic.json");
        export_events(&path, &catholic.events, Some("Católico")).unwrap();
        let imported = import_calendar_file(&path, tr).unwrap();
        assert_eq!(imported.events.len(), 17);
        let imported_ascension = imported
            .events
            .iter()
            .find(|event| event.rule == CalendarRule::Easter { offset_days: 42 })
            .unwrap();
        assert_eq!(imported_ascension.source.as_deref(), Some(CATHOLIC_PACK));
        assert_eq!(
            decode_data_url(imported_ascension.image.as_deref().unwrap()).unwrap(),
            IMG_CATHOLIC_ASCENSION
        );
        assert_eq!(
            imported
                .events
                .iter()
                .filter(|event| event.image.is_some())
                .count(),
            17
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn orthodox_pack_dates_and_export_roundtrip() {
        let packs = builtin_packs(Language::PtBr);
        let orthodox = &packs[5];
        assert_eq!(orthodox.id, ORTHODOX_PACK);
        assert_eq!(orthodox.name, "Calendário da Igreja Ortodoxa");
        assert_eq!(orthodox.events.len(), 24);
        assert!(orthodox
            .events
            .iter()
            .all(|event| event.source.as_deref() == Some(ORTHODOX_PACK)
                && (event.hour, event.minute) == (9, 0)));
        let no_image: Vec<_> = orthodox
            .events
            .iter()
            .filter(|event| event.image.is_none())
            .collect();
        assert_eq!(no_image.len(), 1);
        assert_eq!(
            no_image[0].rule,
            CalendarRule::JulianAnnual { month: 1, day: 1 }
        );

        let expected = [
            (
                CalendarRule::JulianAnnual { month: 1, day: 1 },
                (2027, 1, 14),
            ),
            (
                CalendarRule::JulianAnnual { month: 1, day: 6 },
                (2027, 1, 19),
            ),
            (
                CalendarRule::JulianAnnual { month: 2, day: 2 },
                (2027, 2, 15),
            ),
            (
                CalendarRule::JulianAnnual { month: 3, day: 25 },
                (2027, 4, 7),
            ),
            (
                CalendarRule::JulianAnnual { month: 6, day: 24 },
                (2027, 7, 7),
            ),
            (
                CalendarRule::JulianAnnual { month: 6, day: 29 },
                (2027, 7, 12),
            ),
            (
                CalendarRule::JulianAnnual { month: 8, day: 6 },
                (2027, 8, 19),
            ),
            (
                CalendarRule::JulianAnnual { month: 8, day: 15 },
                (2027, 8, 28),
            ),
            (
                CalendarRule::JulianAnnual { month: 9, day: 8 },
                (2027, 9, 21),
            ),
            (
                CalendarRule::JulianAnnual { month: 9, day: 14 },
                (2027, 9, 27),
            ),
            (
                CalendarRule::JulianAnnual { month: 11, day: 21 },
                (2027, 12, 4),
            ),
            (
                CalendarRule::JulianAnnual { month: 12, day: 25 },
                (2027, 1, 7),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: -49 },
                (2027, 3, 14),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: -48 },
                (2027, 3, 15),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: -42 },
                (2027, 3, 21),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: -7 },
                (2027, 4, 25),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: -3 },
                (2027, 4, 29),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: -2 },
                (2027, 4, 30),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: -1 },
                (2027, 5, 1),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: 0 },
                (2027, 5, 2),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: 7 },
                (2027, 5, 9),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: 39 },
                (2027, 6, 10),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: 49 },
                (2027, 6, 20),
            ),
            (
                CalendarRule::OrthodoxEaster { offset_days: 56 },
                (2027, 6, 27),
            ),
        ];
        let jan1 = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        for (rule, (year, month, day)) in expected {
            let event = orthodox
                .events
                .iter()
                .find(|event| event.rule == rule)
                .unwrap();
            let date = chrono::NaiveDate::from_ymd_opt(year, month, day).unwrap();
            assert_eq!(event.date_in_year(year), Some(date));
            assert_eq!(event.next_occurrence(jan1), Some(date));
            assert!(event.occurs_on(date));
        }
        assert_eq!(
            orthodox
                .events
                .iter()
                .filter(|event| !event.rule.is_movable())
                .count(),
            12
        );
        assert_eq!(
            orthodox
                .events
                .iter()
                .filter(|event| event.rule.is_movable())
                .count(),
            12
        );

        // Em 2026 a Páscoa ortodoxa é em 12 de abril (a ocidental é em 5 de abril).
        let pascha = orthodox
            .events
            .iter()
            .find(|event| event.rule == CalendarRule::OrthodoxEaster { offset_days: 0 })
            .unwrap();
        assert_eq!(
            pascha.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 4, 12)
        );
        let ascension = orthodox
            .events
            .iter()
            .find(|event| event.rule == CalendarRule::OrthodoxEaster { offset_days: 39 })
            .unwrap();
        assert_eq!(
            ascension.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 5, 21)
        );

        let tr = Language::PtBr.tr();
        let dir = std::env::temp_dir().join(format!("rc-cal-orthodox-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("orthodox.json");
        export_events(&path, &orthodox.events, Some("Ortodoxo")).unwrap();
        let imported = import_calendar_file(&path, tr).unwrap();
        assert_eq!(imported.events.len(), 24);
        assert!(imported.events.iter().any(|event| event.rule
            == CalendarRule::OrthodoxEaster { offset_days: 0 }
            && event.source.as_deref() == Some(ORTHODOX_PACK)));
        assert!(imported.events.iter().any(|event| event.rule
            == CalendarRule::JulianAnnual { month: 12, day: 25 }
            && event.source.as_deref() == Some(ORTHODOX_PACK)));
        assert_eq!(
            imported
                .events
                .iter()
                .filter(|event| event.image.is_some())
                .count(),
            23
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn us_pack_dates_and_export_roundtrip() {
        let packs = builtin_packs(Language::PtBr);
        let us = &packs[6];
        assert_eq!(us.id, US_PACK);
        assert_eq!(us.name, "Feriados Federais dos EUA");
        assert_eq!(us.events.len(), 11);
        assert!(us.events.iter().all(|event| event.image.is_some()
            && event.source.as_deref() == Some(US_PACK)
            && (event.hour, event.minute)
                == (if matches!(event.rule, CalendarRule::Annual { month: 1, day: 1 }) {
                    (0, 0)
                } else {
                    (9, 0)
                })));

        let expected = [
            (CalendarRule::Annual { month: 1, day: 1 }, (2027, 1, 1)),
            (
                CalendarRule::NthWeekday {
                    month: 1,
                    weekday: 0,
                    nth: 3,
                },
                (2027, 1, 18),
            ),
            (
                CalendarRule::NthWeekday {
                    month: 2,
                    weekday: 0,
                    nth: 3,
                },
                (2027, 2, 15),
            ),
            (
                CalendarRule::NthWeekday {
                    month: 5,
                    weekday: 0,
                    nth: -1,
                },
                (2027, 5, 31),
            ),
            (CalendarRule::Annual { month: 6, day: 19 }, (2027, 6, 19)),
            (CalendarRule::Annual { month: 7, day: 4 }, (2027, 7, 4)),
            (
                CalendarRule::NthWeekday {
                    month: 9,
                    weekday: 0,
                    nth: 1,
                },
                (2027, 9, 6),
            ),
            (
                CalendarRule::NthWeekday {
                    month: 10,
                    weekday: 0,
                    nth: 2,
                },
                (2027, 10, 11),
            ),
            (CalendarRule::Annual { month: 11, day: 11 }, (2027, 11, 11)),
            (
                CalendarRule::NthWeekday {
                    month: 11,
                    weekday: 3,
                    nth: 4,
                },
                (2027, 11, 25),
            ),
            (CalendarRule::Annual { month: 12, day: 25 }, (2027, 12, 25)),
        ];
        let jan1 = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        for (rule, (year, month, day)) in expected {
            let event = us.events.iter().find(|event| event.rule == rule).unwrap();
            let date = chrono::NaiveDate::from_ymd_opt(year, month, day).unwrap();
            assert_eq!(event.date_in_year(year), Some(date));
            assert_eq!(event.next_occurrence(jan1), Some(date));
            assert!(event.occurs_on(date));
        }
        assert_eq!(
            us.events
                .iter()
                .filter(|event| !event.rule.is_movable())
                .count(),
            5
        );
        assert_eq!(
            us.events
                .iter()
                .filter(|event| event.rule.is_movable())
                .count(),
            6
        );
        // Datas móveis acompanham o calendário em outros anos.
        let memorial = us
            .events
            .iter()
            .find(|event| {
                event.rule
                    == CalendarRule::NthWeekday {
                        month: 5,
                        weekday: 0,
                        nth: -1,
                    }
            })
            .unwrap();
        assert_eq!(
            memorial.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 5, 25)
        );
        let thanksgiving = us
            .events
            .iter()
            .find(|event| {
                event.rule
                    == CalendarRule::NthWeekday {
                        month: 11,
                        weekday: 3,
                        nth: 4,
                    }
            })
            .unwrap();
        assert_eq!(
            thanksgiving.date_in_year(2025),
            chrono::NaiveDate::from_ymd_opt(2025, 11, 27)
        );

        let tr = Language::PtBr.tr();
        let dir = std::env::temp_dir().join(format!("rc-cal-us-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("us.json");
        export_events(&path, &us.events, Some("EUA")).unwrap();
        let imported = import_calendar_file(&path, tr).unwrap();
        assert_eq!(imported.events.len(), 11);
        assert!(imported.events.iter().any(|event| event.rule
            == CalendarRule::NthWeekday {
                month: 11,
                weekday: 3,
                nth: 4,
            }
            && event.source.as_deref() == Some(US_PACK)));
        assert!(imported.events.iter().all(|event| event.image.is_some()));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn brazilian_pack_uses_its_own_images() {
        let packs = builtin_packs(Language::PtBr);
        let western = &packs[0];
        let brazil = &packs[1];
        let catholic = &packs[4];

        let image_bytes = |pack: &CalendarPack, rule: CalendarRule| {
            let event = pack.events.iter().find(|e| e.rule == rule).unwrap();
            decode_data_url(event.image.as_deref().unwrap()).unwrap()
        };

        let newyear = CalendarRule::Annual { month: 1, day: 1 };
        let easter = CalendarRule::Easter { offset_days: 0 };
        let christmas = CalendarRule::Annual { month: 12, day: 25 };

        // O calendário Ocidental foi atualizado e compartilha as artes novas
        // das datas que coincidem com outros calendários.
        assert_eq!(image_bytes(western, newyear), IMG_NEW_YEAR);
        assert_eq!(
            image_bytes(western, CalendarRule::Annual { month: 2, day: 14 }),
            IMG_VALENTINE
        );
        assert_eq!(image_bytes(western, easter), IMG_EASTER);
        assert_eq!(
            image_bytes(western, CalendarRule::Annual { month: 10, day: 31 }),
            IMG_HALLOWEEN
        );
        assert_eq!(image_bytes(western, christmas), IMG_CHRISTMAS);

        // O calendário brasileiro usa as novas artes próprias.
        assert_eq!(image_bytes(brazil, newyear), IMG_BR_NEWYEAR);
        assert_eq!(
            image_bytes(brazil, CalendarRule::Easter { offset_days: -47 }),
            IMG_BR_CARNIVAL
        );
        assert_eq!(
            image_bytes(brazil, CalendarRule::Easter { offset_days: -2 }),
            IMG_BR_GOOD_FRIDAY
        );
        assert_eq!(image_bytes(brazil, easter), IMG_BR_EASTER);
        assert_eq!(
            image_bytes(brazil, CalendarRule::Annual { month: 4, day: 21 }),
            IMG_BR_TIRADENTES
        );
        assert_eq!(
            image_bytes(brazil, CalendarRule::Annual { month: 5, day: 1 }),
            IMG_BR_LABOR
        );
        assert_eq!(
            image_bytes(brazil, CalendarRule::Annual { month: 9, day: 7 }),
            IMG_BR_INDEPENDENCE
        );
        assert_eq!(
            image_bytes(brazil, CalendarRule::Annual { month: 10, day: 12 }),
            IMG_APARECIDA
        );
        assert_eq!(
            image_bytes(brazil, CalendarRule::Annual { month: 11, day: 2 }),
            IMG_FINADOS
        );
        assert_eq!(
            image_bytes(brazil, CalendarRule::Annual { month: 11, day: 15 }),
            IMG_REPUBLIC
        );
        assert_eq!(image_bytes(brazil, christmas), IMG_BR_CHRISTMAS);

        // O calendário católico usa as novas artes e reaproveita as imagens
        // das datas iguais (Finados e Natal).
        assert_eq!(
            image_bytes(catholic, CalendarRule::Annual { month: 1, day: 1 }),
            IMG_CATHOLIC_MARY
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Annual { month: 1, day: 6 }),
            IMG_CATHOLIC_EPIPHANY
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: -46 }),
            IMG_CATHOLIC_ASH_WEDNESDAY
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: -7 }),
            IMG_CATHOLIC_PALM_SUNDAY
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: -3 }),
            IMG_CATHOLIC_HOLY_THURSDAY
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: -2 }),
            IMG_CATHOLIC_GOOD_FRIDAY
        );
        assert_eq!(image_bytes(catholic, easter), IMG_EASTER);
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: 7 }),
            IMG_CATHOLIC_DIVINE_MERCY
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: 42 }),
            IMG_CATHOLIC_ASCENSION
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: 49 }),
            IMG_CATHOLIC_PENTECOST
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: 56 }),
            IMG_CATHOLIC_TRINITY
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Easter { offset_days: 60 }),
            IMG_CATHOLIC_CORPUS_CHRISTI
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Annual { month: 8, day: 15 }),
            IMG_CATHOLIC_ASSUMPTION
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Annual { month: 11, day: 1 }),
            IMG_CATHOLIC_ALL_SAINTS
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Annual { month: 11, day: 2 }),
            IMG_FINADOS
        );
        assert_eq!(
            image_bytes(catholic, CalendarRule::Annual { month: 12, day: 8 }),
            IMG_CATHOLIC_IMMACULATE
        );
        assert_eq!(image_bytes(catholic, christmas), IMG_CHRISTMAS);

        // Todas as artes embutidas estão padronizadas em 400x240.
        for pack in &packs {
            for event in pack.events.iter().filter(|event| event.image.is_some()) {
                let image = decode_image(event.image.as_deref().unwrap()).unwrap();
                assert_eq!(image.resolution(), [400, 240]);
            }
        }
        for event in &brazil.events {
            assert!(event.image.is_some());
        }
        let islamic = &packs[2];
        let chinese = &packs[3];
        let orthodox = &packs[5];
        let us = &packs[6];
        assert_eq!(
            islamic.events.iter().filter(|e| e.image.is_some()).count(),
            10
        );
        assert_eq!(
            chinese.events.iter().filter(|e| e.image.is_some()).count(),
            9
        );
        assert_eq!(
            orthodox.events.iter().filter(|e| e.image.is_some()).count(),
            23
        );
        assert_eq!(us.events.iter().filter(|e| e.image.is_some()).count(), 11);
        assert!(islamic.events.iter().all(|e| e.image.is_some()));
        assert!(chinese.events.iter().all(|e| e.image.is_some()));
    }

    #[test]
    fn pack_activate_and_remove() {
        let packs = builtin_packs(Language::En);
        let mut events = Vec::new();
        let now = Local::now();
        let added = activate_pack(&mut events, &packs[0], now);
        assert_eq!(added, 5);
        assert!(pack_active(&events, WESTERN_PACK));
        assert!(!pack_active(&events, BRAZIL_PACK));
        // O calendário do Brasil compartilha Ano Novo, Páscoa e Natal com o
        // Ocidental, mas os eventos dos dois calendários coexistem.
        let added_brazil = activate_pack(&mut events, &packs[1], now);
        assert_eq!(added_brazil, 11);
        assert_eq!(events.len(), 16);
        assert!(pack_active(&events, BRAZIL_PACK));
        // Reativar o mesmo pacote continua idempotente.
        assert_eq!(activate_pack(&mut events, &packs[1], now), 0);
        assert_eq!(events.len(), 16);
        let removed_brazil = remove_pack(&mut events, BRAZIL_PACK);
        assert_eq!(removed_brazil, 11);
        assert_eq!(events.len(), 5);
        let added_islamic = activate_pack(&mut events, &packs[2], now);
        assert_eq!(added_islamic, 10);
        assert!(pack_active(&events, ISLAMIC_PACK));
        assert_eq!(remove_pack(&mut events, ISLAMIC_PACK), 10);
        let added_chinese = activate_pack(&mut events, &packs[3], now);
        assert_eq!(added_chinese, 9);
        assert!(pack_active(&events, CHINESE_PACK));
        assert_eq!(remove_pack(&mut events, CHINESE_PACK), 9);
        let removed = remove_pack(&mut events, WESTERN_PACK);
        assert_eq!(removed, 5);
        assert!(events.is_empty());
        let added_catholic = activate_pack(&mut events, &packs[4], now);
        assert_eq!(added_catholic, 17);
        assert!(pack_active(&events, CATHOLIC_PACK));
        assert_eq!(remove_pack(&mut events, CATHOLIC_PACK), 17);
        let added_orthodox = activate_pack(&mut events, &packs[5], now);
        assert_eq!(added_orthodox, 24);
        assert!(pack_active(&events, ORTHODOX_PACK));
        assert_eq!(remove_pack(&mut events, ORTHODOX_PACK), 24);
        assert!(events.is_empty());
        let added_us = activate_pack(&mut events, &packs[6], now);
        assert_eq!(added_us, 11);
        assert!(pack_active(&events, US_PACK));
        assert_eq!(remove_pack(&mut events, US_PACK), 11);
        assert!(events.is_empty());
    }

    #[test]
    fn image_data_url_roundtrip() {
        let url = png_data_url(IMG_EASTER);
        assert!(url.starts_with("data:image/png;base64,"));
        let image = decode_image(&url).expect("decode image");
        assert_eq!(image.resolution(), [400, 240]);
    }

    #[test]
    fn parse_json_calendar_flexible_formats() {
        let tr = Language::En.tr();
        let json = r#"{
            "name": "My calendar",
            "events": [
                {"title": "Christmas", "description": "Merry Christmas!", "date": "12-25", "time": "09:30", "sound": "bell", "sound_custom": "  C:\\sounds\\natal.mp3  "},
                {"title": "New Year", "month": 1, "day": 1, "hour": 0, "minute": 0},
                {"title": "Easter", "easter_offset": 0, "time": "10:00"},
                {"title": "Ramadan", "hijri_month": 9, "hijri_day": 1},
                {"title": "Dragon Boat", "chinese_month": 5, "chinese_day": 5},
                {"title": "Qingming", "solar_term": "qingming"},
                {"title": "Orthodox Pascha", "orthodox_easter_offset": 0},
                {"title": "Orthodox Christmas", "julian_month": 12, "julian_day": 25}
            ]
        }"#;
        let parsed = parse_calendar_text(json, tr).unwrap();
        assert_eq!(parsed.name.as_deref(), Some("My calendar"));
        assert_eq!(parsed.events.len(), 8);
        assert_eq!(
            parsed.events[0].rule,
            CalendarRule::Annual { month: 12, day: 25 }
        );
        assert_eq!((parsed.events[0].hour, parsed.events[0].minute), (9, 30));
        assert_eq!(parsed.events[0].sound, Some(NotificationSound::Calendar1));
        assert_eq!(
            parsed.events[0].sound_custom.as_deref(),
            Some(r"C:\sounds\natal.mp3")
        );
        assert!(parsed.events[1].sound.is_none());
        assert!(parsed.events[1].sound_custom.is_none());
        assert_eq!(
            parsed.events[2].rule,
            CalendarRule::Easter { offset_days: 0 }
        );
        assert_eq!(parsed.events[2].source.as_deref(), Some(IMPORTED_SOURCE));
        assert_eq!(
            parsed.events[3].rule,
            CalendarRule::Hijri { month: 9, day: 1 }
        );
        assert_eq!(
            parsed.events[4].rule,
            CalendarRule::ChineseLunar { month: 5, day: 5 }
        );
        assert_eq!(parsed.events[5].rule, CalendarRule::Qingming);
        assert_eq!(parsed.events[5].source.as_deref(), Some(IMPORTED_SOURCE));
        assert_eq!(
            parsed.events[6].rule,
            CalendarRule::OrthodoxEaster { offset_days: 0 }
        );
        assert_eq!(
            parsed.events[7].rule,
            CalendarRule::JulianAnnual { month: 12, day: 25 }
        );
    }

    #[test]
    fn parse_exported_calendar_roundtrip() {
        let tr = Language::En.tr();
        let packs = builtin_packs(Language::En);
        let dir = std::env::temp_dir().join(format!("rc-cal-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("calendar.json");
        export_events(&path, &packs[0].events, Some("Western")).unwrap();
        let imported = import_calendar_file(&path, tr).unwrap();
        assert_eq!(imported.events.len(), 5);
        assert_eq!(imported.events[0].id, packs[0].events[0].id);
        assert!(imported.events[0].image.is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn exported_calendar_embeds_custom_audio() {
        let tr = Language::En.tr();
        let dir = std::env::temp_dir().join(format!("rc-cal-audio-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let audio_path = dir.join("festa.mp3");
        let audio_bytes = b"ID3-calendar-audio-test";
        fs::write(&audio_path, audio_bytes).unwrap();
        let mut event =
            CalendarEvent::new_annual("Festa", "", 12, 31, 23, 30, None, None, Utc::now());
        event.sound_custom = Some(audio_path.display().to_string());
        let export_path = dir.join("calendar.json");
        export_events(
            &export_path,
            std::slice::from_ref(&event),
            Some("Minha agenda"),
        )
        .unwrap();
        let exported: Value =
            serde_json::from_str(&fs::read_to_string(&export_path).unwrap()).unwrap();
        assert!(exported["events"][0]["sound_custom_data"]
            .as_str()
            .is_some_and(|data| data.starts_with("data:audio/mpeg;base64,")));

        fs::remove_file(&audio_path).unwrap();
        let imported = import_calendar_file(&export_path, tr).unwrap();
        let restored = imported.events[0]
            .sound_custom
            .as_deref()
            .expect("custom event audio restored");
        assert!(restored.ends_with("festa.mp3"));
        assert_eq!(fs::read(restored).unwrap(), audio_bytes);
        assert!(imported.events[0].sound_custom_data.is_none());
        if let Some(parent) = Path::new(restored).parent() {
            let _ = fs::remove_dir_all(parent);
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn calendar_export_roundtrip_preserves_calendar_tag() {
        let tr = Language::En.tr();
        let dir = std::env::temp_dir().join(format!("rc-cal-tag-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let mut event =
            CalendarEvent::new_annual("Festa", "", 12, 31, 23, 30, None, None, Utc::now());
        event.calendar = Some("Família".into());
        let path = dir.join("selected-calendar.json");
        export_events(&path, std::slice::from_ref(&event), Some("Família")).unwrap();

        let exported: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(exported["name"], "Família");
        assert_eq!(exported["events"][0]["calendar"], "Família");

        let imported = import_calendar_file(&path, tr).unwrap();
        assert_eq!(imported.name.as_deref(), Some("Família"));
        assert_eq!(imported.events.len(), 1);
        assert_eq!(imported.events[0].calendar.as_deref(), Some("Família"));

        // Arquivos antigos, sem o campo de calendário, continuam válidos.
        let legacy = r#"{"events":[{"title":"Old","month":1,"day":1}]}"#;
        let parsed = parse_calendar_text(legacy, tr).unwrap();
        assert!(parsed.events[0].calendar.is_none());

        // Aceita também calendar_name/tag e normaliza espaços.
        let tagged =
            r#"{"events":[{"title":"Tagged","month":1,"day":1,"calendar":"  Trabalho  "}]}"#;
        let parsed = parse_calendar_text(tagged, tr).unwrap();
        assert_eq!(parsed.events[0].calendar.as_deref(), Some("Trabalho"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn parse_ics_calendar() {
        let tr = Language::En.tr();
        let ics = "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
X-WR-CALNAME:Internet calendar\r\n\
BEGIN:VEVENT\r\n\
SUMMARY:Christmas\r\n\
DESCRIPTION:Today is Christmas.\\nMerry Christmas!\r\n\
DTSTART;VALUE=DATE:20261225\r\n\
RRULE:FREQ=YEARLY\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
SUMMARY:Weekly thing\r\n\
DTSTART:20260101T100000Z\r\n\
RRULE:FREQ=WEEKLY\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
SUMMARY:Party\r\n\
DTSTART:20261231T233000\r\n\
RRULE:FREQ=YEARLY\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";
        let parsed = parse_calendar_text(ics, tr).unwrap();
        assert_eq!(parsed.name.as_deref(), Some("Internet calendar"));
        assert_eq!(parsed.events.len(), 2);
        assert_eq!(parsed.events[0].title, "Christmas");
        assert_eq!(
            parsed.events[0].description,
            "Today is Christmas.\nMerry Christmas!"
        );
        assert_eq!(
            parsed.events[0].rule,
            CalendarRule::Annual { month: 12, day: 25 }
        );
        assert_eq!((parsed.events[0].hour, parsed.events[0].minute), (9, 0));
        assert_eq!((parsed.events[1].hour, parsed.events[1].minute), (23, 30));
    }

    #[test]
    fn fetch_rejects_invalid_urls_without_echoing_them() {
        assert_eq!(fetch_calendar(""), Err(FetchError::InvalidUrl));
        assert_eq!(
            fetch_calendar("file:///etc/passwd"),
            Err(FetchError::InvalidUrl)
        );
        assert_eq!(
            fetch_calendar("https://example.com/has space"),
            Err(FetchError::InvalidUrl)
        );
    }

    #[test]
    fn invalid_calendar_is_rejected() {
        let tr = Language::En.tr();
        assert!(parse_calendar_text("hello world", tr).is_err());
        assert!(parse_calendar_text("{\"events\":[]}", tr).is_err());
    }
}
