
//STATIC_STRUCTS_GO_HERE

pub fn is_hebrew(c: char) -> bool {
    ('\u{0590}'..='\u{05FF}').contains(&c) || ('\u{FB1D}'..='\u{FB4F}').contains(&c)
}

pub fn is_greek(c: char) -> bool {
    ('\u{0370}'..='\u{03FF}').contains(&c) || ('\u{1F00}'..='\u{1FFF}').contains(&c)
}

fn is_hebrew_word_char(c: char) -> bool {
    ('א'..='ת').contains(&c) || ('\u{0591}'..='\u{05BD}').contains(&c)
        || ('\u{05BF}'..='\u{05C2}').contains(&c)
        || matches!(c, '\u{05C4}' | '\u{05C5}' | '\u{05C7}' | '\u{2060}')
}

fn hebrew_word_key(word: &str) -> String {
    // Ignore accents/meteg and point ordering for lexical lookup only.
    let mut result = String::new();
    let mut points = Vec::new();
    for c in word.chars() {
        if ('א'..='ת').contains(&c) {
            points.sort_unstable();
            result.extend(points.drain(..));
            result.push(c);
        } else if "ְֱֲֳִֵֶַָׇֹֺֻּׁׂ".contains(c) {
            points.push(if c == 'ׇ' { 'ָ' } else { c });
        }
    }
    points.sort_unstable();
    result.extend(points);
    result
}

fn mark_word_qamats_qatan(word: &str) -> String {
    if !word.contains('ָ') {
        return word.to_string();
    }
    let key = hebrew_word_key(word);
    let Some(row) = HEBREW_QAMATS_QATAN_WORDS.iter().find(|row| row.source == key) else {
        return word.to_string();
    };
    let mut qamats_index = 0;
    word.chars().map(|c| {
        if matches!(c, 'ָ' | 'ׇ') {
            let marked = if row.qamats.contains(&qamats_index) { 'ׇ' } else { c };
            qamats_index += 1;
            marked
        } else {
            c
        }
    }).collect()
}

fn mark_hebrew_qamats_qatan(input: &str) -> String {
    // A qamats before shewa can also be long a (e.g. Darius). Infer short o
    // only for attested whole words from the shared table. Keep all other
    // vowels, accents, word joiners, and surrounding text unchanged.
    let mut result = String::with_capacity(input.len());
    let mut word = String::new();
    for c in input.chars() {
        if is_hebrew_word_char(c) {
            word.push(c);
        } else {
            result.push_str(&mark_word_qamats_qatan(&word));
            word.clear();
            result.push(c);
        }
    }
    result.push_str(&mark_word_qamats_qatan(&word));
    result
}

