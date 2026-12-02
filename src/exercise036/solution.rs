struct DigitMap {
    digits: Vec<bool>,
}

impl DigitMap {
    fn new() -> DigitMap {
        DigitMap { digits: vec![false; 10] }
    }

    fn set(&mut self, index: Option<usize>) {
        if let Some(i) = index {
            self.digits[i] = true;
        }
    }

    fn is_set(&self, index: Option<usize>) -> bool {
        if let Some(i) = index {
            return self.digits[i]
        }
        false
    }

    fn clear(&mut self) {
        self.digits.fill(false);
    }
}
struct Solution {}

impl Solution {

    fn check_rows(board: &Vec<Vec<Option<usize>>>, m: &mut DigitMap) -> bool {
        m.clear();
        for row in 0..9 {
            for col in 0..9 {
                if m.is_set(board[row][col]) {
                    return false;
                }
                m.set(board[row][col]);
            }
            m.clear();
        }
        true
    }
    fn check_columns(board: &Vec<Vec<Option<usize>>>, m: &mut DigitMap) -> bool {
        m.clear();
        for col in 0..9 {
            for row in 0..9 {
                if m.is_set(board[row][col]) {
                    return false;
                }
                m.set(board[row][col]);
            }
            m.clear();
        }
        true
    }

    fn is_valid_field(board: &Vec<Vec<Option<usize>>>, m: &mut DigitMap, r_start: usize, c_start: usize) -> bool {
        m.clear();
        for i in 0..3 {
            for j in 0..3 {
                if m.is_set(board[r_start + i][c_start + j]) {
                    return false;
                }
                m.set(board[r_start + i][c_start + j]);
            }
        }
        true
    }

    fn check_fields(board: &Vec<Vec<Option<usize>>>, m: &mut DigitMap) -> bool {
        for i in (0..9).step_by(3) {
            for j in (0..9).step_by(3) {
                if !Self::is_valid_field(board, m, i, j) {
                    return false;
                }
            }
        }
        true
    }

    fn build_board(board: &Vec<Vec<char>>) -> Vec<Vec<Option<usize>>> {
        board.iter().map(|row| {
            row.iter().map(|col| { col.to_digit(10).map(|x| {x as usize}) }).collect()
        }).collect()
    }

    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        let b = Self::build_board(&board);
        let mut digit_map = DigitMap::new();
        Self::check_rows(&b, &mut digit_map) && Self::check_columns(&b, &mut digit_map)
            && Self::check_fields(&b, &mut digit_map)

    }
}