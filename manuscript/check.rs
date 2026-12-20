// Exact arithmetic for the two real symmetric matrices in Section 4.
// Each triple stores the upper left, off-diagonal and lower right entries.
type Sym = [i128; 3];

fn det([a, b, c]: Sym) -> i128 {
    a * c - b * b
}

fn square([a, b, c]: Sym) -> Sym {
    [a * a + b * b, b * (a + c), b * b + c * c]
}

fn main() {
    let p = [20, 3, 45]; // 20 P
    let q = [45, 9, 20]; // 45 Q
    assert_eq!((det(p), det(q)), (891, 819));
    assert!(p[0] > 0 && q[0] > 0);
    assert_eq!(p[0] * q[0], 20 * 45);
    assert_eq!(p[2] * q[2], 20 * 45);
    let w = [245713, 75660, 232713];
    for i in 0..3 {
        assert_eq!(det(q) * square(p)[i] + det(p) * square(q)[i], 9 * w[i]);
    }
    let (d, n) = (9009_i128, 5711641_i128);
    assert_eq!(det(p) * det(q) * 10000, d * (20 * 45_i128).pow(2));
    assert_eq!(det(w), d * n);

    // 9559 < 4 sqrt(n) < 9560 and 949 < 10 sqrt(d) < 950.
    assert!(9559 * 9559 < 16 * n && 16 * n < 9560 * 9560);
    assert!(949 * 949 < 100 * d && 100 * d < 950 * 950);
    for (numerator, lo, hi) in [(w[0], 1028, 1029), (w[2], 973, 974)] {
        // lo < 1000 C_ii = 40 W_ii / (4 sqrt(n)) < hi
        assert!(lo * 9560 < 40 * numerator && 40 * numerator < hi * 9559);
    }
    let trace_bound = 1029 + 974 + 2 * 950;
    assert!(trace_bound * 1000 < 1976 * 1976);
    assert!(1028 + 949 > 1976);
    println!("For the rational pair, M_11 > 1977/1976 > 1. The left operator norm exceeds 2.");
}
