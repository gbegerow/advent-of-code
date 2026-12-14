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

use foldhash::{HashMap, HashMapExt};
use std::error::Error;

fn match_pattern(pattern: &str, barcode: &str) -> bool {
    barcode
        .chars()
        .zip(pattern.chars().cycle())
        // .inspect(|(c, p)| println!("p: '{p}' c: '{c}'"))
        .all(|(c, p)| c == '?' || c == p)
}

fn get_indices(barcode: &str) -> HashMap<char, Vec<usize>> {
    // collect all indices of letter
    let mut alphabet = HashMap::new();
    for (index, c) in barcode.char_indices() {
        if c == '?' {
            continue;
        }
        alphabet.entry(c).or_insert(Vec::new()).push(index)
    }
    alphabet
}

fn calc(barcode: &str) -> usize {
    let alphabet = get_indices(barcode);

    // println!("{barcode} -> {alphabet:?}");
    // No or only one letter => 1
    if alphabet.len() <= 1 {
        return 1;
    }

    // barcode is permutation of alphabet, no repeat possible
    if alphabet.len() == barcode.len() {
        return barcode.len();
    }

    // exists a length where all index % length are unique between letters?
    // it should be necessary and (maybe) sufficient to match
    'outer: for len in alphabet.len()..barcode.len() + 1 {
        let mut pattern: Vec<char> = (0..len).map(|_| '?').collect();

        for (c, indices) in &alphabet {
            for i in indices {
                let index = i % len;
                // index is free
                if pattern[index] == '?' {
                    pattern[index] = *c;
                }
                // expected c, non unique index found
                else if pattern[index] != *c {
                    continue 'outer;
                }
            }
        }

        // if we come here, pattern should match
        // test it
        let str_pattern = pattern.iter().collect::<String>();
        if match_pattern(&str_pattern, barcode) {
            println!("Matching pattern: {str_pattern} #{len}");
            return len;
        } else {
            println!("All unique but not matching: {str_pattern}");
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
    let all = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>();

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
        assert_eq!(super::aoc_2026_04_b(super::INPUT).unwrap(), 1605);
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
