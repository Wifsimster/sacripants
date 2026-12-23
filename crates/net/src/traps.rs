//! Des fichiers piégés, fabriqués ici : chacun fermait le jeu avant que `id3` et `reel` ne regardent avant d'ouvrir.
//!
//! Une pile qui déborde ou une mémoire épuisée ne se rattrapent pas : si l'un de ces essais régresse, c'est toute la suite
//! qui tombe, et son nom est le dernier affiché.

use std::time::{Duration, Instant};

use crate::Unread;
use crate::reel::tests::{Attic, NOTE, open, play};

/// Une étiquette ID3v2.3 autour de ces trames.
fn tag(body: Vec<u8>) -> Vec<u8> {
    let n = body.len();
    let size = [n >> 21, n >> 14, n >> 7, n].map(|b| (b & 0x7f) as u8);
    [b"ID3\x03\0\0".as_slice(), &size, &body].concat()
}

/// Une table des matières : son nom, si c'est la première de toutes, et ce qu'elle contient.
fn contents(name: &str, top: bool, child: &str) -> Vec<u8> {
    let data = [name.as_bytes(), &[0, if top { 2 } else { 0 }, 1], child.as_bytes(), &[0]].concat();
    [b"CTOC".as_slice(), &(data.len() as u32).to_be_bytes(), &[0, 0], &data].concat()
}

/// Cinquante mille tables des matières qui se renvoient l'une à l'autre : autant d'appels empilés pour qui les suit.
#[test]
fn a_chain_of_chapters_does_not_overflow_the_stack() {
    let chain = (0..50_000).flat_map(|k| contents(&format!("t{k}"), k == 0, &format!("t{}", k + 1))).collect();
    let attic = Attic::new("chapitres");
    let mut song = open(&attic.put("Chapitres.mp3", &[tag(chain), NOTE.to_vec()].concat())).unwrap();
    assert_eq!(song.title(), "Chapitres");
    assert!(play(&mut song).1.len() > 80_000, "la musique est derrière, et se lit");
}

/// La même chose, mais chaque table est rangée dans la précédente.
#[test]
fn chapters_inside_chapters_do_not_either() {
    const DEEP: u32 = 50_000;
    let nested = (0..DEEP).flat_map(|k| [b"CTOC".as_slice(), &((DEEP - k) * 14 - 10).to_be_bytes(), &[0, 0, b'x', 0, 0, 0]].concat());
    let attic = Attic::new("gigogne");
    let mut song = open(&attic.put("Gigogne.mp3", &[tag(nested.collect()), NOTE.to_vec()].concat())).unwrap();
    assert!(song.title() == "Gigogne" && play(&mut song).1.len() > 80_000);
}

/// Une boîte de fichier MP4.
fn atom(name: &[u8; 4], parts: &[&[u8]]) -> Vec<u8> {
    let data = parts.concat();
    [&(data.len() as u32 + 8).to_be_bytes(), name.as_slice(), &data].concat()
}

/// Un son brut dans un MP4 : tant de voies, et tant d'échantillons annoncés par paquet.
fn raw_in_mp4(voices: u32, frames: u32) -> Vec<u8> {
    let n = u32::to_be_bytes;
    let (one, none) = (n(1), n(0));
    let entry = atom(
        b"lpcm",
        &[
            &[0, 0, 0, 0, 0, 0, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 16, 0xff, 0xfe, 0, 0, 0, 1, 0, 0],
            &n(72),
            &44_100f64.to_be_bytes(),
            &n(voices),
            &n(0x7f00_0000),
            &n(64),
            &one,
            &n(8 * voices),
            &n(frames),
        ],
    );
    let table = atom(
        b"stbl",
        &[
            &atom(b"stsd", &[&none, &one, &entry]),
            &atom(b"stts", &[&none, &one, &one, &one]),
            &atom(b"stsc", &[&none, &one, &one, &one, &one]),
            &atom(b"stsz", &[&none, &n(64), &one]),
            &atom(b"stco", &[&none, &one, &n(32)]),
        ],
    );
    let media = atom(
        b"mdia",
        &[&atom(b"mdhd", &[&[0; 12], &n(44_100), &one, &none]), &atom(b"hdlr", &[&[0; 8], b"soun", &[0; 13]]), &atom(b"minf", &[&table])],
    );
    let track = atom(b"trak", &[&atom(b"tkhd", &[&[0; 12], &one, &[0; 68]]), &media]);
    let movie = atom(b"moov", &[&atom(b"mvhd", &[&[0; 12], &n(44_100), &one, &[0; 80]]), &track]);
    [atom(b"ftyp", &[b"M4A \0\0\0\0M4A mp42"]), atom(b"mdat", &[&[0; 64]]), movie].concat()
}

