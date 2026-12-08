pub fn forward_eliminate(matrix: &mut [Vec<f64>]) {
    let mut row = 0;
    let mut col = 0;
    let row_count = matrix.len();
    let col_count = matrix[0].len();

    while row < row_count && col < col_count {
        let next_row = find_row_with_max_value(matrix, row, col);

        if matrix[next_row][col] == 0.0 {
            col += 1;
        } else {
            matrix.swap(row, next_row);

            for lower_row in (row + 1)..row_count {
                let factor = matrix[lower_row][col] / matrix[row][col];
                matrix[lower_row][col] = 0.0;

                for lower_col in (col + 1)..col_count {
                    matrix[lower_row][lower_col] -= factor * matrix[row][lower_col];
                }
            }

            row += 1;
            col += 1;
        }
    }
}

fn find_row_with_max_value(matrix: &[Vec<f64>], start_row: usize, col: usize) -> usize {
    matrix
        .iter()
        .enumerate()
        .skip(start_row)
        .max_by(|row1, row2| {
            let row1_val = row1.1[col].abs();
            let row2_val = row2.1[col].abs();
            if row1_val < row2_val {
                std::cmp::Ordering::Less
            } else if row1_val == row2_val {
                std::cmp::Ordering::Equal
            } else {
                std::cmp::Ordering::Greater
            }
        })
        .unwrap()
        .0
}
