use std::fs::copy;

struct Solution {}

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        for left_index in 0..nums.len() {
            for right_index in left_index + 1..nums.len() {
                if nums[left_index] + nums[right_index] == target {
                    return vec![left_index as i32, right_index as i32];
                }
            }
        }
        vec![-1, -1]
    }
}