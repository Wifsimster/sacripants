//! Le code d'invitation : six caractères qui suffisent à retrouver l'hôte.
//!
//! La clé réseau de l'hôte est dérivée du code par une fonction volontairement lente. Qui connaît le code peut
//! donc aussi se faire passer pour l'hôte : un code se partage entre amis, et ne sert que le temps d'une soirée.

use argon2::{Algorithm, Argon2, Params, Version};
use iroh::{EndpointId, SecretKey};

/// Sans 0/O ni 1/I : le code se dicte sans erreur.
const ALPHABET: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
pub const LEN: usize = 6;
const SALT: &[u8] = b"sacripants/code/1";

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

    /// Clé de l'hôte. Prend une fraction de seconde : c'est ce qui rend un balayage des codes coûteux.
    pub fn secret(&self) -> SecretKey {
        let params = Params::new(64 * 1024, 3, 1, Some(32)).expect("paramètres valides");
        let mut key = [0u8; 32];
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(self.0.as_bytes(), SALT, &mut key)
            .expect("mémoire disponible");
        SecretKey::from_bytes(&key)
    }

    pub fn endpoint(&self) -> EndpointId {
        self.secret().public()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_reads_back_however_it_is_typed() {
        let code = Code::random();
        assert_eq!(Code::parse(code.as_str()), Some(code.clone()));
        let spaced = format!(" {}-{} ", &code.as_str()[..3].to_lowercase(), &code.as_str()[3..]);
        assert_eq!(Code::parse(&spaced), Some(code));
        for bad in ["", "ABC", "ABCDEFG", "ABCDÉF", "ABCDE!", "ABCD01"] {
            assert_eq!(Code::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_key_depends_only_on_the_code() {
        let code = Code::parse("ABC234").unwrap();
        assert_eq!(code.endpoint(), Code::parse("abc-234").unwrap().endpoint());
        assert_ne!(code.endpoint(), Code::parse("ABC235").unwrap().endpoint());
    }
}
