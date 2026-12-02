
mod exercise005;
mod exercise036;
pub mod exercise10;

use crate::exercise10::solution::Solution;

fn main() {
    let sol = Solution::is_match("ccbab".to_string(), "a*a*..ba*".to_string());
    println!("Sol: {}", sol);
}
