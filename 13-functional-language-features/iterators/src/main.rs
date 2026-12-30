fn main() {
    let v1 = vec![1, 2, 3];

    let v1_iter = v1.iter();

    // the loop takes ownership of v1_iter and makes it mutable
    for val in v1_iter {
        println!("{}", val);
    }
    for val in v1.iter() {
        println!("{}", val);
    }

    let v2: Vec<_> = v1.iter().map(|x| x * 2).collect();
    println!("{:?}", v2);
}

mod tests {
    #[test]
    fn iterator_demonstration() {
        let v1 = vec![1, 2, 3];

        let mut v1_iter = v1.iter();

        assert_eq!(v1_iter.next(), Some(&1));
        assert_eq!(v1_iter.next(), Some(&2));
        assert_eq!(v1_iter.next(), Some(&3));
        assert_eq!(v1_iter.next(), None);
    }

}
