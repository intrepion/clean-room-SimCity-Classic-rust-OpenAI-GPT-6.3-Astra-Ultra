use ebbstreet_mobile::ebb_rgba;

#[test]
fn a_small_output_remains_untouched() {
    let mut buffer = [42; 4];
    // SAFETY: the capacity is the length of the live buffer.
    assert_eq!(unsafe { ebb_rgba(buffer.as_mut_ptr(), buffer.len()) }, 0);
    assert_eq!(buffer, [42; 4]);
}

#[test]
#[ignore = "requires a GPU"]
fn a_full_output_has_the_low_tide_lane() {
    let mut bytes = vec![0; 960 * 600 * 4];
    // SAFETY: the capacity is the length of the live buffer.
    assert_eq!(unsafe { ebb_rgba(bytes.as_mut_ptr(), bytes.len()) }, 1);
    let i = 4 * (300 * 960 + 480);
    assert_eq!(bytes[i + 3], 255);
    assert!(bytes[i] > bytes[i + 2]);
}
