pub struct Solution {}



impl Solution {

    // {3, 7} => 0,1,2,3,4  => (end - start) / 2 = 2
    // {0, 3} => 0,1,2,3    => (end - start) / 2 + 1
    fn is_palindrome(s: &[u8], start: usize , end: usize) -> bool {
        let mut to = (end - start) / 2;
        if (end - start) % 2 != 0 {
            to += 1;
        }
        for i in 0..to {
            if s[start + i] != s[end - i] {
                return false;
            }
        }
        true
    }

    pub fn longest_palindrome(s: String) -> String {
        let chars = s.as_bytes();
        let mut longest = 1;
        let mut longest_start = 0;
        for start in 0..(s.len() - longest) {
            for end in ((start + longest)..s.len()).rev() {
                if Self::is_palindrome(chars, start, end) {
                    longest = end - start + 1;
                    longest_start = start;
                    break;
                }
            }
        }
        if longest == 0 {
            return String::from(&s[0..1]);
        }
        String::from(&s[longest_start..(longest_start + longest)])
    }
}