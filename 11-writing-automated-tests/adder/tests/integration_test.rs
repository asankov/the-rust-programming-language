use adder::add_two;

mod common;

#[test]
fn test_add_two() {
    common::setup();

    let result = add_two(3);
    assert_eq!(result, 5);
}
