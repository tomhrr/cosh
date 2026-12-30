extern crate assert_cmd;
extern crate cosh;
extern crate tempfile;

use assert_cmd::Command;
use std::env;
use std::fs;
use std::fs::File;
use std::io::Write;
use tempfile::{NamedTempFile, TempDir};

#[test]
fn add_file() {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "1 2 +").unwrap();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let path = file.path();
    let assert = cmd.arg("--no-cosh-conf").arg(path).assert();
    assert.success().stdout("3\n");
}

fn basic_test(input: &str, output: &str) {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "{}", input).unwrap();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let path = file.path();
    let assert = cmd.arg("--no-cosh-conf").arg(path).assert();
    let output2 = format!("{}\n", output);
    assert.success().stdout(output2);
}

fn basic_test_no_rt(input: &str, output: &str) {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "{}", input).unwrap();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let path = file.path();
    let assert = cmd.arg("--no-cosh-conf").arg("--no-rt").arg(path).assert();
    let output2 = format!("{}\n", output);
    assert.success().stdout(output2);
}

fn basic_error_test(input: &str, output: &str) {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "{}", input).unwrap();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let path = file.path();
    let assert = cmd.arg("--no-cosh-conf").arg(path).assert();
    assert.failure().stderr(output.to_owned() + "\n");
}

fn basic_error_test_no_rt(input: &str, output: &str) {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "{}", input).unwrap();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let path = file.path();
    let assert = cmd.arg("--no-cosh-conf").arg("--no-rt").arg(path).assert();
    assert.failure().stderr(output.to_owned() + "\n");
}

fn basic_failure_test(input: &str, output: &str) {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "{}", input).unwrap();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let path = file.path();
    let assert = cmd.arg("--no-cosh-conf").arg(path).assert();
    assert.failure().stderr(output.to_owned() + "\n");
}

#[test]
fn add() {
    basic_test_no_rt("1 2 +;", "3");
}

#[test]
fn subtract() {
    basic_test("1 2 -;", "-1");
}

#[test]
fn divide() {
    basic_test("10 5 /;", "2");
}

#[test]
fn multiply() {
    basic_test("10 5 *;", "50");
}

#[test]
fn combination() {
    basic_test("10 5 *; 10 +; 20 -; 10 /", "4");
}

#[test]
fn fn_call() {
    basic_test(": asdf 1 2 + ; ,, asdf ;", "3");
}

#[test]
fn vars_basic() {
    basic_test("x var; 10 x !; x @; 5 +;", "15");
}

#[test]
fn vars_scoped() {
    basic_test(
        concat!(
            "x var; 10 x !; ",
            ": asdf x var; 15 x !; ",
            ": qwer x @; x var; 20 x !; x @; ,, ",
            "qwer; x @; ,, ",
            "asdf; x @;"
        ),
        "15\n20\n15\n10",
    );
}

#[test]
fn if_then() {
    basic_test("1 if; 2 then; 0 if; 3 then;", "2");
}

#[test]
fn if_then_multi() {
    basic_test("1 if; 2 3 4 then; 0 if; 3 then;", "2\n3\n4");
}

#[test]
fn if_then_else_multi() {
    basic_test(
        "1 if; 1 2 3 else; 4 5 6 then; 0 if; 1 2 3 else; 4 5 6 then;",
        "1\n2\n3\n4\n5\n6",
    );
}

#[test]
fn if_then_else_nested() {
    basic_test("1 if; 0 if; 3 else; 2 then; else; 3 then;", "2");
    basic_test("1 if; 2 0 if; 3 then; else; 4 then;", "2");
}

#[test]
fn begin_until() {
    basic_test(
        "x var; 5 x !; begin; x @; println; x @; 1 -; x !; x @; 0 =; until",
        "5\n4\n3\n2\n1",
    );
    basic_test(
        "x var; 5 x !; begin; x @; println; leave; x @; 1 -; x !; x @; 0 =; until",
        "5",
    );
}

#[test]
fn begin_until_nested() {
    basic_test(
        "
x var; 3 x !;
y var;
begin;
    2 y !;
    begin;
        y @; println;
        y @; 1 -; y !;
        y @; 0 =;
        until;
    x @; println;
    x @; 1 -; x !;
    x @; 0 =;
    until;",
        "2\n1\n3\n2\n1\n2\n2\n1\n1",
    );
}

#[test]
fn top_level_functions() {
    basic_test(
        ": asdf 1 2 3 ,, : qwer asdf; 1 2 3 ,, qwer;",
        "1\n2\n3\n1\n2\n3",
    );
}

#[test]
fn fn_name_error() {
    basic_error_test(": 1234 ,,", "1:3: expected name token");
}

#[test]
fn then_error() {
    basic_error_test("then;", "1:1: 'then' without 'if'");
}

#[test]
fn else_error() {
    basic_error_test(" else;", "1:2: 'else' without 'if'");
}

#[test]
fn leave_error() {
    basic_error_test("  leave;", "1:3: 'leave' without 'begin'");
}

#[test]
fn until_error() {
    basic_error_test("  until;", "1:3: 'until' without 'begin'");
}

#[test]
fn add_error() {
    basic_error_test("1 t +;", "1:5: + requires two numbers");
}

#[test]
fn subtract_error() {
    basic_error_test("1 t -;", "1:5: - requires two numbers");
}

#[test]
fn multiply_error() {
    basic_error_test("1 t *;", "1:5: * requires two numbers");
}

#[test]
fn divide_error() {
    basic_error_test("1 t /;", "1:5: / requires two numbers");
}

#[test]
fn equals_error() {
    basic_test("1 t =;", ".f");
}

#[test]
fn function_not_found_error() {
    basic_error_test("asdf;", "1:1: function not found");
}

#[test]
fn var_must_be_string_error() {
    basic_error_test("1 var;", "1:3: variable name must be a string");
}

#[test]
fn could_not_find_var_error() {
    basic_error_test("x @;", "1:3: could not find variable");
}

#[test]
fn var_must_be_string_2_error() {
    basic_error_test("1 @;", "1:3: variable name must be a string");
}

#[test]
fn var_must_be_string_in_fn_error() {
    basic_error_test(
        ": m 100 asdf dup; var; !; ,,",
        "1:19: variable name must precede var",
    );
}

#[test]
fn set_must_be_string_in_fn_error() {
    basic_error_test(
        ": m asdf var; asdf dup; !; ,,",
        "1:25: variable name must precede !",
    );
}

#[test]
fn get_must_be_string_in_fn_error() {
    basic_error_test(
        ": m asdf var; 100 asdf !; asdf dup; @; ,,",
        "1:37: variable name must precede @",
    );
}

#[test]
fn map_test_with_result() {
    basic_test("(1 2 3) [2 +] map", "v[gen (\n    0: 3\n    1: 4\n    2: 5\n)]");
}

#[test]
fn grep_test() {
    basic_test("(1 2 3) [2 =] grep", "v[gen (\n    0: 2\n)]");
}

#[test]
fn foldl_test() {
    basic_test("(1 2 3) 0 [+] foldl", "6");
}

#[test]
fn for_test() {
    basic_test("(1 2 3) [println] for", "1\n2\n3");
}

#[test]
fn generator_basic_test() {
    basic_test(":~ gen 0 0 drop; 1 yield; 2 yield; 3 yield; ,, gen; dup; shift; println; dup; shift; println; shift; println;", "1\n2\n3");
}

#[test]
fn generator_var_test() {
    basic_test(
        "
:~ gen 0 0
    drop;
    n var;
    0 n !;
    begin;
        n @; yield;
        n @; 1 +; n !;
        n @; 3 >;
        until; ,,
n var; 100 n !;
gen; dup; shift; println; dup; shift; println; shift; println;
n @; println;",
        "0\n1\n2\n100",
    );
}

#[test]
fn clear_test() {
    basic_test("1 2 clear; 3 4", "3\n4");
}

#[test]
fn dup_test() {
    basic_test("1 dup; dup;", "1\n1\n1");
}

#[test]
fn swap_test() {
    basic_test("1 2 swap;", "2\n1");
}

#[test]
fn rot_test() {
    basic_test("1 2 3 rot;", "2\n3\n1");
}

#[test]
fn over_test() {
    basic_test("1 2 3 over;", "1\n2\n3\n2");
}

#[test]
fn depth_test() {
    basic_test("1 depth; 2 depth; 3 depth;", "1\n1\n2\n3\n3\n5");
}

#[test]
fn le_test() {
    basic_test("1 5 <=;", ".t");
    basic_test("1 1 <=;", ".t");
    basic_test("1 0 <=;", ".f");
}

#[test]
fn ge_test() {
    basic_test("1 5 >=;", ".f");
    basic_test("1 1 >=;", ".t");
    basic_test("1 0 >=;", ".t");
}

#[test]
fn is_null_test() {
    basic_test(
        ":~ nullgen 0 0 drop; ,, nullgen; dup; shift; is-null; nip;",
        ".t",
    );
}

#[test]
fn is_list_test() {
    basic_test("(1 2 3) is-list;", ".t");
}

#[test]
fn read_file_test() {
    basic_test(
        "
: rl dup; readline; print; ,,
test-data/readfile r open; rl; rl; rl; rl; rl; drop;
",
        "1\n2\n3\n4\n5",
    );
}

#[test]
fn write_file_test() {
    basic_test(
        "
test w open;
    dup; \"asdf\\n\" writeline;
    dup; \"qwer\\n\" writeline;
    close;
test r open;
    dup; readline; print;
    dup; readline; print;
    close;
",
        "asdf\nqwer",
    );
    fs::remove_file("test").unwrap();
}

#[test]
fn lsr_test() {
    basic_test(
        ". lsr; begin; dup; shift; is-null; if; leave; then; 0 until;",
        "v[gen]",
    );
}

#[test]
fn implicit_generator_test() {
    basic_test("lsr; begin; 1 take; drop; ()", "()");
}

#[test]
fn regex_borrow_problem() {
    basic_test(
        "((\"asdf\") (\"asdf\")) [[asdf m] grep] map",
        "v[gen (\n    0: v[gen (\n        0: asdf\n    )]\n    1: v[gen (\n        0: asdf\n    )]\n)]",
    );
}

#[test]
fn import_test() {
    basic_test("(1 2 3) sum;", "6");
}

#[test]
fn push_test() {
    basic_test(
        "(1 2 3) 5 push;",
        "(\n    0: 1\n    1: 2\n    2: 3\n    3: 5\n)",
    );
}

#[test]
fn pop_test() {
    basic_test("(1 2 3) pop;", "3");
}

#[test]
fn unshift_test() {
    basic_test(
        "(1 2 3) 5 unshift;",
        "(\n    0: 5\n    1: 1\n    2: 2\n    3: 3\n)",
    );
}

#[test]
fn shift_test() {
    basic_test("(1 2 3) shift;", "1");
}

#[test]
fn file_copy_test() {
    basic_test("README.md f<; output f>; ()", "()");
    let md1 = fs::metadata("README.md").unwrap();
    let md2 = fs::metadata("output").unwrap();
    assert_eq!(md1.len(), md2.len());
    fs::remove_file("output").unwrap();
}

#[test]
fn single_quote_test() {
    basic_test("'asdf asdf' println;", "asdf asdf");
}

