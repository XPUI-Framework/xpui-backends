//! Reports for tests (`inspect`): what a component says it is reaches dessen's
//! `dsn_describe` as "kind\nlabel\nkey=value" lines, cut to what the runner
//! takes, never with a stray line break inside a label or a value.
#![cfg(feature = "inspect")]

use xpui::host::Surface;
use xpui::{Point, Rect, Size};
use xpui_dessen::Device;
use xpui_dessen::testing::{self, Op};

const PORTRAIT: Device = Device {
    width: 480,
    height: 800,
    has_touch: true,
    has_buttons: true,
    has_psram: false,
    hint_height: 0,
};

fn described(kind: &str, label: &str, props: &[(&str, &str)]) -> Vec<Op> {
    let _guard = testing::lock();
    testing::reset(PORTRAIT);
    testing::backend(PORTRAIT).describe(
        kind,
        Rect {
            origin: Point::new(3, 4),
            size: Size::new(50, 20),
        },
        label,
        props,
    );
    testing::take_ops()
}

#[test]
fn a_report_is_lines_of_kind_label_and_state() {
    assert_eq!(
        described("toggle", "Wi-Fi", &[("state", "on"), ("note", "a b")]),
        [Op::Describe(
            3,
            4,
            50,
            20,
            "toggle\nWi-Fi\nstate=on\nnote=a b".into()
        )]
    );
    assert_eq!(
        described("rule", "", &[]),
        [Op::Describe(3, 4, 50, 20, "rule\n".into())]
    );
}

#[test]
fn line_breaks_in_words_become_spaces() {
    assert_eq!(
        described("text", "two\nlines\t", &[("v", "x\ny")]),
        [Op::Describe(3, 4, 50, 20, "text\ntwo lines \nv=x y".into())]
    );
}

#[test]
fn long_words_are_cut_on_a_character_and_extra_state_left_out() {
    // 301 bytes, whose 200th byte is the first half of an é: cut before it.
    let label = String::from("a") + &"é".repeat(150);
    let ops = described("text", &label, &[]);
    let Op::Describe(_, _, _, _, report) = &ops[0] else {
        panic!("{ops:?}")
    };
    assert_eq!(report.len(), "text\n".len() + 199);
    assert!(report.ends_with('é'));
    let long = "v".repeat(150);
    let props: Vec<(&str, &str)> = (0..20).map(|_| ("k", long.as_str())).collect();
    let ops = described("x", "", &props);
    let Op::Describe(_, _, _, _, report) = &ops[0] else {
        panic!("{ops:?}")
    };
    // Each property is "\nk=" and 100 bytes: four fit in 512 after "x\n".
    assert_eq!(report.matches('\n').count(), 1 + 4);
    assert!(report.len() <= 512);
    // At most 16 properties, however short.
    let short: Vec<(&str, &str)> = (0..20).map(|_| ("k", "1")).collect();
    let ops = described("x", "", &short);
    let Op::Describe(_, _, _, _, report) = &ops[0] else {
        panic!("{ops:?}")
    };
    assert_eq!(report.matches('\n').count(), 1 + 16);
}
