use std::io::{self, Write};

fn rotate_matrix(old_matrix: &mut Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let old_matrix_size: usize = old_matrix.len();
    let mut matrix: Vec<Vec<i32>> = Vec::with_capacity(old_matrix_size);
    let mut xs: usize = 0;

    for xi in 0..old_matrix_size {
        let last_row: Vec<i32> = old_matrix.pop().unwrap();
        let row_size: usize = last_row.len();

        for el in last_row {

            if xi == 0 {
                let mut row: Vec<i32> = Vec::with_capacity(row_size);
                row.push(el);
                matrix.push(row);
            } else {
                matrix[xs].push(el);
                xs += 1;
            }

        }

        xs = 0;
    }

    matrix
}

fn replace_old_matrix(old_matrix: &mut Vec<Vec<i32>>, new_matrix: Vec<Vec<i32>>) {

    for xr in new_matrix {
        old_matrix.push(xr);
    }

}

fn main() {
    let mut buf: String = String::new();

    print!("Enter the size of the matrix: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let size: usize = if let Ok(x) = buf.trim().parse() {x} else {0};
    let mut matrix: Vec<Vec<i32>> = Vec::with_capacity(size);

    buf.clear();

    print!("Enter the size of the each row: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let row_size: usize = if let Ok(x) = buf.trim().parse() {x} else {0};

    for xi in 0..size {
        println!("Enter the elements of {} row", xi + 1);

        let mut row: Vec<i32> = vec![-1; row_size];

        for xk in 0..row_size {
            buf.clear();
            io::stdin().read_line(&mut buf).unwrap();
            row[xk] = if let Ok(x) = buf.trim().parse() {x} else {-1};
        }

        matrix.push(row);
    }

    println!("The matrix is : {:?}", matrix);

    // let mut matrix: Vec<Vec<i32>> = vec![vec![5, 1, 9, 11], vec![2, 4, 8, 10], vec![13, 3, 6, 7], vec![15, 14, 12, 16]];
    let rotate_matrix: Vec<Vec<i32>> = rotate_matrix(&mut matrix);
    replace_old_matrix(&mut matrix, rotate_matrix);

    println!("rotated matrix: {:?}", matrix);
}
