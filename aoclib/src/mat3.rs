use std::ops::{Div, Mul};
use crate::mat2::Mat2;
use crate::vec2::Vector2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat3 {
    values: [f64; 9]
}

pub struct Vector3<T> {
    x: T,
    y: T,
    z: T
}

impl<T> Vector3<T> {
    pub fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
}

impl Mat3 {
    pub fn derive_affine_transform(points: [Vector2<f64>; 3], targets: [Vector2<f64>; 3]) -> Mat3 {
        let target_x = Vector3::new(targets[0].x, targets[1].x, targets[2].x);
        let target_y = Vector3::new(targets[0].y, targets[1].y, targets[2].y);

        let mut points_matrix = Mat3 { values: [0.0; 9] };
        for i in 0..3 {
            points_matrix.values[i * 3] = points[i].x;
            points_matrix.values[i * 3 + 1] = points[i].y;
            points_matrix.values[i * 3 + 2] = 1.0;
        }

        let inv_point_matrix = points_matrix.inverse();
        let param_x = inv_point_matrix * target_x;
        let param_y = inv_point_matrix * target_y;

        Mat3 {
            values: [
                param_x.x, param_x.y, param_x.z,
                param_y.x, param_y.y, param_y.z,
                0.0, 0.0, 1.0
            ]
        }
    }


    /// Calculates the inverse of the 3x3 matrix using the method of cofactors
    pub fn inverse(&self) -> Mat3 {
        let mut m = Mat3 { values: [0.0; 9] };

        // replace each entry by it's minor matrix determinant and apply the correct sign
        for i in 0..9 {
            m.values[i] = ((i % 2) as f64 * -2.0 + 1.0) * self.get_minor_matrix(i).det();
        }

        m = m.transpose();

        m / self.det()
    }

    pub fn get_minor_matrix(&self, index: usize) -> Mat2 {
        let row = index / 3;
        let column = index % 3;

        let mut value_idx = 0;
        let mut values = [0.0; 4];
        for i in 0..9 {
            if i / 3 == row || i % 3 == column {
                continue;
            }
            values[value_idx] = self.values[i];
            value_idx += 1;
        }

        Mat2 {
            values
        }
    }

    pub fn det(&self) -> f64 {
        self.values[0] * self.get_minor_matrix(0).det()
        - self.values[1] * self.get_minor_matrix(1).det()
        + self.values[2] * self.get_minor_matrix(2).det()
    }

    pub fn transpose(&self) -> Mat3 {
        Mat3 {
            values: [
                self.values[0], self.values[3], self.values[6],
                self.values[1], self.values[4], self.values[7],
                self.values[2], self.values[5], self.values[8]
            ]
        }
    }

    pub fn affine_transform_vec2(&self, v: Vector2<f64>) -> Vector2<f64> {
        Vector2::new(
            v.x * self.values[0] + v.y * self.values[1] + self.values[2],
            v.x * self.values[3] + v.y * self.values[4] + self.values[5]
        )
    }
}

impl Div<f64> for Mat3 {
    type Output = Mat3;

    fn div(self, rhs: f64) -> Self::Output {
        let mut m = self.clone();

        for i in 0..9 {
            m.values[i] /= rhs;
        }

        m
    }
}

impl Mul<Vector3<f64>> for Mat3 {
    type Output = Vector3<f64>;

    fn mul(self, rhs: Vector3<f64>) -> Self::Output {
        Vector3 {
            x: self.values[0] * rhs.x + self.values[1] * rhs.y + self.values[2] * rhs.z,
            y: self.values[3] * rhs.x + self.values[4] * rhs.y + self.values[5] * rhs.z,
            z: self.values[6] * rhs.x + self.values[7] * rhs.y + self.values[8] * rhs.z
        }
    }
}

#[test]
fn test_mat3_det() {
    let a = Mat3 {
        values: [
            3.0, 2.0, 0.0,
            6.0, 5.0, 1.0,
            2.0, 0.0, 9.0
        ]
    };
    assert_eq!(a.det(), 31.0);

    let b = Mat3 {
        values: [
            3.0, 1.0, 4.0,
            1.0, -3.0, 8.0,
            -5.0, 0.0, 7.0
        ]
    };
    assert_eq!(b.det(), -170.0);
}

#[test]
fn test_mat3_transpose() {
    let a = Mat3 {
        values: [
            1.0, 2.0, 3.0,
            4.0, 5.0, 6.0,
            7.0, 8.0, 9.0
        ]
    };
    let a_transpose = Mat3 {
        values: [
            1.0, 4.0, 7.0,
            2.0, 5.0, 8.0,
            3.0, 6.0, 9.0
        ]
    };
    assert_eq!(a.transpose(), a_transpose);
}

#[test]
fn test_mat3_inverse() {
    let a = Mat3 {
        values: [
            1.0, -2.0, 0.0,
            3.0, 1.0, -1.0,
            -1.0, 0.0, 1.0
        ]
    };
    let a_inv = Mat3 {
        values: [
            0.2, 0.4, 0.4,
            -0.4, 0.2, 0.2,
            0.2, 0.4, 1.4
        ]
    };
    assert_eq!(a.inverse(), a_inv);
}

#[test]
fn test_mat3_affine_transform() {
    let T = Mat3::derive_affine_transform(
        [
            Vector2::new(3.0, 1.0),
            Vector2::new(2.0, 4.0),
            Vector2::new(2.0, 0.0)
        ],
        [
            Vector2::new(11.0,20.0),
            Vector2::new(10.0, 22.0),
            Vector2::new(12.0, 20.0)
        ]
    );

    assert_eq!(T, Mat3 {
        values: [
            -0.5, -0.5, 13.0,
            -0.5, 0.5, 21.0,
            0.0, 0.0, 1.0
        ]
    });

    assert_eq!(T.affine_transform_vec2(Vector2::new(0.0, 2.0)), Vector2::new(12.0, 22.0));
}