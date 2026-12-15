use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::aoc_test;
use aoclib::vec2::Vector2;
use rustc_hash::{FxHashMap, FxHashSet};

#[derive(Debug)]
enum Input {
    At(Vector2<u16>),
    From(String, Vector2<i16>),
    Between(String, String)
}

#[aoc_generator(day7)]
fn parse_input(input: &str) -> Vec<(String, Input)> {
    input.lines()
        .map(|l| {
            let split: Vec<&str> = l.split_whitespace().collect();

            (split[0].to_string(), match split[2] {
                "at" => Input::At(parse_coordinate(split[3]).apply_fn(|v| v as u16)),
                "between" => Input::Between(split[3].to_string(), split[5].to_string()),
                offset => Input::From(split[4].to_string(), parse_coordinate(offset))
            })
        })
        .collect()
}

fn parse_coordinate(coord: &str) -> Vector2<i16> {
    let mut coord = coord.split(',');
    let x = coord.next().unwrap().parse().unwrap();
    let y = coord.next().unwrap().parse().unwrap();
    Vector2::new(x, y)
}

#[aoc(day7, part1)]
fn part1(input: &[(String, Input)]) -> Vector2<u16> {
    let mut coordinates: FxHashMap<String, Vector2<u16>> = FxHashMap::default();

    // prefill the coordinates
    for (name, i) in input {
        if let Input::At(v) = i {
            coordinates.insert(name.clone(), *v);
        }
    }

    // keep replacing the ones we can until we find SHOVEL
    while !coordinates.contains_key("SHOVEL") {
        for (name, i) in input {
            if coordinates.contains_key(name) {
                continue;
            }

            match i {
                Input::Between(a, b) => {
                    if let Some(v_a) = coordinates.get(a) && let Some(v_b) = coordinates.get(b) {
                        coordinates.insert(name.clone(), (*v_a + *v_b) / 2);
                    }
                },
                Input::From(a, offset) => {
                    if let Some(v_a) = coordinates.get(a) {
                        coordinates.insert(name.clone(), (v_a.apply_fn(|v| v as i16) + *offset).apply_fn(|v| v as u16));
                    }
                },
                _ => ()
            }
        }
    }

    *coordinates.get("SHOVEL").unwrap()
}

#[derive(Debug)]
struct Matrix {
    n: usize,
    rows: Vec<Vec<f64>>,
    results: Vec<Vector2<f64>>
}

impl Matrix {
    fn new(n: usize) -> Self {
        Self {
            n,
            rows: Vec::with_capacity(n),
            results: Vec::with_capacity(n)
        }
    }

    fn add_row(&mut self, row_values: Vec<(usize, f64)>, result: Vector2<f64>) {
        let mut row = vec![0.0; self.n];
        for (idx, val) in row_values {
            row[idx] = val;
        }
        self.rows.push(row);
        self.results.push(result)
    }

    fn gaussian_elimiation(&mut self) {
        let mut h = 0; // pivot row
        let mut k = 0; // pivot column

        while h < self.rows.len() && k < self.n {
            let i_max = self.find_pivot_row(k, h);
            if self.rows[i_max][k] == 0.0 {
                // no pivot in the column
                k += 1;
                continue;
            }

            self.swap_rows(h, i_max);
            for i in 0..self.rows.len() {
                if i == h { continue; }

                let f = self.rows[i][k] / self.rows[h][k];
                self.rows[i][k] = 0.0;
                for j in (k+1)..self.n {
                    self.rows[i][j] -= self.rows[h][j] * f;
                }

                self.results[i] = self.results[i] - self.results[h] * f;
            }

            // normalize the row
            let value = self.rows[h][k];
            for j in k..self.n {
                self.rows[h][j] /= value;
            }
            self.results[h] = self.results[h] / value;

            h += 1;
            k += 1;
        }
    }

    fn find_pivot_row(&self, column: usize, row_start: usize) -> usize {
        let mut max = 0.0;
        let mut max_index = row_start;
        for row_index in row_start..self.rows.len() {
            if self.rows[row_index][column].abs() > max {
                max = self.rows[row_index][column].abs();
                max_index = row_index;
            }
        }

        max_index
    }

    fn swap_rows(&mut self, i1: usize, i2: usize) {
        self.rows.swap(i1, i2);
        self.results.swap(i1, i2);
    }

    fn get_column_result(&self, col_idx: usize) -> Option<Vector2<f64>> {
        // find the row where column col_idx is not 0, and check that the rest of the row is 0
        self.rows.iter().enumerate().filter(|(_, row)| row[col_idx] != 0.0)
            .find(|(_, row)| row.iter().map(|v| v.abs()).sum::<f64>() == 1.0)
            .map(|(row_idx, _)| self.results[row_idx])
    }
}

#[aoc(day7, part2)]
fn part2(input: &[(String, Input)]) -> Vector2<u16> {
    // We build a linear system of equations from the 3 different inputs, where we re-write each input as
    // Input::At(pos) -> name = pos
    // Input::From(name1, pos) -> name1 - name = pos
    // Input::Between(name1, name2) -> 1/2 * name1 + 1/2 * name2 - name = 0
    // We can then formulate this into a matrix with for example
    // A = (1,3)
    // B = A + (2,3) -> A - B = (-2,-3)
    // C = (A+B)/2 -> (A+B)/2 - C = 0
    // In matrix form:
    // |  1   0   0   1  3 |
    // |  1  -1   0   2  3 |
    // | 1/2 1/2 -1   0  0 |
    // |-----------|
    // Then we use gaussian elimination to re-write this 3x3 matrix as the identity matrix, and the
    // result for each point will be the 2D vector value from the 3x2 matrix

    // first, let's see how many different points we have (i.e. the size of the N x N matrix we need to perform gaussian elimination on)
    let mut points = FxHashSet::default();

    for (name, i) in input.iter() {
        points.insert(name);
        match i {
            Input::From(name2, _) => { points.insert(name2); },
            Input::Between(name2, name3) => {
                points.insert(name2);
                points.insert(name3);
            }
            _ => (),
        }
    }

    let point_ids: FxHashMap<String, usize> = FxHashMap::from_iter(points
        .into_iter()
        .enumerate()
        .map(|a| (a.1.clone(), a.0.clone()))
    );

    // The matrix will be very sparse, so we should optimize for this
    // For each row, we will store pairs of index and value, alongside the vector2 of the value
    let mut matrix = Matrix::new(point_ids.len());

    for (name, i) in input.iter() {
        let point_id = *point_ids.get(name).unwrap();

        match i {
            Input::At(pos) => matrix.add_row(vec![(point_id, 1.0)], pos.convert()),
            Input::Between(name1, name2) => matrix.add_row(vec![
                (point_id, -1.0),
                (*point_ids.get(name1).unwrap(), 0.5),
                (*point_ids.get(name2).unwrap(), 0.5)
            ], Vector2::new(0.0, 0.0)),
            Input::From(name1, offset) => matrix.add_row(vec![
                (point_id, -1.0),
                (*point_ids.get(name1).unwrap(), 1.0)
            ], offset.convert() * -1.0)
        }
    }

    // the resulting system of equations has less equations than unknowns, so not all variables
    // can be solved for. For my input 320/911 variables remain undetermined.
    matrix.gaussian_elimiation();

    matrix.get_column_result(*point_ids.get("X").unwrap()).unwrap().apply_fn(|v| v.round() as u16)
}

aoc_test!(test_day7, "../input/2026/day7.txt", Vector2::new(13317, 17582), Vector2::new(12080, 15922));