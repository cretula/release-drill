// SPDX-License-Identifier: AGPL-3.0-only
// The vectors that tests/ref_py/run_all.py checks too.

use cretula_release_drill::fnv1a32;

#[test]
fn vectors() {
    let text = include_str!("vectors.txt");
    let mut n = 0;
    for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (input, want) = line.split_once(' ').expect("two fields");
        let input = if input == "-" { "" } else { input };
        let want = u32::from_str_radix(want, 16).expect("hex");
        assert_eq!(fnv1a32(input.as_bytes()), want, "input {input:?}");
        n += 1;
    }
    assert_eq!(n, 3);
}
