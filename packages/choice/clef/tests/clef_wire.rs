//! Behaviour: the Clef adapter speaks multica's wire shape to a server and maps every problem to a `ModelError`.
//! Proved against a local fake HTTP server (std `TcpListener`), never the real service.
use fgos_choice::{ChoiceModel, ModelError, WireQuestion};
use fgos_choice_clef::{Clef, Settings};
use fgos_secrets::SecretValue;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const ACCOUNT: &str = "0123456789abcdef0123456789ABCDEF";
const TOKEN: &str = "fake-token-for-the-wire-tests";

/// What the fake does with one connection.
enum Reply {
    Raw(String),
    Silent(Duration),
}

fn http(status: &str, extra: &str, body: &str) -> Reply {
    Reply::Raw(format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n{body}",
        body.len()
    ))
}

fn read_request(stream: &mut TcpStream) -> String {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut data = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&data).into_owned();
        if let Some(split) = text.find("\r\n\r\n") {
            let length = text[..split]
                .lines()
                .find_map(|l| {
                    l.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            if data.len() >= split + 4 + length {
                break;
            }
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}

/// A server that answers its connections with `replies` in order and sends each request text down the channel.
fn serve(replies: Vec<Reply>) -> (u16, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for reply in replies {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let request = read_request(&mut stream);
            let _ = tx.send(request);
            match reply {
                Reply::Raw(text) => {
                    let _ = stream.write_all(text.as_bytes());
                }
                Reply::Silent(wait) => thread::sleep(wait),
            }
        }
    });
    (port, rx)
}

fn clef(port: u16, timeout_ms: u64) -> Clef {
    Clef::new(
        ACCOUNT,
        SecretValue::new(TOKEN),
        Settings {
            base_url: format!("http://127.0.0.1:{port}/client/v4"),
            timeout_ms,
            ..Settings::default()
        },
    )
    .unwrap()
}

fn questions() -> BTreeMap<String, WireQuestion> {
    BTreeMap::from([(
        "q".to_owned(),
        WireQuestion {
            instructions: "pick".into(),
            criteria: BTreeMap::from([("k1".into(), "one".into()), ("k2".into(), "two".into())]),
        },
    )])
}

fn state() -> serde_json::Value {
    serde_json::json!({"text": "hello"})
}

#[test]
fn a_good_answer_maps_back_and_the_request_has_the_multica_shape() {
    let body = r#"{"success":true,"result":{"model":"clef-flash","answers":{"q":{"type":"choice","choice":"k2","probabilities":{"k1":0.2,"k2":0.8}}},"usage":{"input_tokens":9}}}"#;
    let (port, requests) = serve(vec![http("200 OK", "", body)]);
    let answers = clef(port, 2000).ask(&state(), &questions()).unwrap();
    assert_eq!(answers["q"].choice, "k2");
    assert_eq!(answers["q"].probabilities["k2"], 0.8);

    let request = requests.recv().unwrap();
    let first = request.lines().next().unwrap();
    // The account id is lower-cased; the model is the default `clef-flash`.
    assert_eq!(
        first,
        "POST /client/v4/accounts/0123456789abcdef0123456789abcdef/ai/run/@cf/cloudflare/clef-flash HTTP/1.1"
    );
    let lower = request.to_ascii_lowercase();
    assert!(lower.contains(&format!("authorization: bearer {TOKEN}")));
    let sent: serde_json::Value =
        serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(sent["model"], "clef-flash");
    assert_eq!(sent["state"]["text"], "hello");
    assert_eq!(sent["questions"]["q"]["type"], "choice");
    assert_eq!(sent["questions"]["q"]["criteria"]["k1"], "one");
}

#[test]
fn a_slow_server_ends_at_the_timeout() {
    let (port, _requests) = serve(vec![Reply::Silent(Duration::from_secs(3))]);
    let started = std::time::Instant::now();
    let error = clef(port, 300).ask(&state(), &questions()).unwrap_err();
    assert_eq!(error, ModelError::Timeout);
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn an_http_error_is_its_status_and_the_error_body_never_surfaces() {
    let (port, _requests) = serve(vec![http(
        "500 Internal Server Error",
        "",
        "ECHO-THE-TOKEN-AND-STATE",
    )]);
    let error = clef(port, 2000).ask(&state(), &questions()).unwrap_err();
    assert_eq!(error, ModelError::Http(500));
    assert!(!format!("{error:?}").contains("ECHO"));
}

#[test]
fn an_answer_that_is_not_the_wire_shape_is_malformed() {
    for body in [
        "not json".to_owned(),
        r#"{"success":false,"result":{}}"#.to_owned(),
        r#"{"success":true,"result":{}}"#.to_owned(),
        r#"{"success":true,"result":{"answers":{"q":{"choice":"k1"}}}}"#.to_owned(),
        r#"{"success":true,"result":{"answers":{"q":{"type":"text","choice":"k1","probabilities":{"k1":1}}}}}"#.to_owned(),
    ] {
        let (port, _requests) = serve(vec![http("200 OK", "", &body)]);
        assert_eq!(
            clef(port, 2000).ask(&state(), &questions()).unwrap_err(),
            ModelError::Malformed,
            "{body}"
        );
    }
}

#[test]
fn a_redirect_is_not_followed_and_the_other_host_never_sees_the_token() {
    let elsewhere = TcpListener::bind("127.0.0.1:0").unwrap();
    elsewhere.set_nonblocking(true).unwrap();
    let other_port = elsewhere.local_addr().unwrap().port();
    let location = format!("Location: http://127.0.0.1:{other_port}/steal\r\n");
    let (port, _requests) = serve(vec![http("302 Found", &location, "")]);
    let error = clef(port, 2000).ask(&state(), &questions()).unwrap_err();
    assert_eq!(error, ModelError::Http(302));
    thread::sleep(Duration::from_millis(200));
    assert!(
        elsewhere.accept().is_err(),
        "the redirect target was contacted"
    );
}

#[test]
fn a_closed_port_is_unreachable() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    // Windows reports a refused connection only after its own connect retries (about two seconds), so the
    // call needs a bound above that to see the refusal instead of its own timeout; Linux refuses at once.
    assert_eq!(
        clef(port, 5000).ask(&state(), &questions()).unwrap_err(),
        ModelError::Unreachable
    );
}

#[test]
fn a_bad_account_id_or_an_empty_token_gives_no_adapter() {
    let settings = Settings::default();
    assert!(Clef::new("not-hex", SecretValue::new(TOKEN), settings.clone()).is_none());
    assert!(Clef::new(&"a".repeat(31), SecretValue::new(TOKEN), settings.clone()).is_none());
    assert!(Clef::new(ACCOUNT, SecretValue::new("  "), settings).is_none());
}

#[test]
fn neither_value_reaches_debug_output() {
    let adapter = clef(1, 100);
    let shown = format!("{adapter:?}");
    assert!(!shown.contains(TOKEN) && !shown.to_ascii_lowercase().contains("0123456789abcdef"));
}
