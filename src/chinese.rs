// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - calendário lunar chinês (lunissolar) e termo solar Qingming.
//
// A tabela de meses lunares abaixo é derivada do projeto
// Lunar-Solar-Calendar-Converter (https://github.com/isee15/Lunar-Solar-Calendar-Converter),
// distribuído sob a licença MIT:
//
// MIT License
//
// Copyright (c) 2020 isee15
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! Conversão entre o calendário gregoriano e o calendário lunar chinês.
//!
//! O calendário chinês é lunissolar: os meses começam na lua nova e o ano
//! começa no segundo (ou terceiro) mês novo após o solstício de inverno,
//! normalmente entre 21 de janeiro e 20 de fevereiro. Um ano lunar tem 12
//! meses (353 a 355 dias) e, em alguns anos, um 13º mês intercalar (leap
//! month), totalizando 383 a 385 dias. As datas seguem o fuso da China
//! (UTC+8), como nas tabelas oficiais de Hong Kong.

use chrono::{Datelike, NaiveDate};

/// Primeiro ano lunar suportado pela tabela.
pub const LUNAR_MIN_YEAR: i32 = 1900;
/// Último ano lunar suportado pela tabela.
pub const LUNAR_MAX_YEAR: i32 = 2100;
const TABLE_BASE_YEAR: i32 = 1887;

/// Codificação por ano lunar (índice 0 = 1887, apenas base):
/// bits 13-16 = mês intercalar (0 = nenhum); bits 12..0 = duração dos meses
/// (1 = 30 dias, 0 = 29 dias), na ordem do ano, incluindo o mês intercalar.
const LUNAR_MONTH_DAYS: [u32; 225] = [
    1887, 0x1694, 0x16aa, 0x4ad5, 0xab6, 0xc4b7, 0x4ae, 0xa56, 0xb52a, 0x1d2a, 0xd54, 0x75aa,
    0x156a, 0x1096d, 0x95c, 0x14ae, 0xaa4d, 0x1a4c, 0x1b2a, 0x8d55, 0xad4, 0x135a, 0x495d, 0x95c,
    0xd49b, 0x149a, 0x1a4a, 0xbaa5, 0x16a8, 0x1ad4, 0x52da, 0x12b6, 0xe937, 0x92e, 0x1496, 0xb64b,
    0xd4a, 0xda8, 0x95b5, 0x56c, 0x12ae, 0x492f, 0x92e, 0xcc96, 0x1a94, 0x1d4a, 0xada9, 0xb5a,
    0x56c, 0x726e, 0x125c, 0xf92d, 0x192a, 0x1a94, 0xdb4a, 0x16aa, 0xad4, 0x955b, 0x4ba, 0x125a,
    0x592b, 0x152a, 0xf695, 0xd94, 0x16aa, 0xaab5, 0x9b4, 0x14b6, 0x6a57, 0xa56, 0x1152a, 0x1d2a,
    0xd54, 0xd5aa, 0x156a, 0x96c, 0x94ae, 0x14ae, 0xa4c, 0x7d26, 0x1b2a, 0xeb55, 0xad4, 0x12da,
    0xa95d, 0x95a, 0x149a, 0x9a4d, 0x1a4a, 0x11aa5, 0x16a8, 0x16d4, 0xd2da, 0x12b6, 0x936, 0x9497,
    0x1496, 0x1564b, 0xd4a, 0xda8, 0xd5b4, 0x156c, 0x12ae, 0xa92f, 0x92e, 0xc96, 0x6d4a, 0x1d4a,
    0x10d65, 0xb58, 0x156c, 0xb26d, 0x125c, 0x192c, 0x9a95, 0x1a94, 0x1b4a, 0x4b55, 0xad4, 0xf55b,
    0x4ba, 0x125a, 0xb92b, 0x152a, 0x1694, 0x96aa, 0x15aa, 0x12ab5, 0x974, 0x14b6, 0xca57, 0xa56,
    0x1526, 0x8e95, 0xd54, 0x15aa, 0x49b5, 0x96c, 0xd4ae, 0x149c, 0x1a4c, 0xbd26, 0x1aa6, 0xb54,
    0x6d6a, 0x12da, 0x1695d, 0x95a, 0x149a, 0xda4b, 0x1a4a, 0x1aa4, 0xbb54, 0x16b4, 0xada, 0x495b,
    0x936, 0xf497, 0x1496, 0x154a, 0xb6a5, 0xda4, 0x15b4, 0x6ab6, 0x126e, 0x1092f, 0x92e, 0xc96,
    0xcd4a, 0x1d4a, 0xd64, 0x956c, 0x155c, 0x125c, 0x792e, 0x192c, 0xfa95, 0x1a94, 0x1b4a, 0xab55,
    0xad4, 0x14da, 0x8a5d, 0xa5a, 0x1152b, 0x152a, 0x1694, 0xd6aa, 0x15aa, 0xab4, 0x94ba, 0x14b6,
    0xa56, 0x7527, 0xd26, 0xee53, 0xd54, 0x15aa, 0xa9b5, 0x96c, 0x14ae, 0x8a4e, 0x1a4c, 0x11d26,
    0x1aa4, 0x1b54, 0xcd6a, 0xada, 0x95c, 0x949d, 0x149a, 0x1a2a, 0x5b25, 0x1aa4, 0xfb52, 0x16b4,
    0xaba, 0xa95b, 0x936, 0x1496, 0x9a4b, 0x154a, 0x136a5, 0xda4, 0x15ac,
];