pub fn transliterate_hebrew(input: &str, capitalise_hebrew: bool) -> String {
    // Find the index of the first Hebrew character in the INPUT string
    let first_hebrew_index = match input.char_indices().find(|&(_, c)| is_hebrew(c)).map(|(i, _)| i) {
        Some(i) => i,
        None => return input.to_string(),
    };

    let past_hebrew_index = input.char_indices().rev().find(|&(_, c)| is_hebrew(c))
        .map(|(i, c)| i + c.len_utf8()).unwrap_or(input.len());

    // Now extract the Hebrew segment of the input
    let hebrew_input = &input[first_hebrew_index..past_hebrew_index];

    // Transliterate Hebrew letters to English
    // Remove non-phonemic marks before matching combinations such as hiriq + yod.
    let mut result: String = mark_hebrew_qamats_qatan(hebrew_input).chars()
        .filter(|&c| !('\u{0591}'..='\u{05AF}').contains(&c) && c != 'ֽ').collect();
    for row in HEBREW_TABLE {
        result = result.replace(row.source, row.en);
    }

    // Fix something like 'שִׁילֹה' which becomes 'Shiyloh' but shouldn't have that 'y'
    let mut search_start_index = 0;
    for _ in 0..2000 {
        if let Some(ix_iy) = result[search_start_index..].find("iy") {
            let abs_ix_iy = search_start_index + ix_iy;
            if let Some(next_char) = result[abs_ix_iy + 2..].chars().next() {
                if "bdfghklmnpqrsştţvz".contains(next_char) {
                    result.remove(abs_ix_iy + 1); // Delete the y
                    search_start_index = abs_ix_iy + 1; // skip 'i' and then the new next_char
                } else {
                    search_start_index = abs_ix_iy + 2;
                }
            } else {
                break; // it was at the end
            }
        } else {
            break;
        }
    }

    // Correct dagesh in first letter giving double letters
    let chars: Vec<char> = result.chars().collect();
    if chars.len() >= 2 && chars[0] == chars[1] {
        result = chars[1..].iter().collect();
    }

    // Correct dagesh giving double letters after maqaf (now hyphen)
    search_start_index = 0;
    for _ in 0..2000 {
        if let Some(ix_hyphen) = result[search_start_index..].find('-') {
            let abs_ix_hyphen = search_start_index + ix_hyphen;
            let chars_after: Vec<char> = result[abs_ix_hyphen + 1..].chars().collect();
            if chars_after.len() >= 2 {
                let next_char1 = chars_after[0];
                let next_char2 = chars_after[1];
                if next_char1 == next_char2 && "bdfghklmnpqrsştţvz".contains(next_char1) {
                    // Delete the whole consonant, including multibyte letters such as ţ and ş.
                    result.remove(abs_ix_hyphen + 1);
                    search_start_index = abs_ix_hyphen + 1;
                } else {
                    search_start_index = abs_ix_hyphen + 1;
                }
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Post-process each transliterated Hebrew word
    let mut cleaned_result = result.clone();
    let cleaned = result.replace(',', " ").replace('.', " ").replace('-', " ")
        .replace("htm#Top\">", " ").replace("htm\">", " ").replace("</a>", "")
        .replace('\n', " ");
    
    let cleaned = cleaned.replace("   ", " ").replace("  ", " ").trim_end().to_string();

    for (cc, cleaned_word) in cleaned.split(' ').enumerate() {
        if cleaned_word.is_empty() || cleaned_word.chars().all(|c| c.is_ascii_digit()) || cleaned_word.chars().count() < 2 {
            continue;
        }

        let mut word_to_fix = cleaned_word.to_string();

        // Handle bad dagesh consonant doubling at the beginning of words
        let word_chars: Vec<char> = word_to_fix.chars().collect();
        if word_chars.len() >= 2 && word_chars[0] == word_chars[1] {
            let replacement = word_chars[1..].iter().collect::<String>();
            
            if cc == 0 && cleaned_result.starts_with(&word_to_fix) {
                cleaned_result = cleaned_result.replacen(&word_to_fix, &replacement, 1);
            } else {
                cleaned_result = cleaned_result.replace(&format!(" {}", word_to_fix), &format!(" {}", replacement));
                cleaned_result = cleaned_result.replace(&format!(">{}", word_to_fix), &format!(">{}", replacement));
            }
            word_to_fix = replacement;
        }

        // Handle final ḩa and ha
        if let Some(stripped) = word_to_fix.strip_suffix("ḩa") {
            let replacement = format!("{}aḩ", stripped);
            if cleaned_result.ends_with(&word_to_fix) {
                cleaned_result = cleaned_result.replace(&word_to_fix, &replacement);
            } else {
                cleaned_result = cleaned_result.replace(&format!("{} ", word_to_fix), &format!("{} ", replacement));
                cleaned_result = cleaned_result.replace(&format!("{}<", word_to_fix), &format!("{}<", replacement));
            }
        } else if word_to_fix.len() > 2 {
            if let Some(stripped) = word_to_fix.strip_suffix("ha") {
                let replacement = format!("{}ah", stripped);
                if cleaned_result.ends_with(&word_to_fix) {
                    cleaned_result = cleaned_result.replace(&word_to_fix, &replacement);
                } else {
                    cleaned_result = cleaned_result.replace(&format!("{} ", word_to_fix), &format!("{} ", replacement));
                    cleaned_result = cleaned_result.replace(&format!("{}<", word_to_fix), &format!("{}<", replacement));
                }
            }
        }
    }
    result = cleaned_result;

    // Handle schwa
    let cleaned = result.replace(',', " ").replace('.', " ").replace('\n', " ")
        .replace("   ", " ").replace("  ", " ").trim_end().to_string();
    
    for cleaned_word in cleaned.split(' ') {
        if cleaned_word.is_empty() || cleaned_word.chars().all(|c| c.is_ascii_digit()) || cleaned_word.chars().count() < 2 {
            continue;
        }
        if !cleaned_word.contains('ə') {
            continue;
        }

        let mut current_word = cleaned_word.to_string();
        let mut word_search_start = 0;
        for _ in 0..6 {
            if let Some(shwa_index) = current_word[word_search_start..].find('ə') {
                let abs_shwa_index = word_search_start + shwa_index;
                let char_indices: Vec<(usize, char)> = current_word.char_indices().collect();
                let char_pos = char_indices.iter().position(|&(i, _)| i == abs_shwa_index).unwrap();
                
                if char_pos < 2 {
                    word_search_start = abs_shwa_index + 'ə'.len_utf8();
                    continue;
                }

                let prev_char1 = char_indices[char_pos - 1].1;
                let prev_char2 = char_indices[char_pos - 2].1;
                
                let next_char1 = char_indices.get(char_pos + 1).map(|&(_, c)| c);
                let next_char2 = char_indices.get(char_pos + 2).map(|&(_, c)| c);

                let mut num_letters_to_delete = 'ə'.len_utf8();
                if "ʼˊbdfghḩkⱪlmnpqrsşštţʦvⱱyz".contains(prev_char1) && "aeiou".contains(prev_char2) {
                    if let Some(nc1) = next_char1 {
                        if let Some(nc2) = next_char2 {
                            if nc1 == nc2 && "dgkmpqrşštţʦy".contains(nc1) {
                                num_letters_to_delete += nc1.len_utf8();
                            }
                        }
                    }
                    
                    let mut new_word = String::with_capacity(current_word.len());
                    new_word.push_str(&current_word[..abs_shwa_index]);
                    new_word.push_str(&current_word[abs_shwa_index + num_letters_to_delete..]);
                    
                    result = result.replace(&current_word, &new_word);
                    current_word = new_word;
                    word_search_start = abs_shwa_index;
                } else {
                    word_search_start = abs_shwa_index + 'ə'.len_utf8();
                }
            } else {
                break;
            }
        }
    }

    result = result.replace('š', "sh");

    if !capitalise_hebrew {
        return format!("{}{}{}", &input[..first_hebrew_index], result, &input[past_hebrew_index..]);
    }

    // Capitalization logic
    let mut capitalised = result.clone();
    if capitalised.is_empty() {
        return format!("{}{}{}", &input[..first_hebrew_index], capitalised, &input[past_hebrew_index..]);
    }

    let first_char = capitalised.chars().next().unwrap();
    let first_char_len = first_char.len_utf8();

    match first_char {
        'ʦ' => {
            capitalised = format!("Ts{}", &capitalised[first_char_len..]);
        }
        'ₐ' => {
            capitalised = format!("A{}", &capitalised[first_char_len..]);
        }
        'ₑ' => {
            capitalised = format!("E{}", &capitalised[first_char_len..]);
        }
        'ⱱ' => {
            capitalised = format!("V{}", &capitalised[first_char_len..]);
        }
        'ʼ' | 'ˊ' => {
            if let Some(second_char) = capitalised.chars().nth(1) {
                let second_char_len = second_char.len_utf8();
                match second_char {
                    'ʦ' => {
                        capitalised = format!("{}Ts{}", first_char, &capitalised[first_char_len + second_char_len..]);
                    }
                    'ₐ' => {
                        capitalised = format!("{}A{}", first_char, &capitalised[first_char_len + second_char_len..]);
                    }
                    'ₑ' => {
                        capitalised = format!("{}E{}", first_char, &capitalised[first_char_len + second_char_len..]);
                    }
                    'ⱱ' => {
                        capitalised = format!("{}V{}", first_char, &capitalised[first_char_len + second_char_len..]);
                    }
                    _ => {
                        let upper = second_char.to_uppercase().to_string();
                        capitalised = format!("{}{}{}", first_char, upper, &capitalised[first_char_len + second_char_len..]);
                    }
                }
            }
        }
        _ => {
            let upper = first_char.to_uppercase().to_string();
            capitalised = format!("{}{}", upper, &capitalised[first_char_len..]);
        }
    }

    format!("{}{}{}", &input[..first_hebrew_index], capitalised, &input[past_hebrew_index..])
}

pub fn transliterate_greek(input: &str) -> String {
    let first_greek_index = match input.char_indices().find(|&(_, c)| is_greek(c)).map(|(i, _)| i) {
        Some(i) => i,
        None => return input.to_string(),
    };

    let mut result = input.to_string();
    for row in GREEK_TABLE {
        result = result.replace(row.source, row.en);
    }

    // Transform aui to awi (esp. Dauid to Dawid)
    if let Some(idx) = result[first_greek_index..].find("aui") {
        let abs_idx = first_greek_index + idx;
        result = format!("{}{}", &result[..abs_idx], result[abs_idx..].replace("aui", "awi"));
    }

    // Transform ie to ye at start
    if result[first_greek_index..].starts_with("ie") {
        result = format!("{}ye{}", &result[..first_greek_index], &result[first_greek_index + 2..]);
    } else if result[first_greek_index..].starts_with("Ie") {
        result = format!("{}Ye{}", &result[..first_greek_index], &result[first_greek_index + 2..]);
    }

    result
}

use pyo3::prelude::*;

#[pyfunction]
#[pyo3(name = "is_hebrew")]
pub fn is_hebrew_py(c: char) -> bool {
    is_hebrew(c)
}

#[pyfunction]
#[pyo3(name = "is_greek")]
pub fn is_greek_py(c: char) -> bool {
    is_greek(c)
}

#[pyfunction]
#[pyo3(signature = (input, capitalise_hebrew=false), name = "transliterate_Hebrew")]
pub fn transliterate_hebrew_py(input: &str, capitalise_hebrew: bool) -> String {
    transliterate_hebrew(input, capitalise_hebrew)
}

#[pyfunction]
#[pyo3(name = "transliterate_Greek")]
pub fn transliterate_greek_py(input: &str) -> String {
    transliterate_greek(input)
}

#[pymodule]
fn bible_transliterations(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(is_hebrew_py, m)?)?;
    m.add_function(wrap_pyfunction!(is_greek_py, m)?)?;
    m.add_function(wrap_pyfunction!(transliterate_hebrew_py, m)?)?;
    m.add_function(wrap_pyfunction!(transliterate_greek_py, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shared_hebrew_regressions() {
        for line in include_str!("../../tests/hebrew_regressions.tsv").lines().skip(1) {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 3, "Invalid regression row: {line}");
            assert_eq!(transliterate_hebrew(fields[0], false), fields[1], "{}", fields[0]);
            assert_eq!(transliterate_hebrew(fields[0], true), fields[2], "{}", fields[0]);
        }
    }

    #[test]
    fn test_qamats_lexical_table() {
        let mut keys = std::collections::HashSet::new();
        for row in HEBREW_QAMATS_QATAN_WORDS {
            assert!(keys.insert(row.source), "Duplicate lexical key: {}", row.source);
            assert_eq!(hebrew_word_key(row.source), row.source);
            let vowel_count = row.source.chars().filter(|&c| c == 'ָ').count();
            assert!(row.qamats.iter().all(|&index| index < vowel_count));
            let marked = mark_hebrew_qamats_qatan(row.source);
            assert!(marked.contains('ׇ'));
            assert_eq!(mark_hebrew_qamats_qatan(&marked), marked);
            assert_eq!(transliterate_hebrew(row.source, false), transliterate_hebrew(&marked, false));
        }
    }

    #[test]
    fn test_some_hebrew_words() {
        assert_eq!(transliterate_hebrew("חַגַּי", true), "Ḩaggay");
        assert_eq!(transliterate_hebrew("דָּרְיָוֶשׁ", true), "Dārəyāvesh");
        assert_eq!(transliterate_hebrew("צִיּוֹן", true), "Tsiyyōn");
    }

    #[test]
    fn test_hebrew_dagesh_after_maqaf() {
        let cases = [
            ("מַה־טּוֹב", "mah-ţōⱱ"),
            ("מַה־סּוֹף", "mah-şōf"),
            ("מַה־בּוֹ", "mah-bō"),
            ("מַה־טּוֹב־סּוֹף־בּוֹ", "mah-ţōⱱ-şōf-bō"),
            ("מַה־טוֹב", "mah-ţōⱱ"),
            ("מַה־טּ", "mah-ţ"),
            ("מַה־ט", "mah-ţ"),
            ("מַה־", "mah-"),
        ];

        for (hebrew, expected) in cases {
            assert_eq!(transliterate_hebrew(hebrew, false), expected, "{hebrew}");
        }
    }

    #[test]
    fn test_micah_6_8_html() {
        // The full verse that triggered a UTF-8 boundary panic in OpenBibleData.
        let hebrew = "הִגִּ֥יד לְ⁠ךָ֛ אָדָ֖ם מַה־טּ֑וֹב וּ⁠מָֽה־יְהוָ֞ה דּוֹרֵ֣שׁ מִמְּ⁠ךָ֗ כִּ֣י אִם־עֲשׂ֤וֹת מִשְׁפָּט֙ וְ⁠אַ֣הֲבַת חֶ֔סֶד וְ⁠הַצְנֵ֥עַ לֶ֖כֶת עִם־אֱלֹהֶֽי⁠ךָ׃פ";
        let expected = "higgīd lə⁠kā ʼādām mah-ţōⱱ ū⁠māh-yəhvāh dōrēsh mimmə⁠kā kī ʼim-ˊₐsōt mishpāţ və⁠ʼahₐⱱat ḩeşed və⁠haʦnēˊa leket ˊim-ʼₑlohey⁠kā.◊";
        assert_eq!(transliterate_hebrew(hebrew, false), expected);

        let html = format!("<span class=\"UHB_trans\">{hebrew}</span>");
        assert_eq!(
            transliterate_hebrew(&html, false),
            format!("<span class=\"UHB_trans\">{expected}</span>"),
        );
    }

    #[test]
    fn test_hebrew_schwas() {
        let cases = vec![
            ("וְ⁠אֶל־מֹשֶׁ֨ה", "vəʼel-mosheh"),
            ("אֶל־יְהוָ֗ה", "ʼel-yəhvāh"),
            ("וְ⁠אַהֲרֹן֙", "vəʼahₐron"),
            ("וְ⁠שִׁבְעִ֖ים", "vəshiⱱˊīm"),
            ("מִ⁠זִּקְנֵ֣י", "mizziqnēy"),
            ("יִשְׂרָאֵ֑ל", "yisrāʼēl"),
            ("וְ⁠הִשְׁתַּחֲוִיתֶ֖ם", "vəhishtaḩₐvītem"),
        ];

        for (heb, expected) in cases {
            let heb = heb.replace('\u{2060}', "");
            let result = transliterate_hebrew(&heb, false);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_title_casing() {
        let cases = vec![
            ("אֲרָם", "ʼₐrām", "ʼArām"),
        ];

        for (heb, expected_false, expected_true) in cases {
            let heb = heb.replace('\u{2060}', "");
            let res_false = transliterate_hebrew(&heb, false);
            let res_true = transliterate_hebrew(&heb, true);
            assert_eq!(res_false, expected_false);
            assert_eq!(res_true, expected_true);
        }
    }

    const GENESIS_1: &str = r#"Chapter 1
1 בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃
2 וְהָאָ֗רֶץ הָיְתָ֥ה תֹ֨הוּ֙ וָבֹ֔הוּ וְחֹ֖שֶׁךְ עַל־פְּנֵ֣י תְה֑וֹם וְר֣וּחַ אֱלֹהִ֔ים מְרַחֶ֖פֶת עַל־פְּנֵ֥י הַמָּֽיִם׃
3 וַיֹּ֥אמֶר אֱלֹהִ֖ים יְהִ֣י א֑וֹר וַֽיְהִי־אֽוֹר׃
4 וַיַּ֧רְא אֱלֹהִ֛ים אֶת־הָא֖וֹר כִּי־ט֑וֹב וַיַּבְדֵּ֣ל אֱלֹהִ֔ים בֵּ֥ין הָא֖וֹר וּבֵ֥ין הַחֹֽשֶׁךְ׃
5 וַיִּקְרָ֨א אֱלֹהִ֤ים ׀ לָאוֹר֙ י֔וֹם וְלַחֹ֖שֶׁךְ קָ֣רָא לָ֑יְלָה וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר י֥וֹם אֶחָֽד׃ פ
6 וַיֹּ֣אמֶר אֱלֹהִ֔ים יְהִ֥י רָקִ֖יעַ בְּת֣וֹךְ הַמָּ֑יִם וִיהִ֣י מַבְדִּ֔יל בֵּ֥ין מַ֖יִם לָמָֽיִם׃
7 וַיַּ֣עַשׂ אֱלֹהִים֮ אֶת־הָרָקִיעַ֒ וַיַּבְדֵּ֗ל בֵּ֤ין הַמַּ֨יִם֙ אֲשֶׁר֙ מִתַּ֣חַת לָרָקִ֔יעַ וּבֵ֣ין הַמַּ֔יִם אֲשֶׁ֖ר מֵעַ֣ל לָרָקִ֑יעַ וַֽיְהִי־כֵֽן׃
8 וַיִּקְרָ֧א אֱלֹהִ֛ים לָֽרָקִ֖יעַ שָׁמָ֑יִם וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר י֥וֹם שֵׁנִֽי׃ פ
9 וַיֹּ֣אמֶר אֱלֹהִ֗ים יִקָּו֨וּ הַמַּ֜יִם מִתַּ֤חַת הַשָּׁמַ֨יִם֙ אֶל־מָק֣וֹם אֶחָ֔ד וְתֵרָאֶ֖ה הַיַּבָּשָׁ֑ה וַֽיְהִי־כֵֽן׃
10 וַיִּקְרָ֨א אֱלֹהִ֤ים ׀ לַיַּבָּשָׁה֙ אֶ֔רֶץ וּלְמִקְוֵ֥ה הַמַּ֖יִם קָרָ֣א יַמִּ֑ים וַיַּ֥רְא אֱלֹהִ֖ים כִּי־טֽוֹב׃
11 וַיֹּ֣אמֶר אֱלֹהִ֗ים תַּֽדְשֵׁ֤א הָאָ֨רֶץ֙ דֶּ֔שֶׁא עֵ֚שֶׂב מַזְרִ֣יעַ זֶ֔רַע עֵ֣ץ פְּרִ֞י עֹ֤שֶׂה פְּרִי֙ לְמִינ֔וֹ אֲשֶׁ֥ר זַרְעוֹ־ב֖וֹ עַל־הָאָ֑רֶץ וַֽיְהִי־כֵֽן׃
12 וַתּוֹצֵ֨א הָאָ֜רֶץ דֶּ֠שֶׁא עֵ֣שֶׂב מַזְרִ֤יעַ זֶ֨רַע֙ לְמִינֵ֔הוּ וְעֵ֧ץ עֹֽשֶׂה־פְּרִ֛י   אֲשֶׁ֥ר זַרְעוֹ־ב֖וֹ לְמִינֵ֑הוּ וַיַּ֥רְא אֱלֹהִ֖ים כִּי־טֽוֹב׃
13 וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר י֥וֹם שְׁלִישִֽׁי׃ פ
14 וַיֹּ֣אמֶר אֱלֹהִ֗ים יְהִ֤י מְאֹרֹת֙ בִּרְקִ֣יעַ הַשָּׁמַ֔יִם לְהַבְדִּ֕יל בֵּ֥ין הַיּ֖וֹם וּבֵ֣ין הַלָּ֑יְלָה וְהָי֤וּ לְאֹתֹת֙ וּלְמ֣וֹעֲדִ֔ים וּלְיָמִ֖ים וְשָׁנִֽים׃
15 וְהָי֤וּ לִמְאוֹרֹת֙ בִּרְקִ֣יעַ הַשָּׁמַ֔יִם לְהָאִ֖יר עַל־הָאָ֑רֶץ וַֽיְהִי־כֵֽן׃
16 וַיַּ֣עַשׂ אֱלֹהִ֔ים אֶת־שְׁנֵ֥י הַמְּאֹרֹ֖ת הַגְּדֹלִ֑ים אֶת־הַמָּא֤וֹר הַגָּדֹל֙ לְמֶמְשֶׁ֣לֶת הַיּ֔וֹם וְאֶת־הַמָּא֤וֹר הַקָּטֹן֙ לְמֶמְשֶׁ֣לֶת הַלַּ֔יְלָה וְאֵ֖ת הַכּוֹכָבִֽים׃
17 וַיִּתֵּ֥ן אֹתָ֛ם אֱלֹהִ֖ים בִּרְקִ֣יעַ הַשָּׁמָ֑יִם לְהָאִ֖יר עַל־הָאָֽרֶץ׃
18 וְלִמְשֹׁל֙ בַּיּ֣וֹם וּבַלַּ֔יְלָה וּֽלֲהַבְדִּ֔יל בֵּ֥ין הָא֖וֹר וּבֵ֣ין הַחֹ֑שֶׁךְ וַיַּ֥רְא אֱלֹהִ֖ים כִּי־טֽוֹב׃
19 וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר י֥וֹם רְבִיעִֽי׃ פ
20 וַיֹּ֣אמֶר אֱלֹהִ֔ים יִשְׁרְצ֣וּ הַמַּ֔יִם שֶׁ֖רֶץ נֶ֣פֶשׁ חַיָּ֑ה וְעוֹף֙ יְעוֹפֵ֣ף עַל־הָאָ֔רֶץ עַל־פְּנֵ֖י רְקִ֥יעַ הַשָּׁמָֽיִם׃
21 וַיִּבְרָ֣א אֱלֹהִ֔ים אֶת־הַתַּנִּינִ֖ם הַגְּדֹלִ֑ים וְאֵ֣ת כָּל־נֶ֣פֶשׁ הַֽחַיָּ֣ה ׀ הָֽרֹמֶ֡שֶׂת אֲשֶׁר֩ שָׁרְצ֨וּ הַמַּ֜יִם לְמִֽינֵהֶ֗ם וְאֵ֨ת כָּל־ע֤וֹף כָּנָף֙ לְמִינֵ֔הוּ וַיַּ֥רְא אֱלֹהִ֖ים כִּי־טֽוֹב׃
22 וַיְבָ֧רֶךְ אֹתָ֛ם אֱלֹהִ֖ים לֵאמֹ֑ר פְּר֣וּ וּרְב֗וּ וּמִלְא֤וּ אֶת־הַמַּ֨יִם֙ בַּיַּמִּ֔ים וְהָע֖וֹף יִ֥רֶב בָּאָֽרֶץ׃
23 וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר י֥וֹם חֲמִישִֽׁי׃ פ
24 וַיֹּ֣אמֶר אֱלֹהִ֗ים תּוֹצֵ֨א הָאָ֜רֶץ נֶ֤פֶשׁ חַיָּה֙ לְמִינָ֔הּ בְּהֵמָ֥ה וָרֶ֛מֶשׂ וְחַֽיְתוֹ־אֶ֖רֶץ לְמִינָ֑הּ וַֽיְהִי־כֵֽן׃
25 וַיַּ֣עַשׂ אֱלֹהִים֩ אֶת־חַיַּ֨ת הָאָ֜רֶץ לְמִינָ֗הּ וְאֶת־הַבְּהֵמָה֙ לְמִינָ֔הּ וְאֵ֛ת כָּל־רֶ֥מֶשׂ הָֽאֲדָמָ֖ה לְמִינֵ֑הוּ וַיַּ֥רְא אֱלֹהִ֖ים כִּי־טֽוֹב׃
26 וַיֹּ֣אמֶר אֱלֹהִ֔ים נַֽעֲשֶׂ֥ה אָדָ֛ם בְּצַלְמֵ֖נוּ כִּדְמוּתֵ֑נוּ וְיִרְדּוּ֩ בִדְגַ֨ת הַיָּ֜ם וּבְע֣וֹף הַשָּׁמַ֗יִם וּבַבְּהֵמָה֙ וּבְכָל־הָאָ֔רֶץ וּבְכָל־הָרֶ֖מֶשׂ הָֽרֹמֵ֥שׂ עַל־הָאָֽרֶץ׃
27 וַיִּבְרָ֨א אֱלֹהִ֤ים ׀ אֶת־הָֽאָדָם֙ בְּצַלְמ֔וֹ בְּצֶ֥לֶם אֱלֹהִ֖ים בָּרָ֣א אֹת֑וֹ זָכָ֥ר וּנְקֵבָ֖ה בָּרָ֥א אֹתָֽם׃
28 וַיְבָ֣רֶךְ אֹתָם֮ אֱלֹהִים֒ וַיֹּ֨אמֶר לָהֶ֜ם אֱלֹהִ֗ים פְּר֥וּ וּרְב֛וּ וּמִלְא֥וּ אֶת־הָאָ֖רֶץ וְכִבְשֻׁ֑הָ וּרְד֞וּ בִּדְגַ֤ת הַיָּם֙ וּבְע֣וֹף הַשָּׁמַ֔יִם וּבְכָל־חַיָּ֖ה הָֽרֹמֶ֥שֶׂת עַל־הָאָֽרֶץ׃
29 וַיֹּ֣אמֶר אֱלֹהִ֗ים הִנֵּה֩ נָתַ֨תִּי לָכֶ֜ם אֶת־כָּל־עֵ֣שֶׂב ׀ זֹרֵ֣עַ זֶ֗רַע אֲשֶׁר֙ עַל־פְּנֵ֣י כָל־הָאָ֔רֶץ וְאֶת־כָּל־הָעֵ֛ץ אֲשֶׁר־בּ֥וֹ פְרִי־עֵ֖ץ זֹרֵ֣עַ זָ֑רַע לָכֶ֥ם יִֽהְיֶ֖ה לְאָכְלָֽה׃
30 וּֽלְכָל־חַיַּ֣ת הָ֠אָרֶץ וּלְכָל־ע֨וֹף הַשָּׁמַ֜יִם וּלְכֹ֣ל ׀ רוֹמֵ֣שׂ עַל־הָאָ֗רֶץ אֲשֶׁר־בּוֹ֙ נֶ֣פֶשׁ חַיָּ֔ה אֶת־כָּל־יֶ֥רֶק עֵ֖שֶׂב לְאָכְלָ֑ה וַֽיְהִי־כֵֽן׃
31 וַיַּ֤רְא אֱלֹהִים֙ אֶת־כָּל־אֲשֶׁ֣ר עָשָׂ֔ה וְהִנֵּה־ט֖וֹב מְאֹ֑ד וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר י֥וֹם הַשִּׁשִּֽׁי׃ פ
2:4 אֵ֣לֶּה תוֹלְד֧וֹת הַשָּׁמַ֛יִם וְהָאָ֖רֶץ בְּהִבָּֽרְאָ֑ם בְּי֗וֹם עֲשׂ֛וֹת יְהוָ֥ה אֱלֹהִ֖ים אֶ֥רֶץ וְשָׁמָֽיִם׃
6:8 וְנֹ֕חַ מָ֥צָא חֵ֖ן בְּעֵינֵ֥י יְהוָֽה׃פ
"#;

    const EXPECTED_GEN_1_RESULT_WORDS: &[&str] = &[
        "Chapter", "1",
        "1", "bərēʼshīt", "bārāʼ", "ʼₑlohīm", "ʼēt", "hashshāmayim", "vəʼēt", "hāʼāreʦ.",
        "2", "vəhāʼāreʦ", "hāyətāh", "tohū", "vāⱱohū", "vəḩoshek", "ˊal-pənēy", "təhōm", "vərūaḩ", "ʼₑlohīm", "məraḩefet", "ˊal-pənēy", "hammāyim.",
        "3", "vayyoʼmer", "ʼₑlohīm", "yəhī", "ʼōr", "vayhī-ʼōr.",
        "4", "vayyarʼ", "ʼₑlohīm", "ʼet-hāʼōr", "kī-ţōⱱ", "vayyaⱱdēl", "ʼₑlohīm", "bēyn", "hāʼōr", "ūⱱēyn", "haḩoshek.",
        "5", "vayyiqrāʼ", "ʼₑlohīm", "lāʼōr", "yōm", "vəlaḩoshek", "qārāʼ", "lāyəlāh", "vayhī-ˊereⱱ", "vayhī-ⱱoqer", "yōm", "ʼeḩād.", "f",

        "6", "vayyoʼmer", "ʼₑlohīm", "yəhī", "rāqīˊa", "bətōk", "hammāyim", "vīhī", "maⱱdīl", "bēyn", "mayim", "lāmāyim.",
        "7", "vayyaˊas", "ʼₑlohīm", "ʼet-hārāqīˊa", "vayyaⱱdēl", "bēyn", "hammayim", "ʼₐsher", "mittaḩat", "lārāqīˊa", "ūⱱēyn", "hammayim", "ʼₐsher", "mēˊal", "lārāqīˊa", "vayhī-kēn.",
        "8", "vayyiqrāʼ", "ʼₑlohīm", "lārāqīˊa", "shāmāyim", "vayhī-ˊereⱱ", "vayhī-ⱱoqer", "yōm", "shēnī.", "f",

        "9", "vayyoʼmer", "ʼₑlohīm", "yiqqāvū", "hammayim", "mittaḩat", "hashshāmayim", "ʼel-māqōm", "ʼeḩād", "vətērāʼeh", "hayyabāshāh", "vayhī-kēn.",
        "10", "vayyiqrāʼ", "ʼₑlohīm", "layyabāshāh", "ʼereʦ", "ūləmiqvēh", "hammayim", "qārāʼ", "yammīm", "vayyarʼ", "ʼₑlohīm", "kī-ţōⱱ.",
        "11", "vayyoʼmer", "ʼₑlohīm", "tadshēʼ", "hāʼāreʦ", "desheʼ", "ˊēseⱱ", "mazrīˊa", "zeraˊ", "ˊēʦ", "pərī", "ˊoseh", "pərī", "ləmīnō", "ʼₐsher", "zarˊō-ⱱō", "ˊal-hāʼāreʦ", "vayhī-kēn.",
        "12", "vattōʦēʼ", "hāʼāreʦ", "desheʼ", "ˊēseⱱ", "mazrīˊa", "zeraˊ", "ləmīnēhū", "vəˊēʦ", "ˊoseh-pərī", "", "ʼₐsher", "zarˊō-ⱱō", "ləmīnēhū", "vayyarʼ", "ʼₑlohīm", "kī-ţōⱱ.",
        "13", "vayhī-ˊereⱱ", "vayhī-ⱱoqer", "yōm", "shəlīshī.", "f",

        "14", "vayyoʼmer", "ʼₑlohīm", "yəhī", "məʼorot", "birqīˊa", "hashshāmayim", "ləhaⱱdīl", "bēyn", "hayyōm", "ūⱱēyn", "hallāyəlāh", "vəhāyū", "ləʼotot", "ūləmōˊₐdīm", "ūləyāmīm", "vəshānīm.",
        "15", "vəhāyū", "limʼōrot", "birqīˊa", "hashshāmayim", "ləhāʼīr", "ˊal-hāʼāreʦ", "vayhī-kēn.",
        "16", "vayyaˊas", "ʼₑlohīm", "ʼet-shənēy", "hamməʼorot", "haggədolīm", "ʼet-hammāʼōr", "haggādol", "ləmemshelet", "hayyōm",
                "vəʼet-hammāʼōr", "haqqāţon", "ləmemshelet", "hallaylāh", "vəʼēt", "hakkōkāⱱīm.",
        "17", "vayyittēn", "ʼotām", "ʼₑlohīm", "birqīˊa", "hashshāmāyim", "ləhāʼīr", "ˊal-hāʼāreʦ.",
        "18", "vəlimshol", "bayyōm", "ūⱱallaylāh", "ūlₐhaⱱdīl", "bēyn", "hāʼōr", "ūⱱēyn", "haḩoshek", "vayyarʼ", "ʼₑlohīm", "kī-ţōⱱ.",
        "19", "vayhī-ˊereⱱ", "vayhī-ⱱoqer", "yōm", "rəⱱīˊī.", "f",

        "20", "vayyoʼmer", "ʼₑlohīm", "yishrəʦū", "hammayim", "shereʦ", "nefesh", "ḩayyāh", "vəˊōf", "yəˊōfēf", "ˊal-hāʼāreʦ", "ˊal-pənēy", "rəqīˊa", "hashshāmāyim.",
        "21", "vayyiⱱrāʼ", "ʼₑlohīm", "ʼet-hattannīnim", "haggədolīm",
                "vəʼēt", "kol-nefesh", "haḩayyāh", "hāromeset", "ʼₐsher", "shārəʦū", "hammayim", "ləmīnēhem", "vəʼēt", "kol-ˊōf", "kānāf", "ləmīnēhū", "vayyarʼ", "ʼₑlohīm", "kī-ţōⱱ.",
        "22", "vayⱱārek", "ʼotām", "ʼₑlohīm", "lēʼmor", "pərū", "ūrəⱱū", "ūmilʼū", "ʼet-hammayim", "bayyammīm", "vəhāˊōf", "yireⱱ", "bāʼāreʦ.",
        "23", "vayhī-ˊereⱱ", "vayhī-ⱱoqer", "yōm", "ḩₐmīshī.", "f",

        "24", "vayyoʼmer", "ʼₑlohīm", "tōʦēʼ", "hāʼāreʦ", "nefesh", "ḩayyāh", "ləmīnāh", "bəhēmāh", "vāremes", "vəḩaytō-ʼereʦ", "ləmīnāh", "vayhī-kēn.",
        "25", "vayyaˊas", "ʼₑlohīm", "ʼet-ḩayyat", "hāʼāreʦ", "ləmīnāh", "vəʼet-habhēmāh", "ləmīnāh", "vəʼēt", "kol-remes", "hāʼₐdāmāh", "ləmīnēhū", "vayyarʼ", "ʼₑlohīm", "kī-ţōⱱ.",
        "26", "vayyoʼmer", "ʼₑlohīm", "naˊₐseh", "ʼādām", "bəʦalmēnū", "kidmūtēnū", "vəyirdū", "ⱱidgat", "hayyām", "ūⱱəˊōf", "hashshāmayim", "ūⱱabhēmāh", "ūⱱəkāl-hāʼāreʦ", "ūⱱəkāl-hāremes", "hāromēs", "ˊal-hāʼāreʦ.",
        "27", "vayyiⱱrāʼ", "ʼₑlohīm", "ʼet-hāʼādām", "bəʦalmō", "bəʦelem", "ʼₑlohīm", "bārāʼ", "ʼotō", "zākār", "ūnəqēⱱāh", "bārāʼ", "ʼotām.",
        "28", "vayⱱārek", "ʼotām", "ʼₑlohīm", "vayyoʼmer", "lāhem", "ʼₑlohīm", "pərū", "ūrəⱱū", "ūmilʼū", "ʼet-hāʼāreʦ",
                "vəkiⱱshuhā", "ūrədū", "bidgat", "hayyām", "ūⱱəˊōf", "hashshāmayim", "ūⱱəkāl-ḩayyāh", "hāromeset", "ˊal-hāʼāreʦ.",
        "29", "vayyoʼmer", "ʼₑlohīm", "hinnēh", "nātattī", "lākem", "ʼet-kol-ˊēseⱱ", "zorēˊa", "zeraˊ", "ʼₐsher", "ˊal-pənēy", "kāl-hāʼāreʦ",
                "vəʼet-kol-hāˊēʦ", "ʼₐsher-bō", "fərī-ˊēʦ", "zorēˊa", "zāraˊ", "lākem", "yihyeh", "ləʼākəlāh.",
        "30", "ūləkāl-ḩayyat", "hāʼāreʦ", "ūləkāl-ˊōf", "hashshāmayim", "ūləkol", "rōmēs", "ˊal-hāʼāreʦ", "ʼₐsher-bō", "nefesh", "ḩayyāh", "ʼet-kol-yereq", "ˊēseⱱ", "ləʼākəlāh", "vayhī-kēn.",
        "31", "vayyarʼ", "ʼₑlohīm", "ʼet-kol-ʼₐsher", "ˊāsāh", "vəhinnēh-ţōⱱ", "məʼod", "vayhī-ˊereⱱ", "vayhī-ⱱoqer", "yōm", "hashshishshī.", "f",
        "2:4", "ʼēlleh", "tōlədōt", "hashshāmayim", "vəhāʼāreʦ", "bəhibārəʼām", "bəyōm", "ˊₐsōt", "yəhvāh", "ʼₑlohīm", "ʼereʦ", "vəshāmāyim.",
        "6:8", "vənoaḩ", "māʦāʼ", "ḩēn", "bəˊēynēy", "yəhvāh.◊"
        ];

    #[test]
    fn test_full_genesis_1() {
        let result = transliterate_hebrew(GENESIS_1, false);
        let result_words: Vec<String> = result.trim_end().replace('\n', " ").replace("  ", " ").split(' ').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
        
        let expected: Vec<String> = EXPECTED_GEN_1_RESULT_WORDS.iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();

        for (n, (res, exp)) in result_words.iter().zip(expected.iter()).enumerate() {
            assert_eq!(res, exp, "Word {} differs: {:?} vs {:?}", n + 1, res, exp);
        }
        assert_eq!(result_words.len(), expected.len());
    }

    const MATTHEW_1: &str = r#"\v 1 ¶Βίβλος γενέσεως Ἰησοῦ Χριστοῦ, υἱοῦ Δαυὶδ, υἱοῦ Ἀβραάμ:
\v 2 ¶Ἀβραὰμ ἐγέννησεν τὸν Ἰσαάκ, Ἰσαὰκ δὲ ἐγέννησεν τὸν Ἰακώβ, Ἰακὼβ δὲ ἐγέννησεν τὸν Ἰούδαν καὶ τοὺς ἀδελφοὺς αὐτοῦ,
\v 3 Ἰούδας δὲ ἐγέννησεν τὸν Φαρὲς καὶ τὸν Ζάρα ἐκ τῆς Θαμάρ, Φαρὲς δὲ ἐγέννησεν τὸν Ἑσρώμ, Ἑσρὼμ δὲ ἐγέννησεν τὸν Ἀράμ,
\v 4 Ἀρὰμ δὲ ἐγέννησεν τὸν Ἀμιναδάβ, Ἀμιναδὰβ δὲ ἐγέννησεν τὸν Ναασσών, Ναασσὼν δὲ ἐγέννησεν τὸν Σαλμών,
\v 5 Σαλμὼν δὲ ἐγέννησεν τὸν Βόες ἐκ τῆς Ῥαχάβ, Βόες δὲ ἐγέννησεν τὸν Ἰωβὴδ ἐκ τῆς Ῥούθ, Ἰωβὴδ δὲ ἐγέννησεν τὸν Ἰεσσαί,
\v 6 Ἰεσσαὶ δὲ ἐγέννησεν τὸν Δαυὶδ τὸν βασιλέα. ¶Δαυὶδ δὲ ἐγέννησεν τὸν Σολομῶνα ἐκ τῆς τοῦ Οὐρίου,
\v 7 Σολομὼν δὲ ἐγέννησεν τὸν Ῥοβοάμ, Ῥοβοὰμ δὲ ἐγέννησεν τὸν Ἀβιά, Ἀβιὰ δὲ ἐγέννησεν τὸν Ἀσάφ,
\v 8 Ἀσὰφ δὲ ἐγέννησεν τὸν Ἰωσαφάτ, Ἰωσαφὰτ δὲ ἐγέννησεν τὸν Ἰωράμ, Ἰωρὰμ δὲ ἐγέννησεν τὸν Ὀζίαν,
\v 9 Ὀζίας δὲ ἐγέννησεν τὸν Ἰωαθάμ, Ἰωαθὰμ δὲ ἐγέννησεν τὸν Ἀχάζ, Ἀχὰζ δὲ ἐγέννησεν τὸν Ἑζεκίαν,
\v 10 Ἑζεκίας δὲ ἐγέννησεν τὸν Μανασσῆ, Μανασσῆ δὲ ἐγέννησεν τὸν Ἀμώς, Ἀμὼς δὲ ἐγέννησεν τὸν Ἰωσίαν,
\v 11 Ἰωσίας δὲ ἐγέννησεν τὸν Ἰεχονίαν καὶ τοὺς ἀδελφοὺς αὐτοῦ ἐπὶ τῆς μετοικεσίας Βαβυλῶνος.
\v 12 ¶Μετὰ δὲ τὴν μετοικεσίαν Βαβυλῶνος, Ἰεχονίας ἐγέννησεν τὸν Σαλαθιήλ, Σαλαθιὴλ δὲ ἐγέννησεν τὸν Ζοροβαβέλ,
\v 13 Ζοροβαβὲλ δὲ ἐγέννησεν τὸν Ἀβιούδ, Ἀβιοὺδ δὲ ἐγέννησεν τὸν Ἐλιακείμ, Ἐλιακεὶμ δὲ ἐγέννησεν τὸν Ἀζώρ,
\v 14 Ἀζὼρ δὲ ἐγέννησεν τὸν Σαδώκ, Σαδὼκ δὲ ἐγέννησεν τὸν Ἀχείμ, Ἀχεὶμ δὲ ἐγέννησεν τὸν Ἐλιούδ,
\v 15 Ἐλιοὺδ δὲ ἐγέννησεν τὸν Ἐλεάζαρ, Ἐλεάζαρ δὲ ἐγέννησεν τὸν Ματθάν, Ματθὰν δὲ ἐγέννησεν τὸν Ἰακώβ,
\v 16 Ἰακὼβ δὲ ἐγέννησεν τὸν Ἰωσὴφ τὸν ἄνδρα Μαρίας, ἐξ ἧς ἐγεννήθη Ἰησοῦς, ὁ λεγόμενος Χριστός.
\v 17 ¶Πᾶσαι οὖν αἱ γενεαὶ ἀπὸ Ἀβραὰμ ἕως Δαυὶδ γενεαὶ δεκατέσσαρες, καὶ ἀπὸ Δαυὶδ ἕως τῆς μετοικεσίας Βαβυλῶνος γενεαὶ δεκατέσσαρες, καὶ ἀπὸ τῆς μετοικεσίας Βαβυλῶνος ἕως τοῦ Χριστοῦ γενεαὶ δεκατέσσαρες.
\v 18 ¶Τοῦ δὲ Ἰησοῦ Χριστοῦ ἡ γένεσις οὕτως ἦν: μνηστευθείσης τῆς μητρὸς αὐτοῦ Μαρίας τῷ Ἰωσήφ, πρὶν ἢ συνελθεῖν αὐτοὺς, εὑρέθη ἐν γαστρὶ ἔχουσα ἐκ Πνεύματος Ἁγίου.
\v 19 Ἰωσὴφ δὲ ὁ ἀνὴρ αὐτῆς, δίκαιος ὢν καὶ μὴ θέλων αὐτὴν δειγματίσαι, ἐβουλήθη λάθρᾳ ἀπολῦσαι αὐτήν.
\v 20 Ταῦτα δὲ αὐτοῦ ἐνθυμηθέντος, ἰδοὺ, ἄγγελος Κυρίου κατʼ ὄναρ ἐφάνη αὐτῷ λέγων, “Ἰωσὴφ, υἱὸς Δαυίδ, μὴ φοβηθῇς παραλαβεῖν Μαριὰμ τὴν γυναῖκά σου, τὸ γὰρ ἐν αὐτῇ γεννηθὲν ἐκ Πνεύματός ἐστιν Ἁγίου.
\v 21 Τέξεται δὲ υἱὸν, καὶ καλέσεις τὸ ὄνομα αὐτοῦ Ἰησοῦν, αὐτὸς γὰρ σώσει τὸν λαὸν αὐτοῦ ἀπὸ τῶν ἁμαρτιῶν αὐτῶν.”
\v 22 Τοῦτο δὲ ὅλον γέγονεν, ἵνα πληρωθῇ τὸ ῥηθὲν ὑπὸ Κυρίου διὰ τοῦ προφήτου λέγοντος,
\v 23 “Ἰδοὺ, ἡ παρθένος ἐν γαστρὶ ἕξει καὶ τέξεται υἱόν, καὶ καλέσουσιν τὸ ὄνομα αὐτοῦ Ἐμμανουήλ”, ὅ ἐστιν μεθερμηνευόμενον, “Μεθʼ ἡμῶν ὁ Θεός”.
\v 24 Ἐγερθεὶς δὲ ὁ Ἰωσὴφ ἀπὸ τοῦ ὕπνου, ἐποίησεν ὡς προσέταξεν αὐτῷ ὁ ἄγγελος Κυρίου, καὶ παρέλαβεν τὴν γυναῖκα αὐτοῦ,
\v 25 καὶ οὐκ ἐγίνωσκεν αὐτὴν ἕως οὗ ἔτεκεν υἱόν· καὶ ἐκάλεσεν τὸ ὄνομα αὐτοῦ, Ἰησοῦν.
"#;

    const EXPECTED_MATTHEW_1_RESULT_WORDS: &[&str] = &[
        "\\v", "1", "¶Biblos", "geneseōs", "Yaʸsou", "Ⱪristou,", "huiou", "Dawid,", "huiou", "Abraʼam:",
        "\\v", "2", "¶Abraʼam", "egennaʸsen", "ton", "Isaʼak,", "Isaʼak", "de", "egennaʸsen", "ton", "Yakōb,", "Yakōb", "de", "egennaʸsen", "ton", "Youdan", "kai", "tous", "adelfous", "autou,",
        "\\v", "3", "Youdas", "de", "egennaʸsen", "ton", "Fares", "kai", "ton", "Zara", "ek", "taʸs", "Thamar,", "Fares", "de", "egennaʸsen", "ton", "Hesrōm,", "Hesrōm", "de", "egennaʸsen", "ton", "Aram,",
        "\\v", "4", "Aram", "de", "egennaʸsen", "ton", "Aminadab,", "Aminadab", "de", "egennaʸsen", "ton", "Naʼassōn,", "Naʼassōn", "de", "egennaʸsen", "ton", "Salmōn,",
        "\\v", "5", "Salmōn", "de", "egennaʸsen", "ton", "Boes", "ek", "taʸs", "Ɽaⱪab,", "Boes", "de", "egennaʸsen", "ton", "Yōbaʸd", "ek", "taʸs", "Ɽouth,", "Yōbaʸd", "de", "egennaʸsen", "ton", "Iessai,",
        "\\v", "6", "Iessai", "de", "egennaʸsen", "ton", "Dawid", "ton", "basilea.", "¶Dawid", "de", "egennaʸsen", "ton", "Solomōna", "ek", "taʸs", "tou", "Ouriou,",
        "\\v", "7", "Solomōn", "de", "egennaʸsen", "ton", "Ɽoboam,", "Ɽoboam", "de", "egennaʸsen", "ton", "Abia,", "Abia", "de", "egennaʸsen", "ton", "Asaf,",
        "\\v", "8", "Asaf", "de", "egennaʸsen", "ton", "Yōsafat,", "Yōsafat", "de", "egennaʸsen", "ton", "Yōram,", "Yōram", "de", "egennaʸsen", "ton", "Ozian,",
        "\\v", "9", "Ozias", "de", "egennaʸsen", "ton", "Yōatham,", "Yōatham", "de", "egennaʸsen", "ton", "Aⱪaz,", "Aⱪaz", "de", "egennaʸsen", "ton", "Hezekian,",
        "\\v", "10", "Hezekias", "de", "egennaʸsen", "ton", "Manassaʸ,", "Manassaʸ", "de", "egennaʸsen", "ton", "Amōs,", "Amōs", "de", "egennaʸsen", "ton", "Yōsian,",
        "\\v", "11", "Yōsias", "de", "egennaʸsen", "ton", "Ieⱪonian", "kai", "tous", "adelfous", "autou", "epi", "taʸs", "metoikesias", "Babulōnos.",
        "\\v", "12", "¶Meta", "de", "taʸn", "metoikesian", "Babulōnos,", "Ieⱪonias", "egennaʸsen", "ton", "Salathiaʸl,", "Salathiaʸl", "de", "egennaʸsen", "ton", "Zorobabel,",
        "\\v", "13", "Zorobabel", "de", "egennaʸsen", "ton", "Abioud,", "Abioud", "de", "egennaʸsen", "ton", "Eliakeim,", "Eliakeim", "de", "egennaʸsen", "ton", "Azōr,",
        "\\v", "14", "Azōr", "de", "egennaʸsen", "ton", "Sadōk,", "Sadōk", "de", "egennaʸsen", "ton", "Aⱪeim,", "Aⱪeim", "de", "egennaʸsen", "ton", "Elioud,",
        "\\v", "15", "Elioud", "de", "egennaʸsen", "ton", "Eleazar,", "Eleazar", "de", "egennaʸsen", "ton", "Matthan,", "Matthan", "de", "egennaʸsen", "ton", "Yakōb,",
        "\\v", "16", "Yakōb", "de", "egennaʸsen", "ton", "Yōsaʸf", "ton", "andra", "Marias,", "ex", "haʸs", "egennaʸthaʸ", "Yaʸsous,", "ho", "legomenos", "Ⱪristos.",
        "\\v", "17", "¶Pasai", "oun", "hai", "geneai", "apo", "Abraʼam", "heōs", "Dawid", "geneai", "dekatessares,", "kai", "apo", "Dawid", "heōs", "taʸs", "metoikesias", "Babulōnos", "geneai", "dekatessares,", "kai", "apo", "taʸs", "metoikesias", "Babulōnos", "heōs", "tou", "Ⱪristou", "geneai", "dekatessares.",
        "\\v", "18", "¶Tou", "de", "Yaʸsou", "Ⱪristou", "haʸ", "genesis", "houtōs", "aʸn:", "mnaʸsteutheisaʸs", "taʸs", "maʸtros", "autou", "Marias", "tōᵢ", "Yōsaʸf,", "prin", "aʸ", "sunelthein", "autous,", "heurethaʸ", "en", "gastri", "eⱪousa", "ek", "Pneumatos", "Hagiou.",
        "\\v", "19", "Yōsaʸf", "de", "ho", "anaʸr", "autaʸs,", "dikaios", "ōn", "kai", "maʸ", "thelōn", "autaʸn", "deigmatisai,", "eboulaʸthaʸ", "lathraᵢ", "apolusai", "autaʸn.",
        "\\v", "20", "Tauta", "de", "autou", "enthumaʸthentos,", "idou,", "angelos", "Kuriou", "katʼ", "onar", "efanaʸ", "autōᵢ", "legōn,", "“Yōsaʸf,", "huios", "Dawid,", "maʸ", "fobaʸthaʸᵢs", "paralabein", "Mariam", "taʸn", "gunaika", "sou,", "to", "gar", "en", "autaʸᵢ", "gennaʸthen", "ek", "Pneumatos", "estin", "Hagiou.",
        "\\v", "21", "Texetai", "de", "huion,", "kai", "kaleseis", "to", "onoma", "autou", "Yaʸsoun,", "autos", "gar", "sōsei", "ton", "laon", "autou", "apo", "tōn", "hamartiōn", "autōn.”",
        "\\v", "22", "Touto", "de", "holon", "gegonen,", "hina", "plaʸrōthaʸᵢ", "to", "ɽaʸthen", "hupo", "Kuriou", "dia", "tou", "profaʸtou", "legontos,",
        "\\v", "23", "“Idou,", "haʸ", "parthenos", "en", "gastri", "hexei", "kai", "texetai", "huion,", "kai", "kalesousin", "to", "onoma", "autou", "Emmanouaʸl”,", "ho", "estin", "methermaʸneuomenon,", "“Methʼ", "haʸmōn", "ho", "Theos”.",
        "\\v", "24", "Egertheis", "de", "ho", "Yōsaʸf", "apo", "tou", "hupnou,", "epoiaʸsen", "hōs", "prosetaxen", "autōᵢ", "ho", "angelos", "Kuriou,", "kai", "parelaben", "taʸn", "gunaika", "autou,",
        "\\v", "25", "kai", "ouk", "eginōsken", "autaʸn", "heōs", "hou", "eteken", "huion;", "kai", "ekalesen", "to", "onoma", "autou,", "Yaʸsoun."
    ];

    #[test]
    fn test_full_matthew_1() {
        let result = transliterate_greek(MATTHEW_1);
        let result_words: Vec<String> = result.trim_end().replace('\n', " ").replace("  ", " ").split(' ').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
        
        let expected: Vec<String> = EXPECTED_MATTHEW_1_RESULT_WORDS.iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();

        for (n, (res, exp)) in result_words.iter().zip(expected.iter()).enumerate() {
            assert_eq!(res, exp, "Word {} differs: {:?} vs {:?}", n + 1, res, exp);
        }
        assert_eq!(result_words.len(), expected.len());
    }
}