#[test]
fn regex_tests() {
    basic_test("'asdf asdf' asdf m;", ".t");
    basic_test("'asdf asdf' asdf/g qwer s;", "\"qwer qwer\"");
    basic_test(
        "'12341234' \\d\\d\\d\\d/g c; () ++ foldl",
        "v[multi-gen (\n    0: 1234\n    1: 1234\n)]",
    );
}

#[test]
fn get_test() {
    basic_test("(1 2 3) 1 get", "2");
    basic_test("(1 2 3) 1 100 set", "(\n    0: 1\n    1: 100\n    2: 3\n)");
    basic_test("s(1 2 3) 1 get", "2");
    basic_test("s(1 2 3 4 5) (0 4 5) get", "(\n    0: 1\n    1: 5\n    2: null\n)");
    basic_test("(1.2.3.4) ips; 0 get", "v[ip 1.2.3.4]");
    basic_test("(1.2.3.4 2000::) ips; 1 get", "v[ip 2000::]");
    basic_test("(1.2.3.4 2000::) ips; 2 get", "null");
}

#[test]
fn dotted_set_test() {
    // Basic dotted field specifier test - issue #157
    basic_test("((0 0)) 0.1 asdf set", "(\n    0: (\n        0: 0\n        1: asdf\n    )\n)");

    // Test with nested lists - simple case
    basic_test("((a b) (c d)) 0.1 xyz set", "(\n    0: (\n        0: a\n        1: xyz\n    )\n    1: (\n        0: c\n        1: d\n    )\n)");

    // Test with 3 levels of nesting
    basic_test("(((a b) (c d)) ((e f) (g h))) 1.0.1 xyz set", "(\n    0: (\n        0: (\n            0: a\n            1: b\n        )\n        1: (\n            0: c\n            1: d\n        )\n    )\n    1: (\n        0: (\n            0: e\n            1: xyz\n        )\n        1: (\n            0: g\n            1: h\n        )\n    )\n)");

    // Test first index access
    basic_test("((first second) (third fourth)) 1.0 new_first set", "(\n    0: (\n        0: first\n        1: second\n    )\n    1: (\n        0: new_first\n        1: fourth\n    )\n)");

    // Ensure backward compatibility with simple integer indices
    basic_test("(a b c) 1 xyz set", "(\n    0: a\n    1: xyz\n    2: c\n)");
}

#[test]
fn take_test() {
    basic_test("(1 2 3) 2 take", "(\n    0: 1\n    1: 2\n)");
    basic_test("(1 2 3) take-all", "(\n    0: 1\n    1: 2\n    2: 3\n)");
    basic_test("README.md f<; 1 take", "(\n    0: \"## cosh\\n\"\n)");
}

#[test]
fn grep_test_generator() {
    basic_test(
        "10 range; [5 <] grep; take-all",
        "(\n    0: 0\n    1: 1\n    2: 2\n    3: 3\n    4: 4\n)",
    );
    basic_test(
        "10 range; take-all; [5 <] grep",
        "v[gen (\n    0: 0\n    1: 1\n    2: 2\n    3: 3\n    4: 4\n)]",
    );
}

#[test]
fn map_test_generator() {
    basic_test(
        "5 range; [2 *] map; take-all",
        "(\n    0: 0\n    1: 2\n    2: 4\n    3: 6\n    4: 8\n)",
    );
    basic_test(
        "5 range; take-all; [2 *] map",
        "v[gen (\n    0: 0\n    1: 2\n    2: 4\n    3: 6\n    4: 8\n)]",
    );
}

#[test]
fn split_test() {
    basic_test("test-data/split f<; take-all; 0 get; , split",
               "(\n    0: asdf\n    1: qwer\n    2: \"asdf asdf\"\n    3: asdf,asdf\n    4: \"\"\n    5: \"\"\n    6: \"\"\n    7: \"qwer\\n\"\n)");

    basic_test("asdf:asdf:asdf \":\" split; \":\" join", "asdf:asdf:asdf");
}

#[test]
fn join_test() {
    basic_test_no_rt("(a b c) , join", "a,b,c");
    basic_test_no_rt("('a,b' c d) , join", "\\\"a,b\\\",c,d");
    basic_test_no_rt("(a,b c d) , join", "\\\"a,b\\\",c,d");
    basic_test_no_rt("('a\"b' c d) , join", "\\\"a\\\\\"b\\\",c,d");
    // Test for the period separator issue - elements without period
    // should not be quoted.
    basic_test_no_rt("(1 2) . join", "1.2");
    // Elements containing the separator should still be quoted.
    basic_test_no_rt("('a.b' c d) . join", "\\\"a.b\\\".c.d");
}

#[test]
fn joinr_test() {
    basic_test("(a b c) , joinr", "a,b,c");
    basic_test("('a,b' c d) , joinr", "a,b,c,d");
    basic_test("(a,b c d) , joinr", "a,b,c,d");
    basic_test("('a\"b' c d) , joinr", "a\\\"b,c,d");
    // Test for the period separator issue - elements without period
    // should not be quoted.
    basic_test("(1 2) . joinr", "1.2");
    // Elements containing the separator should still be quoted.
    basic_test("('a.b' c d) . joinr", "a.b.c.d");
}

#[test]
fn append_test() {
    basic_test("a b ++", "ab");
    basic_test(
        "3 range; take-all; 3 range; take-all; ++",
        "v[multi-gen (\n    0: 0\n    1: 1\n    2: 2\n    3: 0\n    4: 1\n    5: 2\n)]",
    );
    basic_test("h(1 2) h(3 4) ++; keys; sort; '-' join", "1-3");
}

#[test]
fn coerce_to_int_test() {
    basic_test(
        "test-data/csv f<; [chomp] map; [, split] map; [0 [+] foldl] map; take-all;",
        "(\n    0: 10\n    1: 26\n    2: 42\n)",
    );
}

#[test]
fn coerce_to_string_test() {
    basic_test("(1 2 3 4 5 6) '' [++] foldl;", "123456");
}

#[test]
fn commands_test() {
    basic_test(
        "{ls}; {sort} |; take-all; [o.toml m] grep; chomp map;",
        "v[gen (\n    0: Cargo.toml\n)]",
    );
    basic_test(". -type f {find {2} -maxdepth 1 {1} {0}}; {sort} |; take-all; [o.toml m] grep; chomp map; nip; nip; nip;",
               "v[gen (\n    0: ./Cargo.toml\n)]");
    basic_test(
        "{ls}; -r {sort {}} |; take-all; [o.toml m] grep; chomp map;",
        "v[gen (\n    0: Cargo.toml\n)]",
    );
    basic_test(
        "hello world {expr \"{1} {0}\" : 'hello \\(.*\\)'}; shift; chomp; nip; nip",
        "world"
    );
}

#[test]
fn hash_test() {
    basic_test("h(1 2 3 4) 1 get;", "2");
    basic_test("h(1 2 3 4) 1 5 set; 1 get;", "5");
    basic_test("h(1 2 3 4) keys; take-all;", "(\n    0: 3\n    1: 1\n)");
    basic_test("h(1 2 3 4) values; take-all;", "(\n    0: 4\n    1: 2\n)");
    basic_test(
        "h(1 2 3 4) each; take-all;",
        "(\n    0: (\n        0: 3\n        1: 4\n    )\n    1: (\n        0: 1\n        1: 2\n    )\n)",
    );
}

#[test]
fn json_test() {
    basic_test("'{\"3\":4,\"1\":2}' from-json; 3 get", "4");
    basic_test("h(1 2 3 4) to-json", "{\\\"3\\\":4,\\\"1\\\":2}");
    basic_test("test-data/json-bigint f<; \"\" join; from-json;",
        "h(\n    \"num1\": 0\n    \"num2\": 100\n    \"num3\": 123.456\n    \"num4\": -123456789123\n    \"num5\": 123456789123\n)");
    basic_test("test-data/json-bigint f<; from-json;",
        "h(\n    \"num1\": 0\n    \"num2\": 100\n    \"num3\": 123.456\n    \"num4\": -123456789123\n    \"num5\": 123456789123\n)");
}

#[test]
fn json_file_test() {
    basic_test(
        "test-data/json1 f<; \"\" join; from-json;",
        "h(\n    \"asdf\": 1\n)",
    );
    basic_test("test-data/json2 f<; \"\" join; from-json;", "h(\n    \"asdf\": 1\n    \"qwer\": 2\n    \"tyui\": h(\n        \"asdf\": 5\n    )\n    \"zxcv\": (\n        0: 3\n        1: 4\n    )\n)");
}

#[test]
fn xml_test() {
    basic_test(
        "\"<e a='b'>one<a>two</a>three</e>\" from-xml; to-xml;",
        "\"<e a=\\\"b\\\">one<a>two</a>three</e>\"",
    );
}



#[test]
fn bigint_test_add() {
    basic_test("1000000000000000000 1 +;", "1000000000000000001");
}

#[test]
fn float_test_add() {
    basic_test("1.5 2.4 +;", "3.9");
}

#[test]
fn bigint_test_subtract() {
    basic_test("1000000000000000000 1000000000000000001 -;", "-1");
}

#[test]
fn float_test_subtract() {
    basic_test("5.5 2.5 -;", "3");
}

#[test]
fn bigint_test_multiply() {
    basic_test(
        "1000000000000000000 1000000000000000001 *;",
        "1000000000000000001000000000000000000",
    );
}

#[test]
fn float_test_multiply() {
    basic_test("5.5 2.5 *;", "13.75");
}

#[test]
fn local_var_is_zero() {
    basic_test(": mfn x var; x @; ,, mfn;", "0");
}

#[test]
fn global_var_is_zero() {
    basic_test("x var; x @;", "0");
}

#[test]
fn nested_function_vars() {
    /* Now that anonymous functions capture their environment, the 'f
     * @' calls here do not affect the n in the top function.  For the
     * n in the top function to be affected, it needs to be part of a
     * reference type, like a list. */
    basic_test(
        "
: ff n var; 10 n !; f var; [n @; 1 +; n !] f !; f @; funcall; f @; funcall; n @; ,,
ff;
",
        "10",
    );
    basic_test(
        "
: ff n var; (10) n !; f var; [n @; dup; 0 get; 1 +; 0 swap; set; drop] f !; f @; funcall; f @; funcall; n @; ,, ff; 0 get;
",
        "12",
    );
}

#[test]
fn grep_not_iterated_n_is_the_same() {
    basic_test(
        "n var; 10 n !; README.md f<; [n @; 1 +; n !; eeeee m] grep; n @;",
        "v[gen]\n10",
    );
}

#[test]
fn regex_numbers() {
    basic_test("((asdf asdf)) [[243 m] grep] map", "v[gen (\n    0: v[gen]\n)]");
}

#[test]
fn negative_numbers() {
    basic_test("-5 4 +; -6.5 3.2 +;", "-1\n-3.3");
}

#[test]
fn misc_lst_fns() {
    basic_test("(1 2 3) [3 =] any", ".t");
    basic_test("(1 2 3) [4 =] any", ".f");
    basic_test("(1 2 3) [0 >] all", ".t");
    basic_test("(1 2 3) [100 >] all", ".f");
    basic_test("(1 2 3) [0 >] none", ".f");
    basic_test("(1 2 3) [100 >] none", ".t");
    basic_test("(1 2 3) [0 >] notall", ".f");
    basic_test("(1 2 3) [100 >] notall", ".t");
    basic_test("(1 2 3) [2 >] first", "3");
    basic_test("(1 2 3) [100 >] first", "null");
    basic_test("4 range; dup; shift; drop; product", "6");
    basic_test(
        "(1 2 5 1 2 5 3 6) uniq",
        "v[gen (\n    0: 1\n    1: 2\n    2: 5\n    3: 3\n    4: 6\n)]",
    );
    basic_test(
        "(a b 1 b 2) uniq",
        "v[gen (\n    0: a\n    1: b\n    2: 1\n    3: 2\n)]",
    );
}