/// Data gregoriana (ano/mês/dia) do primeiro dia do ano lunar, codificada.
const SOLAR_1_1: [u32; 225] = [
    1887, 0xec04c, 0xec23f, 0xec435, 0xec649, 0xec83e, 0xeca51, 0xecc46, 0xece3a, 0xed04d, 0xed242,
    0xed436, 0xed64a, 0xed83f, 0xeda53, 0xedc48, 0xede3d, 0xee050, 0xee244, 0xee439, 0xee64d,
    0xee842, 0xeea36, 0xeec4a, 0xeee3e, 0xef052, 0xef246, 0xef43a, 0xef64e, 0xef843, 0xefa37,
    0xefc4b, 0xefe41, 0xf0054, 0xf0248, 0xf043c, 0xf0650, 0xf0845, 0xf0a38, 0xf0c4d, 0xf0e42,
    0xf1037, 0xf124a, 0xf143e, 0xf1651, 0xf1846, 0xf1a3a, 0xf1c4e, 0xf1e44, 0xf2038, 0xf224b,
    0xf243f, 0xf2653, 0xf2848, 0xf2a3b, 0xf2c4f, 0xf2e45, 0xf3039, 0xf324d, 0xf3442, 0xf3636,
    0xf384a, 0xf3a3d, 0xf3c51, 0xf3e46, 0xf403b, 0xf424e, 0xf4443, 0xf4638, 0xf484c, 0xf4a3f,
    0xf4c52, 0xf4e48, 0xf503c, 0xf524f, 0xf5445, 0xf5639, 0xf584d, 0xf5a42, 0xf5c35, 0xf5e49,
    0xf603e, 0xf6251, 0xf6446, 0xf663b, 0xf684f, 0xf6a43, 0xf6c37, 0xf6e4b, 0xf703f, 0xf7252,
    0xf7447, 0xf763c, 0xf7850, 0xf7a45, 0xf7c39, 0xf7e4d, 0xf8042, 0xf8254, 0xf8449, 0xf863d,
    0xf8851, 0xf8a46, 0xf8c3b, 0xf8e4f, 0xf9044, 0xf9237, 0xf944a, 0xf963f, 0xf9853, 0xf9a47,
    0xf9c3c, 0xf9e50, 0xfa045, 0xfa238, 0xfa44c, 0xfa641, 0xfa836, 0xfaa49, 0xfac3d, 0xfae52,
    0xfb047, 0xfb23a, 0xfb44e, 0xfb643, 0xfb837, 0xfba4a, 0xfbc3f, 0xfbe53, 0xfc048, 0xfc23c,
    0xfc450, 0xfc645, 0xfc839, 0xfca4c, 0xfcc41, 0xfce36, 0xfd04a, 0xfd23d, 0xfd451, 0xfd646,
    0xfd83a, 0xfda4d, 0xfdc43, 0xfde37, 0xfe04b, 0xfe23f, 0xfe453, 0xfe648, 0xfe83c, 0xfea4f,
    0xfec44, 0xfee38, 0xff04c, 0xff241, 0xff436, 0xff64a, 0xff83e, 0xffa51, 0xffc46, 0xffe3a,
    0x10004e, 0x100242, 0x100437, 0x10064b, 0x100841, 0x100a53, 0x100c48, 0x100e3c, 0x10104f,
    0x101244, 0x101438, 0x10164c, 0x101842, 0x101a35, 0x101c49, 0x101e3d, 0x102051, 0x102245,
    0x10243a, 0x10264e, 0x102843, 0x102a37, 0x102c4b, 0x102e3f, 0x103053, 0x103247, 0x10343b,
    0x10364f, 0x103845, 0x103a38, 0x103c4c, 0x103e42, 0x104036, 0x104249, 0x10443d, 0x104651,
    0x104846, 0x104a3a, 0x104c4e, 0x104e43, 0x105038, 0x10524a, 0x10543e, 0x105652, 0x105847,
    0x105a3b, 0x105c4f, 0x105e45, 0x106039, 0x10624c, 0x106441, 0x106635, 0x106849, 0x106a3d,
    0x106c51, 0x106e47, 0x10703c, 0x10724f, 0x107444, 0x107638, 0x10784c, 0x107a3f, 0x107c53,
    0x107e48,
];

