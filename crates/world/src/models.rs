//! Les modèles 3D, fabriqués par `tools/models` et embarqués dans l'exécutable.

use std::collections::HashMap;
use std::sync::OnceLock;

use glam::Vec3;

pub struct Model {
    pub pos: Vec<[f32; 3]>,
    /// Octets signés, quatre par sommet.
    pub nrm: Vec<[i8; 4]>,
    /// Couleur sRGB, puis l'ouverture vers le ciel.
    pub col: Vec<[u8; 4]>,
    /// Balancement au vent, neige, lueur, teinte.
    pub mat: Vec<[u8; 4]>,
    pub idx: Vec<u32>,
    pub lo: Vec3,
    pub hi: Vec3,
}

pub struct Models(HashMap<String, Model>);

impl Models {
    pub fn get(&self, name: &str) -> &Model {
        self.0.get(name).unwrap_or_else(|| panic!("modèle inconnu : {name}"))
    }
    /// La version allégée, si elle existe.
    pub fn far(&self, name: &str) -> Option<&Model> {
        self.0.get(&format!("{name}~"))
    }
    /// Ce qui arrête les pieds et les ballons : un corps tout simple s'il en a un, sinon la version allégée.
    pub fn body(&self, name: &str) -> &Model {
        self.0.get(&format!("{name}^")).or(self.far(name)).unwrap_or_else(|| self.get(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }
    fn u32(&mut self) -> usize {
        let b = self.take(4);
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize
    }
}

/// Tous les modèles, lus une seule fois.
pub fn models() -> &'static Models {
    static ALL: OnceLock<Models> = OnceLock::new();
    ALL.get_or_init(|| {
        let file = include_bytes!("../assets/models.bin");
        assert_eq!(&file[..4], b"SACR", "fichier de modèles illisible");
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&file[8..]).expect("fichier de modèles abîmé");
        let mut r = Reader(&raw);
        let mut all = HashMap::new();
        while !r.0.is_empty() {
            let len = r.take(1)[0] as usize;
            let name = String::from_utf8_lossy(r.take(len)).into_owned();
            let (verts, count) = (r.u32(), r.u32());
            let float = |b: &[u8]| f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
            let pos: Vec<[f32; 3]> = r.take(verts * 12).chunks_exact(12).map(|c| [float(c), float(&c[4..]), float(&c[8..])]).collect();
            let nrm = r.take(verts * 4).chunks_exact(4).map(|c| [c[0] as i8, c[1] as i8, c[2] as i8, 0]).collect();
            let quad = |b: &[u8]| b.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect::<Vec<_>>();
            let col = quad(r.take(verts * 4));
            let mat = quad(r.take(verts * 4));
            let idx = r.take(count * 4).chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
            for p in &pos {
                lo = lo.min(Vec3::from(*p));
                hi = hi.max(Vec3::from(*p));
            }
            all.insert(name, Model { pos, nrm, col, mat, idx, lo, hi });
        }
        Models(all)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_whole() {
        let all = models();
        assert!(all.names().count() > 250);
        for name in all.names() {
            let m = all.get(name);
            assert!(m.pos.iter().flatten().all(|v| v.is_finite()), "{name}");
            assert!(m.idx.iter().all(|i| (*i as usize) < m.pos.len()), "{name}");
            assert_eq!(m.idx.len() % 3, 0, "{name}");
            // Une normale nulle ferait une tache noire, ou rien du tout, selon la carte graphique.
            assert!(m.idx.iter().all(|i| m.nrm[*i as usize][..3] != [0; 3]), "{name}");
        }
    }

    /// On saute dans les étals toute la journée : s'y cogner doit coûter peu, et la marchandise tenir sur le comptoir.
    #[test]
    fn stalls_have_a_plain_body() {
        for k in 0..3 {
            let body = models().body(&format!("stall{k}"));
            assert!(body.idx.len() / 3 < 250, "{}", body.idx.len() / 3);
            let (lo, hi) = (models().get(&format!("stall{k}")).lo, models().get(&format!("stall{k}")).hi);
            assert!(
                (body.lo - lo).abs().max_element() < 0.06 && (body.hi - hi).abs().max_element() < 0.06,
                "{lo} {hi} {} {}",
                body.lo,
                body.hi
            );
        }
    }
}
