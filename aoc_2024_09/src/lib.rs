// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2024/day/09
    Solution idea:
    Never expand in AoC

    Idea for b
    parse to list:
    - files: add to list with position, id, length
    - gap: add positon to list of gaps of length n

    all gap lists are sorted by position so the most left gab is always at the front

    process list of files from right to left
    gather all leftmost positions with a gap bigger than file len and take minimum out of its list
    update file to position of gap
    if gap was bigger than file, insert the new gap
    the file creates a gap on its old position, but there is no file which could claim the gap, so no need to record it
    terminate if you
    - ran out of gaps (no more gaps on the left of the current file)
    - reach file with id 0
*/
use std::collections::VecDeque;
use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Run {
    // len
    Free(usize),
    // len, id
    File(usize, usize),
}

#[allow(dead_code)]
fn print_runs(runs: &[Run], trail: usize) {
    let sum: usize = runs
        .iter()
        .map(|r| match r {
            Run::Free(len) => *len,
            Run::File(len, _) => *len,
        })
        .sum();
    println!("Listed Blocks: {sum} Trailing {trail}");

    let mut s = String::with_capacity(runs.len() * 9);
    for (i, r) in runs.iter().enumerate() {
        s.clear();
        print!(
            "{}",
            match r {
                Run::Free(l) => &"............"[..*l],
                Run::File(l, id) => {
                    write!(s, "{}", id).unwrap();
                    s = s.repeat(*l);
                    &s[..*l]
                }
            }
        );
        if (0 == (i + 1) % 100) || i == runs.len() - 1 {
            println!();
        }
    }
}

fn parse(input: &str) -> Vec<Run> {
    let mut ids = 0usize..usize::MAX;
    input
        .trim()
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let len = c.to_digit(10).expect("Digit!?!") as usize;
            match i % 2 {
                0 => Run::File(len, ids.next().unwrap()),
                1 => Run::Free(len),
                _ => unreachable!(),
            }
        })
        .collect::<Vec<_>>()
}

// end condition: no File after empty space
#[allow(dead_code)]
fn is_fragmented(runs: &[Run]) -> bool {
    let mut file_seen = false;
    let mut index = runs.len();

    while index > 0 {
        index -= 1;
        match runs[index] {
            Run::Free(_) if file_seen => {
                return true;
            }
            Run::File(_, _) => {
                file_seen = true;
            }
            _ => (),
        };
    }
    false
}

fn checksum(runs: &[Run]) -> usize {
    let c = runs.iter().fold((0, 0), |(pos, sum), r| match r {
        // add len, but leave sum unchanged
        Run::Free(len) => (pos + len - 1, sum),
        // for every block in run add pos * id
        Run::File(len, id) => (
            pos + len,
            (pos..pos + len)
                // .inspect(|p| println!("{}*{}={} [{} {}]", p, id, p * id, pos, len))
                .fold(sum, |accu, p| accu + p * id),
        ),
    });
    c.1
}