fn bits(data: u32, length: u32, shift: u32) -> u32 {
    (data & (((1u32 << length) - 1) << shift)) >> shift
}

fn solar_to_int(y: i64, m: i64, d: i64) -> i64 {
    let m = (m + 9) % 12;
    let y = y - m / 10;
    365 * y + y / 4 - y / 100 + y / 400 + (m * 306 + 5) / 10 + (d - 1)
}

fn solar_from_int(g: i64) -> Option<(i32, u32, u32)> {
    let mut y = (10000 * g + 14780) / 3652425;
    let mut ddd = g - (365 * y + y / 4 - y / 100 + y / 400);
    if ddd < 0 {
        y -= 1;
        ddd = g - (365 * y + y / 4 - y / 100 + y / 400);
    }
    let mi = (100 * ddd + 52) / 3060;
    let mm = (mi + 2) % 12 + 1;
    y += (mi + 2) / 12;
    let dd = ddd - (mi * 306 + 5) / 10 + 1;
    Some((
        i32::try_from(y).ok()?,
        u32::try_from(mm).ok()?,
        u32::try_from(dd).ok()?,
    ))
}

fn year_info(lunar_year: i32) -> Option<u32> {
    if !(LUNAR_MIN_YEAR..=LUNAR_MAX_YEAR).contains(&lunar_year) {
        return None;
    }
    let index = lunar_year - TABLE_BASE_YEAR;
    usize::try_from(index)
        .ok()
        .and_then(|i| LUNAR_MONTH_DAYS.get(i))
        .copied()
}

fn leap_month(info: u32) -> u32 {
    bits(info, 4, 13)
}

/// Posição do mês (0..) na sequência de meses do ano lunar, considerando o
/// mês intercalar. Apenas meses regulares (1-12) são aceitos.
fn month_position(month: u32, leap: u32) -> Option<u32> {
    if !(1..=12).contains(&month) {
        return None;
    }
    Some(if leap != 0 && month > leap {
        month
    } else {
        month - 1
    })
}

fn month_days_at(info: u32, position: u32) -> u32 {
    if bits(info, 1, 12 - position) == 1 {
        30
    } else {
        29
    }
}

/// Quantidade de dias de um mês lunar regular (1-12) no ano lunar informado.
#[allow(dead_code)]
pub fn lunar_month_length(lunar_year: i32, month: u32) -> Option<u32> {
    let info = year_info(lunar_year)?;
    let leap = leap_month(info);
    let position = month_position(month, leap)?;
    Some(month_days_at(info, position))
}

