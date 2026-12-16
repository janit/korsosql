use korsosql_translate::translate;

#[test]
fn clauses_in_the_wrong_order_are_an_error_not_a_crash() {
    for source in [
        "VAIHA t PISTÄ a = 1 JA NIINKO JÄRJESTYKSES a TIETSÄ MISS a = 1;",
        "VIE TOST t MUT VAA 1 TIETSÄ MISS a = 1;",
        "VAIHA t PISTÄ a = 1 JA NÄYTÄ VIEL a JA NIINKO JÄRJESTYKSES a;",
        "VIE TOST t JA NÄYTÄ VIEL a MUT VAA 1;",
    ] {
        let result = std::panic::catch_unwind(|| translate(source, None));
        assert!(result.is_ok(), "translator panicked on {source}");
        assert!(result.unwrap().is_err(), "expected an error for {source}");
    }
}

#[test]
fn deep_nesting_is_an_error_not_a_crash() {
    for (open, close) in [
        ("YRITÄ ", "JOS KUSEE HOMMA SELVÄ; "),
        ("JOS 1 NII ", "HOMMA SELVÄ; "),
    ] {
        let source = format!("{}{}", open.repeat(5000), close.repeat(5000));
        let outcome = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || translate(&source, None).is_err())
            .expect("thread")
            .join();
        assert_eq!(
            outcome.ok(),
            Some(true),
            "deep nesting of {open} must give an error without overflowing the stack"
        );
    }
}

#[test]
fn random_token_soup_never_panics() {
    let words = [
        "VALKKAA",
        "TOST",
        "TIETSÄ",
        "MISS",
        "PAA",
        "NÄÄ",
        "VITUN",
        "VAIHA",
        "PISTÄ",
        "VIE",
        "KATO",
        "JOS",
        "NII",
        "MUUTE",
        "HOMMA",
        "SELVÄ",
        "YRITÄ",
        "KUSEE",
        "PERKELE",
        "OHO",
        "MUT",
        "VAA",
        "NE",
        "PORUKAT",
        "JOIL",
        "JA",
        "NIINKO",
        "JÄRJESTYKSES",
        "NÄYTÄ",
        "VIEL",
        "TEESIIT",
        "NIINKU",
        "NUMERO",
        "TYHJII",
        "FIKSAA",
        "LÖYTYY",
        "DUUNAA",
        "TAULU",
        "KORJAA",
        "TOTANOIN",
        "LAIT",
        "VITTUU",
        "SOVITAA",
        "ET",
        "SIT",
        "OTTAA",
        "MESSIIN",
        "ON",
        "EI",
        "OO",
        "MITÄÄ",
        "t",
        "a",
        "(",
        ")",
        ",",
        ";",
        "'x'",
        "1",
        "-",
        "*",
        ".",
        "=",
        "TIETSÄ",
        "MINÄ",
        "NYT",
    ];
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..20_000 {
        let mut source = String::new();
        let len = (next(&mut state) % 30) as usize;
        for _ in 0..len {
            source.push_str(words[(next(&mut state) as usize) % words.len()]);
            source.push(' ');
        }
        let result = std::panic::catch_unwind(|| translate(&source, None));
        assert!(result.is_ok(), "translator panicked on: {source}");
    }
}

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn a_question_mark_parameter_cannot_carry_raw_sql_words() {
    let steps = translate("VALKKAA * TOST t TIETSÄ MISS a ON NIINKU ?ALTER;", None).unwrap();
    let korsosql_translate::Step::Sql { statements, .. } = &steps[0] else {
        panic!()
    };
    assert_eq!(
        statements[0],
        "SELECT * FROM \"t\" WHERE \"a\" = ? \"alter\""
    );
    let steps = translate("VALKKAA ?12, :nimi, @nimi, $nimi;", None).unwrap();
    let korsosql_translate::Step::Sql { statements, .. } = &steps[0] else {
        panic!()
    };
    assert_eq!(statements[0], "SELECT ?12, :nimi, @nimi, $nimi");
}

#[test]
fn the_table_the_permission_check_sees_is_the_table_the_sql_writes() {
    let changes = korsosql_translate::changed_tables(
        &translate("VIE TOST \"\"\"steissin_piikki\"\"\";", None).unwrap(),
    );
    assert_eq!(
        changes,
        vec![(
            korsosql_translate::Action::Delete,
            Some("\"steissin_piikki\"".to_string())
        )]
    );
}

#[test]
fn sql_keywords_cannot_be_called_as_functions() {
    assert!(translate("VALKKAA reindex(80);", None).is_err());
    assert!(translate("VALKKAA drop(1);", None).is_err());
    assert!(translate("VALKKAA replace('ab', 'a', 'x'), abs(-1);", None).is_ok());
}

#[test]
fn a_write_target_cannot_be_followed_by_a_dot() {
    for source in [
        "PAA steissin_piikki . korso_tekija VALKKAA 1, 1;",
        "VIE TOST asukkaat . korso_tekija;",
        "VAIHA asukkaat . korso_tekija PISTÄ nimi = 'x';",
    ] {
        assert!(translate(source, None).is_err(), "{source} was accepted");
    }
}

#[test]
fn a_cast_takes_one_type_that_is_not_an_sql_keyword() {
    for source in [
        "VALKKAA TEESIIT(1 NIINKU select);",
        "VALKKAA TEESIIT(1 NIINKU x NIINKU y);",
    ] {
        assert!(translate(source, None).is_err(), "{source} was accepted");
    }
    assert!(translate("VALKKAA TEESIIT(1 NIINKU TEXT);", None).is_ok());
}

#[test]
fn many_casts_translate_in_linear_time() {
    let casts = vec!["TEESIIT(1 NIINKU TEXT)"; 2000].join(", ");
    let source = format!("VALKKAA {casts};");
    let started = std::time::Instant::now();
    translate(&source, None).unwrap();
    assert!(
        started.elapsed() < std::time::Duration::from_millis(500),
        "took {:?}",
        started.elapsed()
    );
}

#[test]
fn unique_rows_with_a_limit_before_other_clauses_is_not_a_crash() {
    for source in [
        "VALKKAA NIINKU nimi TOST asukkaat MUT VAA 1 TIETSÄ MISS nimi = 'ÄÄ' JA NIINKO JÄRJESTYKSES nimi;",
        "VALKKAA NIINKU nimi TOST asukkaat MUT VAA 1 TOTANOI MISS nimiÄHÄ 'P%' JA NIINKO JÄRJESTYKSES nimi;",
        "VALKKAA NIINKU nimi TOST asukkaat MUT VAA 2 JA NIINKO JÄRJESTYKSES nimi;",
    ] {
        let result = std::panic::catch_unwind(|| translate(source, None));
        assert!(result.is_ok(), "translator panicked on {source}");
    }
}
