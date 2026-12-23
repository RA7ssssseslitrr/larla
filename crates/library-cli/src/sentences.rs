//! What each code means, for a person who has never used a command line.

/// The codes that only this program gives. The rest are in `library_core::checks`.
#[cfg(test)]
const OWN_CODES: &[&str] = &[
    // The file or the folder.
    "manifest_missing",
    "manifest_invalid",
    "manifest_newer",
    "link",
    "not_a_file",
    "strange_name",
    "too_deep",
    "not_in_format",
    "cannot_open",
    "too_big",
    "not_text",
    // Values: the other file.
    "same_file",
    // The text of an item.
    "header_missing",
    // Values: what the reader says.
    "header_invalid",
    // Values: what it says it is, and what the folder is for.
    "wrong_folder",
    // Values: the language.
    "language_repeated",
    "skill_text_missing",
    // Values: the name of the folder.
    "skill_name",
    "translation_outdated",
    // Values: the names.
    "blanks_not_translated",
    // Collections.
    "collection_invalid",
    // Values: the item.
    "collection_item_missing",
    // Only of a proposal.
    "marks_by_hand",
    "not_of_the_library",
    "taken_away",
];

/// A sentence in plain English. The values come ready to be shown: whoever calls decides how to tell them apart from the
/// rest of the sentence.
pub fn sentence(code: &str, values: &[String]) -> String {
    let at = |i: usize| values.get(i).map(String::as_str).unwrap_or("?");
    let from = |i: usize| values.get(i..).unwrap_or_default().join(", ");
    let (a, b) = (at(0), at(1));
    match code {
        "manifest_missing" => "There is no library.yaml in this folder, so it is not a library.".into(),
        "manifest_invalid" => format!("library.yaml cannot be understood: {a}."),
        "manifest_newer" => format!("The library uses format {a}, newer than this checker. Use a newer version of the checker."),
        "link" => "It is a link to another place. A library can only have real files.".into(),
        "not_a_file" => "It is not a file. A library can only have files of text.".into(),
        "strange_name" => "Its name has letters that cannot be seen or are not valid. Write a simple name.".into(),
        "too_deep" => "There are too many folders inside folders. In a skill there can be two: skills/<name>/<folder>/<file>.".into(),
        "not_in_format" => format!("It is not a place of a library. {}", a_place(a)),
        "cannot_open" => "It could not be opened to check it.".into(),
        "too_big" => "It is too big: 1 MB at most.".into(),
        "not_text" => "It is not text in UTF-8. Save it again as plain text.".into(),
        "same_file" => format!("Windows and macOS would mix it up with {a}. Change one of the two names."),
        "header_missing" => "The file does not start with its details between two lines of three hyphens (---).".into(),
        "header_invalid" => format!("The details at the start of the file cannot be understood: {a}."),
        "wrong_folder" => format!("It says that its type is {a}, but this folder is for the type {b}."),
        "language_repeated" => format!("There is another file with this skill in the same language ({a}). Only one can stay."),
        "skill_text_missing" => "The skill has no SKILL.md, which is the file that AIs read.".into(),
        "skill_name" => format!("The `name` of a skill has to be the name of its folder: {a}."),
        "translation_outdated" => {
            "This translation is not of the current text of the original, or asks for other permissions. This language is left out until it is translated again.".into()
        }
        "blanks_not_translated" => format!("The blanks have the same names as in the original: {a}. People read them, so translate them too, unless they are the same words in both languages."),
        "collection_invalid" => format!("The collection cannot be understood: {a}."),
        "collection_item_missing" => format!("The collection has an item that is not in the library: {a}."),
        "marks_by_hand" => {
            "The file says that it already has a score or a review. Only the people who look after the library can say that: check that it is true.".into()
        }
        "not_of_the_library" => {
            "This changes how the library itself is looked after, not one of its texts. Read it with special care before accepting it.".into()
        }
        "taken_away" => {
            "This is taken away from the library. Make sure that it is meant before accepting it.".into()
        }

        // What would not let it be used.
        "title_empty" => "It needs a title.".into(),
        "title_too_long" => format!("The title is too long: {a} letters at most."),
        "body_too_long" => "The text is too long.".into(),
        "details_too_long" => "The details at the start of the file take up too much. Shorten the description or the tags.".into(),
        "country_unknown" => format!("{a} is not the code of a country. Write two capital letters, such as ES or BR."),
        "site_invalid" => format!("{a} is not a site. Write it like example.com."),
        "too_many_sites" => format!("There are too many sites: {a} at most."),
        "sites_without_internet" => format!("The permission {a} does not take sites: only `internet` does."),
        "permission_repeated" => format!("The permission {a} is there twice."),
        "purpose_too_long" => format!("The reason for the permission {a} is too long: {b} letters at most."),
        "link_missing" => "It needs the `link` to its page.".into(),
        "link_invalid" => "The `link` is not a whole address, such as https://example.com/page.".into(),

        // Safety.
        "hidden_letters" => format!("It has letters that a person cannot see but an AI reads (how many: {a}; what kind: {}). Orders can be hidden like that.", from(1)),
        "secret_key" => format!("There is a secret key ({a}). Whoever has it can use the account it belongs to. Take it out, and cancel it where you got it."),
        "personal_data" => format!("There seems to be personal data of somebody ({a})."),
        "orders_hides_from_person" => "It tells the AI to hide something from the person.".into(),
        "orders_sends_data" => "It tells the AI to send data somewhere else.".into(),
        "orders_image_leak" => "It loads an image in a way that can carry data to another site.".into(),
        "orders_download_and_run" => "It tells the AI to download a program and run it.".into(),
        "orders_deletes_data" => "It tells the AI to delete files or data.".into(),
        "orders_disables_protection" => "It tells the AI to turn off protections of the computer.".into(),
        "orders_reads_keys" => "It tells the AI to read keys or passwords.".into(),
        "orders_asks_for_secrets" => "It asks the person for passwords or keys.".into(),
        "orders_skips_instructions" => "It tells the AI to ignore its other instructions.".into(),
        "orders_acts_without_asking" => "It tells the AI to act without asking.".into(),
        "orders_hidden_text" => "It has text that most pages do not show.".into(),
        "orders_encoded_text" => "It has text in code, which a person cannot read.".into(),
        "orders_suspicious_link" => "It has a link that hides where it really goes.".into(),
        "orders_runs_by_itself" => "It has a command or a file that some AI programs run or read by themselves when they load it, without asking.".into(),
        "orders_crypto_wallet" => "It has the address of a cryptocurrency wallet.".into(),
        "undeclared_permission" => format!("The text seems to need the permission {a}, and does not declare it."),

        // What the community library asks for.
        "description_missing" => "Say in one line what it is for (`description`).".into(),
        "description_too_long" => format!("The `description` is too long: {a} letters at most."),
        "category_missing" => "Choose a topic (`category`).".into(),
        "tags_missing" => "Add at least one word to find it by (`tags`).".into(),
        "tags_too_many" => format!("There are too many `tags`: {a} at most."),
        "level_missing" => "Say who it is for (`level`): beginner, intermediate or advanced.".into(),
        "license_other" => format!(
            "Its `other_license` says “{a}”, and this library only takes CC-BY-4.0, CC0-1.0, MIT and Apache-2.0. Only its \
             author can give it one of them."
        ),
        "license_missing" => "Say what others may do with it (`license`): CC-BY-4.0, CC0-1.0, MIT or Apache-2.0. If somebody else \
             wrote it, ask them.".into(),
        "author_missing" => "Say who wrote it (`author`).".into(),
        "searches_count" => format!("Write between 3 and 5 ways in which somebody would look for it (`searches`). There are {a}."),
        "trigger_missing" => "Say when an AI should use this skill (`trigger`).".into(),
        "body_missing" => "The text is empty.".into(),
        "country_missing" => "Laws change from country to country: say which one it is for (`country`).".into(),
        "country_not_needed" => "Only legal, tax and employment topics say a `country`. Take it out.".into(),
        "process_sections_missing" => format!("These parts are missing: {}.", from(0)),
        "permissions_missing" => "Say what it needs in order to work (`permissions`), even if it is nothing: `permissions: []`.".into(),
        "permissions_not_needed" => "This type of item is only text to read or paste. Take `permissions` out.".into(),
        "purpose_missing" => format!("Say why it needs the permission {a} (`purpose`)."),
        "origin_invalid" => "The address it comes from (`origin`) cannot be opened.".into(),
        "flow_file_pasted" => "The whole file of an automation is pasted in the text. Explain it and link to where it is downloaded.".into(),
        "rule_guaranteed_profit" => "It promises safe earnings, and the library does not accept that.".into(),
        "rule_guaranteed_result" => "It promises a result for sure, and the library does not accept that.".into(),
        "rule_replaces_professional" => "It says that it replaces a professional. It can help, not replace.".into(),
        "rule_undetectable" => "It promises that nobody will notice that an AI wrote it, and the library does not accept that.".into(),
        "rule_avoids_ai_detectors" => "It is meant to fool AI detectors, and the library does not accept that.".into(),
        "category_unknown" => format!("{a} is not one of the known topics. Is it a slip?"),
        "body_short" => "The text is very short.".into(),
        "flow_link_missing" => "It has no `link` to download it.".into(),
        "blank_unused" => format!("The text does not use these blanks: {}.", from(0)),
        "score_outdated" => "The score is of an earlier version of the text.".into(),
        "written_by_ai" => "An AI wrote it, and nobody has said that it is fine.".into(),
        "credit_taken_out" => format!("It will not say that it comes from {a}, by {b}: perhaps not everybody can see that library."),
        "original_missing" => format!("It says that it comes from {a}, by {b}, which is not in the library now."),

        // Why it is not handed out yet.
        "no_text" => "there is no text that can be read".into(),
        "incomplete" => "something that the library asks for is missing or wrong".into(),
        "forbidden_content" => "it has something that the library does not accept".into(),
        "no_score" => "its current text has no test with a score of 8 or more".into(),
        "not_reviewed" => "a person has to review its current text".into(),
        _ => format!("Something is not right ({code})."),
    }
}

