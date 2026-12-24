//! What the scanners of the libraries leave out, one text for all of them.

/// `--skip GLOB`: a path under DIR left out, as .gitignore reads a pattern: `*` and `?` within a name, `**` across
/// folders; a pattern without `/` is a name at any depth (`*.test.ts`, `fixtures`), one with `/` a path from DIR
/// (`src/**/gen`). A folder skipped is not walked.
pub fn skipped(rel: &str, skip: &[String]) -> bool {
    fn glob(p: &[u8], s: &[u8]) -> bool {
        match p {
            [] => s.is_empty(),
            [b'*', b'*', b'/', rest @ ..] => glob(rest, s) || (0..s.len()).any(|i| s[i] == b'/' && glob(rest, &s[i + 1..])),
            [b'*', b'*', rest @ ..] => (0..=s.len()).any(|i| glob(rest, &s[i..])),
            [b'*', rest @ ..] => (0..=s.len()).take_while(|&i| i == 0 || s[i - 1] != b'/').any(|i| glob(rest, &s[i..])),
            [b'?', rest @ ..] => s.first().is_some_and(|&c| c != b'/') && glob(rest, &s[1..]),
            [c, rest @ ..] => s.first() == Some(c) && glob(rest, &s[1..]),
        }
    }
    let name = rel.rsplit('/').next().unwrap_or(rel);
    skip.iter().any(|p| if p.contains('/') { glob(p.as_bytes(), rel.as_bytes()) } else { glob(p.as_bytes(), name.as_bytes()) })
}
