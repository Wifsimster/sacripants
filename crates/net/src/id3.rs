//! Les étiquettes ID3v2, collées devant la musique : on les saute, et l'on n'en retient que le titre.
//!
//! Leurs trames peuvent contenir d'autres trames, et leurs chapitres d'autres chapitres : qui les suit jusqu'au bout finit par
//! faire déborder sa pile, et rien ne rattrape cela. Ici on les parcourt une seule fois, à plat, et on lit peu.

use std::io::{Read, Result, Seek, SeekFrom};

use game::talk::tidy_line;

/// Certains outils en collent une de plus à chaque passage, sans enlever l'ancienne.
const TAGS: usize = 8;
/// Octets lus dans chacune à la recherche du titre : de quoi passer une très belle pochette.
const SEEN: u64 = 8 << 20;
const FRAMES: usize = 1000;
/// Octets regardés d'un titre.
const LONG: usize = 4096;

/// Où commence la musique, et le titre le plus complet trouvé avant elle.
pub fn step_over(file: &mut (impl Read + Seek)) -> Result<(u64, Option<String>)> {
    let (mut start, mut best) = (0, None);
    for _ in 0..TAGS {
        file.seek(SeekFrom::Start(start))?;
        let mut head = [0; 10];
        if file.read_exact(&mut head).is_err() || !head.starts_with(b"ID3") {
            break;
        }
        let (version, flags, size) = (head[3], head[5], number(&head[6..], 7) as u64);
        let mut body = vec![];
        file.by_ref().take(size.min(SEEN)).read_to_end(&mut body)?;
        best = best.into_iter().chain(title(version, flags, body)).max_by_key(String::len);
        // Un pied répète l'en-tête à la fin, sans être compté dans la taille.
        start += 10 + size + if version == 4 && flags & 0x10 != 0 { 10 } else { 0 };
    }
    file.seek(SeekFrom::Start(start))?;
    Ok((start, best))
}

/// Un nombre dont chaque octet ne porte que tant de bits.
fn number(bytes: &[u8], bits: u32) -> usize {
    bytes.iter().fold(0, |n, b| n << bits | usize::from(b & 0xff >> (8 - bits)))
}

fn title(version: u8, flags: u8, body: Vec<u8>) -> Option<String> {
    let stuffed = flags & 0x80 != 0;
    let body = if stuffed && version < 4 { unstuffed(&body) } else { body };
    // Un second en-tête, dont rien ne sert ici ; la version 4 compte aussi les octets de sa taille.
    let more = match (version, flags & 0x40 != 0) {
        (3, true) => 4 + number(body.get(..4)?, 8),
        (4, true) => number(body.get(..4)?, 7),
        _ => 0,
    };
    let mut rest = body.get(more..)?;
    let (name, front) = if version == 2 { ("TT2", 6) } else { ("TIT2", 10) };
    for _ in 0..FRAMES {
        let (head, after) = rest.split_at_checked(front)?;
        let size = match version {
            2 => number(&head[3..6], 8),
            3 => number(&head[4..8], 8),
            _ => number(&head[4..8], 7),
        };
        let (data, next) = after.split_at(size.min(after.len()));
        if head.starts_with(name.as_bytes()) {
            let options = if version == 2 { 0 } else { head[9] };
            let on = |bits: u8| options & bits != 0;
            // Comprimé ou chiffré : tant pis. Les autres options ne font que décaler le texte.
            let (locked, shift) = match version {
                3 => (on(0xc0), usize::from(on(0x20))),
                _ => (on(0x0c), usize::from(on(0x40)) + if on(0x01) { 4 } else { 0 }),
            };
            let data = data.get(shift..).filter(|_| !locked)?;
            let data = &data[..data.len().min(LONG)];
            return if version == 4 && (stuffed || on(0x02)) { words(&unstuffed(data)) } else { words(data) };
        }
        rest = next;
    }
    None
}

/// Un zéro est glissé après chaque octet plein, pour que les vieux lecteurs ne le prennent pas pour de la musique : on l'enlève.
fn unstuffed(data: &[u8]) -> Vec<u8> {
    let extra = |k: usize| data[k] == 0 && k > 0 && data[k - 1] == 0xff;
    (0..data.len()).filter(|k| !extra(*k)).map(|k| data[k]).collect()
}

