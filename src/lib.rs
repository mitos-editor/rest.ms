use mitos_plugin::{PickerAction, PickerItem, Plugin, ProcessOptions, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Request {
    method: String,
    url: String,
    headers: Vec<String>,
    body: String,
}

fn request(text: &str, line: usize) -> Result<Request> {
    let mut start = 0;
    let lines: Vec<_> = text.lines().collect();
    let mut end = lines.len();
    for (i, s) in lines.iter().enumerate() {
        if s.trim_start().starts_with("###") {
            if i <= line {
                start = i + 1;
            } else {
                end = i;
                break;
            }
        }
    }
    let mut block = lines[start..end]
        .iter()
        .copied()
        .skip_while(|l| l.trim().is_empty() || l.trim_start().starts_with('#'));
    let mut words = block
        .next()
        .ok_or("Place the cursor on a request")?
        .split_whitespace();
    let method = words.next().ok_or("Missing method")?;
    let url = words
        .next()
        .ok_or("Expected an HTTP method followed by a URL")?;
    if !matches!(method, "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE")
        || words.next().is_some()
    {
        return Err("Use an HTTP method and URL on the first line".into());
    }
    let authority = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .and_then(|u| u.split(['/', '?', '#']).next())
        .ok_or("Use an http or https URL")?;
    if authority.is_empty()
        || authority.contains('@')
        || !url.is_ascii()
        || url.contains(['\\', '"'])
        || url.contains(char::is_control)
        || url.len() > 1024
    {
        return Err(
            "Use a plain HTTP URL without credentials. Percent-encode special characters.".into(),
        );
    }
    let mut headers = Vec::new();
    for header in block.by_ref() {
        if header.trim().is_empty() {
            break;
        }
        let (key, _) = header
            .split_once(':')
            .ok_or("Separate headers and body with a blank line")?;
        if key.is_empty()
            || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            || header.contains(char::is_control)
            || ["host", "content-length", "transfer-encoding"]
                .iter()
                .any(|name| key.eq_ignore_ascii_case(name))
        {
            return Err("Invalid header. Let curl set the host and body length.".into());
        }
        headers.push(header.to_owned());
    }
    let body = block.collect::<Vec<_>>().join("\n");
    if body.contains(|c: char| c.is_control() && !matches!(c, '\n' | '\t'))
        || (matches!(method, "HEAD" | "GET") && !body.is_empty())
    {
        return Err("Use a text body with POST, PUT, PATCH or DELETE".into());
    }
    Ok(Request {
        method: method.into(),
        url: url.into(),
        headers,
        body,
    })
}

// Quote each value as one curl config parameter. Only this plugin emits options.
fn parameter(input: &mut String, key: &str, value: &str) {
    input.push_str(key);
    input.push_str(" = \"");
    for c in value.chars() {
        match c {
            '"' => input.push_str("\\\""),
            '\\' => input.push_str("\\\\"),
            '\n' => input.push_str("\\n"),
            '\t' => input.push_str("\\t"),
            c => input.push(c),
        }
    }
    input.push_str("\"\n");
}

fn setup(editor: &mut Plugin) {
    let submit = editor.response(|ctx, value| {
        let req: Request = serde_json::from_str(value).map_err(|e| e.to_string())?;
        let mut input = String::new();
        parameter(&mut input, "url", &req.url);
        if req.method == "HEAD" {
            input.push_str("head\n");
        } else {
            parameter(&mut input, "request", &req.method);
        }
        for header in &req.headers {
            parameter(&mut input, "header", header);
        }
        if !req.body.is_empty() {
            parameter(&mut input, "data-raw", &req.body);
        }
        let out = ctx.process().run_with(
            &[
                "curl",
                "-q",
                "--globoff",
                "--proto",
                "=http,https",
                "--silent",
                "--max-time",
                "20",
                "--max-filesize",
                "131072",
                "--include",
                "--config",
                "-",
            ],
            ProcessOptions {
                stdin: Some(input),
                ..Default::default()
            },
        )?;
        if out.exit_code != Some(0) {
            return Err(format!(
                "curl failed ({:?}). Check the address, connection and 128 KiB response limit.",
                out.exit_code
            ));
        }
        let status: String = out
            .stdout
            .lines()
            .next()
            .unwrap_or("HTTP response")
            .chars()
            .filter(|c| !c.is_control())
            .take(120)
            .collect();
        let preview: String = out
            .stdout
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
            .take(50000)
            .collect();
        ctx.ui().pick(
            "HTTP response",
            [(
                PickerItem::new("response", &status).preview(preview),
                PickerAction::Message(status),
            )],
        )
    });
    editor.command(
        "send",
        "Preview the HTTP request under the cursor and confirm before sending",
        move |ctx, _| {
            let line = ctx.document().position(ctx.selection().cursor()?)?.line;
            let req = request(&ctx.document().contents()?, line as usize)?;
            if !ctx.process().executable_exists("curl")? {
                return Err("Install curl to send HTTP requests".into());
            }
            let prompt = format!(
                "Send {} {} with {} headers and {} body bytes?",
                req.method,
                req.url,
                req.headers.len(),
                req.body.len()
            );
            let value = serde_json::to_string(&req).map_err(|e| e.to_string())?;
            ctx.ui().confirm(&prompt, submit, &value)
        },
    );
}
mitos_plugin::export!(setup);
