// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::code::{code, without_tests};

fn found(text: &str) -> Vec<(usize, String)> {
    let tokens = without_tests(&code(text));
    check(Path::new("a.rs"), text, &tokens)
        .into_iter()
        .map(|finding| (finding.line, finding.what))
        .collect()
}

#[test]
fn loops_without_a_limit_are_found() {
    for line in [
        "while more() {}",
        "loop {}",
        "for i in 0.. {}",
        "for (i, x) in (0..).zip(list) {}",
        "let all = 1..;",
        "for (i, x) in zip(0.., list) {}",
        "take((get(a), 0..))",
        "let all = (a + b)..;",
        "core::iter::repeat(1)",
        "list.iter().cycle()",
        "successors(None, f)",
        "from_fn(f)",
        "repeat_with(f)",
    ] {
        let text = format!("fn f() {{\n    {line}\n}}\n");
        assert_eq!(found(&text).len(), 1, "{line}: {:?}", found(&text));
        assert_eq!(found(&text)[0].0, 2, "{line}");
    }
}

#[test]
fn loops_with_a_limit_pass() {
    for line in [
        "for i in 0..4 {}",
        "for x in list.iter().take(3) {}",
        "let tail = &list[1..];",
        "let tail = list.get(1..=2);",
        "let tail = list.get(1..);",
        "let tail = list.get_mut(at(a)..);",
        "let All { a, .. } = all;",
        "let new = All { a, ..old };",
        "if let Some(..) = x {}",
        "match n { 0.. => {} _ => {} }",
        "let word = \"while loop\"; // while loop",
        "#[doc = \"loop\"] let a = 1;",
    ] {
        let text = format!("fn f() {{\n    {line}\n}}\n");
        assert_eq!(found(&text), [], "{line}");
    }
}

#[test]
fn a_function_that_calls_itself_is_found_at_its_head() {
    for call in [
        "f(n)",
        "f::<u8>(n)",
        "self.f(n)",
        "Self::f(n)",
        "Self::f::<u8>(n)",
        "n.map(Self::f)",
        "self::f(n)",
        "crate::a::f(n)",
    ] {
        let text = format!("struct S;\nfn f(n: u8) -> A<{{ N }}> {{\n    {call}\n}}\n");
        assert_eq!(found(&text), [(2, "function f calls itself".into())]);
    }
}

#[test]
fn a_method_may_be_named_by_its_type() {
    for head in [
        "impl S",
        "impl<T: A<B>> S<T>",
        "impl T for S",
        "unsafe impl<'a> x::T<u8> for S where u8: X",
    ] {
        let text = format!("fn g() {{}}\n{head} {{ fn f() {{ S::f() }} }}\n");
        assert_eq!(found(&text).len(), 1, "{head}");
        let text = format!("{head} {{ fn g() {{}} }}\nfn f() {{ S::f() }}\n");
        assert_eq!(found(&text), [], "{head}");
    }
}

#[test]
fn another_function_of_the_same_name_is_not_itself() {
    for call in [
        "self.inner.f(n)",
        "other.f(n)",
        "f64::f(n)",
        "x::S::f(n)",
        "f.g(n)",
        "g(f)",
        "fn f() {}",
    ] {
        let text = format!("fn f(n: u8) {{\n    {call}\n}}\n");
        assert_eq!(found(&text), [], "{call}");
    }
    assert_eq!(found("trait T {\n    fn f();\n    fn g() { f() }\n}\n"), []);
}

#[test]
fn a_reason_on_the_line_above_is_enough() {
    let with = |above: &str| format!("fn f() {{\n    {above}\n    loop {{}}\n}}\n");
    assert_eq!(found(&with("// bounded: ends after eight, see N")), []);
    for above in ["// bounded:", "// bounded: ", "// why not", ""] {
        assert_eq!(found(&with(above)).len(), 1, "{above:?}");
    }
}

#[test]
fn tests_may_loop() {
    let text = "#[cfg(test)]\nmod tests {\n    fn f() { loop {} }\n}\nfn g() { loop {} }\n";
    assert_eq!(found(text).len(), 1);
    assert_eq!(found(text)[0].0, 5);
}
