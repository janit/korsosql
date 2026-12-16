use korsosql_translate::{
    changed_tables, strongest_effect, translate, translate_as, Action, Effect, Level, Step,
    UniqueRows,
};

fn sql(source: &str) -> Vec<String> {
    let steps = translate(source, None).unwrap_or_else(|e| panic!("{source}: {e}"));
    steps
        .into_iter()
        .flat_map(|step| match step {
            Step::Sql { statements, .. } => statements,
            other => panic!("expected SQL, got {other:?}"),
        })
        .collect()
}

fn one(source: &str) -> String {
    let statements = sql(source);
    assert_eq!(statements.len(), 1, "{statements:?}");
    statements[0].clone()
}

fn error(source: &str) -> String {
    match translate(source, None) {
        Ok(steps) => panic!("expected an error for {source}, got {steps:?}"),
        Err(e) => e.message,
    }
}

#[test]
fn section_1_query_becomes_one_select_with_join_group_and_having() {
    assert_eq!(
        one("VALKKAA k.nimi, PALJONKS(v.määrä) NIINKU yhteensä TOST käyttäjät NIINKU k \
             OTTAA MESSIIN velat NIINKU v SILLEE ET v.käyttäjä ON NIINKU k.tunnus \
             TIETSÄ MISS v.maksettu ON NIINKU VITUT PISTÄ PORUKOIHIN k.tunnus, k.nimi \
             MUT VAA NE PORUKAT JOIL PALJONKS(v.määrä) AINASKI 25 \
             JA NIINKO JÄRJESTYKSES yhteensä ALAS, k.nimi YLÖS MUT VAA 10;"),
        "SELECT \"k\".\"nimi\", sum(\"v\".\"määrä\") AS \"yhteensä\" FROM \"käyttäjät\" AS \"k\" \
         JOIN \"velat\" AS \"v\" ON \"v\".\"käyttäjä\" = \"k\".\"tunnus\" WHERE \"v\".\"maksettu\" = 0 \
         GROUP BY \"k\".\"tunnus\", \"k\".\"nimi\" HAVING sum(\"v\".\"määrä\") >= 25 \
         ORDER BY \"yhteensä\" DESC, \"k\".\"nimi\" ASC LIMIT 10"
    );
}

#[test]
fn create_table_maps_types_and_column_rules() {
    assert_eq!(
        one("DUUNAA TAULU velat (tunnus NUMERO PÄÄAVAIN, käyttäjä NUMERO PAKKO OLLA VIITTAA TOHON käyttäjät(tunnus), \
             määrä PILKKUNUMERO(10, 2) PAKKO OLLA KATO ET (määrä >= 0), maksettu JOO TAI EI TIETSÄ VITUT PAKKO OLLA, \
             lisätty AIKALEIMA TIETSÄ NYT());"),
        "CREATE TABLE \"velat\" (\"tunnus\" INTEGER PRIMARY KEY, \"käyttäjä\" INTEGER NOT NULL REFERENCES \"käyttäjät\" (\"tunnus\"), \
         \"määrä\" DECIMAL(10, 2) NOT NULL CHECK (\"määrä\" >= 0), \"maksettu\" BOOLEAN DEFAULT (0) NOT NULL, \
         \"lisätty\" TIMESTAMP DEFAULT (CURRENT_TIMESTAMP))"
    );
}

#[test]
fn acceptance_cases_from_section_10() {
    assert_eq!(
        one("VALKKAA 5 AINASKI 5, 5 EI AINASKAA 5;"),
        "SELECT 5 >= 5, 5 <= 5"
    );
    assert_eq!(
        one("VALKKAA TYHJII(EMT), TYHJII(0), EMT ON NIINKU EMT;"),
        "SELECT ((NULL) IS NULL), ((0) IS NULL), NULL = NULL"
    );
    assert_eq!(
        one("VALKKAA FIKSAA('yksi');"),
        "SELECT replace(replace('yksi', 'ks', 'x'), 'ts', 'z')"
    );
    assert_eq!(
        one("VALKKAA 'PAA VITTU' NIINKU \"TIETSÄ MISS\";"),
        "SELECT 'PAA VITTU' AS \"TIETSÄ MISS\""
    );
    assert_eq!(
        one("valkkaa 1 niinku lisätty, 2 niinku lisatty;"),
        "SELECT 1 AS \"lisätty\", 2 AS \"lisatty\""
    );
    assert_eq!(
        one("VALKKAA tunnus TOST velat MUT VAA 1, 1 JA NIINKO JÄRJESTYKSES tunnus ALAS;"),
        "SELECT \"tunnus\" FROM \"velat\" ORDER BY \"tunnus\" DESC LIMIT 1, 1"
    );
    assert_eq!(
        one("VALKKAA MONTAKS(*) TOST velat MUT VAA NE PORUKAT JOIL MONTAKS(*) > 2;"),
        "SELECT count(*) FROM \"velat\" HAVING count(*) > 2"
    );
    assert_eq!(
        translate(
            "YRITÄ PERKELE 'Hups'; JOS KUSEE PERKELE; HOMMA SELVÄ;",
            None
        )
        .unwrap(),
        vec![Step::Try {
            body: vec![Step::Raise {
                message: Some("'Hups'".to_string())
            }],
            handler: vec![Step::Raise { message: None }],
        }]
    );
    assert!(error("VALKKAA 1 MUT VAA -1;").contains("negative"));
}

