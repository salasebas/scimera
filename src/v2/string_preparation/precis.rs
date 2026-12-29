//! The RFC 7613 profiles for usernames and passwords.

use std::{iter, str::Chars};

use icu_casemap::CaseMapperBorrowed;
use icu_locale_core::LanguageIdentifier;
use icu_normalizer::ComposingNormalizerBorrowed;
use icu_properties::{
    props::{
        BidiClass, CanonicalCombiningClass, DefaultIgnorableCodePoint, EastAsianWidth,
        GeneralCategory, HangulSyllableType, JoiningType, Script,
    },
    CodePointMapData, CodePointSetData,
};

/// [RFC 8264 section 7](https://www.rfc-editor.org/rfc/rfc8264#section-7).
const MAX_REAPPLICATIONS: usize = 3;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Rejected;

/// Enforces `UsernameCaseMapped` on each userpart of
/// [RFC 7613 section 3.1](https://www.rfc-editor.org/rfc/rfc7613#section-3.1).
pub(super) fn enforce_user_name(name: &str) -> Result<String, Rejected> {
    if name.is_empty() || name.starts_with(' ') || name.ends_with(' ') {
        return Err(Rejected);
    }
    let userparts: Vec<String> = name
        .split(' ')
        .map(|userpart| match userpart {
            "" => Ok(String::new()),
            userpart => until_stable(userpart, enforce_userpart),
        })
        .collect::<Result<_, _>>()?;
    Ok(userparts.join(" "))
}

/// Applies the mappings of `UsernameCaseMapped` without its checks.
pub(super) fn map_user_name(name: &str) -> String {
    compose(&lowercase(&map_width(name)))
}

/// Enforces `OpaqueString`,
/// [RFC 7613 section 4.2](https://www.rfc-editor.org/rfc/rfc7613#section-4.2).
pub(super) fn enforce_password(password: &str) -> Result<String, Rejected> {
    until_stable(password, |password| {
        check_string_class(password, StringClass::Freeform)?;
        let output = compose(&map_spaces(password));
        if output.is_empty() {
            return Err(Rejected);
        }
        Ok(output)
    })
}

fn enforce_userpart(userpart: &str) -> Result<String, Rejected> {
    let width_mapped = map_width(userpart);
    check_string_class(&width_mapped, StringClass::Identifier)?;
    let output = compose(&lowercase(&width_mapped));
    check_bidi_rule(&output)?;
    Ok(output)
}

fn until_stable(
    value: &str,
    enforce: impl Fn(&str) -> Result<String, Rejected>,
) -> Result<String, Rejected> {
    let mut output = enforce(value)?;
    for _ in 0..MAX_REAPPLICATIONS {
        let reapplied = enforce(&output)?;
        if reapplied == output {
            return Ok(output);
        }
        output = reapplied;
    }
    Err(Rejected)
}

fn map_width(value: &str) -> String {
    let widths = CodePointMapData::<EastAsianWidth>::new();
    let nfkc = ComposingNormalizerBorrowed::new_nfkc();
    let mut output = String::with_capacity(value.len());
    for c in value.chars() {
        match widths.get(c) {
            EastAsianWidth::Fullwidth | EastAsianWidth::Halfwidth => {
                output.extend(nfkc.normalize_iter(iter::once(c)));
            }
            _ => output.push(c),
        }
    }
    output
}

/// Maps each code point alone. A whole-string mapping would turn a last U+03A3
/// into U+03C2, which RFC 7613 section 3.6 keeps apart from U+03C3.
fn lowercase(value: &str) -> String {
    let case_mapper = CaseMapperBorrowed::new();
    let mut output = String::with_capacity(value.len());
    for c in value.chars() {
        let mut buffer = [0; 4];
        output.push_str(
            &case_mapper
                .lowercase_to_string(c.encode_utf8(&mut buffer), &LanguageIdentifier::UNKNOWN),
        );
    }
    output
}

fn map_spaces(value: &str) -> String {
    let categories = CodePointMapData::<GeneralCategory>::new();
    value
        .chars()
        .map(|c| match categories.get(c) {
            GeneralCategory::SpaceSeparator => ' ',
            _ => c,
        })
        .collect()
}

