use super::*;
use book::parse_grade;

fn call(request: Value) -> Value {
    execute(&request.to_string(), &[]).unwrap()
}

fn fixture() -> Value {
    json!({
        "v":1, "savedAt":1796000000123_i64, "demo":false,
        "subjects":["Matematica","Italiano","Storia"],
        "grades":[
            {"id":"a","subject":"Matematica","value":6.0,"date":"2027-01-17","ts":3,"note":"Città 📖"},
            {"id":"b","subject":"Matematica","value":8.0,"date":"2027-01-31","ts":1,"type":"Orale"},
            {"id":"c","subject":"Italiano","value":10.0,"date":"2027-02-01","ts":2}
        ],
        "settings":{"cutoff":"2027-01-31","mode":"subjects"}
    })
}

fn draft() -> Value {
    json!({"subject":"matematica","raw":"7−","day":"2027-01-31","type":"Orale"})
}

#[test]
fn grades_keep_android_labels() {
    for (raw, score, label) in [
        (" 6 + ", 6.25, "6+"),
        ("6.50", 6.5, "6½"),
        ("7–", 6.75, "7-"),
        ("7−", 6.75, "7-"),
        ("7/6", 6.5, "6/7"),
        ("6,75", 6.75, "6,75"),
        ("9½", 9.5, "9½"),
        ("10", 10.0, "10"),
    ] {
        assert_eq!(parse_grade(raw), Some((score, label.into())));
    }
    for raw in [
        "1", "2-", "10+", "7/9", "8/8", "6.5+", "6e0", "7.001", "NaN", "",
    ] {
        assert_eq!(parse_grade(raw), None);
    }
}

#[test]
fn guest_and_backup_roundtrip_preserves_old_fields() {
    let before = fixture();
    let result = call(json!({"op":"backup","strict":true,"text":before.to_string()}));
    assert_eq!(result, before);
    let demo = include_str!("../../app/src/main/res/raw/registro_demo.json");
    let book = Book::read(demo, true).unwrap();
    assert!(book.demo && book.grades.len() >= 10);
    let save = json!({"kind":"save","id":"real","draft":draft(),"ts":4,"note":"🙂"});
    let after = call(json!({"op":"change","book":book,"change":save}));
    assert_eq!(after["book"]["grades"].as_array().unwrap().len(), 1);
    assert_eq!(after["book"]["grades"][0]["note"], "🙂");
    assert_eq!(after["book"]["demo"], false);
    assert_eq!(
        call(json!({"op":"empty","today":"2026-08-31"}))["settings"]["cutoff"],
        "2026-01-31"
    );
    assert_eq!(
        call(json!({"op":"empty","today":"2026-09-01"}))["settings"]["cutoff"],
        "2027-01-31"
    );
}

#[test]
fn invalid_backups_do_not_replace_existing_grades() {
    let bad = |book: Value| assert!(Book::read(&book.to_string(), true).is_err());
    let mut invalid = fixture();
    invalid["grades"][1]["id"] = json!("a");
    bad(invalid);
    for (field, value) in [
        ("subject", json!("unknown")),
        ("id", json!("")),
        ("value", json!(10.1)),
        ("date", json!("2026-02-29")),
        ("date", json!("2027-1-2")),
        ("note", json!({})),
        ("label", json!(7)),
    ] {
        let mut book = fixture();
        book["grades"][0][field] = value;
        bad(book);
    }
    let mut old = fixture();
    old["grades"][0]["label"] = json!(6);
    assert!(Book::read(&old.to_string(), false).is_ok());
    let mut many = fixture();
    many["subjects"] = json!(vec!["X"; 61]);
    bad(many);
    assert!(Book::read(&" ".repeat(2 * 1024 * 1024 + 1), true)
        .unwrap_err()
        .contains("2 MiB"));
    assert!(Book::read("{", true).is_err());
}

#[test]
fn edits_keep_stable_ids_and_reject_a_stale_revision() {
    let before = fixture();
    let edit = json!({"kind":"save","old":before["grades"][0],"draft":draft(),"id":"new","ts":5,"note":"edit"});
    let after = call(json!({"op":"change","book":before,"change":edit}))["book"].clone();
    assert_eq!(after["grades"][2]["id"], "a");
    assert_eq!(after["grades"][2]["ts"], 3);
    assert_eq!(after["grades"][2]["value"], 6.75);
    assert_eq!(after["grades"][2]["subject"], "Matematica");
    assert_eq!(after["grades"][0], before["grades"][1]);
    assert_eq!(
        call(json!({"op":"change","book":after,"change":edit})),
        json!({})
    );
    let mut changed = after;
    changed["grades"][2]["note"] = json!("altro dispositivo");
    for action in [edit, json!({"kind":"delete","row":before["grades"][0]})] {
        let op = json!({"op":"change","book":changed,"change":action});
        assert!(execute(&op.to_string(), &[])
            .unwrap_err()
            .contains("cambiato"));
    }
}

