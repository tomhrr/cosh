extern crate assert_cmd;
extern crate cosh;
extern crate tempfile;

use assert_cmd::Command;
use std::io::Write;
use tempfile::NamedTempFile;

fn basic_test(input: &str, output: &str) {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "{}", input).unwrap();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let path = file.path();
    let assert = cmd.arg("--no-cosh-conf").arg(path).assert();
    let output2 = format!("{}\n", output);
    assert.success().stdout(output2);
}

#[test]
fn rov_valid_test() {
    basic_test("
rpkiv import;
1.0.0.0/24
13335
((13335 1.0.0.0/24 ip; 24 apnic))
_rpkiv.rov;
println;
        ",
        "valid"
    );
}

#[test]
fn rov_invalid_test() {
    basic_test("
rpkiv import;
1.0.0.0/24
13334
((13335 1.0.0.0/24 ip; 24 apnic))
_rpkiv.rov;
println;
        ",
        "invalid"
    );
}

#[test]
fn rov_unknown_test() {
    basic_test("
rpkiv import;
2.0.0.0/24
13334
((13335 1.0.0.0/24 ip; 24 apnic))
_rpkiv.rov;
println;
        ",
        "unknown"
    );
}

#[test]
fn rov_valid_more_specific_test() {
    basic_test("
rpkiv import;
1.0.0.0/25
13335
((13335 1.0.0.0/24 ip; 26 apnic))
_rpkiv.rov;
println;
        ",
        "valid"
    );
}

#[test]
fn rov_invalid_more_specific_test() {
    basic_test("
rpkiv import;
1.0.0.0/25
13335
((13335 1.0.0.0/24 ip; 24 apnic))
_rpkiv.rov;
println;
        ",
        "invalid"
    );
}

#[test]
fn rov_unknown_less_specific_test() {
    basic_test("
rpkiv import;
1.0.0.0/23
13335
((13335 1.0.0.0/24 ip; 24 apnic))
_rpkiv.rov;
println;
        ",
        "unknown"
    );
}

#[test]
fn av_unknown_test() {
    basic_test("
rpkiv import;
(1 2 3)
h()
_rpkiv.av;
println;
        ",
        "unknown"
    );
}

#[test]
fn av_valid_downstream_noupramp_test() {
    basic_test("
rpkiv import;
(1 2 3)
h(1 s(2) 2 s(3))
_rpkiv.av;
println;
        ",
        "valid"
    );
}

#[test]
fn av_valid_downstream_hasupramp_test() {
    basic_test("
rpkiv import;
(1 2 3)
h(1 s(2) 3 s(2))
_rpkiv.av;
println;
        ",
        "valid"
    );
}

#[test]
fn av_unknown_downstream_test() {
    basic_test("
rpkiv import;
(1 2 3 4 5)
h(1 s(2) 3 s(2 4) 5 s(4))
_rpkiv.av;
println;
        ",
        "unknown"
    );
}

#[test]
fn av_invalid_downstream_test() {
    basic_test("
rpkiv import;
(1 2 3 4 5)
h(1 s(2) 2 s(0) 3 s(2 4) 4 s(0) 5 s(4))
_rpkiv.av;
println;
        ",
        "invalid"
    );
}

#[test]
fn av_valid_upstream_test() {
    basic_test("
rpkiv import;
(1 2 3)
h(2 s(1) 3 s(2))
_rpkiv.av;
println;
        ",
        "valid"
    );
}

#[test]
fn av_unknown_upstream_test() {
    basic_test("
rpkiv import;
(1 2 3)
h(2 s(1))
_rpkiv.av;
println;
        ",
        "unknown"
    );
}