fn compose(value: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(value)
        .into_owned()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StringClass {
    Identifier,
    Freeform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DerivedProperty {
    Valid,
    FreeformValid,
    ContextualRuleRequired,
    Disallowed,
}

/// The algorithm of
/// [RFC 7564 section 8](https://www.rfc-editor.org/rfc/rfc7564#section-8).
/// The literal code points are the exceptions of
/// [RFC 5892 section 2.6](https://www.rfc-editor.org/rfc/rfc5892#section-2.6)
/// and the two join controls. Unassigned code points count as disallowed.
fn derived_property(c: char) -> DerivedProperty {
    use DerivedProperty::{ContextualRuleRequired, Disallowed, FreeformValid, Valid};
    use GeneralCategory as Gc;

    match c {
        '\u{DF}' | '\u{3C2}' | '\u{6FD}' | '\u{6FE}' | '\u{F0B}' | '\u{3007}' => return Valid,
        '\u{B7}'
        | '\u{375}'
        | '\u{5F3}'
        | '\u{5F4}'
        | '\u{660}'..='\u{669}'
        | '\u{6F0}'..='\u{6F9}'
        | '\u{200C}'
        | '\u{200D}'
        | '\u{30FB}' => return ContextualRuleRequired,
        '\u{640}' | '\u{7FA}' | '\u{302E}' | '\u{302F}' | '\u{3031}'..='\u{3035}' | '\u{303B}' => {
            return Disallowed
        }
        '\u{21}'..='\u{7E}' => return Valid,
        _ => {}
    }

    let category = CodePointMapData::<GeneralCategory>::new().get(c);
    let is_old_hangul_jamo = matches!(
        CodePointMapData::<HangulSyllableType>::new().get(c),
        HangulSyllableType::LeadingJamo
            | HangulSyllableType::VowelJamo
            | HangulSyllableType::TrailingJamo
    );
    if matches!(category, Gc::Unassigned | Gc::Control)
        || is_old_hangul_jamo
        || CodePointSetData::new::<DefaultIgnorableCodePoint>().contains(c)
    {
        return Disallowed;
    }
    let has_compatibility_equivalent =
        !ComposingNormalizerBorrowed::new_nfkc().is_normalized(c.encode_utf8(&mut [0; 4]));
    if has_compatibility_equivalent {
        return FreeformValid;
    }
    match category {
        Gc::LowercaseLetter
        | Gc::UppercaseLetter
        | Gc::OtherLetter
        | Gc::DecimalNumber
        | Gc::ModifierLetter
        | Gc::NonspacingMark
        | Gc::SpacingMark => Valid,
        Gc::TitlecaseLetter
        | Gc::LetterNumber
        | Gc::OtherNumber
        | Gc::EnclosingMark
        | Gc::SpaceSeparator
        | Gc::MathSymbol
        | Gc::CurrencySymbol
        | Gc::ModifierSymbol
        | Gc::OtherSymbol
        | Gc::ConnectorPunctuation
        | Gc::DashPunctuation
        | Gc::OpenPunctuation
        | Gc::ClosePunctuation
        | Gc::InitialPunctuation
        | Gc::FinalPunctuation
        | Gc::OtherPunctuation => FreeformValid,
        _ => Disallowed,
    }
}

fn check_string_class(value: &str, class: StringClass) -> Result<(), Rejected> {
    let mut context = Context::new(value);
    let mut rest = value.chars();
    while let Some(c) = rest.next() {
        let is_allowed = match derived_property(c) {
            DerivedProperty::Valid => true,
            DerivedProperty::FreeformValid => class == StringClass::Freeform,
            DerivedProperty::ContextualRuleRequired => context.allows(c, rest.clone()),
            DerivedProperty::Disallowed => false,
        };
        if !is_allowed {
            return Err(Rejected);
        }
        context.advance(c);
    }
    Ok(())
}

/// The state that the contextual rules of
/// [RFC 5892 Appendix A](https://www.rfc-editor.org/rfc/rfc5892#appendix-A)
/// read.
struct Context {
    has_arabic_indic_digits: bool,
    has_extended_arabic_indic_digits: bool,
    has_japanese_script: bool,
    previous: Option<char>,
    previous_joining_type: Option<JoiningType>,
}

impl Context {
    fn new(value: &str) -> Self {
        Self {
            has_arabic_indic_digits: value.contains(|c| matches!(c, '\u{660}'..='\u{669}')),
            has_extended_arabic_indic_digits: value
                .contains(|c| matches!(c, '\u{6F0}'..='\u{6F9}')),
            has_japanese_script: value.contains(|c| {
                matches!(script(c), Script::Hiragana | Script::Katakana | Script::Han)
            }),
            previous: None,
            previous_joining_type: None,
        }
    }

    fn advance(&mut self, c: char) {
        self.previous = Some(c);
        self.previous_joining_type = visible_joining_type(c).or(self.previous_joining_type);
    }

    fn allows(&self, c: char, mut rest: Chars<'_>) -> bool {
        match c {
            '\u{200C}' => self.follows_virama() || self.joins_across(rest),
            '\u{200D}' => self.follows_virama(),
            '\u{B7}' => self.previous == Some('l') && rest.next() == Some('l'),
            '\u{375}' => rest.next().is_some_and(|c| script(c) == Script::Greek),
            '\u{5F3}' | '\u{5F4}' => self.previous.is_some_and(|c| script(c) == Script::Hebrew),
            '\u{660}'..='\u{669}' => !self.has_extended_arabic_indic_digits,
            '\u{6F0}'..='\u{6F9}' => !self.has_arabic_indic_digits,
            '\u{30FB}' => self.has_japanese_script,
            _ => false,
        }
    }

    fn follows_virama(&self) -> bool {
        self.previous.is_some_and(|c| {
            CodePointMapData::<CanonicalCombiningClass>::new().get(c)
                == CanonicalCombiningClass::Virama
        })
    }

    /// Neither join control is transparent, so this scan ends at the next one
    /// and never reads a run of marks twice.
    fn joins_across(&self, mut rest: Chars<'_>) -> bool {
        matches!(
            self.previous_joining_type,
            Some(JoiningType::LeftJoining | JoiningType::DualJoining)
        ) && matches!(
            rest.find_map(visible_joining_type),
            Some(JoiningType::RightJoining | JoiningType::DualJoining)
        )
    }
}

fn script(c: char) -> Script {
    CodePointMapData::<Script>::new().get(c)
}

fn visible_joining_type(c: char) -> Option<JoiningType> {
    let joining_type = CodePointMapData::<JoiningType>::new().get(c);
    (joining_type != JoiningType::Transparent).then_some(joining_type)
}

/// Applies the conditions of
/// [RFC 5893 section 2](https://www.rfc-editor.org/rfc/rfc5893#section-2) to a
/// string that has right-to-left characters. Condition 5 allows none of them
/// after a left-to-right start, so such a string always fails.
fn check_bidi_rule(value: &str) -> Result<(), Rejected> {
    use BidiClass as B;

    let classes: Vec<BidiClass> = value
        .chars()
        .map(|c| CodePointMapData::<BidiClass>::new().get(c))
        .collect();
    let has = |class: BidiClass| classes.contains(&class);
    if !(has(B::RightToLeft) || has(B::ArabicLetter) || has(B::ArabicNumber)) {
        return Ok(());
    }

    let starts_right_to_left = matches!(classes.first(), Some(&(B::RightToLeft | B::ArabicLetter)));
    let has_only_allowed_classes = classes.iter().all(|class| {
        matches!(
            *class,
            B::RightToLeft
                | B::ArabicLetter
                | B::ArabicNumber
                | B::EuropeanNumber
                | B::EuropeanSeparator
                | B::CommonSeparator
                | B::EuropeanTerminator
                | B::OtherNeutral
                | B::BoundaryNeutral
                | B::NonspacingMark
        )
    });
    let ends_with_letter_or_number = matches!(
        classes.iter().rfind(|class| **class != B::NonspacingMark),
        Some(&(B::RightToLeft | B::ArabicLetter | B::EuropeanNumber | B::ArabicNumber))
    );
    let mixes_numbers = has(B::EuropeanNumber) && has(B::ArabicNumber);
    if starts_right_to_left
        && has_only_allowed_classes
        && ends_with_letter_or_number
        && !mixes_numbers
    {
        Ok(())
    } else {
        Err(Rejected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_context(value: &str) -> Result<(), Rejected> {
        check_string_class(value, StringClass::Identifier)
    }

    #[test]
    fn contextual_rules_of_rfc5892_appendix_a() {
        for (rule, accepted, rejected) in [
            ("A.1 virama", "\u{915}\u{94D}\u{200C}", "\u{915}\u{200C}"),
            (
                "A.1 joining types",
                "\u{628}\u{64E}\u{200C}\u{64E}\u{627}",
                "\u{627}\u{64E}\u{200C}\u{64E}\u{628}",
            ),
            (
                "A.1 right side",
                "\u{628}\u{200C}\u{628}",
                "\u{628}\u{200C}",
            ),
            (
                "A.1 join control in between",
                "\u{628}\u{200C}\u{627}",
                "\u{628}\u{200C}\u{200C}\u{627}",
            ),
            ("A.2", "\u{915}\u{94D}\u{200D}", "\u{628}\u{200D}\u{628}"),
            ("A.3 before", "l\u{B7}l", "a\u{B7}l"),
            ("A.3 after", "l\u{B7}l", "l\u{B7}"),
            ("A.4", "\u{375}\u{3B1}", "\u{3B1}\u{375}"),
            ("A.5", "\u{5D0}\u{5F3}", "\u{5F3}\u{5D0}"),
            ("A.6", "\u{5D0}\u{5F4}", "\u{5F4}\u{5D0}"),
            ("A.7 Hiragana", "\u{30FB}\u{3042}", "\u{30FB}a"),
            ("A.7 Katakana", "\u{30A2}\u{30FB}", "\u{30FB}"),
            ("A.7 Han", "a\u{30FB}\u{4E00}", "a\u{30FB}\u{AC00}"),
            ("A.8", "\u{660}\u{669}", "\u{660}\u{6F0}"),
            ("A.9", "\u{6F0}\u{6F9}", "\u{6F9}\u{669}"),
        ] {
            assert_eq!(check_context(accepted), Ok(()), "{rule}");
            assert_eq!(check_context(rejected), Err(Rejected), "{rule}");
        }
    }

    #[test]
    fn bidi_rule_of_rfc5893_section_2() {
        for (condition, accepted, rejected) in [
            (1, "\u{5D0}1", "1\u{5D0}"),
            (2, "\u{5D0}-\u{5B0}\u{627}", "\u{5D0}a\u{5D0}"),
            (3, "\u{5D0}\u{5B0}", "\u{5D0}-\u{5B0}"),
            (4, "\u{627}\u{660}", "\u{627}\u{660}1"),
            (5, "a1-\u{300}b", "a\u{5D0}b"),
            (6, "a1\u{300}", "a\u{5D0}-"),
        ] {
            assert_eq!(check_bidi_rule(accepted), Ok(()), "condition {condition}");
            assert_eq!(
                check_bidi_rule(rejected),
                Err(Rejected),
                "condition {condition}"
            );
        }
    }

    #[test]
    fn derived_properties_of_rfc7564_section_8() {
        use DerivedProperty::{ContextualRuleRequired, Disallowed, FreeformValid, Valid};

        for (category, c, expected) in [
            ("Exceptions, valid", '\u{3007}', Valid),
            ("Exceptions, contextual", '\u{30FB}', ContextualRuleRequired),
            ("Exceptions, disallowed", '\u{640}', Disallowed),
            ("Unassigned", '\u{378}', Disallowed),
            ("ASCII7", '~', Valid),
            ("JoinControl", '\u{200D}', ContextualRuleRequired),
            ("OldHangulJamo", '\u{1100}', Disallowed),
            ("PrecisIgnorableProperties", '\u{AD}', Disallowed),
            ("PrecisIgnorableProperties", '\u{FDD0}', Disallowed),
            ("Controls", '\u{7F}', Disallowed),
            ("HasCompat", '\u{FB01}', FreeformValid),
            ("LetterDigits", '\u{4E00}', Valid),
            ("OtherLetterDigits", '\u{16EE}', FreeformValid),
            ("Spaces", ' ', FreeformValid),
            ("Symbols", '\u{2603}', FreeformValid),
            ("Punctuation", '\u{2010}', FreeformValid),
            ("Private use", '\u{E000}', Disallowed),
        ] {
            assert_eq!(derived_property(c), expected, "{category}");
        }
    }

    #[test]
    fn a_userpart_holds_no_space() {
        assert_eq!(enforce_userpart("foo bar"), Err(Rejected));
    }

    #[test]
    fn output_that_never_settles_is_rejected() {
        let grow = |value: &str| Ok(format!("{value}a"));
        assert_eq!(until_stable("", grow), Err(Rejected));
        let settle_on_the_last_try = |value: &str| Ok(format!("{value:a<3}").replace("aaa", "b"));
        assert!(until_stable("", settle_on_the_last_try).is_ok());
    }

    #[test]
    fn halfwidth_and_fullwidth_forms_map_to_their_decomposition() {
        assert_eq!(map_width("\u{FF21}\u{FF76}\u{FF9E}"), "A\u{30AB}\u{3099}");
        assert_eq!(map_width("\u{FB01}\u{2163}"), "\u{FB01}\u{2163}");
    }
}
