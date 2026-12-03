//! Construction and validation of `Domain`, `Lut1d` and `Lut3d`.
//!
//! Every rejection test asserts the exact error value, so a case cannot pass for the
//! wrong reason. The bit patterns are measured (SPEC-003 "Verified at design time").

use lut_rs::{Domain, DomainError, Lut1d, Lut3d, SizeError, TableError};

const UNIT: Domain = Domain::UNIT;

fn domain(lo: [f32; 3], hi: [f32; 3]) -> Domain {
    Domain::new(lo, hi).expect("test domain is valid")
}

fn out_of_range(size: u32, min: u32, max: u32) -> SizeError {
    SizeError::OutOfRange { size, min, max }
}

fn bits(v: [f32; 3]) -> [u32; 3] {
    [v[0].to_bits(), v[1].to_bits(), v[2].to_bits()]
}

#[test]
fn domain_cases_table() {
    let nan = f32::NAN;
    let inf = f32::INFINITY;
    let max = f32::MAX;

    assert!(Domain::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]).is_ok());
    assert_eq!(
        Domain::new([nan, 0.0, 0.0], [1.0, 1.0, 1.0]),
        Err(DomainError::NonFinite { channel: 0 })
    );
    assert_eq!(
        Domain::new([0.0, 0.0, 0.0], [1.0, inf, 1.0]),
        Err(DomainError::NonFinite { channel: 1 })
    );
    assert_eq!(
        Domain::new([0.0, 0.0, -inf], [1.0, 1.0, 1.0]),
        Err(DomainError::NonFinite { channel: 2 })
    );
    assert_eq!(
        Domain::new([0.0, 0.5, 0.0], [1.0, 0.5, 1.0]),
        Err(DomainError::Inverted { channel: 1 })
    );
    assert_eq!(
        Domain::new([0.0, 0.0, 2.0], [1.0, 1.0, 1.0]),
        Err(DomainError::Inverted { channel: 2 })
    );
    // Non-finite wins over inverted within a channel.
    assert_eq!(
        Domain::new([nan, 0.0, 0.0], [-1.0, 1.0, 1.0]),
        Err(DomainError::NonFinite { channel: 0 })
    );
    // `inf >= 1` is true, so only the check order keeps this NonFinite rather than Inverted
    // (a NaN bound compares false and cannot show it).
    assert_eq!(
        Domain::new([inf, 0.0, 0.0], [1.0, 1.0, 1.0]),
        Err(DomainError::NonFinite { channel: 0 })
    );
    // The first offending channel wins, even when a later one is also bad.
    assert_eq!(
        Domain::new([1.0, -max, 0.0], [0.0, max, 1.0]),
        Err(DomainError::Inverted { channel: 0 })
    );
    assert_eq!(
        Domain::new([0.0, -max, 0.0], [1.0, max, 1.0]),
        Err(DomainError::SpanNotFinite { channel: 1 })
    );
}

#[test]
fn domain_default_is_unit() {
    assert_eq!(Domain::default(), Domain::UNIT);
    assert_eq!(Domain::UNIT.lo(), [0.0, 0.0, 0.0]);
    assert_eq!(Domain::UNIT.hi(), [1.0, 1.0, 1.0]);
    assert_eq!(
        Domain::new([0.0; 3], [1.0; 3]).expect("unit is valid"),
        Domain::UNIT
    );
}

#[test]
fn size_bounds_3d() {
    for size in [0u16, 1, 257, 65_535] {
        let err = out_of_range(u32::from(size), 2, 256);
        assert_eq!(Lut3d::identity(size), Err(err.clone()));

        let mut calls = 0u32;
        let baked = Lut3d::bake(size, UNIT, |c| {
            calls += 1;
            c
        });
        assert_eq!(baked, Err(TableError::Size(err.clone())));
        assert_eq!(calls, 0, "closure must not run for size {size}");

        assert_eq!(
            Lut3d::from_table(size, UNIT, Vec::new().into_boxed_slice()),
            Err(TableError::Size(err))
        );
    }
    assert_eq!(Lut3d::MIN_SIZE, 2);
    assert_eq!(Lut3d::MAX_SIZE, 256);
    assert_eq!(Lut3d::identity(2).expect("size 2").size(), 2);

    // One allocation of about 201 MB; measured and reported in the handback.
    let largest = Lut3d::identity(256).expect("size 256");
    assert_eq!(largest.size(), 256);
    assert_eq!(largest.table().len(), 256 * 256 * 256);
}