#[test]
fn section_9_block_becomes_try_with_if_and_notice() {
    let steps = translate(
        "YRITÄ VAIHA velat PISTÄ määrä = määrä + 20 TIETSÄ MISS tunnus ON NIINKU 1; \
         JOS LÖYTYY (VALKKAA * TOST velat TIETSÄ MISS tunnus ON NIINKU 1 JA TIETSÄ määrä > 25) NII \
         PERKELE 'Nyt meni yli!'; HOMMA SELVÄ; JOS KUSEE OHO 'Peruttiin koko säätö.'; HOMMA SELVÄ;",
        None,
    )
    .unwrap();
    let Step::Try { body, handler } = &steps[0] else {
        panic!("{steps:?}")
    };
    assert_eq!(body.len(), 2);
    assert_eq!(
        body[1],
        Step::If {
            condition: "EXISTS (SELECT * FROM \"velat\" WHERE \"tunnus\" = 1 AND \"määrä\" > 25)"
                .to_string(),
            then: vec![Step::Raise {
                message: Some("'Nyt meni yli!'".to_string())
            }],
            otherwise: vec![],
        }
    );
    assert_eq!(
        handler,
        &vec![Step::Message {
            level: Level::Notice,
            message: "'Peruttiin koko säätö.'".to_string()
        }]
    );
}

#[test]
fn case_insensitive_distinct_moves_limit_to_the_browser() {
    let steps = translate("VALKKAA NIINKU nimi TOST käyttäjät MUT VAA 2, 5;", None).unwrap();
    let Step::Sql {
        statements,
        unique_rows,
        ..
    } = &steps[0]
    else {
        panic!()
    };
    assert_eq!(
        statements,
        &vec!["SELECT \"nimi\" FROM \"käyttäjät\"".to_string()]
    );
    assert_eq!(
        unique_rows,
        &Some(UniqueRows {
            ignore_case: true,
            offset: 2,
            limit: Some(5)
        })
    );
    assert_eq!(
        one("VALKKAA x TOST (VALKKAA NIINKU VITTU nimi TOST t) NIINKU s;"),
        "SELECT \"x\" FROM (SELECT DISTINCT \"nimi\" FROM \"t\") AS \"s\""
    );
    assert!(error("VALKKAA x TOST (VALKKAA NIINKU nimi TOST t) NIINKU s;").contains("outermost"));
}

#[test]
fn delete_and_update_with_order_and_limit_go_through_rowid() {
    assert_eq!(
        one("VIE TOST velat TIETSÄ MISS määrä > 1 JA NIINKO JÄRJESTYKSES määrä ALAS MUT VAA 2;"),
        "DELETE FROM \"velat\" WHERE rowid IN (SELECT rowid FROM \"velat\" WHERE \"määrä\" > 1 ORDER BY \"määrä\" DESC LIMIT 2)"
    );
    assert_eq!(
        one("VAIHA velat PISTÄ maksettu = JOO MUT VAA 1 JA NÄYTÄ VIEL tunnus;"),
        "UPDATE \"velat\" SET \"maksettu\" = 1 WHERE rowid IN (SELECT rowid FROM \"velat\" LIMIT 1) RETURNING \"tunnus\""
    );
    assert_eq!(
        one("VIE TOST velat TIETSÄ MISS maksettu ON NIINKU JOO;"),
        "DELETE FROM \"velat\" WHERE \"maksettu\" = 1"
    );
}

#[test]
fn default_values_split_the_insert_by_which_columns_are_given() {
    assert_eq!(
        sql("PAA velat (tunnus, käyttäjä, maksettu) NÄÄ VITUN (5, 1, TIETSÄ), (6, 1, TIETSÄ), (7, 2, JOO);"),
        vec![
            "INSERT INTO \"velat\" (\"tunnus\", \"käyttäjä\") VALUES (5, 1), (6, 1)".to_string(),
            "INSERT INTO \"velat\" (\"tunnus\", \"käyttäjä\", \"maksettu\") VALUES (7, 2, 1)".to_string(),
        ]
    );
    assert!(error("PAA velat NÄÄ VITUN (1, TIETSÄ);").contains("column list"));
}