#[test]
fn return_test() {
    basic_test(": f ding println; return; ding println; ,, f;", "ding");
}

#[test]
fn sort_test() {
    basic_test(
        "(5 2 3 4 1) sort;",
        "(\n    0: 1\n    1: 2\n    2: 3\n    3: 4\n    4: 5\n)",
    );
    basic_test(
        "(5 2 3 4 1) <=> sortp;",
        "(\n    0: 1\n    1: 2\n    2: 3\n    3: 4\n    4: 5\n)",
    );
}

#[test]
fn conv_test() {
    basic_test("5 int; \"10\" int;", "5\n10");
    basic_test("5 str; \"10\" str;", "5\n10");
    basic_test("5 float; \"10\" float;", "5\n10");
}

#[test]
fn search_replace_test() {
    basic_test("asdf \"(as)(df)\" as\\2\\1df s;", "asdfasdf");
}

#[test]
fn eq_test() {
    basic_test("asdf asdf =", ".t");
}

#[test]
fn nth_bounds_test1() {
    basic_test(
        "10 range; take-all; 15 get",
        "null"
    );
}

#[test]
fn nth_bounds_test2() {
    basic_error_test(
        "10 range; take-all; 10 15 set",
        "1:27: second set argument must fall within list bounds",
    );
}

#[test]
fn dotted_set_bounds_test() {
    // Test out of bounds error with dotted field specifier
    basic_error_test(
        "((a b)) 1.0 xyz set",
        "1:18: second set argument must fall within list bounds",
    );

    // Test out of bounds error with deep nesting
    basic_error_test(
        "((a b)) 0.2 xyz set",
        "1:18: second set argument must fall within list bounds",
    );
}

#[test]
fn anon_fn_var_test() {
    basic_test(
        "3 range; [drop; x var; 3 x !; x @] map;",
        "v[gen (\n    0: 3\n    1: 3\n    2: 3\n)]",
    );
}

#[test]
fn generator_closure_test() {
    basic_test(
        "
: f
    x var;
    10 x !;
    : e
        z var;
        20 z !;
        : q x @; z @; +; 5 +; ,,
        :~ gen 0 0 drop;
            y var; 30 y !;
            begin; y @; q; +; y !; y @; yield; 0 until; ,,
        gen;
    ,,
    e; ,,

f;
dup; shift; println;
dup; shift; println;
dup; shift; println;
drop;
    ",
        "65\n100\n135",
    );
}

#[test]
fn anon_fn_test() {
    basic_test(
        "
: f
    x var;
    10 x !;
    [x @; 20 +;] ,,

f;
funcall;
    ",
        "30",
    );
}

#[test]
fn bool_test() {
    basic_test(".t if; 1 else; 2 then;", "1");
    basic_test(".f if; 1 else; 2 then;", "2");
}

#[test]
fn json_bool_test() {
    basic_test("\"[true, false]\" from-json; to-json", "[true,false]");
}

#[test]
fn comment_test() {
    basic_test(
        "
# A function.
: f 100 ,,
f;
",
        "100",
    );
    basic_test("mystring#allgood", "mystring#allgood");
}

#[test]
fn clone_test() {
    basic_test(
        "3 range; take-all; dup; clone; shift;",
        "(\n    0: 0\n    1: 1\n    2: 2\n)\n0",
    );
    basic_test(
        "3 range; dup; clone; take-all; swap; take-all; ++; '-' join;",
        "0-1-2-0-1-2",
    );
    basic_test("h(1 2) keys; dup; clone; 0 get; swap; 0 get; ++", "11");
    basic_test("h(1 2) values; dup; clone; 0 get; swap; 0 get; ++", "22");
}

#[test]
fn date_test() {
    basic_test("now; now; =", ".f");
    basic_test("date; date; =", ".f");
    basic_test("now; now; <", ".t");
    basic_test("now; now; >", ".f");
    basic_test("now; to-epoch; \\d+ m;", ".t");
    basic_test(
        "now; dup; '%F %T' strftime; swap; to-epoch; from-epoch; '%F %T' strftime; =",
        ".t",
    );
    basic_test(
        "1664280627 from-epoch; '%F %T' strftime",
        "\"2022-09-27 12:10:27\"",
    );
    basic_test("now; dup; '%F %T' strftime; swap; Australia/Brisbane set-tz; UTC set-tz; '%F %T' strftime; =",
               ".t");
    basic_test(
        "'2022-09-27 12:10:27' '%F %T' strptime; to-epoch;",
        "1664280627",
    );
    basic_test(
        "'2022-09-27 22:10:27' '%F %T' Australia/Brisbane strptimez; to-epoch;",
        "1664280627",
    );
    basic_test(
        "'2022' '%Y' Australia/Brisbane strptimez; '%F %T %z' strftime;",
        "\"2022-01-01 00:00:00 +1000\"",
    );

    basic_test("'2022-09-27' '%F' strptime; '%F' strftime;", "2022-09-27");
    basic_test(
        "'2022-09-27' '%F' strptime; '%F %T' strftime;",
        "\"2022-09-27 00:00:00\"",
    );
    basic_test(
        "'02' '%H' strptime; '%F %T' strftime;",
        "\"1970-01-01 02:00:00\"",
    );
    basic_test(
        "'02 +10:00' '%H %z' strptime; '%F %T %z' strftime;",
        "\"1970-01-01 02:00:00 +1000\"",
    );

    basic_test("\"2000-01-01 00:00:00\" \"%F %T\" Asia/Vladivostok strptimez; \"2000-01-01 00:00:00 +1000\" \"%F %T %z\" strptime; =",
               ".t");
    basic_test("\"2000-01-01 00:00:00\" \"%F %T\" Asia/Vladivostok strptimez; \"2000-01-01 00:00:00 +1000\" \"%F %T %z\" strptime; <",
               ".f");
    basic_test("\"2000-02-01 00:00:00\" \"%F %T\" Asia/Vladivostok strptimez; \"2000-01-01 00:00:00 +1000\" \"%F %T %z\" strptime; >",
               ".t");
}

#[test]
fn ip_test() {
    basic_test("1.0.0.0/24 ip", "v[ip 1.0.0.0/24]");
    basic_test("16777216 4 ip.from-int; str", "1.0.0.0");
    basic_test("1.0.0.0/24 ip; ip.addr", "1.0.0.0");
    basic_test("3.1.0.0/16 ip; ip.len", "16");
    basic_test("0.0.0.0/0 ip; ip.addr-int", "0");
    basic_test("16.0.0.0/7 ip; ip.last-addr", "17.255.255.255");
    basic_test("16.0.0.0/7 ip; ip.last-addr-int", "301989887");
    basic_test("1.0.0.0/24 ip; ip.size", "256");
    basic_test("1.0.0.0/24 ip; ip.version", "4");
    basic_test("1.0.0.0/24 ip; str", "1.0.0.0/24");

    basic_test("::/128 ip", "v[ip ::]");
    basic_test("10000000000 6 ip.from-int; str", "::2:540b:e400");
    basic_test("31CC::/64 ip; ip.addr", "31cc::");
    basic_test("305F:305F::/32 ip; ip.len", "32");
    basic_test("::2:540b:e400 ip; ip.addr-int", "10000000000");
    basic_test(
        "3000::/16 ip; ip.last-addr",
        "3000:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
    );
    basic_test(
        "3000::/16 ip; ip.last-addr-int",
        "63808136094534496727011269389785759743",
    );
    basic_test("::/112 ip; ip.size", "65536");
    basic_test(":: ip; ip.version", "6");
    basic_test("ABCD::/32 ip; str", "abcd::/32");

    basic_test("1.0.0.0-1.0.0.255 ip", "v[ip 1.0.0.0-1.0.0.255]");
    basic_test("1.0.0.0-1.0.0.255 ip; ip.addr", "1.0.0.0");
    basic_test("3.1.0.0-3.1.255.255 ip; ip.len", "16");
    basic_test("0.0.0.0-255.255.255.255 ip; ip.addr-int", "0");
    basic_test("16.0.0.0-17.255.255.255 ip; ip.last-addr", "17.255.255.255");
    basic_test("16.0.0.0-17.255.255.255 ip; ip.last-addr-int", "301989887");
    basic_test("1.0.0.0-1.0.0.255 ip; ip.size", "256");
    basic_test("1.0.0.0-1.0.0.255 ip; ip.version", "4");
    basic_test("1.0.0.0-1.0.0.255 ip; str", "1.0.0.0-1.0.0.255");

    basic_test("31CC::-31CC::ffff:ffff:ffff:ffff ip; ip.addr", "31cc::");
    basic_test(
        "305F:305F::-305F:305F:ffff:ffff:ffff:ffff:ffff:ffff ip; ip.len",
        "32",
    );
    basic_test("::2:540b:e400 ip; ip.addr-int", "10000000000");
    basic_test(
        "3000::-3000:ffff:ffff:ffff:ffff:ffff:ffff:ffff ip; ip.last-addr",
        "3000:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
    );
    basic_test(
        "3000::-3000:ffff:ffff:ffff:ffff:ffff:ffff:ffff ip; ip.last-addr-int",
        "63808136094534496727011269389785759743",
    );
    basic_test("::/112 ip; ip.size", "65536");
    basic_test(":: ip; ip.version", "6");
    basic_test(
        "ABCD::-ABCD:0000:ffff:ffff:ffff:ffff:ffff:ffff ip; str",
        "abcd::-abcd:0:ffff:ffff:ffff:ffff:ffff:ffff",
    );
}

