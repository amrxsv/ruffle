use unicode_bidi::{Level, utf16::ParagraphBidiInfo};
fn main() {
    let mut count = [0; 3];
    let mut failed = [0; 3];
    let mut wrong_levels = [0; 3];
    for (line, s) in include_str!("../../BidiCharacterTest.txt")
        .lines()
        .enumerate()
    {
        if s.starts_with('#') || s.trim().is_empty() {
            continue;
        }
        let fields: Vec<_> = s.split(';').collect();
        let mut text = Vec::new();
        let mut indices = vec![];
        for (i, x) in fields[0].split_whitespace().enumerate() {
            let c = char::from_u32(u32::from_str_radix(x, 16).unwrap()).unwrap();
            indices.push(Some(i));
            if c.len_utf16() == 2 {
                indices.push(None)
            }
            text.extend_from_slice(c.encode_utf16(&mut [0; 2]))
        }
        let dir = fields[1].parse::<usize>().unwrap();
        count[dir] += 1;
        let base = [Some(Level::ltr()), Some(Level::rtl()), None][dir];
        let bidi = ParagraphBidiInfo::new(&text, base);
        let (levels, ranges) = bidi.visual_runs(0..text.len());
        let expected_levels: Vec<_> = fields[3].split_whitespace().collect();
        let expected: Vec<_> = fields[4]
            .split_whitespace()
            .map(|s| s.parse::<usize>().unwrap())
            .collect();
        let mut actual = Vec::new();
        let mut wrong = bidi.paragraph_level.number().to_string() != fields[2];
        for range in ranges {
            let rtl = levels[range.start].is_rtl();
            let begin = actual.len();
            for k in range {
                if let Some(i) = indices[k] {
                    if expected_levels[i] != "x" {
                        actual.push(i);
                        wrong |= levels[k].number().to_string() != expected_levels[i];
                    }
                }
            }
            if rtl {
                actual[begin..].reverse()
            }
        }
        if wrong {
            wrong_levels[dir] += 1
        }
        if actual != expected {
            failed[dir] += 1;
            if failed[dir] <= 3 {
                println!("line {} {s} actual {actual:?}", line + 1)
            }
        }
    }
    println!(
        "LTR RTL auto count={count:?} visual_order_fail={failed:?} level_fail={wrong_levels:?}"
    );
}