#[tracing::instrument]
pub fn aoc_2024_09_a(input: &str) -> usize {
    let mut runs = parse(input);
    // invariant: runs.sum(len) + trail(len) is constant
    // let start_sum: usize = runs
    //     .iter()
    //     .map(|r| match r {
    //         Run::Free(len) => *len,
    //         Run::File(len, _) => *len,
    //     })
    //     .sum();
    // let mut trail = 0;

    // println!("{runs:?}");
    // print_runs(&runs, trail);

    // do not restart every search
    let mut last_file = runs.len() - 1;
    let mut first_free: usize = 0;

    loop {
        while let Run::Free(_) = runs[last_file] {
            if last_file == 0 {
                panic!("No file found!");
            }
            last_file -= 1;
        }
        let Run::File(file_len, id) = runs[last_file] else {
            unreachable!("file")
        };

        while let Run::File(_, _) = runs[first_free] {
            first_free += 1;
            // no empty block, we are done moving files
            if first_free >= runs.len() {
                break;
            }
        }
        // no empty block in front, we are done moving files
        if first_free > last_file || first_free >= runs.len() {
            break;
        }
        let Run::Free(free_len) = runs[first_free] else {
            unreachable!("free")
        };

        // println!("Free: @{first_free} {free_len} File: @{last_file} {file_len} #{id}");
        if file_len == 0 {
            // remove empty files?
            // println!("rm empty file");
            runs.remove(last_file);
        } else if free_len == 0 {
            // println!("rm empty space");
            runs.remove(first_free);
        } else if file_len < free_len {
            // println!("insert file in space");
            let d = free_len - file_len;
            //   shorten empty.len by len of file, add to trail
            // trail += file_len;

            // removing at the end does not change the first free
            runs.remove(last_file);

            // update empty run
            if let Some(free) = runs.get_mut(first_free) {
                *free = Run::Free(d);
            }

            //   move file in front of empty
            runs.insert(first_free, Run::File(file_len, id));
        } else if file_len == free_len {
            // println!("replace with file");
            //   add empty len to trailing space
            // trail += free_len;

            // removing at the end does not change the first free
            runs.remove(last_file);

            //   replace empty with file
            if let Some(free) = runs.get_mut(first_free) {
                *free = Run::File(file_len, id);
            }
        } else {
            // println!("partial file");
            // file does not fit in empty space
            let d = file_len - free_len;

            //   add empty len to trailing
            // trail += free_len;

            //   replace empty with file a of empty.len and id
            if let Some(free) = runs.get_mut(first_free) {
                *free = Run::File(free_len, id);
            }

            if let Some(file) = runs.get_mut(last_file) {
                *file = Run::File(d, id)
            }
        }

        // println!("{runs:?}");
        // print_runs(&runs, trail);

        // assert invariant
        // let sum: usize = runs
        //     .iter()
        //     .map(|r| match r {
        //         Run::Free(len) => *len,
        //         Run::File(len, _) => *len,
        //     })
        //     .sum();

        // println!(
        //     "{} - {} [{}] {:?}",
        //     first_free,
        //     last_file,
        //     runs.len(),
        //     &runs[first_free - 1..first_free + 3]
        // );
        // assert_eq!(sum + trail, start_sum, "sum {} tail {}", sum, trail);
    }

    checksum(&runs)
}

// part b
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, PartialOrd, Ord)]
struct File {
    position: usize,
    id: usize,
    len: usize,
}

struct Index {
    gaps: [VecDeque<usize>; 10], // positons of gaps of size
    files: Vec<File>,
}

impl std::fmt::Debug for Index {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // we cannot index into a string but into [u8]
        const ID_ALPHABET: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
        let mut current_pos = 0;
        // we need the files in order of position, just copy
        let mut files = self.files.clone();
        files.sort_unstable_by_key(|f| f.position);

        for file in files {
            let len = file.len as usize;
            let position = file.position;
            if current_pos < position {
                // show a gap before
                let gap_length = position - current_pos;
                for _ in 0..gap_length {
                    write!(f, ".")?;
                }
            }

            let id_char = ID_ALPHABET[file.id % ID_ALPHABET.len()] as char;
            // just loop, no need to allocate
            for _ in 0..len {
                write!(f, "{}", id_char)?;
            }
            current_pos = position + len;
        }

        let files_len = self.files.len();
        let gaps_len = self.gaps.iter().map(|g| g.len()).collect::<Vec<_>>();
        write!(f, " ({} files, {:?} gaps)", files_len, gaps_len)
    }
}

impl Index {
    fn new(input: &str) -> Self {
        let input = input.trim();
        let len = input.len();
        let mut idx = Index {
            gaps: core::array::from_fn(|_i| VecDeque::with_capacity(len / 5)),
            files: Vec::with_capacity(len / 2),
        };

        // ASCII guaranteed
        let mut is_file = true; // first digit is file
        let mut pos = 0;
        let mut current_id = 0;
        for l in input.as_bytes().iter().map(|b| *b - b'0') {
            if is_file {
                let file = File {
                    position: pos,
                    id: current_id,
                    len: l as usize,
                };

                current_id += 1;

                idx.files.push(file);
            } else {
                // len gives the slot
                let slot = l as usize;
                // we only need the position of the gap
                idx.gaps[slot].push_back(pos);
            }

            pos += l as usize;
            is_file = !is_file;
        }

        idx
    }

