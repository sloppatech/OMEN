fn check_rust_brace_balance(text: &str) -> anyhow::Result<()> {
    #[derive(Clone, Copy, Debug)]
    enum Mode {
        Code,
        LineComment,
        BlockComment { depth: usize },
        String,
        Char,
        RawString { hashes: usize },
    }

    let mut mode = Mode::Code;
    let mut brace_depth: i64 = 0;
    let mut escape = false;

    let bytes = text.as_bytes();
    let mut i: usize = 0;
    let mut line: usize = 1;
    let mut col: usize = 1;

    let mut bump = |b: u8| {
        if b == b'\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    };

    while i < bytes.len() {
        let b = bytes[i];

        match mode {
            Mode::Code => {
                if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                    mode = Mode::LineComment;
                    bump(b);
                    i += 1;
                    bump(bytes[i]);
                    i += 1;
                    continue;
                }
                if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                    mode = Mode::BlockComment { depth: 1 };
                    bump(b);
                    i += 1;
                    bump(bytes[i]);
                    i += 1;
                    continue;
                }
                if (b == b'r' || b == b'b')
                    && i + 1 < bytes.len()
                    && (b == b'r' || bytes[i + 1] == b'r')
                {
                    let mut j = i;
                    if bytes[j] == b'b' {
                        j += 1;
                    }
                    if j < bytes.len() && bytes[j] == b'r' {
                        j += 1;
                        let mut hashes = 0usize;
                        while j < bytes.len() && bytes[j] == b'#' {
                            hashes += 1;
                            j += 1;
                        }
                        if j < bytes.len() && bytes[j] == b'"' {
                            while i <= j {
                                bump(bytes[i]);
                                i += 1;
                            }
                            mode = Mode::RawString { hashes };
                            continue;
                        }
                    }
                }
                if b == b'"' {
                    mode = Mode::String;
                    escape = false;
                    bump(b);
                    i += 1;
                    continue;
                }
                if b == b'\'' {
                    mode = Mode::Char;
                    escape = false;
                    bump(b);
                    i += 1;
                    continue;
                }

                if b == b'{' {
                    brace_depth += 1;
                } else if b == b'}' {
                    brace_depth -= 1;
                    if brace_depth < 0 {
                        return Err(anyhow::anyhow!(
                            "Unbalanced braces: saw '}}' before matching '{{' at line {}, col {}",
                            line,
                            col
                        ));
                    }
                }

                bump(b);
                i += 1;
            }
            Mode::LineComment => {
                bump(b);
                i += 1;
                if b == b'\n' {
                    mode = Mode::Code;
                }
            }
            Mode::BlockComment { mut depth } => {
                if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                    depth += 1;
                    mode = Mode::BlockComment { depth };
                    bump(b);
                    i += 1;
                    bump(bytes[i]);
                    i += 1;
                    continue;
                }
                if b == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                    depth = depth.saturating_sub(1);
                    bump(b);
                    i += 1;
                    bump(bytes[i]);
                    i += 1;
                    if depth == 0 {
                        mode = Mode::Code;
                    } else {
                        mode = Mode::BlockComment { depth };
                    }
                    continue;
                }
                bump(b);
                i += 1;
                mode = Mode::BlockComment { depth };
            }
            Mode::String => {
                if escape {
                    escape = false;
                    bump(b);
                    i += 1;
                    continue;
                }
                if b == b'\\' {
                    escape = true;
                    bump(b);
                    i += 1;
                    continue;
                }
                bump(b);
                i += 1;
                if b == b'"' {
                    mode = Mode::Code;
                }
            }
            Mode::Char => {
                if escape {
                    escape = false;
                    bump(b);
                    i += 1;
                    continue;
                }
                if b == b'\\' {
                    escape = true;
                    bump(b);
                    i += 1;
                    continue;
                }
                bump(b);
                i += 1;
                if b == b'\'' {
                    mode = Mode::Code;
                }
            }
            Mode::RawString { hashes } => {
                if b == b'"' {
                    let mut j = i + 1;
                    let mut matched = 0usize;
                    while matched < hashes && j < bytes.len() && bytes[j] == b'#' {
                        matched += 1;
                        j += 1;
                    }
                    if matched == hashes {
                        while i < j {
                            bump(bytes[i]);
                            i += 1;
                        }
                        mode = Mode::Code;
                        continue;
                    }
                }
                bump(b);
                i += 1;
            }
        }
    }

    if brace_depth != 0 {
        return Err(anyhow::anyhow!(
            "Unbalanced braces: final brace depth {} (expected 0)",
            brace_depth
        ));
    }
    Ok(())
}
