//! A password that can be read aloud and written by hand, for whoever does not want to think of one, and a warning for
//! one that is easy to guess.

use leptos::prelude::*;

/// The least that the program accepts for a backup.
pub const SHORTEST: usize = 10;

/// None that is confused with another when it is read aloud or written by hand.
const CONSONANTS: &[u8] = b"bdfgklmnrstz";
const VOWELS: &[u8] = b"aeiou";
/// Each group is two syllables: ten in all are 59 bits, beyond what anybody would try against a backup.
const GROUPS: usize = 5;

/// Groups that mean something rude in a language of the program.
const NOT_THESE: &[&str] = &[
    "baka", "boba", "bobo", "boze", "foda", "fode", "kaka", "kago", "kaga", "koko", "kona", "kuzo",
    "kuso", "kulo", "lesa", "loka", "loko", "mata", "mede", "meto", "naze", "nazi", "nega", "nego",
    "rabo", "robo", "sida", "teta", "tete", "tito", "tola", "tolo",
];

/// A new one: «dabo-nime-ruto-fasi-melu». `None`: this computer does not give good random numbers.
pub fn suggest() -> Option<String> {
    let crypto = window().crypto().ok()?;
    written(|| {
        let mut one = [0u8];
        crypto.get_random_values_with_u8_array(&mut one).ok()?;
        Some(one[0])
    })
}

fn written(mut random: impl FnMut() -> Option<u8>) -> Option<String> {
    let mut groups = Vec::with_capacity(GROUPS);
    while groups.len() < GROUPS {
        let mut group = String::with_capacity(4);
        for letters in [CONSONANTS, VOWELS, CONSONANTS, VOWELS] {
            group.push(char::from(pick(letters, &mut random)?));
        }
        if !NOT_THESE.contains(&group.as_str()) && !groups.contains(&group) {
            groups.push(group);
        }
    }
    Some(groups.join("-"))
}

/// One of them, all as likely: the numbers that would favour the first ones are thrown again.
fn pick(letters: &[u8], random: &mut impl FnMut() -> Option<u8>) -> Option<u8> {
    let many = letters.len() as u8;
    let fair = u8::MAX - u8::MAX % many;
    loop {
        let n = random()?;
        if n < fair {
            return letters.get(usize::from(n % many)).copied();
        }
    }
}

/// Long enough, but among the first that anybody would try.
pub fn is_easy(password: &str) -> bool {
    let plain = password.trim().to_lowercase();
    let mut different: Vec<char> = plain.chars().collect();
    different.sort_unstable();
    different.dedup();
    let row = |keys: &str| keys.contains(&plain);
    different.len() < 5
        || plain.chars().all(|c| c.is_ascii_digit())
        || row("abcdefghijklmnopqrstuvwxyz")
        || row("qwertyuiopasdfghjklzxcvbnm")
        || [
            "password",
            "contraseña",
            "contrasena",
            "senha",
            "qwerty",
            "123456",
        ]
        .iter()
        .any(|known| plain.contains(known))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Not random at all, which is what a test wants.
    fn count_from(mut n: u8, by: u8) -> impl FnMut() -> Option<u8> {
        move || {
            n = n.wrapping_add(by);
            Some(n)
        }
    }

    #[test]
    fn what_it_suggests_can_be_read_and_the_program_accepts_it() {
        for by in [1, 7, 13, 41, 77, 101] {
            let password = written(count_from(by, by)).unwrap();
            assert!(password.len() >= SHORTEST);
            assert!(!is_easy(&password), "{password}");
            let groups: Vec<_> = password.split('-').collect();
            assert_eq!(groups.len(), GROUPS);
            for group in groups {
                assert!(!NOT_THESE.contains(&group), "{password}");
                for (at, letter) in group.bytes().enumerate() {
                    let of = if at % 2 == 0 { CONSONANTS } else { VOWELS };
                    assert!(of.contains(&letter), "{password}");
                }
            }
        }
    }

    #[test]
    fn every_letter_is_as_likely() {
        let mut times = [0u32; 12];
        let mut all = (0..=u8::MAX).cycle();
        for _ in 0..252 {
            let letter = pick(CONSONANTS, &mut || all.next()).unwrap();
            let at = CONSONANTS.iter().position(|c| *c == letter).unwrap();
            times[at] += 1;
        }
        assert_eq!(times, [21; 12]);
    }

    #[test]
    fn without_random_numbers_it_suggests_nothing() {
        assert_eq!(written(|| None), None);
    }

    #[test]
    fn the_easy_ones_are_known() {
        for easy in [
            "1234567890",
            "aaaaaaaaaaaa",
            "mi contraseña",
            "Password2026",
            "qwertyuiop",
            "abcdefghij",
            "2512197400",
        ] {
            assert!(is_easy(easy), "{easy}");
        }
        for good in [
            "tres gatos en marzo",
            "correcto caballo",
            "dabo-nime-ruto-fasi-melu",
            "ひみつのことばです",
        ] {
            assert!(!is_easy(good), "{good}");
        }
    }
}