#[test]
fn no_cross_account_state_and_no_overwrite_on_retry() {
    let save = json!({"kind":"save","draft":draft(),"id":"attempt","ts":5,"note":"primo"});
    let after = call(json!({"op":"change","book":fixture(),"change":save}))["book"].clone();
    let second = call(json!({"op":"empty","today":"2026-10-12"}));
    assert_eq!(second["grades"], json!([]));
    let mut other = save.clone();
    other["note"] = json!("collisione");
    assert!(execute(
        &json!({"op":"change","book":after,"change":other}).to_string(),
        &[]
    )
    .is_err());
    assert_eq!(
        call(json!({"op":"change","book":after,"change":save})),
        json!({})
    );
    other = save;
    other["id"] = json!("attempt-2");
    let both = call(json!({"op":"change","book":after,"change":other}));
    assert_eq!(both["book"]["grades"].as_array().unwrap().len(), 5);
}

#[test]
fn periods_averages_and_simulation_match_gradebook_rules() {
    let mut book: Book = serde_json::from_value(fixture()).unwrap();
    let report = report::report(&book, 0).unwrap();
    assert_eq!(report.averages, [Some(8.5), Some(7.0), Some(10.0)]);
    assert_eq!(report.previous, Some(6.0));
    assert_eq!(report.subjects["Matematica"].means, [6.0, 7.0]);
    assert_eq!(report.subjects["Storia"].averages, [None; 3]);
    assert_eq!(report.latest, [0, 2, 1]);
    assert_eq!(report.timeline[2].mean, 8.5);
    assert_eq!(report::report(&book, 1).unwrap().rows, [1, 0]);
    assert_eq!(report::report(&book, 2).unwrap().rows, [2]);
    assert_eq!(
        report.totals.needed("Matematica", "8", false),
        Some([10.0, 9.0, 8.75])
    );
    assert_eq!(
        report.totals.needed("Matematica", "8", true).unwrap()[0],
        4.0
    );
    assert_eq!(report.totals.predict("Storia", "7+").unwrap().0, 7.25);
    book.settings.mode = book::Mode::All;
    let all = report::report(&book, 0).unwrap();
    assert_eq!(all.averages[0], Some(8.0));
    assert_eq!(all.totals.needed("Matematica", "8", true).unwrap()[0], 8.0);
    assert_eq!(all.totals.predict("Storia", "7").unwrap().1, 7.75);
}

#[test]
fn screenshot_import_checks_aliases_dates_and_duplicates_again_at_commit() {
    let english =
        json!({"subject":"Lingua inglese","day":"2026-10-12","type":"Scritto","raw":"6/7"});
    let same = json!({"subject":"Inglese","day":"2026-10-12","type":"Scritto","raw":"6½"});
    let existing = json!({"subject":"Lingua e letteratura italiana","day":"2027-02-01","type":"Scritto","raw":"10"});
    let batch = json!([english, same, existing]);
    let rows: Vec<scan::Row> = serde_json::from_value(batch.clone()).unwrap();
    let book: Book = serde_json::from_value(fixture()).unwrap();
    assert_eq!(scan::duplicates(&book, &rows), [false, true, true]);
    let import = json!({"kind":"import","rows":batch,"ids":["x","y","z"],"ts":42});
    let after = call(json!({"op":"change","book":fixture(),"change":import}));
    assert_eq!(after["added"], 1);
    assert_eq!(after["book"]["grades"][3]["subject"], "Inglese");
    let request = json!({"op":"change","book":after["book"],"change":import});
    assert_eq!(
        execute(&request.to_string(), &[]).unwrap_err(),
        "Tutti i voti sono già presenti."
    );
    let mut invalid = import;
    invalid["rows"][1]["day"] = json!("2026-02-29");
    let request = json!({"op":"change","book":fixture(),"change":invalid});
    assert!(execute(&request.to_string(), &[])
        .unwrap_err()
        .contains("riga 2"));
}

#[test]
fn screenshot_fallback_joins_columns_and_keeps_unreadable_dates_blank() {
    let op = json!({"op":"scan","image":{"width":100,"height":120,"names":["Italiano"],"words":[],"lines":[
        ["7+ Orale 04 / 11 / 26 10:30",48,11,86,20],["Italiano",5,10,39,20],
        ["Storia 8 31/02/2026",4,32,89,44],["6½",5,60,30,70]
    ]}});
    let result = execute(&op.to_string(), &vec![0; 26 * 120]).unwrap();
    assert_eq!(result["rows"].as_array().unwrap().len(), 3);
    assert_eq!(
        result["rows"][0],
        json!({"subject":"Italiano","raw":"7+","type":"Orale","day":"2026-11-04"})
    );
    assert_eq!(result["rows"][1]["day"], "");
    assert_eq!(result["rows"][2]["subject"], "Storia");
    assert_eq!(result["rows"][2]["day"], "");
    assert!(execute(&op.to_string(), &[0; 2]).is_err());
}

#[test]
fn adjacent_badges_cannot_borrow_each_others_date() {
    let mut pixels = vec![0; 52 * 200];
    for start in [40, 130] {
        for y in start..start + 16 {
            pixels[y * 52 + 5..y * 52 + 37].fill(0x0080ff);
        }
    }
    let op = json!({"op":"scan","image":{"width":200,"height":200,"names":["Italiano","Storia"],"lines":[],"words":[
        ["Italiano",50,28,95,40],["7",15,41,20,53],["20/10/26",50,51,140,68],
        ["Storia",50,118,95,130],["8",15,131,20,143]
    ]}});
    let result = execute(&op.to_string(), &pixels).unwrap();
    assert_eq!(result["rows"].as_array().unwrap().len(), 2);
    assert_eq!(result["rows"][0]["day"], "2026-10-20");
    assert_eq!(result["rows"][1]["day"], "");
}