/// Converte `(ano lunar, mês 1-12, dia 1-30)` para uma data gregoriana.
///
/// Apenas meses regulares são usados (meses intercalares não aparecem no
/// calendário de feriados). O dia é limitado ao último dia real do mês (29 ou
/// 30); assim, o dia 30 representa o último dia do mês, útil para a véspera do
/// Ano Novo Chinês.
pub fn lunar_to_gregorian(lunar_year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    if !(1..=30).contains(&day) {
        return None;
    }
    let info = year_info(lunar_year)?;
    let leap = leap_month(info);
    let position = month_position(month, leap)?;
    let day = day.min(month_days_at(info, position));
    let mut offset: i64 = 0;
    for pos in 0..position {
        offset += i64::from(month_days_at(info, pos));
    }
    offset += i64::from(day);
    let solar11 = SOLAR_1_1[usize::try_from(lunar_year - TABLE_BASE_YEAR).ok()?];
    let y = i64::from(bits(solar11, 12, 9));
    let m = i64::from(bits(solar11, 4, 5));
    let d = i64::from(bits(solar11, 5, 0));
    let (gy, gm, gd) = solar_from_int(solar_to_int(y, m, d) + offset - 1)?;
    NaiveDate::from_ymd_opt(gy, gm, gd)
}

/// Converte uma data gregoriana para `(ano lunar, mês, dia, intercalar)`.
/// Retorna `None` fora do intervalo suportado (1900-01-31 a 2100-12-31,
/// equivalente aos anos lunares 1900 a 2100).
pub fn gregorian_to_lunar(date: NaiveDate) -> Option<(i32, u32, u32, bool)> {
    let year = date.year();
    if !(LUNAR_MIN_YEAR..=LUNAR_MAX_YEAR).contains(&year) {
        return None;
    }
    let mut index = year - TABLE_BASE_YEAR;
    let data = ((year as u32) << 9) | (date.month() << 5) | date.day();
    let first_day = *SOLAR_1_1.get(usize::try_from(index).ok()?)?;
    if first_day > data {
        index -= 1;
    }
    let solar11 = *SOLAR_1_1.get(usize::try_from(index).ok()?)?;
    let y = i64::from(bits(solar11, 12, 9));
    let m = i64::from(bits(solar11, 4, 5));
    let d = i64::from(bits(solar11, 5, 0));
    let mut offset = solar_to_int(
        i64::from(year),
        i64::from(date.month()),
        i64::from(date.day()),
    ) - solar_to_int(y, m, d);
    let info = *LUNAR_MONTH_DAYS.get(usize::try_from(index).ok()?)?;
    let leap = leap_month(info);
    let mut raw_month = 1u32;
    offset += 1;
    for i in 0..13u32 {
        let dm = if bits(info, 1, 12 - i) == 1 { 30 } else { 29 };
        if offset > i64::from(dm) {
            raw_month += 1;
            offset -= i64::from(dm);
        } else {
            break;
        }
    }
    let lunar_year = index + TABLE_BASE_YEAR;
    if !(LUNAR_MIN_YEAR..=LUNAR_MAX_YEAR).contains(&lunar_year) {
        return None;
    }
    let mut lunar_month = raw_month;
    let mut is_leap = false;
    if leap != 0 && raw_month > leap {
        lunar_month = raw_month - 1;
        if raw_month == leap + 1 {
            is_leap = true;
        }
    }
    Some((
        lunar_year,
        lunar_month,
        u32::try_from(offset).ok()?,
        is_leap,
    ))
}

