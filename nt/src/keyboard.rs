// SPDX-License-Identifier: GPL-2.0-or-later
//! Deutsche Belegung: welche Nummer (`VK_…`) und welches Zeichen eine Taste hat. Kernel und
//! `user32` benutzen dieselben Tabellen, sonst passten Tastendruck und Zeichen nicht zusammen.

/// Nummern bei Windows für die Tasten 0x3a bis 0x58
const OTHER_KEYS: [u8; 31] = [0x14, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x90, 0x91,
    0x67, 0x68, 0x69, 0x6d, 0x64, 0x65, 0x66, 0x6b, 0x61, 0x62, 0x63, 0x60, 0x6e, 0, 0, 0xe2, 0x7a, 0x7b];
/// Und mit vorangestelltem 0xe0 ab 0x47
const MOVE_KEYS: [u8; 13] = [0x24, 0x26, 0x21, 0, 0x25, 0, 0x27, 0, 0x23, 0x28, 0x22, 0x2d, 0x2e];

const NORMAL: &str = "1234567890ß\0\0\0qwertzuiopü+\n\0asdfghjklöä^\0#yxcvbnm,.-";
const SHIFTED: &str = "!\"§$%&/()=?\0\0\0QWERTZUIOPÜ*\n\0ASDFGHJKLÖÄ°\0'YXCVBNM;:_";
const NUMBERS: &str = "789-456+1230,";

/// Nummer der Taste bei Windows
pub fn number(scan: u8, extended: bool) -> Option<u8> {
    let number = match scan {
        0x47..=0x53 if extended => MOVE_KEYS[usize::from(scan) - 0x47],
        0x1c => 0x0d,
        0x1d => 0x11,
        0x38 => 0x12,
        0x35 if extended => 0x6f,
        0x5b if extended => 0x5b,
        0x5c if extended => 0x5c,
        0x5d if extended => 0x5d,
        _ if extended => 0,
        0x01 => 0x1b,
        0x0e => 0x08,
        0x0f => 0x09,
        0x2a | 0x36 => 0x10,
        0x37 => 0x6a,
        0x39 => 0x20,
        0x3a..=0x58 => OTHER_KEYS[usize::from(scan) - 0x3a],
        0x02..=0x35 => match NORMAL.chars().nth(usize::from(scan) - 2)? {
            'ß' => 0xdb,
            '\0' if scan == 0x0d => 0xdd,
            'ü' => 0xba,
            '+' => 0xbb,
            'ö' => 0xc0,
            'ä' => 0xde,
            '^' => 0xdc,
            '#' => 0xbf,
            ',' => 0xbc,
            '-' => 0xbd,
            '.' => 0xbe,
            c => u8::try_from(c.to_ascii_uppercase()).ok()?,
        },
        _ => 0,
    };
    (number != 0).then_some(number)
}
/// Umgekehrt: die Taste zu einer Nummer
pub fn scan(number: u8) -> Option<(u8, bool)> {
    [false, true].into_iter().flat_map(|extended| (1..=0x5d).map(move |scan| (scan, extended)))
        .find(|&(scan, extended)| self::number(scan, extended) == Some(number))
}

/// Welche Umschalttasten gelten
#[derive(Clone, Copy, Default)]
pub struct Shift {
    pub shift: bool,
    pub caps: bool,
    pub alt_gr: bool,
}
/// Was eine Taste schreibt. `\n` ist die Eingabetaste, `\u{8}` die Rücktaste.
pub fn character(scan: u8, extended: bool, Shift { shift, caps, alt_gr }: Shift) -> Option<char> {
    if extended {
        return match scan {
            0x1c => Some('\n'),
            0x35 => Some('/'),
            _ => None,
        };
    }
    if alt_gr {
        return Some(match scan {
            0x03 => '²', 0x04 => '³', 0x08 => '{', 0x09 => '[', 0x0a => ']', 0x0b => '}', 0x0c => '\\',
            0x10 => '@', 0x12 => '€', 0x1b => '~', 0x32 => 'µ', 0x56 => '|',
            _ => return None,
        });
    }
    match scan {
        0x01 => Some('\u{1b}'),
        0x0e => Some('\u{8}'),
        0x0f => Some('\t'),
        0x39 => Some(' '),
        0x37 => Some('*'),
        0x56 => Some(if shift { '>' } else { '<' }),
        0x47..=0x53 => NUMBERS.chars().nth(scan as usize - 0x47),
        0x02..=0x35 => {
            let index = scan as usize - 2;
            let normal = NORMAL.chars().nth(index)?;
            // Die Feststelltaste wirkt nur auf Buchstaben.
            let upper = shift != (caps && normal.is_alphabetic() && normal != 'ß');
            let c = if upper { SHIFTED.chars().nth(index)? } else { normal };
            (c != '\0').then_some(c)
        }
        _ => None,
    }
}
