use grid::Grid;

// const INPUT: &str = include_str!("test_input.txt");
const INPUT: &str = include_str!("real_input.txt");

fn main() {
    let mut grid_lines : Vec<String> = Vec::new();

    INPUT.lines().for_each(|line| {
        let my_line = get_new_line(line);
        grid_lines.push(my_line);
    });

    let parsed = parse_grid(grid_lines.clone());
    let grid = parsed;

    let rows = grid.rows();
    let cols = grid.cols();

    let mut squares = 0;

    for row_index in 0..rows {
        for col_index in 0..cols {
            if grid[(row_index, col_index)] == '#' {
                for test_index in (col_index + 1)..cols {
                    if grid[(row_index, test_index)] == '#' {
                        let result = is_square(grid.clone(), col_index.try_into().unwrap(), row_index.try_into().unwrap(), test_index.try_into().unwrap());
                        if result {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{:?}", squares);
}

fn is_square(grid: Grid<char>, col_one: i64, row: i64, col_two: i64) -> bool {
    let diff = col_two - col_one;
    let bottom_row = row + diff;

    if bottom_row < grid.rows().try_into().unwrap() {
        let bottom_left =  grid[(bottom_row as usize, col_one as usize)];
        let bottom_right =  grid[(bottom_row as usize, col_two as usize)];

        bottom_left == '#' && bottom_right == '#'
    } else {
        false
    }
}

fn get_new_line(line: &str) -> String {
    let mut new_line = String::new();
    
    for c in line.chars() {
        new_line.push(c);
    }

    new_line
}

fn parse_grid(grid_lines: Vec<String>) -> Grid<char> {
    let mut grid : Grid<char> = Grid::new(grid_lines.len().try_into().unwrap(), grid_lines[0].len().try_into().unwrap());

    let mut row = 0;
    for line in grid_lines {
        grid.insert_row(row.try_into().unwrap(), line.chars().collect());
        grid.remove_row(grid.rows() - 1);
        row += 1;
    }

    grid
}