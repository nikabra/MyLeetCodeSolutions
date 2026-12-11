pub struct Solution {}

fn fac(n: i32) -> i32 {
    (1..n + 1).product()
}
impl Solution {



    // num = [1, 2], k = 1
    // n = 2 top_index = 0, new_k = 1 % 1 = 0. new_num = [2], num[top_index] = 1
    fn get_next(num: &Vec<i32>, k: i32) -> (i32, i32, Vec<i32>) {
        if num.len() == 1 {
            return (num[0], k, vec![]);
        }
        if k == 0 {
            return (num[0], 0, num[1..].to_vec());
        }
        let n = num.len() as i32; // k 1 n = 2 (n-1)! = 1  /
        let top_index = (k - 1) / fac(n - 1);
        let new_k = k - top_index * fac(n - 1);
        let mut new_num = Vec::new();
        for i in 0..n {
            if i != top_index {
                new_num.push(num[i as usize]);
            }
        }
        (num[top_index as usize], new_k, new_num)

    }
    pub fn get_permutation(n: i32, k: i32) -> String {
        let num = (1..n + 1).collect::<Vec<i32>>();
        let mut result = Vec::new();
        let mut next_top = 0 ;
        let mut current_k = k;
        let mut remain = num.clone();
        while !remain.is_empty() {
            (next_top, current_k, remain) = Self::get_next(&remain, current_k);
            result.push(next_top);
        }
        result.iter()
            .map(|x| x.to_string())
            .fold(String::new(), |acc, x| acc + &x.to_string())
    }
}