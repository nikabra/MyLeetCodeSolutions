use std::str::Chars;

pub struct Solution {}

struct AlphaBitMap {
    map: Vec<bool>
}

impl AlphaBitMap {
    fn new() -> AlphaBitMap {
        AlphaBitMap { map: vec![false; 256] }
    }
    fn is_set(&self, c: u8) -> bool {
        self.map[c as usize]
    }

    fn set_bit(&mut self, c: u8) {
        self.map[c as usize] = true;
    }

    fn clear_bit(&mut self, c: u8) {
        self.map[c as usize] = false;
    }
}

fn max(a: usize, b: usize) -> usize {
    if a > b {
        return a;
    }
    b
}

fn find_longest(s: &String) -> i32 {
    let mut longest = 0;
    let mut start = 0;
    let mut end = 0;
    let mut bitmap = AlphaBitMap::new();
    while end < s.len() {
        let c = s.as_bytes()[end];
        if bitmap.is_set(c) {
            longest = max(longest, end - start);
            for i in start..end {
                let k = s.as_bytes()[i];
                if k == c {
                    start = i + 1;
                    break;
                }
                else {
                    bitmap.clear_bit(k)
                }
            }
        }
        else {
            bitmap.set_bit(c);
        }
        end += 1;
    }
    max(longest, end - start) as i32
}




impl Solution {

    pub fn length_of_longest_substring(s: String) -> i32 {
        find_longest(&s)
    }
}