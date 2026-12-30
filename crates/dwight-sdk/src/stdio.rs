use crate::{Plugin, Result};
use dwight_protocol::{MAX_FRAME_BYTES, PLUGIN_PROTOCOL_VERSION, PluginCall};
use serde_json::{Value, json, to_value};
use std::io;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

/// Serve one request at a time until the host closes stdin. Reserve stdout for
/// length-prefixed JSON-RPC messages; send plugin diagnostics to stderr.
pub async fn serve(plugin: impl Plugin) -> io::Result<()> {
    let mut input = BufReader::new(tokio::io::stdin());
    let mut output = tokio::io::stdout();
    while !input.fill_buf().await?.is_empty() {
        let len = input.read_u32().await? as usize;
        if len > MAX_FRAME_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "request too large",
            ));
        }
        let mut frame = vec![0; len];
        input.read_exact(&mut frame).await?;
        let Some(response) = respond(&plugin, &frame).await else {
            continue;
        };
        let mut bytes = serde_json::to_vec(&response)?;
        if bytes.len() > MAX_FRAME_BYTES {
            bytes = serde_json::to_vec(&error(&response["id"], -32001, "response too large"))?;
            if bytes.len() > MAX_FRAME_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "response id too large",
                ));
            }
        }
        output.write_u32(bytes.len() as u32).await?;
        output.write_all(&bytes).await?;
        output.flush().await?;
    }
    Ok(())
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

async fn respond(plugin: &dyn Plugin, frame: &[u8]) -> Option<Value> {
    let Ok(mut request) = serde_json::from_slice::<Value>(frame) else {
        return Some(error(&Value::Null, -32700, "parse error"));
    };
    if request["jsonrpc"] != "2.0" || !request["method"].is_string() {
        return Some(error(&Value::Null, -32600, "invalid request"));
    }
    // Plugin v1 defines no fire-and-forget operations.
    let id = request.get_mut("id")?.take();
    if !(id.is_string() || id.is_number() || id.is_null()) {
        return Some(error(&Value::Null, -32600, "invalid request id"));
    }
    if !matches!(
        request["method"].as_str(),
        Some("plugin.version" | "plugin.query" | "plugin.preview" | "plugin.execute")
    ) {
        return Some(error(&id, -32601, "method not found"));
    }
    if matches!(request.get("params"), None | Some(Value::Null)) {
        request["params"] = json!({});
    }
    let Ok(call) = serde_json::from_value(request) else {
        return Some(error(&id, -32602, "invalid params"));
    };
    Some(match dispatch(plugin, call).await {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(err) => error(&id, -32000, &err.to_string()),
    })
}

async fn dispatch(plugin: &dyn Plugin, call: PluginCall) -> Result<Value> {
    Ok(match call {
        PluginCall::Version {} => json!(PLUGIN_PROTOCOL_VERSION),
        PluginCall::Query { context, query } => to_value(plugin.query(&context, query).await?)?,
        PluginCall::Preview { context, token } => {
            to_value(plugin.preview(&context, &token).await?)?
        }
        PluginCall::Execute { context, action } => {
            to_value(plugin.execute(&context, action).await?)?
        }
    })
}