#[test]
fn ipset_test() {
    basic_test(
        "0.0.0.0-1.0.0.0 ip; ip.prefixes; str map;",
        "v[gen (\n    0: 0.0.0.0/8\n    1: 1.0.0.0\n)]",
    );
    basic_test(
        "0.0.0.0-1.0.0.0 ips; take-all; str map;",
        "v[gen (\n    0: 0.0.0.0/8\n    1: 1.0.0.0\n)]",
    );
    basic_test("::-FFFF:: ip; ip.prefixes; str map;", "v[gen (\n    0: ::/1\n    1: 8000::/2\n    2: c000::/3\n    3: e000::/4\n    4: f000::/5\n    5: f800::/6\n    6: fc00::/7\n    7: fe00::/8\n    8: ff00::/9\n    9: ff80::/10\n    10: ffc0::/11\n    11: ffe0::/12\n    12: fff0::/13\n    13: fff8::/14\n    14: fffc::/15\n    15: fffe::/16\n    16: ffff::\n)]");
    basic_test("::-FFFF:: ips; take-all; str map;", "v[gen (\n    0: ::/1\n    1: 8000::/2\n    2: c000::/3\n    3: e000::/4\n    4: f000::/5\n    5: f800::/6\n    6: fc00::/7\n    7: fe00::/8\n    8: ff00::/9\n    9: ff80::/10\n    10: ffc0::/11\n    11: ffe0::/12\n    12: fff0::/13\n    13: fff8::/14\n    14: fffc::/15\n    15: fffe::/16\n    16: ffff::\n)]");

    basic_test(
        "1.0.0.0/8 ip; ip.prefixes; str map;",
        "v[gen (\n    0: 1.0.0.0/8\n)]",
    );
    basic_test("0.0.0.251-0.0.5.16 ip; ip.prefixes; str map;",
               "v[gen (\n    0: 0.0.0.251\n    1: 0.0.0.252/30\n    2: 0.0.1.0/24\n    3: 0.0.2.0/23\n    4: 0.0.4.0/24\n    5: 0.0.5.0/28\n    6: 0.0.5.16\n)]");
    basic_test("::/120 ip; ip.prefixes; str map;", "v[gen (\n    0: ::/120\n)]");
    basic_test("1:0:0:0:0:0:0:1-1:0:0:0:0:0:0:8000 ip; ip.prefixes; str map;",
               "v[gen (\n    0: 1::1\n    1: 1::2/127\n    2: 1::4/126\n    3: 1::8/125\n    4: 1::10/124\n    5: 1::20/123\n    6: 1::40/122\n    7: 1::80/121\n    8: 1::100/120\n    9: 1::200/119\n    10: 1::400/118\n    11: 1::800/117\n    12: 1::1000/116\n    13: 1::2000/115\n    14: 1::4000/114\n    15: 1::8000\n)]");

    basic_test("(0.0.0.0/8 1.0.0.0/8) ips; str", "0.0.0.0/7");
    basic_test("(:: ::1) ips; str", "::/127");
    basic_test("(::) ips; ::1 ips; union; str", "::/127");
    basic_test(
        "1.0.0.0-1.255.255.255 ips; 1.128.0.0-2.255.255.255 ips; isect; str",
        "1.128.0.0/9",
    );
    basic_test(
        "1.0.0.0-1.255.255.255 ips; 1.128.0.0-2.255.255.255 ips; diff; str",
        "1.0.0.0/9",
    );
    basic_test(
        "1.0.0.0-1.255.255.255 ips; 1.128.0.0-2.255.255.255 ips; symdiff; str",
        "1.0.0.0/9,2.0.0.0/8",
    );
    basic_test(
        "1.0.0.0-1.255.255.255 ips; take-all; str map",
        "v[gen (\n    0: 1.0.0.0/8\n)]",
    );
    basic_test("1.0.0.0-1.255.255.255 ips; dup; =;", ".t");
    basic_test(
        "1.0.0.0-255.255.255.255 ips; take-all; shift; str;",
        "1.0.0.0/8",
    );
}

#[test]
fn set_test() {
    basic_test("s(1 2 3) 4 push;", "s(\n    1\n    2\n    3\n    4\n)");
    basic_test(
        "s(1 2 3) s(2 3 4) union;",
        "s(\n    1\n    2\n    3\n    4\n)",
    );
    basic_test("s(1 2 3) s(2 3 4) isect;", "s(\n    2\n    3\n)");
    basic_test("s(1 2 3) s(2 3 4) diff;", "s(\n    1\n)");
    basic_test("s(1 2 3) s(2 3 4) symdiff;", "s(\n    1\n    4\n)");
    basic_test("s(1 2 3) dup; shift;", "s(\n    2\n    3\n)\n1");
}

#[test]
fn nested_set_test() {
    // Test that nested sets display without element indices
    basic_test_no_rt("(s(1 2) s(3 4))", "(\n    0: s(\n        1\n        2\n    )\n    1: s(\n        3\n        4\n    )\n)");
    // Test deeply nested sets
    basic_test_no_rt("((s(1 2)))", "(\n    0: (\n        0: s(\n            1\n            2\n        )\n    )\n)");
    // Test single nested set
    basic_test_no_rt("(s(1))", "(\n    0: s(\n        1\n    )\n)");
}

#[test]
fn predicate_test() {
    basic_test(".t is-bool;", ".t");
    basic_test(".f is-bool;", ".t");
    basic_test("100 is-bool;", ".f");

    basic_test("1000 is-int;", ".t");
    basic_test("0 is-int;", ".t");
    basic_test("10.0 is-int;", ".f");
    basic_test("10000000000000000000000000000000000 is-int;", ".f");

    basic_test("1000 is-bigint;", ".f");
    basic_test("10000000000000000000000000000000000 is-bigint;", ".t");

    basic_test("1000 is-str;", ".f");
    basic_test("\"1000\" is-str;", ".t");
    basic_test("asdf is-str;", ".t");
    basic_test("s(1 2 3) is-str;", ".f");

    basic_test("1 is-float;", ".f");
    basic_test("1.0 float; is-float;", ".t");
    basic_test("asdf is-float;", ".f");
    basic_test("\"1.0\" is-float;", ".f");
}

#[test]
fn bigint_conversion_test() {
    basic_test("1 bigint;", "1");
    basic_test(
        "1000000000000000000000000 bigint;",
        "1000000000000000000000000",
    );
    basic_test("asdf bigint;", "null");
}

#[test]
fn chr_test() {
    basic_test("100 chr;", "d");
    basic_test("100 bigint; chr;", "d");
    basic_error_test("-100 bigint; chr", "1:14: chr argument must be u32 integer");
}

#[test]
fn ord_test() {
    basic_test("d ord;", "100");
    basic_test("千 ord;", "21315");
    basic_error_test(
        "asdf ord;",
        "1:6: ord argument must be one character in length",
    );
}

#[test]
fn hex_test() {
    basic_test("5353 unhex;", "21331");
    basic_test("5353 unhex; hex;", "5353");
    basic_test("5353 unhex; hex; unhex", "21331");
    basic_test("0x5353 unhex;", "21331");
    basic_test("0x5353535353535353 unhex;", "6004234345560363859");
    basic_error_test("asdf unhex;", "1:6: unhex argument must be hexadecimal string");
}

#[test]
fn oct_test() {
    basic_test("777 unoct;", "511");
    basic_test("777 unoct; oct;", "777");
}

#[test]
fn lc_test() {
    basic_test("AsDf lc;", "asdf");
    basic_error_test("[] lc;", "1:4: lc argument must be string");
}

#[test]
fn lcfirst_test() {
    basic_test("'' lcfirst;", "\"\"");
    basic_test("AsDf lcfirst;", "asDf");
    basic_error_test("[] lcfirst;", "1:4: lcfirst argument must be string");
}

#[test]
fn uc_test() {
    basic_test("AsDf uc;", "ASDF");
    basic_error_test("[] uc;", "1:4: uc argument must be string");
}

#[test]
fn ucfirst_test() {
    basic_test("'' ucfirst;", "\"\"");
    basic_test("asDf ucfirst;", "AsDf");
    basic_error_test("[] ucfirst;", "1:4: ucfirst argument must be string");
}

#[test]
fn reverse_test() {
    basic_test("(1 2 3) reverse;", "(\n    0: 3\n    1: 2\n    2: 1\n)");
    basic_test("asdf reverse;", "fdsa");
}

#[test]
fn sqrt_test() {
    basic_test("100 sqrt;", "10");
    basic_test("100.0 sqrt;", "10");
    basic_test("1 sqrt;", "1");
}

#[test]
fn exp_test() {
    basic_test("2 2 **;", "4");
    basic_test("100000000000000 50 **;", "10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000");
    basic_test("\"100\" \"2.0\" **;", "10000");
}

#[test]
fn abs_test() {
    basic_test("-100 abs;", "100");
    basic_test("-100.50 abs;", "100.5");
    basic_test("-10000000000000 abs;", "10000000000000");
}

#[test]
fn len_test() {
    basic_test("asdf len;", "4");
    basic_test("(1 2 3) len;", "3");
    basic_test("s(1 2 3) len;", "3");
    basic_test("h(1 2 3 4) len;", "2");
    basic_test("10 range; count;", "10");

    basic_test("\"\" empty;", ".t");
    basic_test("(1 2 3) empty;", ".f");
    basic_test("s() empty;", ".t");
    basic_test("h(1 2 3 4) empty;", ".f");
    basic_test("10 range; count; 0 =", ".f");
}

#[test]
fn delete_test() {
    basic_test("h(1 2 3 4) dup; 1 delete;", "h(\n    \"3\": 4\n)");
}

#[test]
fn exists_test() {
    basic_test("s(1 2 3 4) 2 exists;", ".t");
}

#[cfg(target_os = "macos")]
#[test]
fn chmod_test() {
    basic_test(
        "() asdf f>; asdf 700 unoct; chmod; {stat -f '%p' asdf}; shift; chomp; 700 m; asdf rm",
        ".t",
    );
}

#[cfg(not(target_os = "macos"))]
#[test]
fn chmod_test() {
    basic_test(
        "() asdf f>; asdf 700 unoct; chmod; {stat -c '%a' asdf}; shift; chomp; 700 m; asdf rm",
        ".t",
    );
}

#[test]
fn stat_test() {
    basic_test("{rm -f asdf}; take-all; drop; {rm -f temp}; take-all; drop; Cargo.toml temp cp; {ln -s temp asdf}; take-all; drop; asdf stat; size get; 500 >; asdf lstat; size get; 100 <; and; {rm -f asdf}; take-all; drop; {rm -f temp}; take-all; drop;", ".t");
}