#[test]
fn size_bounds_1d() {
    for size in [0u32, 1, 65_537] {
        let err = out_of_range(size, 2, 65_536);
        assert_eq!(Lut1d::identity(size), Err(err.clone()));

        let mut calls = 0u32;
        let baked = Lut1d::bake(size, UNIT, |c| {
            calls += 1;
            c
        });
        assert_eq!(baked, Err(TableError::Size(err.clone())));
        assert_eq!(calls, 0, "closure must not run for size {size}");

        assert_eq!(
            Lut1d::from_table(size, UNIT, Vec::new().into_boxed_slice()),
            Err(TableError::Size(err))
        );
    }
    assert_eq!(Lut1d::MIN_SIZE, 2);
    assert_eq!(Lut1d::MAX_SIZE, 65_536);
    assert_eq!(Lut1d::identity(2).expect("size 2").size(), 2);
    let largest = Lut1d::identity(65_536).expect("size 65536");
    assert_eq!(largest.size(), 65_536);
    assert_eq!(largest.table().len(), 65_536);
}

#[test]
fn identity_layout_red_fastest() {
    let two = Lut3d::identity(2).expect("size 2");
    let expected: [[f32; 3]; 8] = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
    ];
    assert_eq!(two.table(), &expected[..]);
    assert_eq!(two.domain(), Domain::UNIT);

    let three = Lut3d::identity(3).expect("size 3");
    assert_eq!(three.table().len(), 27);
    assert_eq!(three.table()[1], [0.5, 0.0, 0.0]);
    assert_eq!(three.table()[3], [0.0, 0.5, 0.0]);
    assert_eq!(three.table()[9], [0.0, 0.0, 0.5]);
}

#[test]
fn identity_node_bits() {
    let seven = Lut3d::identity(7).expect("size 7");
    assert_eq!(seven.table()[1][0].to_bits(), 0x3E2A_AAAB);
    let seventeen = Lut3d::identity(17).expect("size 17");
    assert_eq!(seventeen.table()[5][0].to_bits(), 0x3EA0_0000);
    // n = 3, k = 1.
    let three = Lut1d::identity(3).expect("size 3");
    assert_eq!(three.table()[1][0].to_bits(), 0x3F00_0000);
    // Domain [-1, 1], n = 3, k = 1 is positive zero.
    let signed = Lut1d::bake(3, domain([-1.0; 3], [1.0; 3]), |c| c).expect("bake");
    assert_eq!(bits(signed.table()[1]), [0, 0, 0]);
}

#[test]
fn bake_pins_end_nodes() {
    let lut = Lut1d::bake(5, domain([-0.7; 3], [0.9; 3]), |c| c).expect("bake");
    let got: Vec<u32> = lut.table().iter().map(|e| e[0].to_bits()).collect();
    // The last node is `hi` (0x3F666666), not the unpinned 0x3F666665.
    assert_eq!(
        got,
        [
            0xBF33_3333,
            0xBE99_999A,
            0x3DCC_CCC8,
            0x3EFF_FFFE,
            0x3F66_6666
        ]
    );
}

#[test]
fn bake_node_operation_order() {
    // DEC-006: lo + (hi - lo) * (k / (n - 1)). The rearrangement lo + (hi - lo) * k / (n - 1)
    // gives 0x3E851EB6 and 0xBE78AF8C for these two nodes.
    let d = domain([-0.7; 3], [0.9; 3]);
    let six = Lut1d::bake(6, d, |c| c).expect("bake");
    assert_eq!(six.table()[3][0].to_bits(), 0x3E85_1EB8);
    let eight = Lut1d::bake(8, d, |c| c).expect("bake");
    assert_eq!(eight.table()[2][0].to_bits(), 0xBE78_AF8A);
}

#[test]
fn bake_uses_per_channel_domain() {
    let d = domain([0.0, -1.0, 2.0], [1.0, 1.0, 4.0]);
    let one = Lut1d::bake(3, d, |c| c).expect("bake 1d");
    assert_eq!(one.table()[1], [0.5, 0.0, 3.0]);
    assert_eq!(one.table()[0], [0.0, -1.0, 2.0]);
    assert_eq!(one.table()[2], [1.0, 1.0, 4.0]);

    let three = Lut3d::bake(3, d, |c| c).expect("bake 3d");
    assert_eq!(three.table().first().copied(), Some([0.0, -1.0, 2.0]));
    assert_eq!(three.table().last().copied(), Some([1.0, 1.0, 4.0]));
    assert_eq!(three.domain(), d);
}

#[test]
fn bake_call_order_and_count() {
    let mut seen: Vec<[f32; 3]> = Vec::new();
    let lut = Lut3d::bake(2, UNIT, |c| {
        seen.push(c);
        c
    })
    .expect("bake");
    let expected: [[f32; 3]; 8] = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
    ];
    assert_eq!(seen, expected);
    assert_eq!(lut.table(), &expected[..]);
}

