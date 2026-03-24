mod core;

use core::{convert_opml_to_md, ConvertOptions};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let addr = "127.0.0.1:7878";
    println!("SNW OPML -> Markdown: http://{}", addr);

    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", "http://127.0.0.1:7878"])
            .spawn();
    }

    let listener = TcpListener::bind(addr)?;
    for incoming in listener.incoming() {
        if let Ok(mut stream) = incoming {
            let _ = handle_connection(&mut stream);
        }
    }
    Ok(())
}

fn handle_connection(stream: &mut TcpStream) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (headers, body) = read_http_request(stream)?;
    if headers.is_empty() {
        return Ok(());
    }

    let request_line = headers.lines().next().unwrap_or_default();

    if request_line.starts_with("GET /") {
        write_response(stream, 200, "text/html; charset=utf-8", INDEX_HTML)?;
        return Ok(());
    }

    if request_line.starts_with("POST /api/convert") {
        println!("POST /api/convert body_bytes={}", body.as_bytes().len());
        let options = parse_options(&headers);
        match convert_opml_to_md(&body, &options) {
            Ok(result) => {
                write_response(stream, 200, "text/plain; charset=utf-8", &result.output)?;
            }
            Err(err) => {
                write_response(stream, 400, "text/plain; charset=utf-8", &err)?;
            }
        }
        return Ok(());
    }

    println!("Unhandled request: {}", request_line);
    write_response(stream, 404, "text/plain; charset=utf-8", "Not Found")?;
    Ok(())
}

fn read_http_request(stream: &mut TcpStream) -> std::io::Result<(String, String)> {
    const MAX_REQUEST_SIZE: usize = 4 * 1024 * 1024;

    let mut buf = Vec::with_capacity(8192);
    let mut tmp = [0_u8; 4096];
    let mut header_end = None;

    while header_end.is_none() {
        let size = stream.read(&mut tmp)?;
        if size == 0 {
            break;
        }

        buf.extend_from_slice(&tmp[..size]);
        if buf.len() > MAX_REQUEST_SIZE {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "request too large",
            ));
        }
        header_end = find_header_end(&buf);
    }

    let Some((header_idx, sep_len)) = header_end else {
        if buf.is_empty() {
            return Ok((String::new(), String::new()));
        }
        return Ok((String::from_utf8_lossy(&buf).into_owned(), String::new()));
    };

    let headers = String::from_utf8_lossy(&buf[..header_idx]).into_owned();
    let content_len = parse_content_length(&headers).unwrap_or(0);
    let body_start = header_idx + sep_len;
    let expected_total = body_start.saturating_add(content_len);

    if expects_continue(&headers) {
        stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
        stream.flush()?;
    }

    while buf.len() < expected_total {
        let size = match stream.read(&mut tmp) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => break,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(e) => return Err(e),
        };
        if size == 0 {
            break;
        }

        buf.extend_from_slice(&tmp[..size]);
        if buf.len() > MAX_REQUEST_SIZE {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "request too large",
            ));
        }
    }

    let available_body = buf.len().saturating_sub(body_start);
    let body_len = content_len.min(available_body);
    let body = String::from_utf8_lossy(&buf[body_start..body_start + body_len]).into_owned();
    Ok((headers, body))
}

fn find_header_end(buf: &[u8]) -> Option<(usize, usize)> {
    if let Some(idx) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
        return Some((idx, 4));
    }
    buf.windows(2).position(|w| w == b"\n\n").map(|idx| (idx, 2))
}

fn parse_content_length(headers: &str) -> Option<usize> {
    for line in headers.lines() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("content-length") {
            continue;
        }
        if let Ok(size) = value.trim().parse::<usize>() {
            return Some(size);
        }
    }
    None
}

fn expects_continue(headers: &str) -> bool {
    for line in headers.lines() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("expect") {
            continue;
        }
        if value.trim().eq_ignore_ascii_case("100-continue") {
            return true;
        }
    }
    false
}

fn parse_options(headers: &str) -> ConvertOptions {
    let mut opt = ConvertOptions::default();
    for line in headers.lines() {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("x-open-root:") {
            opt.open_root = line.ends_with('1');
        }
    }
    opt
}

fn write_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &str,
) -> std::io::Result<()> {
    let status_text = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "OK",
    };
    let response = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        status_text,
        content_type,
        body.as_bytes().len(),
        body
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

