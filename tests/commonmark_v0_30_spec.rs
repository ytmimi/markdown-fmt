// @generated
// generated running `cargo build -F gen-tests`
// test macros are defined in tests/common/mod.rs
#![allow(missing_docs)]
mod common;

#[test]
fn markdown_backslash_escapes_20() {
    // https://spec.commonmark.org/0.30/#example-20
    test_identical_markdown_events!(r##"<http://example.com?find=\*>"##);
}

#[test]
fn markdown_code_spans_345() {
    // https://spec.commonmark.org/0.30/#example-345
    test_identical_markdown_events!(r##"`<http://foo.bar.`baz>`"##);
}

#[test]
fn markdown_code_spans_346() {
    // https://spec.commonmark.org/0.30/#example-346
    test_identical_markdown_events!(r##"<http://foo.bar.`baz>`"##);
}

#[test]
fn markdown_emphasis_and_strong_emphasis_479() {
    // https://spec.commonmark.org/0.30/#example-479
    test_identical_markdown_events!(r##"**a<http://foo.bar/?q=**>"##);
}

#[test]
fn markdown_emphasis_and_strong_emphasis_480() {
    // https://spec.commonmark.org/0.30/#example-480
    test_identical_markdown_events!(r##"__a<http://foo.bar/?q=__>"##);
}

#[test]
fn markdown_links_500() {
    // https://spec.commonmark.org/0.30/#example-500
    test_identical_markdown_events!(r##"[link](#fragment)

[link](http://example.com#fragment)

[link](http://example.com?foo=3#frag)"##);
}

#[test]
fn markdown_links_525() {
    // https://spec.commonmark.org/0.30/#example-525
    test_identical_markdown_events!(r##"[foo<http://example.com/?search=](uri)>"##);
}

#[test]
fn markdown_links_537() {
    // https://spec.commonmark.org/0.30/#example-537
    test_identical_markdown_events!(r##"[foo<http://example.com/?search=][ref]>

[ref]: /uri"##);
}

#[test]
fn markdown_autolinks_594() {
    // https://spec.commonmark.org/0.30/#example-594
    test_identical_markdown_events!(r##"<http://foo.bar.baz/test?q=hello&id=22&boolean>"##);
}

#[test]
fn markdown_autolinks_599() {
    // https://spec.commonmark.org/0.30/#example-599
    test_identical_markdown_events!(r##"<http://../>"##);
}

#[test]
fn markdown_autolinks_601() {
    // https://spec.commonmark.org/0.30/#example-601
    test_identical_markdown_events!(r##"<http://foo.bar/baz bim>"##);
}

#[test]
fn markdown_autolinks_602() {
    // https://spec.commonmark.org/0.30/#example-602
    test_identical_markdown_events!(r##"<http://example.com/\[\>"##);
}

#[test]
fn markdown_autolinks_607() {
    // https://spec.commonmark.org/0.30/#example-607
    test_identical_markdown_events!(r##"< http://foo.bar >"##);
}

#[test]
fn markdown_autolinks_610() {
    // https://spec.commonmark.org/0.30/#example-610
    test_identical_markdown_events!(r##"http://example.com"##);
}

#[test]
fn markdown_raw_html_624() {
    // https://spec.commonmark.org/0.30/#example-624
    test_identical_markdown_events!(r##"foo <!-- this is a
comment - with hyphen -->"##);
}

#[test]
fn markdown_raw_html_625() {
    // https://spec.commonmark.org/0.30/#example-625
    test_identical_markdown_events!(r##"foo <!-- not a comment -- two hyphens -->"##);
}

#[test]
fn markdown_raw_html_626() {
    // https://spec.commonmark.org/0.30/#example-626
    test_identical_markdown_events!(r##"foo <!--> foo -->

foo <!-- foo--->"##);
}