    fn defrag(&mut self) {
        // process list of files from right to left
        let mut file_index = self.files.len() - 1;
        let mut work_todo = true;

        while work_todo {
            let len = (&self.files[file_index]).len as usize;
            let pos = (&self.files[file_index]).position;

            // println!("{}: {:?}", file_index, self);

            // gather all leftmost positions with a gap bigger than file len and take minimum out of its list
            let mut min_pos = usize::MAX;
            let mut min_slot = 0;
            for slot in len..self.gaps.len() {
                // are there any gaps of this size left?
                if self.gaps[slot].is_empty() {
                    // println!("No gap of len {}", slot);
                    continue;
                }
                // point this to an earlier gap then known minimum and is the gap left of pos
                let gap_pos = self.gaps[slot][0];
                if gap_pos < min_pos && gap_pos < pos {
                    min_pos = self.gaps[slot][0];
                    min_slot = slot;
                    // println!("Found gap of len {} at {}", slot, min_pos);
                }
            }

            // no fitting gap found, leave the file alone, but check if there is any further defrag possible
            if min_pos == usize::MAX {
                // println!("No gap found");
                // more files left?
                file_index = file_index.saturating_sub(1);
                // still gaps on the left of current file?
                let gaps_left = self
                    .gaps
                    .iter()
                    .any(|gaps_of_n| !gaps_of_n.is_empty() && gaps_of_n[0] < pos);
                work_todo = file_index > 0 && gaps_left;
                continue;
            }

            // update file to position of gap
            let file = &mut self.files[file_index];
            file.position = min_pos;

            // remove old gap
            self.gaps[min_slot].pop_front();

            // if gap was bigger than file, insert the new gap
            if min_slot > len {
                // beware of 1-of here!
                let gap_pos = min_pos + len; // position of new, smaller gap
                let gap_slot = min_slot - len; // how big is the new gap?
                // binary search might be overkill, a bubble sort might give better cache locality. To be measured
                let insert_idx = self.gaps[gap_slot]
                    .binary_search(&gap_pos)
                    .unwrap_or_else(|idx| idx);
                self.gaps[gap_slot].insert(insert_idx, gap_pos);
            }

            // the file creates a gap on its old position, but there is no file which could claim the gap, so no need to record it
            // terminate if you
            // - ran out of gaps (no more gaps on the left of the current file)
            // - reach file with id 0
            file_index = file_index.saturating_sub(1);
            if file_index == 0 {
                work_todo = false;
            }
        }
    }

    fn checksum(&self) -> usize {
        // checksum is position * id for *every* block
        // so for 0...222 checksum is 2*4+2*5+2*6 = 2* (4+5+6) =  2* sum(pos..pos+len-1)
        // Gauss: sum(pos..pos+len-1) = len * (2* pos + len-1)/ 2
        self.files
            .iter()
            .map(|f| f.id * (f.len * (2 * f.position + f.len.saturating_sub(1)) / 2))
            .sum()
    }
}

#[tracing::instrument]
pub fn aoc_2024_09_b(input: &str) -> usize {
    let mut index = Index::new(input);

    index.defrag();
    index.checksum()
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(TEST_INPUT, 1928)]
    fn aoc_2024_09_a_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2024_09_a(input), expected);
    }

    #[test]
    fn aoc_2024_09_a() {
        assert_eq!(super::aoc_2024_09_a(super::INPUT), 6432869891895);
    }

    #[rstest]
    #[case(TEST_INPUT, 2858)]
    fn aoc_2024_09_b_example(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(super::aoc_2024_09_b(input), expected);
    }

    #[test]
    fn aoc_2024_09_b() {
        // 8664287909542 too high
        assert_eq!(super::aoc_2024_09_b(super::INPUT), 6467290479134);
    }

    const TEST_INPUT: &str = "2333133121414131402";

    #[allow(dead_code)]
    const TEST_INPUT_2: &str = "12345";
}