const INDEX_HTML: &str = r#"<!doctype html>
<html lang='zh-CN'>
<head>
  <meta charset='utf-8' />
  <meta name='viewport' content='width=device-width, initial-scale=1' />
  <title>SNW OPML -> Markdown</title>
  <style>
    :root {
      --bg: #0f172a;
      --panel: #111827;
      --line: #334155;
      --text: #e5e7eb;
      --muted: #94a3b8;
      --btn: #10b981;
      --btn2: #38bdf8;
    }
    * { box-sizing: border-box; }
    body { margin: 0; background: radial-gradient(1000px 500px at 20% -10%, #1e293b 0, var(--bg) 60%); color: var(--text); font-family: Segoe UI, Microsoft YaHei, sans-serif; }
    .wrap { max-width: 1400px; margin: 20px auto; padding: 0 16px; }
    h1 { margin: 8px 0 8px; font-size: 22px; }
    .sub { color: var(--muted); margin-bottom: 12px; font-size: 14px; }
    .toolbar { display: flex; flex-wrap: wrap; gap: 10px; margin-bottom: 12px; align-items: center; }
    button { border: 1px solid var(--line); background: var(--btn); color: white; padding: 8px 12px; border-radius: 8px; cursor: pointer; }
    button.alt { background: var(--btn2); }
    button.gray { background: #374151; }
    .opts { display: flex; gap: 12px; color: var(--muted); font-size: 14px; }
    .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
    .panel { background: color-mix(in srgb, var(--panel) 90%, transparent); border: 1px solid var(--line); border-radius: 12px; padding: 10px; }
    .title { color: var(--muted); margin-bottom: 8px; }
    textarea { width: 100%; min-height: 66vh; border: 1px solid var(--line); border-radius: 8px; background: #020617; color: var(--text); padding: 10px; resize: vertical; font-family: Consolas, Menlo, monospace; line-height: 1.45; }
    .status { margin-top: 10px; color: var(--muted); }
    @media (max-width: 960px) { .grid { grid-template-columns: 1fr; } textarea { min-height: 35vh; } }
  </style>
</head>
<body>
  <div class='wrap'>
    <h1>SNW OPML -> Markdown</h1>
    <div class='sub'>每个节点用 &lt;details&gt; 包裹，&lt;summary&gt; 前用 __ 表示层级缩进</div>
    <div class='toolbar'>
      <button id='paste'>粘贴</button>
      <button id='convert' class='alt'>转换</button>
      <button id='copy'>一键复制结果</button>
      <button id='clear' class='gray'>清空</button>
      <div class='opts'>
        <label><input id='openRoot' type='checkbox' checked /> 根节点默认展开</label>
      </div>
    </div>

    <div class='grid'>
      <div class='panel'>
        <div class='title'>输入 OPML</div>
        <textarea id='input' placeholder='在这里粘贴 OPML...'></textarea>
      </div>
      <div class='panel'>
        <div class='title'>输出 Markdown</div>
        <textarea id='output' placeholder='转换结果会显示在这里...'></textarea>
      </div>
    </div>

    <div class='status' id='status'>Ready</div>
  </div>

  <script>
    const $ = (id) => document.getElementById(id);

    async function convert() {
      const res = await fetch('/api/convert', {
        method: 'POST',
        headers: {
          'Content-Type': 'text/plain; charset=utf-8',
          'X-Open-Root': $("openRoot").checked ? '1' : '0',
        },
        body: $("input").value,
      });

      const out = await res.text();
      if (!res.ok) {
        $("status").textContent = `转换失败: ${out}`;
        return;
      }

      $("output").value = out;
      $("status").textContent = `Converted`;
    }

    $("paste").addEventListener('click', async () => {
      try {
        const txt = await navigator.clipboard.readText();
        $("input").value = txt;
        $("status").textContent = 'Pasted from clipboard';
      } catch (_) {
        $("status").textContent = '粘贴失败：请手动 Ctrl+V';
      }
    });

    $("convert").addEventListener('click', () => {
      convert().catch((e) => {
        $("status").textContent = `转换异常: ${e}`;
      });
    });

    $("copy").addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText($("output").value);
        $("status").textContent = '已复制输出';
      } catch (_) {
        $("status").textContent = '复制失败，请手动 Ctrl+C';
      }
    });

    $("clear").addEventListener('click', () => {
      $("input").value = '';
      $("output").value = '';
      $("status").textContent = 'Cleared';
    });
  </script>
</body>
</html>
"#;