#[test]
fn effects_tell_reads_writes_and_deletes_apart() {
    let effect = |s: &str| strongest_effect(&translate(s, None).unwrap());
    assert_eq!(effect("VALKKAA 1;"), Effect::Read);
    assert_eq!(effect("PAA t (a) NÄÄ VITUN (1);"), Effect::Write);
    assert_eq!(effect("VAIHA t PISTÄ a = 1;"), Effect::Write);
    assert_eq!(effect("DUUNAA TAULU t (a NUMERO);"), Effect::Write);
    assert_eq!(effect("VIE TOST t;"), Effect::Delete);
    assert_eq!(effect("HEIVAA TAULU t VITTUUN;"), Effect::Delete);
    assert_eq!(effect("VEDÄ TAULU t TYHJÄX;"), Effect::Delete);
    assert_eq!(
        effect("KORJAA t TOTANOIN LAIT NIINKU a VITTUU;"),
        Effect::Delete
    );
    assert_eq!(
        effect("YRITÄ VIE TOST t; JOS KUSEE OHO 'x'; HOMMA SELVÄ;"),
        Effect::Delete
    );
}

#[test]
fn now_is_fixed_when_the_caller_gives_a_time() {
    let steps = translate("VALKKAA NYT();", Some("2026-12-16 12:00:00")).unwrap();
    let Step::Sql { statements, .. } = &steps[0] else {
        panic!()
    };
    assert_eq!(statements[0], "SELECT '2026-12-16 12:00:00'");
}

#[test]
fn unsupported_features_fail_before_running() {
    assert!(error("PAA SIT t (a) NÄÄ VITUN (1);").contains("isn't supported"));
    assert!(error("VIE VITTUUN TOST t;").contains("isn't supported"));
    assert!(error("KORJAA t TOTANOIN LAIT NIINKU b NUMERO TOHO a;").contains("TOHO"));
    assert!(error("DUUNAA KANTA k;").contains("isn't supported"));
    assert!(error("YRITÄ NY LÄHTEE; JOS KUSEE OHO 'x'; HOMMA SELVÄ;").contains("inside YRITÄ"));
    assert!(error("VALKKAA 1 TIETSÄ MISS a = 1 TIETSÄ MISS b = 2;").contains("twice"));
}

#[test]
fn words_in_strings_comments_and_quoted_names_are_left_alone() {
    assert_eq!(
        one("VALKKAA 'TOST' NIINKU \"VALKKAA\" -- TIETSÄ MISS\n /* VIE */ ;"),
        "SELECT 'TOST' AS \"VALKKAA\""
    );
}

#[test]
fn the_steissi_schema_and_data_translate() {
    let schema = include_str!("../../site/try/steissi.ksql");
    let data = include_str!("../../site/try/steissi-1337.ksql");
    assert!(
        translate(schema, None).is_ok(),
        "{:?}",
        translate(schema, None).err()
    );
    assert!(
        translate(data, None).is_ok(),
        "{:?}",
        translate(data, None).err()
    );
}

#[test]
fn changed_tables_lists_every_write_with_its_table() {
    let changes = |s: &str| changed_tables(&translate(s, None).unwrap());
    assert_eq!(changes("VALKKAA * TOST alkot;"), vec![]);
    assert_eq!(changes("NY LÄHTEE; SE ON SIIN;"), vec![]);
    assert_eq!(
        changes("NY LÄHTEE; PAA steissin_piikki (a) NÄÄ VITUN (1); VAIHA alkot PISTÄ kylmä = JOO; SE ON SIIN;"),
        vec![(Action::Insert, Some("steissin_piikki".to_string())), (Action::Update, Some("alkot".to_string()))]
    );
    assert_eq!(
        changes("YRITÄ VIE TOST asukkaat; JOS KUSEE OHO 'x'; HOMMA SELVÄ;"),
        vec![(Action::Delete, Some("asukkaat".to_string()))]
    );
    assert_eq!(
        changes("DUUNAA TAULU uusi (a NUMERO);"),
        vec![(Action::Create, Some("uusi".to_string()))]
    );
    assert_eq!(
        changes("KORJAA alkot TOTANOIN LAIT NIINKU b NUMERO;"),
        vec![(Action::Alter, Some("alkot".to_string()))]
    );
}

#[test]
fn mina_is_the_owner_given_by_the_caller() {
    let steps = translate_as(
        "PAA asukkaat (nimi, omistaja) NÄÄ VITUN ('Römpö', MINÄ());",
        None,
        Some("abc123"),
    )
    .unwrap();
    let Step::Sql { statements, .. } = &steps[0] else {
        panic!()
    };
    assert_eq!(
        statements[0],
        "INSERT INTO \"asukkaat\" (\"nimi\", \"omistaja\") VALUES ('Römpö', 'abc123')"
    );
    assert_eq!(one("VALKKAA MINÄ();"), "SELECT NULL");
}
