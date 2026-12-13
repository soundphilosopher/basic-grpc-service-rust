use rand::prelude::IndexedRandom;

use crate::talk::globals::{
    DEFAULT_RESPONSES, FACTS, GOODBYE_INPUTS, GOODBYE_RESPONSES, INTRO_RESPONSES, REFLECTED_WORDS,
    REGEX_RESPONSES,
};

pub fn preprocess(input: &str) -> String {
    input
        .trim_matches(|c: char| c.is_ascii_punctuation() || c.is_whitespace())
        .to_lowercase()
}

fn random_element_from(list: &[&'static str]) -> &'static str {
    list.choose(&mut rand::rng()).unwrap_or(&"")
}

fn reflect(fragment: &str) -> String {
    fragment
        .split_whitespace()
        .map(|word| REFLECTED_WORDS.get(word).cloned().unwrap_or(word))
        .collect::<Vec<_>>()
        .join(" ")
}

fn lookup_response(input: &str) -> String {
    for (re, responses) in REGEX_RESPONSES.iter() {
        if let Some(captures) = re.captures(input) {
            let response = random_element_from(responses);
            if response.contains("%s") {
                if let Some(fragment) = captures.get(1) {
                    let reflected = reflect(fragment.as_str());
                    return response.replace("%s", &reflected);
                }
            } else {
                return response.to_string();
            }
        }
    }

    random_element_from(&DEFAULT_RESPONSES).to_string()
}

pub fn reply(input: &str) -> (String, bool) {
    let input = preprocess(input);
    if GOODBYE_INPUTS.contains(input.as_str()) {
        (random_element_from(&GOODBYE_RESPONSES).to_string(), true)
    } else {
        (lookup_response(&input), false)
    }
}

pub fn get_intro_responses(name: &str) -> Vec<String> {
    let mut intros: Vec<String> = INTRO_RESPONSES
        .iter()
        .map(|r| r.replace("%s", name))
        .collect();
    intros.push(random_element_from(&FACTS).to_string());
    intros.push("How are you feeling today?".to_string());
    intros
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::globals::{DEFAULT_RESPONSES, FACTS, GOODBYE_RESPONSES, REGEX_RESPONSES};

    /// All answers a pattern can produce for a given (already reflected) fragment.
    /// Responses are picked at random, so tests assert membership in this set.
    fn candidates(pattern: &str, fragment: &str) -> Vec<String> {
        let (_, responses) = REGEX_RESPONSES
            .iter()
            .find(|(re, _)| re.as_str() == pattern)
            .unwrap_or_else(|| panic!("pattern {pattern:?} not found"));
        responses
            .iter()
            .map(|r| r.replace("%s", fragment))
            .collect()
    }

    fn assert_one_of(answer: &str, allowed: &[String]) {
        assert!(
            allowed.iter().any(|a| a == answer),
            "{answer:?} not in {allowed:#?}"
        );
    }

    // ── preprocess ──────────────────────────────────────────────────────────

    #[test]
    fn preprocess_trims_punctuation_whitespace_and_lowercases() {
        assert_eq!(preprocess("  Hello, World!  "), "hello, world");
        assert_eq!(preprocess("...Why?!"), "why");
    }

    #[test]
    fn preprocess_of_only_punctuation_is_empty() {
        assert_eq!(preprocess(""), "");
        assert_eq!(preprocess(" ?!. "), "");
    }

    // ── reflect ─────────────────────────────────────────────────────────────

    #[test]
    fn reflect_swaps_first_and_second_person() {
        assert_eq!(
            reflect("i am sure my dog likes you"),
            "you are sure your dog likes me"
        );
        assert_eq!(reflect("your idea and mine"), "my idea and mine");
    }

    #[test]
    fn reflect_keeps_unknown_words_and_normalizes_spaces() {
        assert_eq!(reflect("rust  is   fun"), "rust is fun");
        assert_eq!(reflect(""), "");
    }

    // ── reply: goodbye handling ─────────────────────────────────────────────

    #[test]
    fn reply_detects_every_goodbye_input() {
        for input in ["bye", "exit", "goodbye", "quit", "  GoodBye! ", "Quit."] {
            let (answer, is_goodbye) = reply(input);
            assert!(is_goodbye, "{input:?} should end the talk");
            assert!(GOODBYE_RESPONSES.contains(&answer.as_str()), "{answer:?}");
        }
    }

    #[test]
    fn reply_goodbye_word_inside_a_sentence_does_not_end_talk() {
        let (_, is_goodbye) = reply("I will say goodbye later");
        assert!(!is_goodbye);
    }

    // ── reply: pattern matching ─────────────────────────────────────────────

    #[test]
    fn reply_matches_pattern_and_fills_fragment() {
        let (answer, is_goodbye) = reply("I need a vacation.");
        assert!(!is_goodbye);
        assert_one_of(&answer, &candidates("i need (.*)", "a vacation"));
    }

    #[test]
    fn reply_reflects_pronouns_in_fragment() {
        let (answer, _) = reply("I need my coffee");
        assert_one_of(&answer, &candidates("i need (.*)", "your coffee"));
    }

    #[test]
    fn reply_is_case_insensitive_via_preprocess() {
        let (answer, _) = reply("I FEEL HAPPY");
        assert_one_of(&answer, &candidates("i feel (.*)", "happy"));
    }

    #[test]
    fn reply_uses_first_matching_pattern() {
        // matches both "i need (.*)" and "what (.*)"; "i need" comes first
        let (answer, _) = reply("i need to know what time it is");
        assert_one_of(
            &answer,
            &candidates("i need (.*)", "to know what time it is"),
        );
    }

    #[test]
    fn reply_falls_back_to_default_responses() {
        for input in ["bananas", ""] {
            let (answer, is_goodbye) = reply(input);
            assert!(!is_goodbye);
            assert!(
                DEFAULT_RESPONSES.contains(&answer.as_str()),
                "{input:?} → {answer:?}"
            );
        }
    }

    #[test]
    fn reply_never_leaks_placeholder() {
        let inputs = [
            "I need help",
            "I am tired",
            "I'm fine",
            "Are you real",
            "Because I can",
            "I feel lost",
            "I have a cat",
            "Hello there",
            "bananas",
        ];
        // run several rounds to cover the random choice of response
        for _ in 0..20 {
            for input in inputs {
                let (answer, _) = reply(input);
                assert!(!answer.contains("%s"), "{input:?} → {answer:?}");
                assert!(!answer.is_empty(), "{input:?} gave empty answer");
            }
        }
    }

    // ── helpers ─────────────────────────────────────────────────────────────

    #[test]
    fn random_element_from_empty_list_is_empty_string() {
        assert_eq!(random_element_from(&[]), "");
        assert_eq!(random_element_from(&["only"]), "only");
    }

    #[test]
    fn intro_responses_greet_by_name_then_fact_then_question() {
        let intros = get_intro_responses("Ada");
        assert_eq!(intros.len(), 4);
        assert!(intros[0].contains("Ada"), "{:?}", intros[0]);
        assert!(intros[1].contains("Ada"), "{:?}", intros[1]);
        assert!(intros.iter().all(|s| !s.contains("%s")), "{intros:?}");
        assert!(FACTS.contains(&intros[2].as_str()));
        assert_eq!(intros[3], "How are you feeling today?");
    }
}
