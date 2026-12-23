//! The categories the library knows, in the order in which people see them. The interface translates their names.

/// Identifiers of the known categories.
pub const CATEGORIES: &[&str] = &[
    "work",
    "study",
    "writing",
    "daily-life",
    "creativity",
    "images-video",
    "health",
    "local-ai",
    "ai-setup",
    "development",
    "legal",
    "tax",
    "employment",
    "finance",
    "marketing",
];

/// What changes from country to country, so the item must say which one it is for.
pub const NEED_COUNTRY: &[&str] = &["legal", "tax", "employment"];

/// Where a mistake hurts: in the community library a person reviews them, whatever the score.
pub const NEED_REVIEW: &[&str] = &["legal", "tax", "employment", "health", "finance"];

/// Every country of ISO 3166-1, two letters each.
const COUNTRIES: &str = "ADAEAFAGAIALAMAOAQARASATAUAWAXAZBABBBDBEBFBGBHBIBJBLBMBNBOBQBRBSBTBVBWBYBZCACCCDCFCGCHCICKCLCMCNCOCRCU\
CVCWCXCYCZDEDJDKDMDODZECEEEGEHERESETFIFJFKFMFOFRGAGBGDGEGFGGGHGIGLGMGNGPGQGRGSGTGUGWGYHKHMHNHRHTHUIDIEILIMINIOIQIRISITJEJMJOJPKEKG\
KHKIKMKNKPKRKWKYKZLALBLCLILKLRLSLTLULVLYMAMCMDMEMFMGMHMKMLMMMNMOMPMQMRMSMTMUMVMWMXMYMZNANCNENFNGNINLNONPNRNUNZOMPAPEPFPGPHPKPLPMPN\
PRPSPTPWPYQARERORSRURWSASBSCSDSESGSHSISJSKSLSMSNSOSRSSSTSVSXSYSZTCTDTFTGTHTJTKTLTMTNTOTRTTTVTWTZUAUGUMUSUYUZVAVCVEVGVIVNVUWFWSYEYT\
ZAZMZW";

/// The code of a country (`ES`, `BR`, `JP`), in capitals.
pub fn is_country(code: &str) -> bool {
    code.len() == 2 && countries().any(|c| c == code)
}

/// Every code, in alphabetical order.
pub fn countries() -> impl Iterator<Item = &'static str> {
    (0..COUNTRIES.len() / 2).filter_map(|i| COUNTRIES.get(i * 2..i * 2 + 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countries_are_the_249_of_the_standard() {
        let all: Vec<_> = countries().collect();
        assert_eq!(all.len(), 249);
        assert!(all.is_sorted() && all.windows(2).all(|w| w[0] != w[1]));
        for code in ["ES", "MX", "AR", "CO", "BR", "PT", "JP", "US", "GB"] {
            assert!(is_country(code), "{code}");
        }
        for code in ["", "es", "UK", "EU", "SMX", "XX", "Ñ"] {
            assert!(!is_country(code), "{code}");
        }
    }

    #[test]
    fn the_special_categories_exist() {
        assert!(
            NEED_COUNTRY
                .iter()
                .chain(NEED_REVIEW)
                .all(|c| CATEGORIES.contains(c))
        );
    }
}
