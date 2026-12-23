//! The item file: today's byte layout, the facts a legacy file never had, and the diff of a file.

use fgos_work_item::model::refusal::code;
use fgos_work_item::render::{
    diff, item_fields_of_text, prose_of, render_item, render_item_over, Field, Scope,
};

use crate::render::support::*;

const PROSE: &str = "\n# Why\n\nbecause\n\n# Done when\n\nit works\n\n# Notes\n\n...\n";

#[test]
fn an_item_renders_in_todays_byte_layout_with_its_prose_untouched() {
    let mut c = created("p-7r4yxkqx3e", "Idle leads: cannot be woken", "proposed");
    c.priority = "P0".into();
    c.area = "session-host".into();
    c.created_by = Some("supervisor:fgos-udwl@fg-server2".into());
    let rendered = render_item(&item_view(c), "p-7r4yxkqx3e", PROSE).unwrap();
    let expected = format!(
        "---\nid: p-7r4yxkqx3e\ntitle: \"Idle leads: cannot be woken\"\nstatus: proposed\npriority: P0\narea: session-host\ncreated: 2026-12-10\ncreatedBy: supervisor:fgos-udwl@fg-server2\n---\n{PROSE}"
    );
    assert_eq!(rendered.text, expected);
    assert_eq!(prose_of(&rendered.text).unwrap(), PROSE);
}

#[test]
fn the_blob_sha_is_that_of_the_text_the_render_returns() {
    let rendered = render_item(&item_view(created("p-a", "t", "todo")), "p-a", PROSE).unwrap();
    assert_eq!(
        rendered.blob_sha,
        fgos_work_item::render::blob_sha(&rendered.text)
    );
    assert_eq!(rendered.blob_sha.len(), 40);
}

#[test]
fn store_facts_render_after_area_and_unset_ones_leave_no_line() {
    let mut c = created("p-a", "t", "todo");
    c.status_c = Some("in-review".into());
    c.work_type = "bug".into();
    c.goal_rank = Some(2);
    c.active = Some(true);
    c.ceiling = Some("plan".into());
    c.links = Some(fgos_work_item::model::event::Links {
        source: vec!["ds-x".into()],
        depends_on: vec!["p-b".into()],
        parent: Some("p-c".into()),
        ..Default::default()
    });
    let text = render_item(&item_view(c), "p-a", "").unwrap().text;
    assert_eq!(
        text,
        "---\nid: p-a\ntitle: t\nstatus: todo\nstatusC: in-review\narea: work\nworkType: bug\nsource:\n  - ds-x\ndependsOn:\n  - p-b\nparent: p-c\ngoalRank: 2\nactive: true\nceiling: plan\ncreated: 2026-12-10\n---\n"
    );
}

#[test]
fn a_ceiling_recorded_under_the_old_word_renders_and_loads_as_shape() {
    let mut c = created("p-a", "t", "todo");
    c.ceiling = Some("exploring".into());
    let text = render_item(&item_view(c), "p-a", "").unwrap().text;
    assert!(text.contains("ceiling: shape\n"), "{text}");
    let by_hand = text.replace("ceiling: shape", "ceiling: exploring");
    assert_eq!(
        item_fields_of_text(&by_hand).unwrap(),
        item_fields_of_text(&text).unwrap()
    );
}

#[test]
fn an_unknown_item_is_refused() {
    let err = render_item(&item_view(created("p-a", "t", "todo")), "p-zz", "").unwrap_err();
    assert_eq!(err.code, code::UNKNOWN_ITEM);
}

#[test]
fn the_diff_names_each_changed_field_and_ignores_prose() {
    let view = item_view(created("p-a", "t", "todo"));
    let last = render_item(&view, "p-a", PROSE).unwrap().text;
    let edited = last
        .replace("status: todo", "status: blocked")
        .replace("because", "a different reason")
        .replace(
            "created: 2026-12-10\n",
            "created: 2026-12-10\nceiling: plan\n",
        );
    let changes = diff(Scope::Item, &last, &edited).unwrap();
    let names: Vec<&str> = changes.iter().map(|c| c.field.as_str()).collect();
    assert_eq!(names, ["ceiling", "status"]);
    assert_eq!(changes[1].was, Some(Field::Str("todo".into())));
    assert_eq!(changes[1].now, Some(Field::Str("blocked".into())));
    assert_eq!(changes[0].was, None);

    let prose_only = last.replace("because", "something else");
    assert!(diff(Scope::Item, &last, &prose_only).unwrap().is_empty());
}

#[test]
fn a_file_without_frontmatter_cannot_be_diffed() {
    assert!(diff(Scope::Item, "---\nid: a\n---\n", "no frontmatter").is_err());
}

#[test]
fn a_default_domain_or_work_type_line_is_no_change() {
    let view = item_view(created("p-a", "t", "todo"));
    let last = render_item(&view, "p-a", "").unwrap().text;
    let explicit = last.replace(
        "area: work\n",
        "area: work\ndomain: coding\nworkType: feature\n",
    );
    assert!(diff(Scope::Item, &last, &explicit).unwrap().is_empty());
    // And rendering over that file keeps the lines as written.
    assert_eq!(
        render_item_over(&view, "p-a", &explicit).unwrap().text,
        explicit
    );
}

#[test]
fn a_render_over_a_file_keeps_frontmatter_entries_it_does_not_model_where_they_are() {
    // A file claim-planner wrote: planner and host lines between modeled ones, a comment after one.
    let file = "---\nid: p-a\ntitle: \"old title\"\nstatus: todo\nplanner: planner-7\nhost: fg-server2\n# claimed on 2026-12-09\npriority: P2\narea: work\ncreated: 2026-12-10\n---\nprose stays\n";
    let mut c = created("p-a", "a much longer new title", "todo");
    c.priority = "P0".into();
    let out = render_item_over(&item_view(c), "p-a", file).unwrap().text;
    assert_eq!(
        out,
        "---\nid: p-a\ntitle: a much longer new title\nstatus: todo\nplanner: planner-7\nhost: fg-server2\n# claimed on 2026-12-09\npriority: P0\narea: work\ncreated: 2026-12-10\n---\nprose stays\n"
    );
}

#[test]
fn a_render_over_a_file_inserts_a_missing_fact_in_file_order_and_drops_one_the_view_lost() {
    let file = "---\nid: p-a\ntitle: t\nstatus: todo\nceiling: plan\nplanner: x\npriority: P2\narea: work\ncreated: 2026-12-10\n---\n";
    let mut c = created("p-a", "t", "todo");
    c.goal_rank = Some(4);
    let out = render_item_over(&item_view(c), "p-a", file).unwrap().text;
    assert_eq!(
        out,
        "---\nid: p-a\ntitle: t\nstatus: todo\nplanner: x\npriority: P2\narea: work\ngoalRank: 4\ncreated: 2026-12-10\n---\n"
    );
}

#[test]
fn a_render_over_a_crlf_file_inserts_crlf_lines() {
    let file = "---\r\nid: p-a\r\ntitle: t\r\nstatus: todo\r\npriority: P2\r\narea: work\r\ncreated: 2026-12-10\r\n---\r\nbody\r\n";
    let mut c = created("p-a", "t", "todo");
    c.goal_rank = Some(1);
    assert_eq!(
        render_item_over(&item_view(c), "p-a", file).unwrap().text,
        "---\r\nid: p-a\r\ntitle: t\r\nstatus: todo\r\npriority: P2\r\narea: work\r\ngoalRank: 1\r\ncreated: 2026-12-10\r\n---\r\nbody\r\n"
    );
}