#[test]
fn bake_gamma_square() {
    let lut = Lut1d::bake(5, UNIT, |c| [c[0] * c[0], c[1] * c[1], c[2] * c[2]]).expect("bake");
    let want = [0.0f32, 0.0625, 0.25, 0.5625, 1.0];
    for channel in 0..3 {
        let got: Vec<f32> = lut.table().iter().map(|e| e[channel]).collect();
        assert_eq!(got, want, "channel {channel}");
    }
}

#[test]
fn bake_stops_at_first_non_finite() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut calls = 0usize;
        let result = Lut3d::bake(2, UNIT, |c| {
            calls += 1;
            if calls == 5 { [c[0], bad, c[2]] } else { c }
        });
        assert_eq!(
            result,
            Err(TableError::NonFinite {
                index: 4,
                channel: 1
            })
        );
        assert_eq!(calls, 5, "closure must not run after the failure");
    }

    let mut calls = 0usize;
    let result = Lut1d::bake(4, UNIT, |c| {
        calls += 1;
        if calls == 3 { [f32::NAN; 3] } else { c }
    });
    assert_eq!(
        result,
        Err(TableError::NonFinite {
            index: 2,
            channel: 0
        })
    );
    assert_eq!(calls, 3);
}

#[test]
fn from_table_accepts_and_preserves() {
    let subnormal = f32::from_bits(1);
    let table: Vec<[f32; 3]> = vec![
        [-5.0, 0.0, 1e30],
        [-0.0, subnormal, 0.5],
        [2.0, -1.0, 0.25],
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 1.0],
        [0.1, 0.2, 0.3],
        [-1e30, 7.0, 8.0],
        [f32::MIN_POSITIVE, f32::MAX, f32::MIN],
    ];
    let d = domain([-1.0, -2.0, -3.0], [4.0, 5.0, 6.0]);
    let lut = Lut3d::from_table(2, d, table.clone().into_boxed_slice()).expect("valid table");
    assert_eq!(lut.size(), 2);
    assert_eq!(lut.domain(), d);
    let stored: Vec<[u32; 3]> = lut.table().iter().map(|e| bits(*e)).collect();
    let given: Vec<[u32; 3]> = table.iter().map(|e| bits(*e)).collect();
    assert_eq!(stored, given);
    assert_eq!(stored[1][0], 0x8000_0000, "negative zero kept");
    assert_eq!(stored[1][1], 1, "subnormal kept");

    let back = lut.into_table();
    let returned: Vec<[u32; 3]> = back.iter().map(|e| bits(*e)).collect();
    assert_eq!(returned, given);

    let one = Lut1d::from_table(
        2,
        d,
        vec![[-0.0, 3.0, -4.0], [5.0, 6.0, 7.0]].into_boxed_slice(),
    )
    .expect("valid 1d");
    assert_eq!(one.size(), 2);
    assert_eq!(one.domain(), d);
    assert_eq!(
        bits(one.table()[0]),
        [0x8000_0000, 3.0f32.to_bits(), (-4.0f32).to_bits()]
    );
}

#[test]
fn from_table_rejections_and_order() {
    let ok = [0.0f32; 3];

    assert_eq!(
        Lut3d::from_table(2, UNIT, vec![ok; 7].into_boxed_slice()),
        Err(TableError::Length {
            expected: 8,
            found: 7
        })
    );
    assert_eq!(
        Lut3d::from_table(2, UNIT, Vec::new().into_boxed_slice()),
        Err(TableError::Length {
            expected: 8,
            found: 0
        })
    );
    // The size is checked before the length.
    assert_eq!(
        Lut3d::from_table(1, UNIT, vec![ok; 3].into_boxed_slice()),
        Err(TableError::Size(out_of_range(1, 2, 256)))
    );
    // The length is checked before the entries.
    let mut short = vec![ok; 7];
    short[0] = [f32::NAN, 0.0, 0.0];
    assert_eq!(
        Lut3d::from_table(2, UNIT, short.into_boxed_slice()),
        Err(TableError::Length {
            expected: 8,
            found: 7
        })
    );
    // Two bad entries report the lower index.
    let mut two_bad = vec![ok; 8];
    two_bad[6] = [0.0, f32::INFINITY, 0.0];
    two_bad[2] = [0.0, 0.0, f32::NAN];
    assert_eq!(
        Lut3d::from_table(2, UNIT, two_bad.into_boxed_slice()),
        Err(TableError::NonFinite {
            index: 2,
            channel: 2
        })
    );
    // Within one entry the lowest channel is reported.
    let mut two_channels = vec![ok; 8];
    two_channels[5] = [f32::NEG_INFINITY, 0.0, f32::NAN];
    assert_eq!(
        Lut3d::from_table(2, UNIT, two_channels.into_boxed_slice()),
        Err(TableError::NonFinite {
            index: 5,
            channel: 0
        })
    );

    // The same rules hold for the 1D type.
    assert_eq!(
        Lut1d::from_table(3, UNIT, vec![ok; 2].into_boxed_slice()),
        Err(TableError::Length {
            expected: 3,
            found: 2
        })
    );
    assert_eq!(
        Lut1d::from_table(2, UNIT, vec![ok, [0.0, f32::NAN, 0.0]].into_boxed_slice()),
        Err(TableError::NonFinite {
            index: 1,
            channel: 1
        })
    );
}