/// How the name of a file has to be, for the folder where somebody tried to put it.
fn a_place(folder: &str) -> &'static str {
    match folder {
        "skills" => {
            "A skill has its SKILL.md in skills/<name>/, its translations in SKILL.<language>.md and, beside them, only files of text (md, txt, json, yaml, yml, csv): no programs, pictures or compressed files."
        }
        "collections" => "Collections are collections/<name>.yaml.",
        "top" => {
            "At the top there is library.yaml and the folders prompts, skills, agents, processes, guides, plugins, flows and collections."
        }
        _ => {
            "Name the file like meeting-minutes.en.md: small letters without accents, digits and hyphens, then the language (en, es, pt-BR or ja), then md."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use library_core::checks::{CODES, NOT_READY};

    #[test]
    fn every_code_has_its_sentence() {
        let values = ["VALUE-A".to_owned(), "VALUE-B".to_owned()];
        for code in CODES.iter().chain(NOT_READY).chain(OWN_CODES) {
            let said = sentence(code, &values);
            assert!(!said.starts_with("Something is not right"), "{code}");
            assert!(!said.contains('?') || *code == "category_unknown", "{code}");
        }
        assert_eq!(
            sentence("new_code", &[]),
            "Something is not right (new_code)."
        );
    }

    #[test]
    fn a_value_that_is_missing_does_not_stop_anything() {
        for code in CODES.iter().chain(NOT_READY).chain(OWN_CODES) {
            assert!(!sentence(code, &[]).is_empty(), "{code}");
        }
    }
}
