//! An event reaches every subscriber that wants its name.

use fgos_message_bus::fanout::{fan_out, Subscriber};
use fgos_message_bus::item::{Answer, Item};

#[test]
fn every_subscriber_takes_an_event_though_one_before_it_fails_and_each_item_is_answered_once() {
    let item: Item = serde_json::from_str(
        r#"{"v":1,"id":"n","channel":"broadcast","createdAtMs":1,"deadlineMs":2,"body":{}}"#,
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
                names: &[],
                take: &panics,
            },
            Subscriber {
                name: "second",
                names: &[],
                take: &takes,
            },
            Subscriber {
                name: "third",
                names: &[],
                take: &refuses,
            },
        ],
        &[&item],
        &mut |answer| words.push(answer.answer),
    );
    // The one that failed is said, so the bus counts it.
    assert_eq!(words, ["began", "done"]);
}

#[test]
fn a_subscriber_gets_the_names_it_declared_and_nameless_items_and_what_nobody_wants_is_filtered() {
    let item = |id: &str, name: Option<&str>| -> Item {
        let mut item: Item = serde_json::from_str(
            r#"{"v":1,"id":"n","channel":"broadcast","createdAtMs":1,"deadlineMs":2,"body":{}}"#,
        )
        .unwrap();
        item.id = id.to_owned();
        item.name = name.map(str::to_owned);
        item
    };
    let items = [
        item("a", Some("x.wanted")),
        item("b", Some("x.other")),
        item("c", None),
    ];
    let got = std::cell::RefCell::new(Vec::new());
    let take = |items: &[&Item], emit: &mut dyn FnMut(Answer)| {
        for item in items {
            got.borrow_mut().push(item.id.clone());
            emit(Answer {
                id: item.id.clone(),
                answer: "done".to_owned(),
                code: None,
            });
        }
    };
    let names = ["x.wanted".to_owned()];
    let mut said = Vec::new();
    fan_out(
        &[Subscriber {
            name: "one",
            names: &names,
            take: &take,
        }],
        &items.iter().collect::<Vec<_>>(),
        &mut |answer| said.push((answer.id, answer.answer, answer.code)),
    );
    assert_eq!(*got.borrow(), ["a", "c"]);
    assert_eq!(
        said,
        [
            ("a".to_owned(), "done".to_owned(), None),
            (
                "b".to_owned(),
                "done".to_owned(),
                Some("filtered".to_owned())
            ),
            ("c".to_owned(), "done".to_owned(), None)
        ]
    );
}
