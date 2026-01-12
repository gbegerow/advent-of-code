// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2015/day/05
    Solution idea:

*/
use std::iter::once;

#[tracing::instrument]
pub fn aoc_2015_05_a(input: &str) -> usize {
    input
        .trim()
        .lines()
        .filter_map(|l| {
            // string too short, cannot be nice
            if l.trim().len() <= 1 {
                return None;
            }

            // It contains at least three vowels (aeiou only), like aei, xazegov, or aeiouaeiouaeiou.
            let mut vowel_count = 0;
            // It contains at least one letter that appears twice in a row, like xx, abcdde (dd), or aabbccdd (aa, bb, cc, or dd).
            let mut has_double = false;
            // It does not contain the strings ab, cd, pq, or xy, even if they are part of one of the other requirements.
            let mut has_forbidden = false;

            // map_windows is nightly only, so we do it manually
            for (a, b) in l.trim().chars().zip(
                l.trim()
                    .chars()
                    .chain(once(' ')) // to avoid missing last char
                    .skip(1),
            ) {
                // we would miss a vowel at the end if not for the added space character.
                match a {
                    'a' | 'e' | 'i' | 'o' | 'u' => vowel_count += 1,
                    _ => {}
                }
                if a == b {
                    has_double = true;
                }
                match (a, b) {
                    ('a', 'b') | ('c', 'd') | ('p', 'q') | ('x', 'y') => {
                        has_forbidden = true;
                        break;
                    }
                    _ => {}
                }
            }

            // println!(
            //     "vowels: {}, double: {}, forbidden: {}",
            //     vowel_count, has_double, has_forbidden
            // );
            if vowel_count >= 3 && has_double && !has_forbidden {
                Some(())
            } else {
                None
            }
        })
        .count()
}

#[tracing::instrument]
pub fn aoc_2015_05_b(input: &str) -> usize {
    input
        .trim()
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            // string too short, cannot be nice
            if l.len() <= 2 {
                return None;
            }

            let chars: Vec<char> = l.chars().collect();

            // It contains a pair of any two letters that appears at least twice in the string without overlapping, like xyxy (xy) or aabcdefgaa (aa), but not like aaa (aa, but it overlaps).
            let has_pair = (0..chars.len() - 2).any(|i| {
                let pair = &l[i..i + 2];
                l[i + 2..].contains(pair)
            });

            // It contains at least one letter which repeats with exactly one letter between them, like xyx, abcdefeghi (efe), or even aaa.
            let has_repeat = (0..chars.len() - 2)
                .any(|i| chars[i] == chars[i + 2]);


            // println!("line: {}, has_pair: {}, has_repeat: {}", l, has_pair, has_repeat);
            let nice = has_pair && has_repeat;

            if nice {
                Some(l)
            } else {
                None
            }
        })
        .inspect(|l| println!("nice: {}", l))
        .count()
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case("ugknbfddgicrmopn", 1)]
    #[case("aaa", 1)]
    #[case("jchzalrnumimnmhp", 0)]
    #[case("haegwjzuvuyypxyu", 0)]
    #[case("dvszwmarrgswjxmb", 0)]
    fn aoc_2015_05_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_05_a(input), expected);
    }

    #[test]
    fn aoc_2015_05_a() {
        assert_eq!(super::aoc_2015_05_a(super::INPUT), 258);
    }

    #[rstest]
    // is nice because is has a pair that appears twice (qj) and a letter that repeats with exactly one letter between them (zxz).
    #[case("qjhvhtzxzqqjkmpb", 1)]
    // is nice because it has a pair that appears twice and a letter that repeats with one between, even though the letters used by each rule overlap.
    #[case("xxyxx", 1)]
    // is naughty because it has a pair (tg) but no repeat with a single letter between them.
    #[case("uurcxstgmygtbstg", 0)]
    // is naughty because it has a repeating letter with one between (odo), but no pair that appears twice.
    #[case("ieodomkazucvgmuy", 0)]
    // not nice, overlapping pair
    #[case("aaa", 0)]
    // nice, repeat (grg) and pair (gx)
    #[case("fgrgxsqeducigxvr", 1)]
    fn aoc_2015_05_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_05_b(input), expected);
    }

    // 52 not right, misses repeat at end
    #[test]
    fn aoc_2015_05_b() {
        assert_eq!(super::aoc_2015_05_b(super::INPUT), 53);
    }
}
