/// Computes the Z-function for a given byte slice.
///
/// The Z-array `z` for a slice `s` of length `n` is an array of length `n` where,
/// for each `i` from 0 to `n-1`, `z[i]` is the length of the longest
/// common prefix between `s` and the suffix of `s` starting at `i`.
///
/// # Arguments
///
/// * `s`: A byte slice `&[u8]` for which to compute the Z-function.
///
/// # Returns
///
/// A `Vec<usize>` containing the Z-array.
///
/// # Time Complexity
///
/// O(n), where n is the length of the input slice.
pub fn z_function(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    if n == 0 {
        return vec![];
    }
    
    // Initialise the Z-array with zeros. z[0] is conventionally 0.
    let mut z = vec![0; n];
    
    // `l` and `r` define the boundaries of the rightmost "Z-box" found so far.
    // A Z-box is an interval [l, r] that is a prefix-substring.
    // i.e., s[l..=r] == s[0..=r-l]
    let mut l = 0;
    let mut r = 0;

    // Iterate through the string, starting from index 1.
    for i in 1..n {
        // --- Optimisation Part ---
        // If the current index `i` is within the current Z-box [l, r],
        // we can leverage the already computed z-values.
        if i <= r {
            // `k = i - l` is the corresponding position in the prefix.
            // `z[i]` is at least the smaller of `z[k]` and the remaining
            // length of the Z-box `r - i + 1`.
            z[i] = z[i - l].min(r - i + 1);
        }

        // --- Naive Comparison Part ---
        // Extend the match from the current position `i + z[i]`.
        // This loop runs when:
        // 1. `i` is outside the current Z-box.
        // 2. `i` is inside, but the known `z[i]` value extends exactly to the
        //    boundary `r`, so we might be able to extend it further.
        while i + z[i] < n && s[z[i]] == s[i + z[i]] {
            z[i] += 1;
        }

        // --- Update Z-box ---
        // If the newly found match `s[i..i+z[i]]` extends beyond the
        // current Z-box, update `l` and `r`.
        if i + z[i] - 1 > r {
            l = i;
            r = i + z[i] - 1;
        }
    }
    z
}

fn main() {
    let text = "abacaba";
    let z_values = z_function(text.as_bytes());

    println!("String: {}", text);
    println!("Z-array: {:?}", z_values);

    // Expected output: Z-array: [0, 0, 1, 0, 3, 0, 1]
    assert_eq!(z_values, vec![0, 0, 1, 0, 3, 0, 1]);
}
