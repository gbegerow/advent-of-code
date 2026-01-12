// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2015/day/02
    Solution idea:

*/

#[tracing::instrument]
pub fn aoc_2015_02_a(input: &str) -> usize {
    input.trim().lines().map(|l| {
        let mut parts = l.split('x').map(|n| n.parse::<usize>().unwrap());
        let l = parts.next().unwrap();
        let w = parts.next().unwrap();
        let h = parts.next().unwrap();
        // surface area of the box
        let surface_area = 2*l*w + 2*w*h + 2*h*l;
        // slack is the area of the smallest side
        let slack = [l*w, w*h, h*l].iter().min().copied().unwrap();
        
        surface_area + slack
    }).sum::<usize>()
}

#[tracing::instrument]
pub fn aoc_2015_02_b(input: &str) -> usize {
    input.trim().lines().map(|l| {
        let mut parts = l.split('x').map(|n| n.parse::<usize>().unwrap());
        let l = parts.next().unwrap();
        let w = parts.next().unwrap();
        let h = parts.next().unwrap();

        let mut sides = vec![l,w,h];
        sides.sort_unstable();

        let perimeter = 2 * (sides[0] + sides[1]);
        let bow = l * w * h;
        perimeter + bow
    }).sum::<usize>()
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2015_02_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_02_a(input), expected);
    }

    #[test]
    fn aoc_2015_02_a() {
        assert_eq!(super::aoc_2015_02_a(super::INPUT), 1586300);
    }

    #[rstest]
    #[case(TEST_INPUT, 0)]
    fn aoc_2015_02_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2015_02_b(input), expected);
    }

    #[test]
    fn aoc_2015_02_b() {
        assert_eq!(super::aoc_2015_02_b(super::INPUT), 3737498);
    }

    const TEST_INPUT: &str = "";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "";
}
