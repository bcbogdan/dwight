use dwight_plugin_hello::Hello;
use dwight_protocol::MAX_FRAME_BYTES;
use dwight_sdk::{ActionRequest, Context, Plugin, Query, Value, json};
use std::io::{Cursor, Read, Write};
use std::process::{Command, Output, Stdio};

fn run(input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dwight-plugin-hello"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn exchange(requests: &[Value]) -> Vec<Value> {
    let mut input = vec![];
    for request in requests {
        let frame = serde_json::to_vec(request).unwrap();
        input.extend((frame.len() as u32).to_be_bytes());
        input.extend(frame);
    }
    let output = run(&input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut stream = Cursor::new(output.stdout.as_slice());
    let mut replies = Vec::new();
    while stream.position() < output.stdout.len() as u64 {
        let mut size = [0; 4];
        stream.read_exact(&mut size).unwrap();
        let len = u32::from_be_bytes(size) as usize;
        assert!(len <= MAX_FRAME_BYTES);
        let mut frame = vec![0; len];
        stream.read_exact(&mut frame).unwrap();
        replies.push(serde_json::from_slice(&frame).unwrap());
    }
    replies
}

#[tokio::test]
async fn native_and_in_process_plugins_agree() {
    let ctx = Context {
        command: "greet".into(),
        cwd: ".".into(),
        args: Value::Null,
    };
    let query = Query { text: "HOL".into() };
    let action = ActionRequest {
        item_id: "es".into(),
        action_id: "choose".into(),
    };
    let replies = exchange(&[
        json!({"jsonrpc":"2.0","id":0,"method":"plugin.version"}),
        json!({"jsonrpc":"2.0","id":1,"method":"plugin.query","params":{"context":ctx,"query":query}}),
        json!({"jsonrpc":"2.0","id":2,"method":"plugin.preview","params":{"context":ctx,"token":"es"}}),
        json!({"jsonrpc":"2.0","id":"choose","method":"plugin.execute","params":{"context":ctx,"action":action}}),
    ]);
    assert_eq!(replies.len(), 4);
    assert_eq!(replies[0], json!({"jsonrpc":"2.0","id":0,"result":1}));
    let view = Hello.query(&ctx, query).await.unwrap();
    assert_eq!(view.items.len(), 1);
    assert_eq!(replies[1]["result"], json!(view));
    assert_eq!(
        replies[1]["result"]["items"][0]["preview"],
        json!({"kind":"lazy","value":"es"})
    );
    assert_eq!(
        replies[2]["result"],
        json!(Hello.preview(&ctx, "es").await.unwrap())
    );
    let outcome = Hello.execute(&ctx, action).await.unwrap();
    assert_eq!(
        replies[3],
        json!({"jsonrpc":"2.0","id":"choose","result":outcome})
    );
    assert_eq!(replies[3]["result"]["data"], "Hola");
    assert_eq!(
        replies[3]["result"]["effects"][0]["message"],
        "Hola, Dwight!"
    );
}

#[test]
fn v1_wire_format_matches_fixed_examples() {
    let replies = exchange(&[
        json!({"jsonrpc":"2.0","id":1,"method":"plugin.query","params":{
            "context":{"command":"greet","cwd":"."},
            "query":{"text":"HOL","future_option":true}
        }}),
        json!({"jsonrpc":"2.0","id":2,"method":"plugin.preview","params":{
            "context":{"command":"greet","cwd":"."},"token":"es"
        }}),
        json!({"jsonrpc":"2.0","id":"choose","method":"plugin.execute","params":{
            "context":{"command":"greet","cwd":"."},
            "action":{"item_id":"es","action_id":"choose"}
        }}),
    ]);

    // Keep both sides independent of the SDK types so a coordinated rename fails here.
    assert_eq!(
        replies,
        [
            json!({"jsonrpc":"2.0","id":1,"result":{
                "layout":"preview",
                "items":[{
                    "id":"es","title":"Hola",
                    "preview":{"kind":"lazy","value":"es"},
                    "actions":[{"id":"choose","title":"Choose greeting"}]
                }]
            }}),
            json!({"jsonrpc":"2.0","id":2,"result":{
                "kind":"text","content":"Hola, Dwight!"
            }}),
            json!({"jsonrpc":"2.0","id":"choose","result":{
                "data":"Hola","effects":[{"effect":"toast","message":"Hola, Dwight!"}]
            }}),
        ]
    );
}

#[test]
fn bad_requests_do_not_break_later_calls() {
    let replies = exchange(&[
        json!({"jsonrpc":"2.0","method":"ignored.notification"}),
        json!({"jsonrpc":"2.0","id":1,"method":"unknown"}),
        json!({"jsonrpc":"2.0","id":2,"method":"plugin.query","params":{}}),
        json!({"jsonrpc":"2.0","id":3,"method":"plugin.preview","params":{
            "context":{"command":"greet","cwd":"."},"token":"missing"}}),
        json!({"jsonrpc":"2.0","id":4,"method":"plugin.version"}),
        json!({"jsonrpc":"2.0","id":5,"method":"plugin.version","params":null}),
    ]);
    assert_eq!(replies.len(), 5);
    for (reply, code) in replies.iter().zip([-32601, -32602, -32000]) {
        assert_eq!(reply["error"]["code"], code);
    }
    assert_eq!(replies[3]["result"], 1);
    assert_eq!(replies[4]["result"], 1);
}

#[test]
fn oversized_and_truncated_frames_fail() {
    for bytes in [
        &((MAX_FRAME_BYTES + 1) as u32).to_be_bytes()[..],
        &[0, 0, 0, 4, b'{'],
        &[0, 0],
    ] {
        assert!(!run(bytes).status.success());
    }
}
