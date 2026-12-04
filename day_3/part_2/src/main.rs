use cgmath::Point2;

const INPUT: &str = include_str!("test_input.txt");
// const INPUT: &str = include_str!("real_input.txt");

fn main() {
    let mut points : Vec<Point2<i64>> = Vec::new();
    let mut square_set: Vec<Vec<Point2<i64>>>  = Vec::new(); 
    let mut total_squares = 0;

    let total_rows = INPUT.lines().count();
    let mut total_cols = 0;
     INPUT.lines().for_each(|line| {
        total_cols = line.len();
    });

    let mut row = 0;
    INPUT.lines().for_each(|line| {
        let mut col = 0;
        for c in line.chars() {
            if c == '#' {
                let point = Point2{y:row as i64, x: col as i64};
                points.push(point);
            }
            col += 1;
        }
        row += 1;
    });

    points.sort_by_key(|a| a.y);

    let mut i = 0;
    while i < points.len() {
        let mut j = i + 1;
        while j < points.len() {
            let first_point = points[i];
            let test_point = points[j];

            let result = is_square(&mut square_set, points.clone(), total_rows.try_into().unwrap(), total_cols.try_into().unwrap(), first_point, test_point);

            if result {
                total_squares += 1;
            }
            j += 1;
        }

        i += 1;
    }

    println!("{:?}", total_squares);
}

fn is_square(squares: &mut Vec<Vec<Point2<i64>>>, mut points: Vec<Point2<i64>>, rows: i64, cols: i64, point: Point2<i64>, test_point: Point2<i64>) -> bool {
    let rise = test_point.y - point.y;
    let run = test_point.x - point.x;

    let third_point = Point2{y: test_point.y + run, x: test_point.x - rise};
    let fourth_point = Point2{y: third_point.y - rise, x: third_point.x - run};

    if third_point.x < 0 || third_point.x >= cols ||
        third_point.y < 0 || third_point.y >= rows ||
        fourth_point.x < 0 || fourth_point.x >= cols ||
        fourth_point.y < 0 || fourth_point.y >= rows {
            return false;
        }

    if points.contains(&third_point) && points.contains(&fourth_point) {
        let mut point_set: Vec<Point2<i64>> = Vec::new();
        point_set.push(point);
        point_set.push(test_point);
        point_set.push(third_point);
        point_set.push(fourth_point);

        point_set.sort_unstable_by_key(|item| (item.x, item.y));

        if !squares.contains(&point_set) {
            squares.push(point_set);
            return true;
        } else {
            return false;
        }
    } else {
        return false;
    }
}