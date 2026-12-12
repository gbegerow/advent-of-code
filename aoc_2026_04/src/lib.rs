// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2026/day/04
    Solution idea:
    nfa / dfa generieren
    branch on `?`
    you never need any color in the word that is not in the pattern
    scan fixed strings without `?` for prefixes, test if prefix in repeat match pattern

    now what? Try to build it intelligently?
    b:  o??v???y  o = 0, v = 3, y = 7; Alphabet = [ovy]
    p:  ovyvo     o = 0, 4 v = 1, 3 y = 2 => i % 5

    b:  ??bg?v?? b = 2, g = 3, v = 5; Alphabet = [bgv]
    p:  bvbg     b = 0,2 v= 1, g = 3 => i % 4
    every letter from barcode must be at position
    i % p.len
    can we find the len from multiple occurences of the letter?
    No, letters might occur multiple times in both b and p
    len may vary between #Alpha and #barcode,
    there might be no other pattern than the barcoed itself


    no time today
*/

use foldhash::HashSet;
use std::error::Error;

fn match_pattern(pattern: &str, barcode: &str) -> bool {
    barcode
        .chars()
        .zip(pattern.chars().cycle())
        // .inspect(|(c, p)| println!("p: '{p}' c: '{c}'"))
        .all(|(c, p)| c == '?' || c == p)
}

fn calc(barcode: &str) -> usize {
    // keep the original order,
    // maybe we need all indices of a letter? Either all or none. all
    let alphabet = barcode
        .chars()
        .enumerate()
        .filter(|(_, c)| *c != '?')
        // char is key, (one) index is value
        .map(|(_i, c)| c)
        .collect::<HashSet<_>>();
    println!("{barcode} -> {alphabet:?}");
    // No or only one letter => 1
    if alphabet.len() <= 1 {
        return 1;
    }
    let letters = alphabet.iter().copied().collect::<Vec<_>>();
    let base = letters.len();
    let mut pattern = String::with_capacity(alphabet.len() * 3);

    // Just go with all permutation of alphabet.
    // We cannot reject on position
    // we can validate, every letter from alphabet is at least once in pattern at a position index % len
    // but it might be simpler and faster to just check for match. Or not for part 2
    for pattern_len in alphabet.len()..barcode.len() + 1 {
        let total_variations = base.pow(pattern_len as u32);

        // we need all(?) variations of alphabet with pattern_len length
        for mut i in 0..total_variations {
            // convert number at base to pattern
            pattern.clear();
            for _index in 0..pattern_len {
                let letter_idx = i % base;
                pattern.push(letters[letter_idx]);
                i /= base;
            }

            if match_pattern(&pattern, barcode) {
                return pattern_len;
            }
        }
    }

    unreachable!("No pattern found for {barcode}!");
}

#[tracing::instrument]
pub fn aoc_2026_04_a(input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    let cost = input.trim().lines().map(|l| calc(l.trim())).sum();

    Ok(cost)
}

#[tracing::instrument]
pub fn aoc_2026_04_b(input: &str) -> std::result::Result<usize, Box<dyn Error>> {
    let all = input.trim().lines().collect::<String>();

    Ok(calc(all.as_str()))
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case("yg", 2)]
    #[case(TEST_INPUT, 16)]
    #[case(TEST_INPUT_2, 16)]
    fn aoc_2026_04_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_04_a(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_04_a() {
        assert_eq!(super::aoc_2026_04_a(super::INPUT).unwrap(), 8029);
    }

    #[rstest]
    #[case(TEST_INPUT_2, 16)]
    fn aoc_2026_04_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2026_04_b(input).unwrap(), expected);
    }

    #[test]
    fn aoc_2026_04_b() {
        assert_eq!(super::aoc_2026_04_b(super::INPUT).unwrap(), 0);
    }

    #[rstest]
    #[case("rgbrgbrgbr", "rgb")]
    #[case("?rv", "vr")]
    #[case("o??v???y", "ovyvo")]
    #[case("??bg?v??", "bvbg")]
    #[case("??b?????", "b")]
    #[case("???", "b")]
    fn match_should(#[case] barcode: &str, #[case] pattern: &str) {
        assert!(super::match_pattern(pattern, barcode))
    }

    const TEST_INPUT: &str = "
    rgbrgbrgbr
    ?rv
    o??v???y
    ??bg?v??
    ??b?????
    ???";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str =
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
}