/// Un demi-kilo-octet qui réclamait deux cents gigaoctets.
#[test]
fn a_raw_sound_in_an_mp4_does_not_ask_for_all_the_memory() {
    let attic = Attic::new("brut");
    for (voices, frames) in [(8, u32::MAX), (2, u32::MAX), (2, 1024)] {
        let path = attic.put("brut.m4a", &raw_in_mp4(voices, frames));
        assert_eq!(open(&path).err(), Some(Unread::Garbled), "{voices} {frames}");
    }
}

/// Ce que lit un décodeur Vorbis : les bits de chaque octet, du plus faible au plus fort.
#[derive(Default)]
struct Bits(Vec<u8>, usize);

impl Bits {
    fn put(&mut self, value: u32, long: usize) {
        for k in 0..long {
            if self.1.is_multiple_of(8) {
                self.0.push(0);
            }
            *self.0.last_mut().unwrap() |= ((value >> k & 1) as u8) << (self.1 % 8);
            self.1 += 1;
        }
    }
}

/// Une page OGG d'un seul paquet, avec sa somme de contrôle.
fn page(kind: u8, nth: u32, packet: &[u8]) -> Vec<u8> {
    let mut laces = vec![255; packet.len() / 255];
    laces.push((packet.len() % 255) as u8);
    let mut out = [b"OggS\0".as_slice(), &[kind], &[0; 8], &7u32.to_le_bytes(), &nth.to_le_bytes(), &[0; 4], &[laces.len() as u8]].concat();
    out.extend(laces);
    out.extend(packet);
    let sum = out
        .iter()
        .fold(0u32, |sum, b| (0..8).fold(sum ^ u32::from(*b) << 24, |s, _| if s >> 31 == 1 { s << 1 ^ 0x04c1_1db7 } else { s << 1 }));
    out[22..26].copy_from_slice(&sum.to_le_bytes());
    out
}

/// Un OGG qui décrit tant de fois cette table, écrite en morceaux de tant de bits.
fn ogg(books: u32, book: &[(u32, usize)]) -> Vec<u8> {
    let mut b = Bits::default();
    b.put(books - 1, 8);
    (0..books).for_each(|_| book.iter().for_each(|(value, long)| b.put(*value, *long)));
    b.0.extend([0; 8]);
    let ident = [b"\x01vorbis\0\0\0\0\x01".as_slice(), &44_100u32.to_le_bytes(), &[0; 12], &[0xb8, 1]].concat();
    let setup = [b"\x05vorbis".as_slice(), &b.0].concat();
    [page(2, 0, &ident), page(0, 1, b"\x03vorbis\0\0\0\0\0\0\0\0\x01"), page(0, 2, &setup), page(4, 3, &[0; 40])].concat()
}

/// Six kilo-octets : deux cent cinquante-six tables de cent trente mille mots, tous de dix-sept bits, et chacun vaut les mêmes
/// trente et un nombres. Il en réclamait soixante-huit milliards, et cherchait pendant plus d'une minute.
#[test]
fn a_greedy_ogg_is_refused_before_it_is_served() {
    let words = [(0x56_4342, 24), (31, 16), (1 << 17, 24), (1, 1), (16, 5), (1 << 17, 18)];
    let values = [(1, 4), (0, 32), (0, 32), (0, 4), (0, 1), (0, 1)];
    let bytes = ogg(256, &[words, values].concat());
    assert!(bytes.len() < 6_000, "{}", bytes.len());
    let since = Instant::now();
    assert_eq!(open(&Attic::new("glouton").put("glouton.ogg", &bytes)).err(), Some(Unread::Garbled));
    assert!(since.elapsed() < Duration::from_secs(5), "{:?}", since.elapsed());
}
