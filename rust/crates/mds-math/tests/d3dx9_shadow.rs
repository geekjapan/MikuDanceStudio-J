use mds_math::{d3dx9, Mat4};

#[test]
fn win64_light_projection_preserves_the_d3dx9_float_operations() {
    let rows = include_str!("../../../../tests/fixtures/rust/math/d3dx9-shadow.txt");
    for row in rows.lines().filter(|row| !row.starts_with('#')) {
        let mut fields = row.split_whitespace();
        let name = fields.next().unwrap();
        let mut matrix = || {
            Mat4(std::array::from_fn(|_| {
                fields.next().unwrap().parse().unwrap()
            }))
        };
        let view = matrix();
        let combined = matrix();
        let expected_inverse = matrix();
        let expected_projection = matrix();
        assert!(fields.next().is_none());
        let inverse = d3dx9::inverse(&view).unwrap();
        let projection = d3dx9::multiply(&inverse, &combined);
        assert_eq!(
            inverse.0.map(f32::to_bits),
            expected_inverse.0.map(f32::to_bits),
            "{name}: inverse"
        );
        assert_eq!(
            projection.0.map(f32::to_bits),
            expected_projection.0.map(f32::to_bits),
            "{name}: projection"
        );
    }
}