#[test]
fn identity_equals_bake_identity() {
    for n in [2u16, 3, 7, 17, 33, 65] {
        assert_eq!(
            Lut3d::identity(n).expect("identity"),
            Lut3d::bake(n, UNIT, |c| c).expect("bake"),
            "3d size {n}"
        );
        assert_eq!(
            Lut1d::identity(u32::from(n)).expect("identity"),
            Lut1d::bake(u32::from(n), UNIT, |c| c).expect("bake"),
            "1d size {n}"
        );
    }
}

const fn assert_send_sync<T: Send + Sync>() {}
const _: () = {
    assert_send_sync::<Domain>();
    assert_send_sync::<Lut1d>();
    assert_send_sync::<Lut3d>();
    assert_send_sync::<DomainError>();
    assert_send_sync::<SizeError>();
    assert_send_sync::<TableError>();
};

#[test]
fn send_sync_and_error_traits() {
    let domain_err = DomainError::NonFinite { channel: 0 };
    let size_err = out_of_range(0, 2, 256);
    let table_err = TableError::Length {
        expected: 8,
        found: 7,
    };
    let errors: [&dyn core::error::Error; 3] = [&domain_err, &size_err, &table_err];
    for e in errors {
        assert!(!e.to_string().is_empty());
    }
    assert_eq!(
        TableError::from(size_err.clone()),
        TableError::Size(size_err)
    );
}

#[test]
fn display_is_one_line() {
    // "2" is a substring of "256", so compare the whole line.
    let size = out_of_range(257, 2, 256).to_string();
    assert_eq!(
        size,
        "table size 257 is outside the supported range 2 to 256"
    );

    let cases: Vec<(String, Vec<&str>)> = vec![
        (DomainError::NonFinite { channel: 1 }.to_string(), vec!["1"]),
        (DomainError::Inverted { channel: 2 }.to_string(), vec!["2"]),
        (
            DomainError::SpanNotFinite { channel: 1 }.to_string(),
            vec!["1"],
        ),
        (size, vec![]),
        (
            TableError::Size(out_of_range(300, 2, 256)).to_string(),
            vec!["300", "256"],
        ),
        (
            TableError::Length {
                expected: 8,
                found: 7,
            }
            .to_string(),
            vec!["8", "7"],
        ),
        (
            TableError::NonFinite {
                index: 4321,
                channel: 2,
            }
            .to_string(),
            vec!["4321", "2"],
        ),
    ];
    for (text, needles) in cases {
        assert!(!text.is_empty());
        assert!(!text.contains('\n'), "{text:?} has a newline");
        for needle in needles {
            assert!(text.contains(needle), "{text:?} lacks {needle}");
        }
    }
}

#[test]
fn clone_and_eq() {
    let a = Lut3d::identity(3).expect("identity");
    assert_eq!(a.clone(), a);
    let mut table = a.clone().into_table().into_vec();
    let flipped = f32::from_bits(table[7][1].to_bits() ^ 1);
    table[7][1] = flipped;
    let b = Lut3d::from_table(3, UNIT, table.into_boxed_slice()).expect("one bit apart");
    assert_ne!(a, b);

    let c = Lut1d::identity(5).expect("identity");
    assert_eq!(c.clone(), c);
    let mut table = c.clone().into_table().into_vec();
    table[3][2] = f32::from_bits(table[3][2].to_bits() ^ 1);
    let d = Lut1d::from_table(5, UNIT, table.into_boxed_slice()).expect("one bit apart");
    assert_ne!(c, d);

    // The same data on different domains are different values.
    let data = a.clone().into_table();
    let wide = domain([0.0; 3], [2.0; 3]);
    let on_unit = Lut3d::from_table(3, UNIT, data.clone()).expect("unit");
    let on_wide = Lut3d::from_table(3, wide, data.clone()).expect("wide");
    assert_ne!(on_unit, on_wide);
    let one_unit = Lut1d::from_table(2, UNIT, vec![[0.0; 3]; 2].into_boxed_slice()).expect("1d");
    let one_wide = Lut1d::from_table(2, wide, vec![[0.0; 3]; 2].into_boxed_slice()).expect("1d");
    assert_ne!(one_unit, one_wide);
}
