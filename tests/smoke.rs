use rigid::math::Vec3;

#[test]
fn vector_basics() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);
    assert_eq!(a + b, Vec3::new(5.0, 7.0, 9.0));
    assert_eq!(b - a, Vec3::new(3.0, 3.0, 3.0));
    assert_eq!(a.dot(b), 32.0);
    assert_eq!(a * 2.0, Vec3::new(2.0, 4.0, 6.0));
}
