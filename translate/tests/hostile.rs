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
    for (open, close) in [("YRITÄ ", "JOS KUSEE HOMMA SELVÄ; "), ("JOS 1 NII ", "HOMMA SELVÄ; ")] {
        let source = format!("{}{}", open.repeat(5000), close.repeat(5000));
        let outcome = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || translate(&source, None).is_err())
            .expect("thread")
            .join();
        assert_eq!(outcome.ok(), Some(true), "deep nesting of {open} must give an error without overflowing the stack");
    }
}

#[test]
fn random_token_soup_never_panics() {
    let words = [
        "VALKKAA", "TOST", "TIETSÄ", "MISS", "PAA", "NÄÄ", "VITUN", "VAIHA", "PISTÄ", "VIE", "KATO", "JOS", "NII",
        "MUUTE", "HOMMA", "SELVÄ", "YRITÄ", "KUSEE", "PERKELE", "OHO", "MUT", "VAA", "NE", "PORUKAT", "JOIL", "JA",
        "NIINKO", "JÄRJESTYKSES", "NÄYTÄ", "VIEL", "TEESIIT", "NIINKU", "NUMERO", "TYHJII", "FIKSAA", "LÖYTYY",
        "DUUNAA", "TAULU", "KORJAA", "TOTANOIN", "LAIT", "VITTUU", "SOVITAA", "ET", "SIT", "OTTAA", "MESSIIN", "ON",
        "EI", "OO", "MITÄÄ", "t", "a", "(", ")", ",", ";", "'x'", "1", "-", "*", ".", "=", "TIETSÄ", "MINÄ", "NYT",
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
