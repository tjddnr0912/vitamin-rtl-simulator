//! IEEE 1800-2017 5.6.1 / 5.6.2: which escaped identifiers ARE a simple identifier.
//!
//! An escaped identifier `\<body> ` whose body is a simple identifier (5.6) and not a
//! reserved keyword names the same identifier as `<body>` (5.6.1: "the leading backslash
//! character and the terminating white space are not considered to be part of the
//! identifier. Therefore, an escaped identifier \cpu3 is treated the same as a nonescaped
//! identifier cpu3"). [`crate::lex`] reads such a token as `Word(Ident)` over the body ; every
//! other escaped identifier stays `EscapedIdent`. The command line routes its names through
//! the same rule (`cli` `stage_args::argv_name`), so there is one home for it.

/// IEEE 1800-2017 Annex B, Table B.1 (reserved keywords), byte-sorted for
/// `binary_search`. The lexer's own keyword table (`Kw::classify`) is a subset of it
/// plus vita's `priority0` ; the parser reads the rest (`join_any`, `inside`, ...) by text.
#[rustfmt::skip]
const RESERVED: [&str; 248] = [
    "accept_on", "alias", "always", "always_comb", "always_ff", "always_latch", "and", "assert",
    "assign", "assume", "automatic", "before", "begin", "bind", "bins", "binsof", "bit", "break",
    "buf", "bufif0", "bufif1", "byte", "case", "casex", "casez", "cell", "chandle", "checker",
    "class", "clocking", "cmos", "config", "const", "constraint", "context", "continue", "cover",
    "covergroup", "coverpoint", "cross", "deassign", "default", "defparam", "design", "disable",
    "dist", "do", "edge", "else", "end", "endcase", "endchecker", "endclass", "endclocking",
    "endconfig", "endfunction", "endgenerate", "endgroup", "endinterface", "endmodule",
    "endpackage", "endprimitive", "endprogram", "endproperty", "endsequence", "endspecify",
    "endtable", "endtask", "enum", "event", "eventually", "expect", "export", "extends", "extern",
    "final", "first_match", "for", "force", "foreach", "forever", "fork", "forkjoin", "function",
    "generate", "genvar", "global", "highz0", "highz1", "if", "iff", "ifnone", "ignore_bins",
    "illegal_bins", "implements", "implies", "import", "incdir", "include", "initial", "inout",
    "input", "inside", "instance", "int", "integer", "interconnect", "interface", "intersect",
    "join", "join_any", "join_none", "large", "let", "liblist", "library", "local", "localparam",
    "logic", "longint", "macromodule", "matches", "medium", "modport", "module", "nand", "negedge",
    "nettype", "new", "nexttime", "nmos", "nor", "noshowcancelled", "not", "notif0", "notif1",
    "null", "or", "output", "package", "packed", "parameter", "pmos", "posedge", "primitive",
    "priority", "program", "property", "protected", "pull0", "pull1", "pulldown", "pullup",
    "pulsestyle_ondetect", "pulsestyle_onevent", "pure", "rand", "randc", "randcase",
    "randsequence", "rcmos", "real", "realtime", "ref", "reg", "reject_on", "release", "repeat",
    "restrict", "return", "rnmos", "rpmos", "rtran", "rtranif0", "rtranif1", "s_always",
    "s_eventually", "s_nexttime", "s_until", "s_until_with", "scalared", "sequence", "shortint",
    "shortreal", "showcancelled", "signed", "small", "soft", "solve", "specify", "specparam",
    "static", "string", "strong", "strong0", "strong1", "struct", "super", "supply0", "supply1",
    "sync_accept_on", "sync_reject_on", "table", "tagged", "task", "this", "throughout", "time",
    "timeprecision", "timeunit", "tran", "tranif0", "tranif1", "tri", "tri0", "tri1", "triand",
    "trior", "trireg", "type", "typedef", "union", "unique", "unique0", "unsigned", "until",
    "until_with", "untyped", "use", "uwire", "var", "vectored", "virtual", "void", "wait",
    "wait_order", "wand", "weak", "weak0", "weak1", "while", "wildcard", "wire", "with", "within",
    "wor", "xnor", "xor",
];