/// Data do termo solar Qingming (longitude solar de 15°) na China (UTC+8).
/// Fica entre 4 e 6 de abril; usa a fórmula consolidada de 1900 a 2100.
pub fn qingming_date(year: i32) -> Option<NaiveDate> {
    if !(1900..=2100).contains(&year) {
        return None;
    }
    let day = if year == 2100 {
        // A fórmula aproximada retorna 4, mas o termo ocorre em 5/4/2100
        // (00:40 em UTC+8).
        5
    } else {
        let y = year % 100;
        let c = if year >= 2000 { 4.81 } else { 5.59 };
        ((f64::from(y) * 0.2422 + c).floor() as i32) - y / 4
    };
    NaiveDate::from_ymd_opt(year, 4, u32::try_from(day).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn converts_2027_festivals() {
        // Ano Novo Chinês e véspera (último dia do 12º mês lunar de 2026).
        assert_eq!(lunar_month_length(2026, 12), Some(29));
        assert_eq!(lunar_to_gregorian(2026, 12, 30), Some(date(2027, 2, 5)));
        assert_eq!(lunar_to_gregorian(2026, 12, 29), Some(date(2027, 2, 5)));
        assert_eq!(lunar_to_gregorian(2027, 1, 1), Some(date(2027, 2, 6)));
        assert_eq!(lunar_to_gregorian(2027, 5, 5), Some(date(2027, 6, 9)));
        assert_eq!(lunar_to_gregorian(2027, 8, 15), Some(date(2027, 9, 15)));
        assert_eq!(lunar_to_gregorian(2027, 9, 9), Some(date(2027, 10, 8)));
        assert_eq!(
            gregorian_to_lunar(date(2027, 2, 5)),
            Some((2026, 12, 29, false))
        );
        assert_eq!(
            gregorian_to_lunar(date(2027, 6, 9)),
            Some((2027, 5, 5, false))
        );
    }

    #[test]
    fn known_lunar_new_years_and_roundtrips() {
        let new_years = [
            ((2024, 2, 10), 2024),
            ((2025, 1, 29), 2025),
            ((2026, 2, 17), 2026),
            ((2027, 2, 6), 2027),
            ((2028, 1, 26), 2028),
            ((2030, 2, 3), 2030),
        ];
        for ((y, m, d), lunar_year) in new_years {
            let gregorian = date(y, m, d);
            assert_eq!(lunar_to_gregorian(lunar_year, 1, 1), Some(gregorian));
            assert_eq!(
                gregorian_to_lunar(gregorian),
                Some((lunar_year, 1, 1, false))
            );
        }
        for gregorian in [
            date(1900, 1, 31),
            date(2000, 2, 29),
            date(2023, 3, 22),
            date(2026, 12, 27),
            date(2100, 12, 31),
        ] {
            let (y, m, d, is_leap) = gregorian_to_lunar(gregorian).unwrap();
            if !is_leap {
                assert_eq!(lunar_to_gregorian(y, m, d), Some(gregorian));
            }
        }
        // 2023 teve mês intercalar 2: 2/1 regular = 20/02; 2/1 intercalar = 22/03.
        assert_eq!(
            gregorian_to_lunar(date(2023, 3, 22)),
            Some((2023, 2, 1, true))
        );
        assert_eq!(lunar_to_gregorian(2023, 3, 1), Some(date(2023, 4, 20)));
    }

    #[test]
    fn bounds_and_month_lengths() {
        assert_eq!(lunar_month_length(2026, 12), Some(29));
        assert_eq!(lunar_month_length(2026, 13), None);
        assert_eq!(lunar_month_length(1899, 1), None);
        assert_eq!(lunar_month_length(2101, 1), None);
        assert_eq!(lunar_to_gregorian(1899, 1, 1), None);
        assert_eq!(lunar_to_gregorian(2101, 1, 1), None);
        assert_eq!(lunar_to_gregorian(2027, 13, 1), None);
        assert_eq!(lunar_to_gregorian(2027, 1, 31), None);
        assert_eq!(gregorian_to_lunar(date(1900, 1, 30)), None);
        assert_eq!(gregorian_to_lunar(date(2101, 1, 1)), None);
    }

    #[test]
    fn qingming_dates() {
        let cases = [
            ((2000, 4, 4), 2000),
            ((2024, 4, 4), 2024),
            ((2025, 4, 4), 2025),
            ((2026, 4, 5), 2026),
            ((2027, 4, 5), 2027),
            ((2028, 4, 4), 2028),
            ((2100, 4, 5), 2100),
        ];
        for ((y, m, d), year) in cases {
            assert_eq!(qingming_date(year), Some(date(y, m, d)));
        }
        assert_eq!(qingming_date(1899), None);
        assert_eq!(qingming_date(2101), None);
    }
}