/// Un texte et sa sorte d'écriture, jusqu'au premier zéro.
fn words(data: &[u8]) -> Option<String> {
    let (kind, data) = data.split_first()?;
    let wide = |pair: fn([u8; 2]) -> u16, data: &[u8]| {
        let all: Vec<u16> = data.chunks_exact(2).map(|c| pair([c[0], c[1]])).take_while(|c| *c != 0).collect();
        String::from_utf16_lossy(&all)
    };
    let short = data.split(|b| *b == 0).next().unwrap_or_default();
    let text = match (kind, data) {
        (0, _) => short.iter().map(|b| char::from(*b)).collect(),
        (1, [0xfe, 0xff, rest @ ..]) | (2, rest) => wide(u16::from_be_bytes, rest),
        (1, [0xff, 0xfe, rest @ ..]) | (1, rest) => wide(u16::from_le_bytes, rest),
        (3, _) => String::from_utf8_lossy(short).into_owned(),
        _ => return None,
    };
    let text = tidy_line(&text);
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn small(n: usize) -> [u8; 4] {
        [n >> 21, n >> 14, n >> 7, n].map(|b| (b & 0x7f) as u8)
    }

    fn tag(version: u8, flags: u8, body: &[u8]) -> Vec<u8> {
        [b"ID3".as_slice(), &[version, 0, flags], &small(body.len()), body].concat()
    }

    fn frame(options: u8, data: &[u8]) -> Vec<u8> {
        [b"TIT2".as_slice(), &small(data.len()), &[0, options], data].concat()
    }

    fn read(bytes: &[u8]) -> (u64, Option<String>) {
        step_over(&mut Cursor::new(bytes)).unwrap()
    }

    #[test]
    fn every_way_of_writing_a_title_is_read() {
        let title = |bytes: Vec<u8>| {
            let (start, title) = read(&[&bytes, b"musique".as_slice()].concat());
            assert_eq!(start, bytes.len() as u64);
            title.unwrap_or_default()
        };
        let utf16 = [0xff, 0xfe, b'n', 0, 0xe9, 0, 0, 0, b'?', 0];
        assert_eq!(title(tag(3, 0, &frame(0, b"\0No\xebl\0suite"))), "Noël");
        assert_eq!(title(tag(3, 0, &frame(0, &[&[1], &utf16[..]].concat()))), "né");
        assert_eq!(title(tag(4, 0, &frame(0, &[2, 0, b'n', 0, 0xe9]))), "né");
        assert_eq!(title(tag(4, 0, &frame(0, "\u{3}Été 🎵".as_bytes()))), "Été 🎵");
        assert_eq!(title(tag(2, 0, b"TP1\0\0\x04\0moiTT2\0\0\x05\0Ouah")), "Ouah");
        // Des zéros glissés partout, dans un sens puis dans l'autre ; un second en-tête ; un pied.
        assert_eq!(title(tag(3, 0x80, &frame(0, &[1, 0xff, 0xfe, b'a', 0]))), "a");
        assert_eq!(title(tag(3, 0x80, b"TIT2\0\0\0\x05\0\0\x01\xff\0\xfea\0")), "a");
        assert_eq!(title(tag(4, 0x80, &frame(0x03, b"\0\0\0\x05\x01\xff\0\xfea\0"))), "a");
        assert_eq!(title(tag(3, 0x40, &[b"\0\0\0\x06\0\0\0\0\0\0".as_slice(), &frame(0, b"\0ah")].concat())), "ah");
        assert_eq!(title(tag(4, 0x40, &[b"\0\0\0\x06\x01\0".as_slice(), &frame(0x40, b"G\0oh")].concat())), "oh");
        assert_eq!(title([tag(4, 0x10, &frame(0, b"\0pied")), tag(4, 0x10, b"")[..10].to_vec()].concat()), "pied");
        // Comprimé, chiffré, vide, ou d'une sorte inconnue : pas de titre, mais on passe quand même.
        for (options, data) in [(0x08, b"\0abc".as_slice()), (0x04, b"\0abc"), (0, b""), (0, b"\x09abc"), (0x01, b"\0\0")] {
            assert_eq!(title(tag(4, 0, &frame(options, data))), "", "{options} {data:?}");
        }
    }

    #[test]
    fn several_tags_in_a_row_are_all_stepped_over() {
        let one = |t: &str| tag(3, 0, &frame(0, format!("\0{t}").as_bytes()));
        let bytes = [one("court"), one("le plus long"), tag(3, 0, &[0; 500]), b"et la suite".to_vec()].concat();
        assert_eq!(read(&bytes), (bytes.len() as u64 - 11, Some("le plus long".into())));
        // Mille étiquettes : on ne les suit pas toutes.
        assert_eq!(read(&one("x").repeat(1000)).0, (TAGS * one("x").len()) as u64);
        assert_eq!((read(b"").0, read(b"ID3").0, read(b"musique tout de suite").0), (0, 0, 0));
    }

    /// Rien de ce que l'on peut écrire dans une étiquette ne la fait trébucher.
    #[test]
    fn nonsense_never_trips_it() {
        let mut dice = 11u32;
        let mut roll = || {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (dice >> 24) as u8
        };
        for k in 0..20_000 {
            let body = [frame(roll(), &[roll() % 5, roll(), roll(), roll()]), (0..k % 40).map(|_| roll()).collect()].concat();
            let mut bytes = tag(roll() % 6, roll(), &body);
            let at = 3 + roll() as usize % (bytes.len() - 3);
            bytes[at] = roll();
            read(&bytes);
        }
    }
}
