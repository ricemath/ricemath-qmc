//! Boundary tests for the star discrepancy near the mutants of
//! `docs/mutants/6-discrepancy-float.md`. The mutants that a test can kill are killed in the
//! `#[cfg(test)]` module of `src/float.rs`; these tests pin the user-visible results at the
//! boundaries where the equivalent mutants act (unsorted input, ties, a coordinate equal
//! to 1). Every expected value is exact arithmetic on dyadic fractions.

use ricemath_qmc::discrepancy::{star_discrepancy_1d, star_discrepancy_2d};

#[test]
fn star_1d_sorts_descending_and_tied_input() {
    // Sorted {1/4, 3/4}: each point sits on its midpoint (2i - 1) / (2n), so D* = 1 / (2n).
    let mut work = [0.0_f64; 2];
    assert_eq!(star_discrepancy_1d(&[0.75, 0.25], &mut work), Ok(0.25));
    // Four points given in descending order, with one tie: {1/8, 3/8, 3/8, 7/8} has its
    // largest midpoint gap at 3/8 versus 5/8, so D* = 1/8 + 1/4.
    let mut work = [0.0_f64; 4];
    assert_eq!(
        star_discrepancy_1d(&[0.875, 0.375, 0.375, 0.125], &mut work),
        Ok(0.375)
    );
    let mut work = [0.0_f32; 4];
    assert_eq!(
        star_discrepancy_1d(&[0.875_f32, 0.375, 0.375, 0.125], &mut work),
        Ok(0.375)
    );
}

#[test]
fn star_2d_with_ties_and_a_coordinate_equal_to_one() {
    // The point (1/2, 1) is outside the open box [0, 1) x [0, 1), whose volume is 1.
    let mut work = [0.0_f64; 2];
    assert_eq!(star_discrepancy_2d(&[0.5, 1.0], &mut work), Ok(1.0));
    // Two equal points act as one point: the closed box [0, 1/2]^2 holds all of them and
    // has volume 1/4.
    let mut work = [0.0_f64; 4];
    assert_eq!(
        star_discrepancy_2d(&[0.5, 0.5, 0.5, 0.5], &mut work),
        Ok(0.75)
    );
    // Equal x values with different y values, given in decreasing order of y. The open box
    // [0, 1) x [0, 1) holds only (1/2, 1/2): 1 - 1/2. The closed box [0, 1/2] x [0, 1]
    // holds both points: 1 - 1/2. No box does worse.
    let mut work = [0.0_f32; 4];
    assert_eq!(
        star_discrepancy_2d(&[0.5_f32, 1.0, 0.5, 0.5], &mut work),
        Ok(0.5)
    );
}
