use eyre::{Result, bail};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    Tree,
}

impl TryFrom<char> for Cell {
    type Error = eyre::Report;

    fn try_from(value: char) -> Result<Cell> {
        match value {
            '#' => Ok(Cell::Tree),
            '.' => Ok(Cell::Empty),
            c => bail!("invalid character '{c}'"),
        }
    }
}

struct Map {
    data: Vec<Vec<Cell>>,
}

impl Map {
    fn from_str(s: &str) -> Self {
        let mut data = Vec::new();
        for line in s.lines() {
            let mut row = Vec::<Cell>::new();
            for c in line.chars() {
                row.push(c.try_into().unwrap());
            }
            data.push(row);
        }

        Self { data }
    }

    fn cell_at(&self, row: usize, col: usize) -> Option<Cell> {
        self.data.get(row)?.get(col).copied()
    }

    fn dims(&self) -> (usize, usize) {
        (self.data.len(), self.data.first().unwrap().len())
    }
}

impl Map {
    // Like [`Self::cell_at`] but easier for "map" operations
    fn get(&self, row: usize, col: usize) -> Cell {
        self.cell_at(row, col).unwrap_or(Cell::Empty)
    }

    // Count the number of squares where (row, col) is the top-left corner
    fn squares_at(&self, row: usize, col: usize) -> usize {
        let mut total_squares = 0;

        if self.get(row, col) == Cell::Empty {
            return 0;
        }

        let (rows_count, cols_count) = self.dims();
        // 1. Look for a bottom-left corner
        for row_i in row + 1..(rows_count.min(row + cols_count - col)) {
            if self.get(row_i, col) == Cell::Empty {
                continue;
            }

            // 2. There's a bottom-left, check if top-right and bottom-right exist
            let height = row_i - row;
            if (
                self.get(row, col + height),
                self.get(row + height, col + height),
            ) == (Cell::Tree, Cell::Tree)
            {
                total_squares += 1;
            }
        }

        total_squares
    }

    // Count the number of squares where (row, col) is the top-left corner (rotation allowed)
    fn squares_rotated_at(&self, row: usize, col: usize) -> usize {
        let mut total_squares = 0;

        if self.get(row, col) == Cell::Empty {
            return 0;
        }

        let (rows_count, cols_count) = self.dims();
        // 1. Look for a bottom-left corner
        for row_i in row + 1..(rows_count.min(row + cols_count - col)) {
            let drift_left_length = (col + 1).min(rows_count - row);

            for col_i in (col + 1 - drift_left_length..=col).rev() {
                if self.get(row_i, col_i) == Cell::Empty {
                    continue;
                }

                // 2. There's a bottom-left, check if top-right and bottom-right exist
                let height = row_i - row;
                let width = col - col_i;
                if (
                    // Top right
                    self.get(row + width, col + height),
                    // Bottom right
                    self.get(row_i + width, col_i + height),
                ) == (Cell::Tree, Cell::Tree)
                {
                    total_squares += 1;
                }
            }
        }

        total_squares
    }
}

pub fn a(input: String) -> Result<String> {
    let forest = Map::from_str(&input);
    let (col_count, row_count) = forest.dims();
    let mut squares = 0;

    for col in 0..col_count - 1 {
        for row in 0..row_count - 1 {
            squares += forest.squares_at(col, row);
        }
    }

    Ok(squares.to_string())
}

pub fn b(input: String) -> Result<String> {
    let forest = Map::from_str(&input);
    let (col_count, row_count) = forest.dims();
    let mut squares = 0;

    for col in 0..col_count - 1 {
        for row in 0..row_count - 1 {
            squares += forest.squares_rotated_at(col, row);
        }
    }

    Ok(squares.to_string())
}

#[test]
fn examples_a() -> Result<()> {
    let ones = [
        r#"#...#
.....
.....
.....
#...#"#,
        r#".#..#
.....
.....
.#..#
....."#,
        r#".....
.....
.##..
.##..
....."#,
        r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
    ];

    for map in ones {
        assert_eq!(a(map.to_string()).unwrap(), "1".to_string());
    }

    let twos = [
        r#"#..#
.##.
.##.
#..#"#,
        r#"#...#
.....
..#.#
.....
#.#.#"#,
        r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#,
        r#".##..
.##.#
.....
#.##.
..##."#,
    ];

    for map in twos {
        assert_eq!(a(map.to_string()).unwrap(), "2".to_string());
    }

    let five = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;
    assert_eq!(a(five.to_string()).unwrap(), "5".to_string());

    let thirty = r#"#####
#####
#####
#####
#####"#;
    assert_eq!(a(thirty.to_string()).unwrap(), "30".to_string());

    Ok(())
}

#[test]
fn examples_b() -> Result<()> {
    let ones = [
        r#"#...#
.....
.....
.....
#...#"#,
        r#".#...
....#
.....
#....
...#."#,
        r#"..#..
.....
#...#
.....
..#.."#,
        r#"....#..
.......
#......
.......
......#
.......
..#...."#,
    ];

    for map in ones {
        assert_eq!(b(map.to_string()).unwrap(), "1".to_string());
    }

    let sixes = [
        r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#,
        r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#,
    ];
    for map in sixes {
        assert_eq!(b(map.to_string()).unwrap(), "6".to_string());
    }

    let five = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;
    assert_eq!(b(five.to_string()).unwrap(), "5".to_string());

    let hundredninetysix = r#"#######
#######
#######
#######
#######
#######
#######"#;
    assert_eq!(b(hundredninetysix.to_string()).unwrap(), "196".to_string());

    Ok(())
}
