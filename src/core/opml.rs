use roxmltree::Document;

#[derive(Debug, Clone)]
pub struct ConvertOptions {
    pub open_root: bool,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self { open_root: true }
    }
}

#[derive(Debug, Clone)]
pub struct ConvertResult {
    pub output: String,
    pub node_count: usize,
}

#[derive(Debug, Clone)]
struct Node {
    text: String,
    children: Vec<Node>,
}

pub fn convert_opml_to_md(input: &str, opt: &ConvertOptions) -> Result<ConvertResult, String> {
    let doc = Document::parse(input).map_err(|e| format!("XML parse error: {e}"))?;
    let body = doc
        .descendants()
        .find(|n| n.has_tag_name("body"))
        .ok_or_else(|| "Missing <body> element".to_string())?;

    let mut nodes = Vec::new();
    for child in body.children().filter(|n| n.has_tag_name("outline")) {
        nodes.push(build_node(child));
    }

    let mut lines: Vec<String> = Vec::new();
    let mut node_count = 0usize;
    for node in &nodes {
        render_node(node, 0, opt.open_root, &mut lines, &mut node_count);
    }

    let output = normalize_lines(lines);
    Ok(ConvertResult { output, node_count })
}

fn build_node(el: roxmltree::Node) -> Node {
    let text = el.attribute("text").unwrap_or("").to_string();
    let mut children = Vec::new();
    for child in el.children().filter(|n| n.has_tag_name("outline")) {
        children.push(build_node(child));
    }
    Node { text, children }
}

fn render_node(
    node: &Node,
    depth: usize,
    open_root: bool,
    lines: &mut Vec<String>,
    node_count: &mut usize,
) {
    let open_attr = if depth == 0 && open_root { " open" } else { "" };
    lines.push(format!("<details{}>", open_attr));

    let mut summary = String::new();
    for _ in 0..depth {
        summary.push_str("__");
    }
    summary.push_str(&escape_html(&node.text));
    lines.push(format!("<summary>{}</summary>", summary));
    lines.push(String::new());

    *node_count += 1;

    for child in &node.children {
        render_node(child, depth + 1, false, lines, node_count);
    }

    lines.push(String::new());
    lines.push("</details>".to_string());
    lines.push(String::new());
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn normalize_lines(lines: Vec<String>) -> String {
    let mut normalized: Vec<String> = Vec::new();
    let mut prev_blank = false;
    for line in lines {
        let blank = line.trim().is_empty();
        if blank {
            if !prev_blank {
                normalized.push(String::new());
            }
        } else {
            normalized.push(line);
        }
        prev_blank = blank;
    }

    let mut joined = normalized.join("\n");
    joined = joined.trim_end_matches('\n').to_string();
    joined.push('\n');
    joined
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_simple_opml() {
        let input = r#"<?xml version=\"1.0\"?>
<opml version=\"2.0\">
  <body>
    <outline text=\"Root\">
      <outline text=\"Child\" />
    </outline>
  </body>
</opml>"#;

        let result = convert_opml_to_md(input, &ConvertOptions::default()).unwrap();
        assert!(result.output.contains("<summary>Root</summary>"));
        assert!(result.output.contains("<summary>__Child</summary>"));
    }
}
