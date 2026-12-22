use mitos_plugin::{PickerAction, PickerItem, Plugin, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Request {
    method: String,
    url: String,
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
        .ok_or("Expected GET or HEAD followed by an HTTP URL")?;
    if !matches!(method, "GET" | "HEAD")
        || words.next().is_some()
        || block.any(|l| !l.trim().is_empty())
    {
        return Err("Use GET or HEAD with a URL only. Separate requests with ###.".into());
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
    Ok(Request {
        method: method.into(),
        url: url.into(),
    })
}

fn setup(editor: &mut Plugin) {
    let submit = editor.response(|ctx, value| {
        let req: Request = serde_json::from_str(value).map_err(|e| e.to_string())?;
        let mut argv = vec![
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
        ];
        if req.method == "HEAD" {
            argv.push("--head");
        }
        argv.extend(["--url", &req.url]);
        let out = ctx.process().run(&argv)?;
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
            let prompt = format!("Send {} {}?", req.method, req.url);
            let value = serde_json::to_string(&req).map_err(|e| e.to_string())?;
            ctx.ui().confirm(&prompt, submit, &value)
        },
    );
}
mitos_plugin::export!(setup);
