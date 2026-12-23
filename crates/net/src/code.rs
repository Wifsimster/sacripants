//! Le code d'invitation : six caractères qui suffisent à retrouver l'hôte.
//!
//! La clé réseau de l'hôte est dérivée du code par une fonction volontairement lente. Qui connaît le code peut
//! donc aussi se faire passer pour l'hôte : un code se partage entre amis, et ne sert que le temps d'une soirée.
//! Limite acceptée pour un jeu entre amis : le milliard de codes possibles se calcule une fois pour toutes en une
//! dizaine d'années de processeur, et la table obtenue ouvrirait toutes les parties.
//! L'inverse ne suffit pas : l'identité de l'hôte circule sur le réseau local. On n'entre donc qu'avec un mot de
//! passe, tiré lui aussi du code.

use argon2::{Algorithm, Argon2, Params, Version};
use iroh::{EndpointId, SecretKey};

/// Sans 0/O ni 1/I : le code se dicte sans erreur.
const ALPHABET: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
pub const LEN: usize = 6;
const SALT: &[u8] = b"sacripants/code/1";

/// Ce que le code permet de calculer.
pub struct Keys {
    pub secret: SecretKey,
    /// Prouve à l'hôte que l'on connaît le code, et pas seulement son adresse.
    pub pass: [u8; 16],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code(String);

impl Code {
    pub fn random() -> Code {
        let bytes: [u8; LEN] = rand::random();
        Code(bytes.iter().map(|b| ALPHABET[usize::from(*b) % ALPHABET.len()] as char).collect())
    }

    /// Lit un code tapé à la main : casse, espaces et tirets sont sans importance.
    pub fn parse(text: &str) -> Option<Code> {
        let clean: String = text.chars().filter(|c| !c.is_whitespace() && *c != '-').flat_map(char::to_uppercase).collect();
        (clean.len() == LEN && clean.bytes().all(|b| ALPHABET.contains(&b))).then_some(Code(clean))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Prend une fraction de seconde : c'est ce qui rend un balayage des codes coûteux.
    pub fn keys(&self) -> Keys {
        let all: [u8; 48] = digest(self.0.as_bytes(), SALT, 64 * 1024, 3);
        let (key, pass) = (all.first_chunk::<32>(), all.last_chunk::<16>());
        Keys { secret: SecretKey::from_bytes(key.expect("48 octets")), pass: *pass.expect("48 octets") }
    }
}

/// L'identité d'un invité auprès d'un hôte donné : toujours la même pour retrouver sa place, jamais la même d'un
/// hôte à l'autre, et impossible à présenter pour qui n'a pas le jeton.
pub fn guest_key(token: &[u8; 16], host: &EndpointId) -> SecretKey {
    SecretKey::from_bytes(&digest(token, host.as_bytes(), 64, 1))
}

fn digest<const N: usize>(what: &[u8], salt: &[u8], memory: u32, turns: u32) -> [u8; N] {
    let params = Params::new(memory, turns, 1, Some(N)).expect("paramètres valides");
    let mut out = [0u8; N];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into(what, salt, &mut out).expect("mémoire disponible");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_reads_back_however_it_is_typed() {
        let code = Code::random();
        assert_eq!(Code::parse(code.as_str()), Some(code.clone()));
        let spaced = format!(" {}-{} ", code.as_str()[..3].to_lowercase(), &code.as_str()[3..]);
        assert_eq!(Code::parse(&spaced), Some(code));
        for bad in ["", "ABC", "ABCDEFG", "ABCDÉF", "ABCDE!", "ABCD01"] {
            assert_eq!(Code::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_key_depends_only_on_the_code() {
        let of = |text: &str| Code::parse(text).unwrap().keys();
        let (a, same, other) = (of("ABC234"), of("abc-234"), of("ABC235"));
        assert_eq!((a.secret.public(), a.pass), (same.secret.public(), same.pass));
        assert!(a.secret.public() != other.secret.public() && a.pass != other.pass);
    }

    #[test]
    fn a_guest_is_someone_else_for_each_host() {
        let host = |text: &str| Code::parse(text).unwrap().keys().secret.public();
        let (a, b) = (host("ABC234"), host("ABC235"));
        assert_eq!(guest_key(&[7; 16], &a).public(), guest_key(&[7; 16], &a).public());
        assert_ne!(guest_key(&[7; 16], &a).public(), guest_key(&[7; 16], &b).public());
        assert_ne!(guest_key(&[7; 16], &a).public(), guest_key(&[8; 16], &a).public());
    }
}