/// IEEE 1800-2017 5.6.1 / 5.6.2: does the escaped identifier `\<body> ` name the
/// simple identifier `<body>`? Yes when `body` is a simple identifier (5.6:
/// `[A-Za-z_][A-Za-z0-9_$]*`) and not a Table B.1 keyword (`RESERVED`): an escaped
/// keyword is no keyword (5.6.2) and has no nonescaped spelling, so it keeps its `\`.
/// vita's own `priority0` is not excluded (5.6.2 names IEEE's keywords): `\priority0 `
/// is the identifier `priority0`.
pub fn simple_escaped_body(body: &str) -> bool {
    let mut bytes = body.bytes();
    matches!(bytes.next(), Some(c) if c.is_ascii_alphabetic() || c == b'_')
        && bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$')
        && RESERVED.binary_search(&body).is_err()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lex, Kw, Spanned, TokenKind, WordKind};

    /// The tokens of `src` with their text, lex errors asserted absent.
    fn toks(src: &str) -> Vec<(TokenKind, String)> {
        let (t, e) = lex(src);
        assert!(e.is_empty(), "{src:?}: {e:?}");
        t.into_iter()
            .map(|Spanned { kind, span, .. }| (kind, src[span].to_string()))
            .collect()
    }

    /// IEEE 1800-2017 5.6.1 (`\cpu3` is `cpu3`) ; iverilog 13.0 and verilator 5.054 print
    /// `top.w` / `top.a$b` for these names (W/batch9/nb/u2/PLAN-u2.txt sec 6). The span is the
    /// body: the `\` is not part of the identifier, the terminator (space, TAB, LF, CR LF,
    /// end of file) neither.
    #[test]
    fn an_escaped_simple_name_is_the_identifier() {
        let id = |s: &str| (TokenKind::Word(WordKind::Ident), s.to_string());
        for (src, body) in [
            ("\\w ", "w"),
            ("\\a$b ", "a$b"),
            ("\\_x9 ", "_x9"),
            ("\\Z0\t", "Z0"),
            ("\\q$\n", "q$"),
            ("\\q_1\r\n", "q_1"),
            ("\\w", "w"),
        ] {
            assert_eq!(toks(src), vec![id(body)], "{src:?}");
            let (t, _) = lex(src);
            assert_eq!(t[0].span, 1..1 + body.len(), "{src:?}");
        }
        // In context: the two spellings give the same token stream, spans one byte apart.
        let esc = toks("assign \\y = \\a$b ;");
        let plain = toks("assign y = a$b ;");
        assert_eq!(esc, plain);
    }

    /// IEEE 1800-2017 5.6.1: a body that is no simple identifier has no nonescaped spelling, so
    /// the token keeps its kind and its `\` (the elaborator's `\` guards read it).
    #[test]
    fn an_escaped_name_of_another_form_stays_escaped() {
        for src in ["\\a.b ", "\\1x ", "\\$t ", "\\a+ ", "\\a[0] ", "\\a$b.c "] {
            assert_eq!(
                toks(src),
                vec![(TokenKind::EscapedIdent, src.trim_end().to_string())],
                "{src:?}"
            );
        }
        assert!(!simple_escaped_body(""));
    }

    /// IEEE 1800-2017 5.6.2: an escaped keyword is an identifier, never the keyword, and has no
    /// nonescaped spelling: it stays escaped (the parser's by-text readers of `inside` /
    /// `join_any` must not see it). vita's non-IEEE `priority0` is no Table B.1 word: both
    /// oracles print `top.priority0` for `leaf \priority0 ();` (cell u2_kw0).
    #[test]
    fn an_escaped_keyword_stays_escaped() {
        for src in ["\\inside ", "\\join_any ", "\\int ", "\\begin ", "\\xor "] {
            assert_eq!(
                toks(src),
                vec![(TokenKind::EscapedIdent, src.trim_end().to_string())],
                "{src:?}"
            );
        }
        assert_eq!(
            toks("\\priority0 "),
            vec![(TokenKind::Word(WordKind::Ident), "priority0".to_string())]
        );
        assert_eq!(
            toks("priority0"),
            vec![(
                TokenKind::Word(WordKind::Keyword(Kw::Priority0)),
                "priority0".to_string()
            )]
        );
    }

    /// IEEE 1800-2017 5.8: a time literal's unit touches the number. `#1\ns ;` is `#1` and the
    /// identifier `ns` (both oracles: cell u2_tu), so the identifier's span starts after the `\`,
    /// one byte past the number's end ; `#1ns` touches.
    #[test]
    fn an_escaped_unit_is_no_time_literal() {
        let (t, e) = lex("#1\\ns ;");
        assert!(e.is_empty());
        let k: Vec<TokenKind> = t.iter().map(|s| s.kind).collect();
        assert_eq!(
            k,
            vec![
                TokenKind::Hash,
                TokenKind::IntDecimal,
                TokenKind::Word(WordKind::Ident),
                TokenKind::Semi
            ]
        );
        assert_eq!((t[1].span.clone(), t[2].span.clone()), (1..2, 3..5));
        let (t, _) = lex("#1ns ;");
        assert_eq!((t[1].span.end, t[2].span.start), (2, 2));
    }

    /// The `escaped` bit marks exactly the tokens whose source spelling starts one byte
    /// before `span` (the `\`): a simple, non-Table-B.1 escaped name read as `Word(Ident)`.
    /// Every other token, an escaped keyword or a non-simple body included, is spelled
    /// over its whole span (the parser's raw-text accessors rely on it, F-ESC).
    #[test]
    fn the_escaped_bit_marks_the_bodies_read_as_names() {
        let first = |src: &str| {
            let (t, e) = lex(src);
            assert!(e.is_empty(), "{src:?}: {e:?}");
            (t[0].kind, t[0].escaped, src[t[0].span.clone()].to_string())
        };
        let id = TokenKind::Word(WordKind::Ident);
        assert_eq!(first("\\a "), (id, true, "a".to_string()));
        assert_eq!(first("\\priority0 "), (id, true, "priority0".to_string()));
        assert_eq!(first("a"), (id, false, "a".to_string()));
        assert_eq!(first("a$b "), (id, false, "a$b".to_string()));
        let esc = TokenKind::EscapedIdent;
        assert_eq!(first("\\inside "), (esc, false, "\\inside".to_string()));
        assert_eq!(first("\\a.b "), (esc, false, "\\a.b".to_string()));
        // The spelling the bit restores: the byte before the body is the `\`.
        let src = "x = \\y ;";
        let (t, _) = lex(src);
        let marked: Vec<(usize, bool)> = t.iter().map(|s| (s.span.start, s.escaped)).collect();
        assert_eq!(marked, vec![(0, false), (2, false), (5, true), (7, false)]);
        assert_eq!(&src[t[2].span.start - 1..t[2].span.end], "\\y");
    }

    /// `RESERVED` is IEEE 1800-2017 Annex B Table B.1: 248 words, strictly byte-sorted (the
    /// `binary_search` needs it), each word lexes as a keyword or a by-text identifier, and every
    /// word of the lexer's own table (`Kw::classify`, read from this crate's source) but vita's
    /// `priority0` is in it.
    #[test]
    fn reserved_is_table_b1() {
        assert_eq!(RESERVED.len(), 248);
        assert!(RESERVED
            .windows(2)
            .all(|w| w[0].as_bytes() < w[1].as_bytes()));
        for w in RESERVED {
            assert!(!simple_escaped_body(w), "{w}");
            assert!(simple_escaped_body(&format!("{w}$")), "{w}$");
        }
        let src = include_str!("lib.rs");
        let a = src.find("fn classify(s: &str) -> WordKind {").unwrap();
        let b = a + src[a..].find("_ => return WordKind::Ident").unwrap();
        let mut kw: Vec<&str> = src[a..b].split('"').skip(1).step_by(2).collect();
        kw.sort_unstable();
        assert_eq!(kw.len(), 168);
        for w in &kw {
            assert!(matches!(Kw::classify(w), WordKind::Keyword(_)), "{w}");
            assert_eq!(RESERVED.binary_search(w).is_ok(), *w != "priority0", "{w}");
        }
        // The 81 Table B.1 words the lexer leaves to the parser's text readers.
        let by_text = RESERVED
            .iter()
            .filter(|w| kw.binary_search(w).is_err())
            .count();
        assert_eq!(by_text, 81);
    }
}
