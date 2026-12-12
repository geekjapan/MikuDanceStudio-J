use mds_bullet_core::{InvalidArgument, MmdStepClock};

#[test]
fn mmd_clock_matches_native_steps_and_signed_remainder() {
    let mut clock = MmdStepClock::default();
    for line in include_str!("fixtures/mmd-step-clock.tsv").lines() {
        let mut fields = line.split('\t');
        let bits = |s: &str| u32::from_str_radix(s, 16).unwrap();
        let dt = f32::from_bits(bits(fields.next().unwrap()));
        let requested: i32 = fields.next().unwrap().parse().unwrap();
        let executed: i32 = fields.next().unwrap().parse().unwrap();
        let remainder = bits(fields.next().unwrap());
        assert_eq!(fields.next(), None);
        let step = clock.advance(dt).unwrap();
        assert_eq!(
            (step.requested, step.executed, step.remainder.to_bits()),
            (requested, executed, remainder),
            "{line}"
        );
        assert_eq!(step.dt.to_bits(), (1.0_f32 / 60.0).to_bits());
    }
}

#[test]
fn invalid_mmd_step_preserves_the_accumulator() {
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX] {
        let mut clock = MmdStepClock::default();
        assert_eq!(clock.advance(invalid), Err(InvalidArgument));
        assert_eq!(clock.advance(0.0).unwrap().requested, 1);
    }
}
