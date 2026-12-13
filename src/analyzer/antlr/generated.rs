#[allow(dead_code, unused_imports, clippy::all)]
pub(super) mod real_const_lexer {
    include!(concat!(env!("OUT_DIR"), "/real_const_lexer.rs"));
}

#[allow(dead_code, unused_imports, clippy::all)]
pub(super) mod real_const_parser {
    include!(concat!(env!("OUT_DIR"), "/real_const_parser.rs"));
}