#[test]
fn mv_test() {
    basic_test("
mvtest touch;
mvtest mvtest2 rename;
mvtest2 mvtest mv;
mvtest stat;
size get; 0 =;
{rm -f mvtest};
take-all;
{rm -f mvtest2};
take-all;
drop;
drop;", ".t");
}

#[test]
fn dir_test() {
    basic_test("dirtest mkdir; dirtest rmdir; .t", ".t");
}

#[test]
fn lsft_rsft_tests() {
    basic_test("1 1 <<;", "2");
    basic_test("1 31 <<;", "2147483648");
    basic_test("1 32 <<;", "4294967296");
    basic_test("1 33 <<;", "8589934592");
    basic_test("200 2 <<;", "800");
    basic_test("11111111111111 11 <<;", "22755555555555328");

    basic_test("1 1 >>;", "0");
    basic_test("500 3 >>;", "62");
}

#[test]
fn bitwise_tests() {
    basic_test("99 50 ||;", "115");
    basic_test("10 10 ||;", "10");
    basic_test("99 50 ^;", "81");
    basic_test("10 10 ^;", "0");
    basic_test("99 50 &;", "34");
    basic_test("10 10 &;", "10");
}

#[test]
fn stdout_stderr_tests() {
    basic_test("{./test-misc/test.sh}; count; 25 =", ".t");

    basic_test("{./test-misc/test.sh}/o; count; 25 =", ".t");
    basic_test("{./test-misc/test.sh}/o; [output m] all", ".t");
    basic_test("{./test-misc/test.sh}/o; [error m; not] all", ".t");

    basic_test("{./test-misc/test.sh}/e; count; 25 =", ".t");
    basic_test("{./test-misc/test.sh}/e; [output m; not] all", ".t");
    basic_test("{./test-misc/test.sh}/e; [error m] all", ".t");

    basic_test("{./test-misc/test.sh}/oe; count; 50 =", ".t");
    basic_test("{./test-misc/test.sh}/oe; [output m] grep; count", "25");
    basic_test("{./test-misc/test.sh}/oe; [error m] grep; count", "25");

    basic_test("{./test-misc/test.sh}/c; [0 get; 1 =] grep; count", "25");
    basic_test("{./test-misc/test.sh}/c; [0 get; 2 =] grep; count", "25");
    basic_test("{./test-misc/test.sh}/c; count;", "50");
    basic_test("{./test-misc/test.sh}/c; [0 get; 1 =] grep; [1 get] map; [output m] all", ".t");
    basic_test("{./test-misc/test.sh}/c; [0 get; 2 =] grep; [1 get] map; [error  m] all", ".t");
}

#[test]
fn append_generator_tests() {
    basic_test("2 range; 2 range; ++; 2 range; ++; '' join", "010101");
}

#[test]
fn env_tests() {
    basic_test("cosh_key cosh_value setenv; cosh_key getenv", "cosh_value");
    basic_test(
        "cosh_key cosh_value setenv; env; cosh_key get",
        "cosh_value",
    );
}

#[test]
fn regex_modifier_tests() {
    basic_test("asdf asdf m", ".t");
    basic_test("asdf asdf/i m", ".t");
    basic_test("asdF asdf/i m", ".t");
    basic_test("asdF asdf m", ".f");

    basic_test("\"asdf\\nasdf\" asdf.asdf m", ".f");
    basic_test("\"asdf\\nasdf\" asdf.asdf/s m", ".t");

    basic_test("\"asdf\\nasdf\" ^asdf.asdf$/s m", ".t");
    basic_test("\"asdf\\nasdf\" ^asdf$.^asdf$/s m", ".f");
    basic_test("\"asdf\\nasdf\" ^asdf$.^asdf$/sm m", ".t");

    basic_test("asdf_asdf_asdf asdf c", "(\n    0: asdf\n)");
    basic_test(
        "asdf_asdf_asdf asdf/g c; () ++ foldl",
        "v[multi-gen (\n    0: asdf\n    1: asdf\n    2: asdf\n)]",
    );
    basic_test(
        "asDf_aSdf_asdF asdf/ig c; () ++ foldl",
        "v[multi-gen (\n    0: asDf\n    1: aSdf\n    2: asdF\n)]",
    );
}

#[test]
fn regex_escape_tests() {
    basic_test("asdf asdf m", ".t");
    basic_test("asdf asdf\\/asdf m", ".f");
    basic_test("asdf/asdf asdf\\/asdf m", ".t");
    basic_test("asdf/asdF asdf\\/asdf m", ".f");
    basic_test("asdf/asdF asdf\\/asdf/i m", ".t");
}

#[test]
fn xml_ns_test() {
    basic_test(
        "test-misc/test.xml f<; '' join; from-xml; namespaces get; 0 get; name get;",
        "myns",
    );
    basic_test(
        "test-misc/test.xml f<; '' join; from-xml; key get;",
        "myns:top",
    );
    basic_test(
        "test-misc/test.xml f<; '' join; from-xml; value get; 1 get; namespaces get",
        "null",
    );
    basic_test(
        "test-misc/test.xml f<; '' join; from-xml; to-xml; xmlns:myns m",
        ".t",
    );
    basic_test(
        "test-misc/test.xml f<; '' join; from-xml; to-xml; myns:middle m",
        ".t",
    );
    basic_test(
        "test-misc/test.xml f<; '' join; from-xml; to-xml; myns:top m",
        ".t",
    );
    basic_test(
        "test-misc/test.xml f<; '' join; from-xml; to-xml; from-xml; to-xml; xmlns:myns m",
        ".t",
    );
    basic_test(
        "test-misc/test-default.xml f<; '' join; from-xml; to-xml; <middle> m",
        ".t",
    );
    basic_test(
        "test-misc/test-default.xml f<; from-xml; to-xml; <middle> m",
        ".t",
    );
}

#[test]
fn ips_gen_test() {
    basic_test(
        "test-misc/ipv4-data f<; chomp map; ips; str",
        "1.0.0.0/24,2.0.0.0/24",
    );
}

#[test]
fn tab_test() {
    basic_test(
        "asdf\\tqwer\\tzxcv \\t split",
        "(\n    0: asdf\n    1: qwer\n    2: zxcv\n)",
    );
}

#[test]
fn regex_escaping_test() {
    basic_test("\\\\n \\\\ p s", "pn");
    basic_test("10 \\d/g 3 s", "33");
    basic_test("\\\\d \\\\d 5 s", "5");
}

#[test]
fn cmp_test() {
    basic_test("100 150 <=>", "-1");
    basic_test("100 100 <=>", "0");
    basic_test("150 100 <=>", "1");
}

#[test]
fn fmt_test() {
    basic_test("1 2 \"{} {}\" fmt", "\"2 1\"");
    basic_test("1 2 \"{0} {1}\" fmt; nip; nip;", "\"2 1\"");
}

#[test]
fn pairwise_test() {
    basic_test(
        "3 range; 3 range; + pairwise; take-all;",
        "(\n    0: 0\n    1: 2\n    2: 4\n)",
    );
}

#[test]
fn slide_test() {
    basic_test(
        "4 range; ++ slide; take-all;",
        "(\n    0: 01\n    1: 12\n    2: 23\n)",
    );
}

#[test]
fn before_test() {
    basic_test(
        "5 range; [2 >] before; take-all;",
        "(\n    0: 0\n    1: 1\n    2: 2\n)",
    );
}

#[test]
fn after_test() {
    basic_test("5 range; [2 >] after; take-all;", "(\n    0: 4\n)");
}

#[test]
fn newline_command_test() {
    basic_test(
        "{./test-misc/newline.sh}; count",
        "2"
    );
    basic_test(
        "{./test-misc/newline.sh}/e; count",
        "2"
    );
}

#[test]
fn exec_test() {
    basic_test(
        "'ls doc/all.md' exec; drop",
        "doc/all.md"
    );
}

#[test]
fn cmd_test() {
    basic_test(
        "'ls doc/all.md' cmd; take-all",
        "(\n    0: \"doc/all.md\\n\"\n)"
    );
}

#[test]
fn capture_test() {
    basic_test(
        "name=al \"name=(.*)$\" c",
        "(\n    0: name=al\n    1: al\n)"
    );

    basic_test(
        "name=al,name=jim \"name=([a-zA-z]+)/g\" c; () ++ foldl",
        "v[multi-gen (\n    0: name=al\n    1: al\n    2: name=jim\n    3: jim\n)]"
    );
}

#[test]
fn byte_test() {
    basic_test("48 byte", "0x30");
    basic_test("10 range; [48 +; byte] map; str;", "0123456789");
}

#[test]
fn read_test() {
    basic_test(
        "
test-data/readlines r open; 1024 read; str;
5 range; [drop; \"0123456789\n\"] map; '' join;
=
", ".t");

    basic_test(
        "
test-data/readlines r open; fh var; fh !;
() lst var; lst !;
begin;
    lst @; fh @; 1 read; dup; is-null; if;
        drop;
        drop;
        leave;
    then;
    ++; lst !;
    .f until;
lst @; str;
5 range; [drop; \"0123456789\n\"] map; '' join;
=
", ".t");

    basic_test(
        "
test-data/readlines r open; fh var; fh !;
() lst var; lst !;
begin;
    lst @; fh @; 8 read; dup; is-null; if;
        drop;
        drop;
        leave;
    then;
    ++; lst !;
    .f until;
lst @; str;
5 range; [drop; \"0123456789\n\"] map; '' join;
=
", ".t");

    basic_test(
        "
test-data/readlines r open; fh var; fh !;
fh @; 5 read; str; \"01234\" =;
fh @; readline; \"56789\n\" =;
fh @; 3 read; str; \"012\" =;
fh @; readline; \"3456789\n\" =;
fh @; readline; \"0123456789\n\" =;
fh @; 500 read; str;
2 range; [drop; \"0123456789\n\"] map; '' join; =;
", ".t\n.t\n.t\n.t\n.t\n.t");
}

#[test]
fn write_test() {
    basic_test(
        "
test-data/cert.der b<; output-file b>;
output-file b<;        int map; '' join;
test-data/cert.der b<; int map; '' join;
output-file rm;
=;
", ".t");
}

#[test]
fn byte_file_test() {
    basic_test(
        "
{cat test-data/cert.der}/b; output-file b>;
output-file b<;        int map; '' join;
test-data/cert.der b<; int map; '' join;
output-file rm;
=;
", ".t");
}

#[test]
fn remainder_test() {
    basic_test("100 6 %", "4");
    basic_test("-21 4 %", "-1");
    basic_test("10000000000000000000 101 %", "91");
}

#[test]
fn import_var_test() {
    basic_test("test-data/test.ch import; nfn; nfn;", "101\n102");
}

#[test]
fn reify_test() {
    basic_test("100 r", "100");
    basic_test("(1 2 3) r", "(\n    0: 1\n    1: 2\n    2: 3\n)");
    basic_test("3 range; [drop; 3 range] map; r;", "(\n    0: (\n        0: 0\n        1: 1\n        2: 2\n    )\n    1: (\n        0: 0\n        1: 1\n        2: 2\n    )\n    2: (\n        0: 0\n        1: 1\n        2: 2\n    )\n)");
}

#[test]
fn get_clone_test() {
    basic_test("5 range; v var; v !; v @@; count; v @@; count; +", "10");
}

#[test]
fn list_generator_append_test() {
    basic_test("(1 2 3) 3 range; ++",
               "v[multi-gen (\n    0: 1\n    1: 2\n    2: 3\n    3: 0\n    4: 1\n    5: 2\n)]");
    basic_test("3 range; (1 2 3) ++",
               "v[multi-gen (\n    0: 0\n    1: 1\n    2: 2\n    3: 1\n    4: 2\n    5: 3\n)]");
}

#[test]
fn no_zombies() {
    basic_test(
        "
: zs ps; [status get; Zombie =] grep; [name get; sleep|cosh m] grep; [pid get] map; s() swap; push for; ,,
zs; {sleep 1}; drop; zs; swap; diff;
", "s()");
    basic_test(
        "
: zs ps; [status get; Zombie =] grep; [name get; sort|cosh m] grep; [pid get] map; s() swap; push for; ,,
zs; 10 range; {sort -r} |; take-all; drop; zs; swap; diff;
", "s()");
}

#[test]
fn dir_open_error() {
    basic_error_test("eg r open", "1:6: unable to open file: is a directory");
}

#[test]
fn ipset_clone() {
    basic_test("103.0.0.0/8 ips; dup; clone; ++; count;", "2");
}

#[test]
fn mg_self_append() {
    basic_error_test("(0) dup; clone; ++; dup; clone; ++;",
                     "1:34: ++ cannot be used to append generator to itself");
}

#[test]
fn basic_pmap() {
    basic_test("10 range; [1 rand; sleep] 10 pmapn; sum", "45");
}

#[test]
fn cg_datetime_ot() {
    basic_test("2 range; [drop; \"2023-01-01 00:00:00\" \"%F %T\" strptime] pmap;",
               "v[channel-gen (\n    0: v[datetime 2023-01-01 00:00:00 +00:00]\n    1: v[datetime 2023-01-01 00:00:00 +00:00]\n)]");
}

#[test]
fn cg_datetime_nt() {
    basic_test("2 range; [drop; \"2023-01-01 00:00:00\" \"%F %T\" Australia/Brisbane strptimez] pmap;",
               "v[channel-gen (\n    0: v[datetime 2023-01-01 00:00:00 AEST]\n    1: v[datetime 2023-01-01 00:00:00 AEST]\n)]");
}

#[test]
fn rand_test() {
    basic_error_test("0 rand;",
                     "1:3: rand argument must be positive number");
    basic_error_test("-10 rand;",
                     "1:5: rand argument must be positive number");
}

#[test]
fn invalid_strftime_test() {
    basic_error_test("date; \"%T %N\" strftime;",
                     "1:15: second strftime argument is invalid");
}

#[test]
fn env_scope_test() {
    basic_test("env; TEST_VAR get; {TEST_VAR=1234 true}; r; env; TEST_VAR get",
               "null\n()\nnull");
}

#[test]
fn m_test() {
    basic_test("1 2 2 mlist;",
               "(\n    0: 1\n    1: 2\n)");
    basic_test("1 2 2 mset;",
               "s(\n    1\n    2\n)");
    basic_test("1 2 3 4 2 mhash;",
               "h(\n    \"1\": 2\n    \"3\": 4\n)");
}

#[test]
fn shift_all_test() {
    basic_test("10 range; shift-all; 10 mlist; sum", "45");
}

#[test]
fn to_dir_test() {
    basic_test(
        "
tempdir; td var; td !; file touch; file td @; cp; td @; ls; count;
td @; ls; rm for; td @; rmdir; file rm;
", "1");
    basic_test(
        "
tempdir; td var; td !; file touch; file td @; mv; td @; ls; count;
td @; ls; rm for; td @; rmdir;
", "1");
    basic_test(
        "
tempdir; td var; td !; file touch; file td @; link; td @; ls; count;
td @; ls; rm for; td @; rmdir; file rm;
", "1");
}

#[test]
fn space_escape_test() {
    basic_test(
        "
mydir var; cwd; mydir !;
tempdir; td var; td !; td @; cd;
my\\ dir mkdir; my\\ dir cd; .. cd; my\\ dir/qwer touch;
'my dir' ls; count; td @; cd; my\\ dir/qwer rm; . ls; rmdir for;
mydir @; cd;
td @; rmdir;
", "1");
}

#[test]
fn chain_get() {
    basic_test("h(1 2 3 h(4 5)) 3.4 get", "5");
    basic_test("h(1 (0 1 2) 3 h(4 5)) 1.2 get", "2");
    basic_test("h(1 (0 1 2 h(a 7 b 9)) 3 h(4 5)) 1.3.b get", "9");
    basic_test("h(1 h(a 1 b (7 9)) 3 h(4 5)) 1.b.1 get", "9");
    basic_test("h(a (0 1 2 h(a 7 b 9)) 3 h(4 5)) a.3.a get", "7");
    basic_test("((0 1) (2 3)) 1.1 get;", "3");
}

#[test]
fn hash_list_retrieval() {
    basic_test("h(1 2 3 h(4 5)) (1 3) get", "(\n    0: 2\n    1: h(\n        \"4\": 5\n    )\n)");
}

#[test]
fn is_file() {
    basic_test("README.md is-file", ".t");
    basic_test("src is-file", ".f");
}

#[test]
fn is_dir() {
    basic_test("README.md is-dir", ".f");
    basic_test("src is-dir", ".t");
}

#[test]
fn rmf() {
    basic_test("asdf touch; asdf rm; asdf rmf; .t", ".t");
}

#[test]
fn rmrf() {
    basic_test("asdfasdf rmrf; asdfasdf mkdir; asdfasdf/asdf touch; asdfasdf rmrf; asdfasdf is-dir", ".f");
}

#[test]
fn copy_dir() {
    basic_test("
qwerqwer rmrf;
asdfasdf rmrf;
asdfasdf mkdir; asdfasdf/asdf touch;
asdfasdf qwerqwer cp;
qwerqwer/asdf rm; qwerqwer rmdir;
asdfasdf qwerqwer mv;
qwerqwer/asdf rm;
qwerqwer rmdir;
.t", ".t");
}

#[test]
fn ifconfig() {
    /* Possibly not a safe assumption in all test environments. */
    basic_test("ifconfig; len; 0 >", ".t");
}

#[test]
fn pgrep() {
    basic_test("10 range; [5 <] 10 pgrepn; sort; , join",
               "0,1,2,3,4");
}

#[test]
fn pmap_empty_stack() {
    basic_test("10 range; drop map",  "v[gen]");
    basic_test("10 range; drop pmap", "v[channel-gen]");
}

#[test]
fn inner_fn_delayed() {
    basic_test("
: testfn
    thing var; 100 thing !;
    (1) [ thing2 var; thing2 !; thing2 @ ] map;
    ,,

testfn; testfn; ++; r; sum", "2");
}

#[test]
fn anon_fn2_test() {
    basic_test(
        "
: f
    x var;
    10 x !;
    [y var; 10 y !; x @; 20 +;] ,,

f;
funcall;
    ",
        "30",
    );
}

#[test]
fn varm_test() {
    basic_test("a varm; 100 a !; a varm; 100 a !; a @", "100");
    basic_error_test(
        "a var; a varm",
        "1:10: variable has already been declared with var in this scope"
    );
    basic_error_test(
        "a varm; a var",
        "1:11: variable has already been declared in this scope"
    );
    basic_error_test(
        "[a varm; 1]",
        "1:4: varm may only be used at the top level"
    );
}

#[test]
fn var_set_test() {
    // Test basic var! functionality
    basic_test_no_rt("10 v var!; v @", "10");

    // Test var! is equivalent to var; !
    basic_test_no_rt("x var; 20 x !; x @", "20");
    basic_test_no_rt("20 x var!; x @", "20");

    // Test var! cannot redeclare
    basic_error_test_no_rt(
        "10 v var!; 20 v var!",
        "1:17: variable has already been declared in this scope"
    );

    // Test var! works in sub-scopes (like var does)
    basic_test_no_rt("[10 v var!; v @] funcall", "10");
}

#[test]
fn varm_set_test() {
    // Test basic varm! functionality
    basic_test_no_rt("10 v varm!; v @", "10");

    // Test varm! is equivalent to varm; !
    basic_test_no_rt("x varm; 20 x !; x @", "20");
    basic_test_no_rt("20 x varm!; x @", "20");

    // Test varm! can redeclare
    basic_test_no_rt("10 v varm!; 20 v varm!; v @", "20");

    // Test varm! cannot redeclare var!
    basic_error_test_no_rt(
        "10 v var!; 20 v varm!",
        "1:17: variable has already been declared with var in this scope"
    );

    // Test varm! scope restriction
    basic_error_test_no_rt(
        "[10 v varm!; 1]",
        "1:7: varm! may only be used at the top level"
    );
}

#[test]
fn scope_close_test() {
    basic_error_test(",,",        "1:1: attempting to close scope at top level");
    basic_error_test("]",         "1:1: attempting to close scope at top level");
    basic_error_test("end-scope", "1:1: attempting to close scope at top level");
}

#[test]
fn basename_test() {
    basic_test("/ basename", "\"\"");
    basic_test("/asdf basename", "asdf");
    basic_test("/asdf1/asdf2 basename", "asdf2");
    basic_test("/asdf1/asdf2/ basename", "asdf2");
}

#[test]
fn dirname_test() {
    basic_test("/ dirname", "/");
    basic_test("/asdf dirname", "/");
    basic_test("/asdf1/asdf2 dirname", "/asdf1");
    basic_test("/asdf1/asdf2/ dirname", "/asdf1");
}

#[test]
fn escaped_braces_test() {
    basic_test("
{grep -ri \"\\{\" src}; r; len;
{grep -ri \"\\}\" src}; r; len;
{grep -ri \"\\{\\}\" src}; r; len; +; +; 100 >;", ".t"
    )
}

#[test]
fn yaml_test() {
    basic_test("test-data/yaml1.yml f<; from-yaml; str get", "asdf");
    basic_test("test-data/yaml1.yml f<; from-yaml; int get", "1");
    basic_test("test-data/yaml1.yml f<; from-yaml; flt get", "1.1");
    basic_test("test-data/yaml1.yml f<; from-yaml; bl1 get", ".t");
    basic_test("test-data/yaml1.yml f<; from-yaml; bl2 get", ".f");
    basic_test("test-data/yaml1.yml f<; from-yaml; lst1.3 get", "asdf");
    basic_test("test-data/yaml1.yml f<; from-yaml; lst2.1.2 get", "8");
    basic_test("test-data/yaml1.yml f<; from-yaml; map1.second get", "b");

    basic_test("test-data/yaml1.yml f<; from-yaml; to-yaml; from-yaml; str get", "asdf");
    basic_test("test-data/yaml1.yml f<; from-yaml; to-yaml; from-yaml; int get", "1");
    basic_test("test-data/yaml1.yml f<; from-yaml; to-yaml; from-yaml; flt get", "1.1");
    basic_test("test-data/yaml1.yml f<; from-yaml; to-yaml; from-yaml; bl1 get", ".t");
    basic_test("test-data/yaml1.yml f<; from-yaml; to-yaml; from-yaml; bl2 get", ".f");
    basic_test("test-data/yaml1.yml f<; from-yaml; to-yaml; from-yaml; lst1.3 get", "asdf");
    basic_test("test-data/yaml1.yml f<; from-yaml; to-yaml; from-yaml; lst2.1.2 get", "8");
    basic_test("test-data/yaml1.yml f<; from-yaml; to-yaml; from-yaml; map1.second get", "b");
}

#[test]
fn ss_test() {
    basic_test("1 2 3 4 .ss; clear;", "4");
}

#[test]
fn long_json_test() {
    basic_test("test-data/long.json f<; from-json; asdf get; len", "4012");
}

#[test]
fn file_predicate_read_test() {
    basic_test("src is-r", ".t");
}

#[test]
fn file_predicate_write_test() {
    basic_test("src is-w", ".t");
}

#[test]
fn file_predicate_execute_test() {
    basic_test("src is-x", ".t");
}

#[test]
fn file_predicate_no_execute_test() {
    basic_test("tempfile; drop; dup; dup; 0 chmod; is-x; swap; rm", ".f");
}

#[test]
fn file_predicate_is_link_test() {
    basic_test(
        "
tempdir; td var; td !; file touch; file td @; link; td @; /file ++; is-link;
td @; ls; rm for; td @; rmdir; file rm;
", ".t");
}

#[test]
fn digest_test() {
    basic_test("password md5; hex", "5f4dcc3b5aa765d61d8327deb882cf99");
    basic_test("password sha1; hex", "5baa61e4c9b93f3f0682250b6cf8331b7ee68fd8");
    basic_test("password sha256; hex", "5e884898da28047151d0e56f8dc6292773603d0d6aabbdd62a11ef721d1542d8");
    basic_test("password sha512; hex", "b109f3bbbc244eb82441917ed06d618b9008dd09b3befd1b5e07394c706a8bb980b1d7785e5976ec049b46df5f1326af5a2ea6d103fd07c95385ffab0cacbc86");
}

#[test]
fn jobs_test() {
    basic_test("{sleep 2}; n var; n !; jobs; 0.complete get; jobs; 0.pid get; term kill", ".f");
    basic_test("{sleep 2}; n var; n !; jobs; len; 1 =; 3 sleep; jobs; len; 1 =; jobs; len; 0 =; and; and;", ".t");
    basic_test("(1 2) [2 sleep] 2 pmapn; n var; n !; jobs; len; 1 =; 3 sleep; jobs; len; 1 =; jobs; len; 0 =; and; and;", ".t");
}

#[test]
fn status_test() {
    basic_test("{ls}; dup; r; drop; 0.1 sleep; status", "0");
    basic_test("{ls zzzzzzz}; dup; r; drop; 0.1 sleep; status", "2");
}

#[test]
fn source_test() {
    basic_test(": plus +; ,, 1 test-data/s1.ch source; test-data/s1.ch source; 1 plus;", "4");
}

#[test]
fn overflow_test() {
    basic_test("70000 range; sum;", "2449965000");
    basic_test("70000 range; 0 - foldl;", "-2449965000");
    basic_test("20 range; dup; shift; drop; product;", "121645100408832000");
}

#[test]
fn postgres_basic_test() {
    match env::var("COSH_TEST_POSTGRES") {
        Ok(_) => {
            eprintln!("Postgres tests enabled (postgres_basic_test).");
            basic_test("
postgres password test_db COSH_TEST_POSTGRES_HOST getenv; postgresql db.conn; dbc varm; dbc !;
: runp dbc @; swap; db.prep; () db.exec; ,,
'DROP DATABASE IF EXISTS test_basic' runp; drop;
'CREATE DATABASE test_basic' runp; drop;
null dbc !;
postgres password test_basic COSH_TEST_POSTGRES_HOST getenv; postgresql db.conn; dbc varm; dbc !;
'CREATE TABLE test (id integer PRIMARY KEY)' runp; drop;
'INSERT INTO test (id) VALUES (1)' runp; drop;
'SELECT * FROM test' runp;
shift; id get; 1 =;
", ".t");
        }
        _ => {
            eprintln!("Postgres tests disabled (postgres_basic_test).");
        }
    }
}

#[test]
fn postgres_fields_test() {
    match env::var("COSH_TEST_POSTGRES") {
        Ok(_) => {
            eprintln!("Postgres tests enabled (postgres_fields_test).");
            basic_test("
postgres password test_db COSH_TEST_POSTGRES_HOST getenv; postgresql db.conn; dbc varm; dbc !;
: runp dbc @; swap; db.prep; () db.exec; ,,
'DROP DATABASE IF EXISTS test_fields' runp; drop;
'CREATE DATABASE test_fields' runp; drop;
null dbc !;
postgres password test_fields COSH_TEST_POSTGRES_HOST getenv; postgresql db.conn; dbc varm; dbc !;
'CREATE TABLE test (
    id integer PRIMARY KEY,
    fld1 bigint,
    fld2 bigserial,
    fld3 bit(8),
    fld4 bool,
    fld5 bytea,
    fld6 cidr,
    fld7 inet,
    fld8 date,
    fld9 float8,
    fld10 int,
    fld11 interval,
    fld12 json,
    fld13 macaddr,
    fld14 money,
    fld15 float4,
    fld16 uuid
)' runp; drop;
\"INSERT INTO test (
    id,
    fld1,
    fld2,
    fld3,
    fld4,
    fld5,
    fld6,
    fld7,
    fld8,
    fld9,
    fld10,
    fld11,
    fld12,
    fld13,
    fld14,
    fld15,
    fld16
) VALUES (
    1,
    1,
    1,
    B'10111011',
    true,
    '\\xDEADBEEF'::bytea,
    '127.0.0.0/8',
    '127.0.0.1/8',
    '2024-01-01',
    1.0,
    100,
    interval '1 hour',
    '{\\\"a\\\":1234}',
    '12:34:12:12:34:12',
    10.10,
    123.123,
    \'db200fca-68f1-4079-af13-d8526f3ea271\'
)\" runp; drop;
'SELECT * FROM test' runp;
drop;
.t
", ".t");
        }
        _ => {
            eprintln!("Postgres tests disabled (postgres_fields_test).");
        }
    }
}

#[test]
fn sqlite_basic_test() {
    basic_test("
tempdir; td var; td !;
td @; /sqlite-db ++; dup; touch; dbf var; dbf !;
dbf @; sqlite db.conn; dbc var; dbc !;
: runp dbc @; swap; db.prep; () db.exec; ,,
'CREATE TABLE test (id integer PRIMARY KEY)' runp; drop;
'INSERT INTO test (id) VALUES (1)' runp; drop;
'SELECT * FROM test' runp;
shift; id get; 1 =;
", ".t");
}

#[test]
fn sqlite_fields_test() {
    basic_test("
tempdir; td var; td !;
td @; /sqlite-db ++; dup; touch; dbf var; dbf !;
dbf @; sqlite db.conn; dbc var; dbc !;
: runp dbc @; swap; db.prep; () db.exec; ,,
'CREATE TABLE test (
    id integer PRIMARY KEY,
    fld1 text,
    fld2 blob,
    fld3 real,
    fld4 numeric
)' runp; drop;
'INSERT INTO test (
    id,
    fld1,
    fld2,
    fld3,
    fld4
) VALUES (
    1,
    \"asdf\",
    \"qwer\",
    1.0,
    50
)' runp; drop;
'SELECT * FROM test' runp; drop;
.t
", ".t");
}

#[test]
fn mysql_basic_test() {
    match env::var("COSH_TEST_MYSQL") {
        Ok(_) => {
            eprintln!("MySQL tests enabled (mysql_basic_test).");
            basic_test("
root password test_db COSH_TEST_MYSQL_HOST getenv; mysql db.conn; dbc varm; dbc !;
: runp dbc @; swap; db.prep; () db.exec; ,,
'DROP DATABASE IF EXISTS test_basic' runp; drop;
'CREATE DATABASE test_basic' runp; drop;
null dbc !;
root password test_basic COSH_TEST_MYSQL_HOST getenv; mysql db.conn; dbc varm; dbc !;
'CREATE TABLE test (id integer PRIMARY KEY)' runp; drop;
'INSERT INTO test (id) VALUES (1)' runp; drop;
'SELECT * FROM test' runp;
shift; id get; 1 =;
", ".t");
        }
        _ => {
            eprintln!("MySQL tests disabled (mysql_basic_test).");
        }
    }
}

#[test]
fn mysql_fields_test() {
    match env::var("COSH_TEST_MYSQL") {
        Ok(_) => {
            eprintln!("MySQL tests enabled (mysql_fields_test).");
            basic_test("
root password test_db COSH_TEST_MYSQL_HOST getenv; mysql db.conn; dbc varm; dbc !;
: runp dbc @; swap; db.prep; () db.exec; ,,
'DROP DATABASE IF EXISTS test_fields' runp; drop;
'CREATE DATABASE test_fields' runp; drop;
null dbc !;
root password test_fields COSH_TEST_MYSQL_HOST getenv; mysql db.conn; dbc varm; dbc !;
'CREATE TABLE test (
    id integer PRIMARY KEY,
    fld1 integer,
    fld2 smallint,
    fld3 decimal,
    fld4 numeric,
    fld5 float,
    fld6 real,
    fld7 double,
    fld8 date,
    fld9 time,
    fld10 datetime,
    fld11 timestamp,
    fld12 char(10),
    fld13 varchar(10),
    fld14 binary(8),
    fld15 varbinary(8),
    fld16 blob,
    fld17 text,
    fld18 enum(\"a\", \"b\", \"c\"),
    fld19 json
)' runp; drop;
dbc @;
'INSERT INTO test (
    id,
    fld1,
    fld2,
    fld3,
    fld4,
    fld5,
    fld6,
    fld7,
    fld8,
    fld9,
    fld10,
    fld11,
    fld12,
    fld13,
    fld14,
    fld15,
    fld16,
    fld17,
    fld18,
    fld19
) VALUES (
    1,
    1,
    1,
    1.0,
    50.0,
    51.0,
    52.0,
    53.0,
    \"2000-01-01\",
    \"00:00:00\",
    \"2000-01-01 00:00:00\",
    \"2000-01-01 00:00:00\",
    \"asdf\",
    \"asdf\",
    \"asdf\",
    \"asdf\",
    \"asdf\",
    \"asdf\",
    \"a\",
    ?
)' db.prep; 10 range; r; to-json; 1 mlist; db.exec; drop;
'SELECT * FROM test' runp; drop;
.t
", ".t");
        }
        _ => {
            eprintln!("MySQL tests disabled (mysql_fields_test).");
        }
    }
}

#[test]
fn sequence_test() {
    basic_test("'ls Cargo.toml && ls Cargo.toml' exec; drop",
               "Cargo.toml\nCargo.toml");
}

#[test]
fn dns_test() {
    match env::var("COSH_TEST_DNS") {
        Ok(_) => {
            basic_test(". NS dns; answer.0.rdata get; root-servers m", ".t");
            basic_test("google.com A dns; answer.0.sdata.address get; ip; str; len; 0 >", ".t");
            basic_test("google.com A dns; header.status get; NOERROR =", ".t");
            basic_test("brtiortuhbioruthbronibtoinr.com A dns; header.status get; NXDOMAIN =", ".t");
        }
        _ => {
            eprintln!("DNS tests disabled (dns_test).");
        }
    }
}

#[test]
fn lrhr_test() {
    basic_test("10 range; r; 5 [2 *] 6 lr; (5 6 7) get",
               "(\n    0: 5\n    1: 10\n    2: 7\n)");
    basic_test("h(1 2 3 4 5 6) 3 [2 *] 5 hr; (1 3 5) get",
               "(\n    0: 2\n    1: 4\n    2: 8\n)");
}

#[test]
fn redirect_test() {
    basic_test("redtest rmf; 'ls >redtest' exec; drop; redtest f<; count; 0 >; redtest rmf", ".t");
    basic_test("redtest rmf; 'ls > redtest' exec; drop; redtest f<; count; 0 >; redtest rmf", ".t");

    basic_test("redtest rmf; 'ls notexists 2>redtest' exec; drop; redtest f<; count; 0 >; redtest rmf", ".t");
    basic_test("redtest rmf; 'ls notexists 2> redtest' exec; drop; redtest f<; count; 0 >; redtest rmf", ".t");

    basic_test("redtest rmf; 'ls 2>redtest 1>/dev/null' exec; drop; redtest f<; count; 0 =; redtest rmf", ".t");
    basic_test("redtest rmf; 'ls 2> redtest 1>/dev/null' exec; drop; redtest f<; count; 0 =; redtest rmf", ".t");

    basic_test("redtest rmf; 'ls notexists 1>redtest 2>/dev/null' exec; drop; redtest f<; count; 0 =; redtest rmf", ".t");
    basic_test("redtest rmf; 'ls notexists 1> redtest 2>/dev/null' exec; drop; redtest f<; count; 0 =; redtest rmf", ".t");

    basic_test("redtest rmf; 'ls 2>redtest 1>&2' exec; drop; redtest f<; count; 0 >; redtest rmf", ".t");
    basic_test("redtest rmf; 'ls 1>redtest 2>&1' exec; drop; redtest f<; count; 0 >; redtest rmf", ".t");
    basic_test("redtest rmf; 'ls notexists 2>redtest 1>&2' exec; drop; redtest f<; count; 0 >; redtest rmf", ".t");
    basic_test("redtest rmf; 'ls notexists 1>redtest 2>&1' exec; drop; redtest f<; count; 0 >; redtest rmf", ".t");
}

#[test]
fn append_redirect_test() {
    // Test stdout append redirection with >>.
    // Create a file, append to it, then check the results.
    basic_test("'test\\n' append_test f>; 'ls -l >>append_test' exec; drop; append_test f<; count; . ls; count; 2 +; =; append_test rmf", ".t");
    basic_test("'test\\n' append_test f>; 'ls -l >> append_test' exec; drop; append_test f<; count; . ls; count; 2 +; =; append_test rmf", ".t");
    basic_test("'test\\n' append_test f>; 'ls -l 1>>append_test' exec; drop; append_test f<; count; . ls; count; 2 +; =; append_test rmf", ".t");
    basic_test("'test\\n' append_test f>; 'ls -l 1>> append_test' exec; drop; append_test f<; count; . ls; count; 2 +; =; append_test rmf", ".t");

    // Test stderr append redirection with 2>>.
    basic_test("'test\\n' append_test f>; 'ls notexists 2>>append_test' exec; drop; append_test f<; count; 2 =; append_test rmf", ".t");
    basic_test("'test\\n' append_test f>; 'ls notexists 2>> append_test' exec; drop; append_test f<; count; 2 =; append_test rmf", ".t");
}

#[test]
fn hash_literal_test() {
    basic_error_test("h(1)", "1:5: expected even number of elements for hash");
    basic_error_test("h(h(1 2) 3)", "1:13: expected string for hash key");
}

#[test]
fn avg_test() {
    basic_test("10 range; avg", "4.5");
}

#[test]
fn single_address_range() {
    basic_test("1.1.1.1-1.1.1.1 ip", "v[ip 1.1.1.1]");
    basic_test("::-:: ip", "v[ip ::]");
}

#[test]
fn to_format_unhandled() {
    basic_test("(1.1.1.1 ip; README.md f<;) to-json; println",
               "[\"1.1.1.1\",\"v[gen]\"]");
    basic_test("h(key a text 1.1.1.1 ip;) to-xml; println",
               "<a>1.1.1.1</a>");
    basic_test("h(a 1.1.1.1 ip;) to-yaml; println",
               "{\"a\":\"1.1.1.1\"}");
}

#[test]
fn ip_types() {
    basic_test("127.0.0.1 ip; ip.is-loopback", ".t");
    basic_test("128.0.0.1 ip; ip.is-loopback", ".f");
    basic_test("fc00:: ip; ip.is-unique-local", ".t");
    basic_test("fe00:: ip; ip.is-unique-local", ".f");
}

#[test]
fn rpsl_parsem_with_trailing_blank() {
    basic_test(
        "
'rpsl' import;
\"field1: value1
field2: value2

field3: value3
field4: value4

\" \"\\n\" split; rpsl.parsem; shift-all;
        ",
        "(
    0: (
        0: field1
        1: value1
    )
    1: (
        0: field2
        1: value2
    )
)
(
    0: (
        0: field3
        1: value3
    )
    1: (
        0: field4
        1: value4
    )
)"
    );
}

#[test]
fn rpsl_parsem_without_trailing_blank() {
    basic_test(
        "
'rpsl' import;
\"field1: value1
field2: value2

field3: value3
field4: value4\" \"\\n\" split; rpsl.parsem; shift-all;
        ",
        "(
    0: (
        0: field1
        1: value1
    )
    1: (
        0: field2
        1: value2
    )
)
(
    0: (
        0: field3
        1: value3
    )
    1: (
        0: field4
        1: value4
    )
)"
    );
}

#[test]
fn rpsl_str_test() {
    // Test that rpsl.str produces correct output when printed
    basic_test("lib/rpsl.ch import; (\"inetnum\" \"192.0.2.0 - 192.0.2.255\") (\"netname\" \"TEST-NET\") (\"descr\" \"Test network\") 3 mlist; rpsl.str; println", "inetnum: 192.0.2.0 - 192.0.2.255\nnetname: TEST-NET\ndescr: Test network");

    // Test empty list
    basic_test("lib/rpsl.ch import; () rpsl.str; println", "");

    // Test single element
    basic_test("lib/rpsl.ch import; (\"key\" \"value\") 1 mlist; rpsl.str; println", "key: value");
}

#[test]
fn string_escape_single_quote_test() {
    // Test basic single quote escaping
    basic_test("\\' println", "'");

    // Test the specific command from issue #159
    basic_test("\"asdf's\" \\'s m;", ".t");

    // Test single quote in regex pattern doesn't match
    basic_test("\"asdf\" \\'s m;", ".f");

    // Test multiple escaped single quotes
    basic_test("\\'test\\' println", "'test'");
}

#[test]
fn base64_encode_test() {
    basic_test("''   b64e; '' join", "\"\"");
    basic_test("asdf b64e; '' join", "YXNkZg==");
    basic_test("asd  b64e; '' join", "YXNk");
    basic_test("as   b64e; '' join", "YXM=");
}

#[test]
fn base64_decode_test() {
    basic_test("''   b64e; b64d; chr map; '' join", "\"\"");
    basic_test("asdf b64e; b64d; chr map; '' join", "asdf");
    basic_test("asd  b64e; b64d; chr map; '' join", "asd");
    basic_test("as   b64e; b64d; chr map; '' join", "as");
}

#[test]
fn style_test() {
    // Not ideal, but at least confirms that the function appears to
    // do the right thing.
    basic_test("asdf blue green s(underline) style", "asdf");
    basic_test("asdf blue green s() style", "asdf");
    basic_test("asdf null null s() style", "asdf");
}

#[test]
fn getopts_basic_test() {
    basic_test(
        "
getopts import;

-h --sometext asdf

(h(short h
   long help
   type 'bool'
   default .f
   doc 'Display help text.')
 h(short 's' long sometext
   type 'str'
   default 'qwer'
   doc 'Some text.')) getopts;

drop; dup; help get; if; '.t' else; '.f' then; println; sometext get; println
        ",
        ".t\nasdf"
    );
}

#[test]
fn getopts_required_test() {
    basic_failure_test(
        "
getopts import;

--sometext asdf

(h(short h
   long help
   type 'bool'
   doc 'Display help text.'
   required .t)
 h(short 's' long sometext
   type 'str'
   default 'qwer'
   doc 'Some text.')) getopts;
        ",
        "--help is a required argument
Usage:
  -h/--help\tDisplay help text.
  -s/--sometext\tSome text."
    );
}

#[test]
fn getopts_usage_test() {
    basic_test(
        "
getopts import;

(h(short h
   long help
   type 'bool'
   default .f
   doc 'Display help text.')
 h(short 's' long sometext
   type 'str'
   default 'qwer'
   doc 'Some text.')) getopts._usage-text; println;
        ",
        "Usage:
  -h/--help\tDisplay help text.
  -s/--sometext\tSome text."
    );
}

#[test]
fn getopts_short_only_test() {
    basic_test(
        "
getopts import;

-h -s asdf

(h(short h
   type 'bool'
   default .f
   doc 'Display help text.')
 h(short 's'
   type 'str'
   default 'qwer'
   doc 'Some text.')) getopts;

drop; dup; h get; if; '.t' else; '.f' then; println; s get; println
        ",
        ".t\nasdf"
    );
}

#[test]
fn getopts_long_only_test() {
    basic_test(
        "
getopts import;

--help --sometext asdf

(h(long help
   type 'bool'
   default .f
   doc 'Display help text.')
 h(long sometext
   type 'str'
   default 'qwer'
   doc 'Some text.')) getopts;

drop; dup; help get; if; '.t' else; '.f' then; println; sometext get; println
        ",
        ".t\nasdf"
    );
}

#[test]
fn getopts_name_test() {
    basic_test(
        "
getopts import;

--help --sometext asdf

(h(short h
   long help
   name has-help
   type 'bool'
   default .f
   doc 'Display help text.')
 h(long sometext
   type 'str'
   default 'qwer'
   doc 'Some text.')) getopts;

drop; dup; has-help get; if; '.t' else; '.f' then; println; sometext get; println
        ",
        ".t\nasdf"
    );
}

#[test]
fn getopts_list_test() {
    basic_test(
        "
getopts import;

-s a -s b -s 'c'

(h(short 's'
   type 'str'
   is-list .t
   default (4)
   doc 'Some text.')) getopts;

drop; s get; , join; println
        ",
        "a,b,c"
    );
}

#[test]
fn getopts_int_test() {
    basic_test(
        "
getopts import;

-s 4

(h(short 's'
   type 'int'
   default 5
   doc 'Some text.')) getopts;

drop; s get; println
        ",
        "4"
    );
}

#[test]
fn getopts_int_error_test() {
    basic_failure_test(
        "
getopts import;

-s asdf

(h(short 's'
   type 'int'
   default 5
   doc 'Some text.')) getopts;
        ",
        "s must be an integer
Usage:
  -s	Some text."
    );
}

#[test]
fn getopts_flt_test() {
    basic_test(
        "
getopts import;

-s 4.0

(h(short 's'
   type 'flt'
   default 5
   doc 'Some text.')) getopts;

drop; s get; println
        ",
        "4.0"
    );
}

#[test]
fn getopts_flt_error_test() {
    basic_failure_test(
        "
getopts import;

-s asdf

(h(short 's'
   type 'flt'
   default 5
   doc 'Some text.')) getopts;
        ",
        "s must be a floating-point number
Usage:
  -s	Some text."
    );
}

#[test]
fn getopts_free_test() {
    basic_test(
        "
getopts import;

-s 4.0 -- qwer asdf

(h(short 's'
   type 'flt'
   default 5
   doc 'Some text.')) getopts;

swap; drop; , join; println;
        ",
        "qwer,asdf"
    );
}

#[test]
fn libdir_test() {
    let libdir1 = TempDir::new().unwrap();
    let libdir1_str = libdir1.into_path().to_str().unwrap().to_string();

    let libfilepath1 = format!("{}/{}", libdir1_str, "f1.ch");
    let mut libfile1 = File::create(&libfilepath1).unwrap();
    writeln!(libfile1, ": myfn 1 1 +; ,,").unwrap();

    let mut file1 = NamedTempFile::new().unwrap();
    writeln!(file1, "f1 import; myfn;").unwrap();
    let filepath1 = file1.path();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let assert = cmd.arg(filepath1).assert();
    let output = "1:4: unable to open import path";
    assert.failure().stderr(output.to_owned() + "\n");

    let mut cmd2 = Command::cargo_bin("cosh").unwrap();
    let assert2 = cmd2.arg("-l")
                      .arg(libdir1_str)
                      .arg(filepath1).assert();
    let output2 = "2\n";
    assert2.success().stdout(output2);
}

#[test]
fn bytecode_args_test() {
    let mut file1 = NamedTempFile::new().unwrap();
    writeln!(file1, "1 +; println").unwrap();
    let filepath1 = file1.path();

    let file2 = NamedTempFile::new().unwrap();
    let filepath2 = file2.path();

    let mut cmd = Command::cargo_bin("cosh").unwrap();
    let assert = cmd.arg("-c")
                    .arg("-o")
                    .arg(filepath2)
                    .arg(filepath1)
                    .assert();
    assert.success();

    let mut cmd2 = Command::cargo_bin("cosh").unwrap();
    let assert2 = cmd2.arg("--bytecode")
                      .arg(filepath2)
                      .arg("2")
                      .assert();
    assert2.success().stdout("3\n");
}

#[test]
fn semicolon_parse_test() {
    basic_test("'asdf;' println", "asdf;");
}

#[test]
fn anon_fn_comment_test() {
    basic_test(
        "[
    # Test comment.
    1 1 +;
] funcall;
println;
        ",
        "2"
    );
}
