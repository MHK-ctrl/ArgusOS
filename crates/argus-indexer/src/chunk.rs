/// Split extracted text into search-sized chunks on paragraph boundaries.
///
/// Chunking matters for two reasons: excerpts stay readable, and the FTS index
/// does not need to hold one enormous row per file.
pub fn chunk_text(text: &str, target_chars: usize, max_chunks: usize) -> Vec<String> {
    let target = target_chars.max(200);
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();

    let push_current = |chunks: &mut Vec<String>, current: &mut String| {
        let trimmed = current.trim();
        if !trimmed.is_empty() {
            chunks.push(trimmed.to_string());
        }
        current.clear();
    };

    for block in text.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        // A single paragraph larger than the target is split on whitespace so
        // no chunk is wildly oversized.
        if block.chars().count() > target * 2 {
            for word in block.split_whitespace() {
                if current.chars().count() + word.chars().count() + 1 > target {
                    push_current(&mut chunks, &mut current);
                    if chunks.len() >= max_chunks {
                        return chunks;
                    }
                }
                if !current.is_empty() {
                    current.push(' ');
                }
                current.push_str(word);
            }
            push_current(&mut chunks, &mut current);
        } else {
            if current.chars().count() + block.chars().count() > target {
                push_current(&mut chunks, &mut current);
                if chunks.len() >= max_chunks {
                    return chunks;
                }
            }
            if !current.is_empty() {
                current.push_str("\n\n");
            }
            current.push_str(block);
        }
        if chunks.len() >= max_chunks {
            return chunks;
        }
    }
    push_current(&mut chunks, &mut current);
    chunks.truncate(max_chunks);
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_produces_no_chunks() {
        assert!(chunk_text("   \n\n ", 500, 10).is_empty());
    }

    #[test]
    fn paragraphs_are_grouped_until_the_target() {
        let text = format!("{}\n\n{}", "a".repeat(300), "b".repeat(300));
        let chunks = chunk_text(&text, 500, 10);
        assert_eq!(chunks.len(), 2);
    }

    #[test]
    fn oversized_paragraphs_are_split() {
        let text = "word ".repeat(1000);
        let chunks = chunk_text(&text, 400, 100);
        assert!(chunks.len() > 1);
        assert!(
            chunks.iter().all(|c| c.chars().count() <= 900),
            "chunks stay bounded"
        );
    }

    #[test]
    fn max_chunks_is_respected() {
        let text = (0..50)
            .map(|i| format!("paragraph number {i}"))
            .collect::<Vec<_>>()
            .join("\n\n");
        let chunks = chunk_text(&text, 100, 3);
        assert_eq!(chunks.len(), 3);
    }
}
