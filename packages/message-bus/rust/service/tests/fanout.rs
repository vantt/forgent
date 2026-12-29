//! An event reaches every subscriber.

use fgos_message_bus::fanout::{fan_out, Subscriber};
use fgos_message_bus::item::{Answer, Item};

#[test]
fn every_subscriber_takes_an_event_though_one_before_it_fails_and_each_item_is_answered_once() {
    let item: Item = serde_json::from_str(
        r#"{"v":1,"id":"n","channel":"notice","createdAtMs":1,"deadlineMs":2,"body":{}}"#,
    )
    .unwrap();
    let say = |items: &[&Item], emit: &mut dyn FnMut(Answer), word: &str| {
        for item in items {
            emit(Answer {
                id: item.id.clone(),
                answer: word.to_owned(),
                code: None,
            });
        }
    };
    let panics = |_: &[&Item], _: &mut dyn FnMut(Answer)| panic!("a subscriber fails");
    let takes = |items: &[&Item], emit: &mut dyn FnMut(Answer)| {
        say(items, emit, "began");
        say(items, emit, "done");
    };
    let refuses = |items: &[&Item], emit: &mut dyn FnMut(Answer)| {
        say(items, emit, "began");
        say(items, emit, "refused");
    };
    let mut words = Vec::new();
    fan_out(
        &[
            Subscriber {
                name: "first",
                take: &panics,
            },
            Subscriber {
                name: "second",
                take: &takes,
            },
            Subscriber {
                name: "third",
                take: &refuses,
            },
        ],
        &[&item],
        &mut |answer| words.push(answer.answer),
    );
    assert_eq!(words, ["began", "done"]);
}
