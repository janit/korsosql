use korsosql_translate::{parse_spedescript, run_spedescript, Label, Statement};

const TEST_CPP: &str = "#include \"spedescriptlib.hpp\"\n\nsuottaapi x olla_vuan (2)\n\nsuattaapi uuno_turhapuro olla_vuan (\"Uuno\")\nsuattaapi kauppaneuvos_tuura olla_vuan (\"Tuura\")\n\nsuottaapi olla\n  nimittain (x)\n    suattaapi_olla_etta (1)\n      helvata (uuno_turhapuro)\n    suattaapi_olla_etta (2)\n      helvata (kauppaneuvos_tuura)\n    vuan_suattaapi_olla\n      voe_rahma\n  eheheh\neheheh\n";

fn with_x(x: i64) -> String {
    TEST_CPP.replace("olla_vuan (2)", &format!("olla_vuan ({x})"))
}

#[test]
fn the_spedescript_test_program_prints_tuura() {
    let run = run_spedescript(TEST_CPP).unwrap();
    assert_eq!(run.output, "Tuura\n");
    assert_eq!(run.exit_code, 0);
    assert_eq!(run_spedescript(&with_x(1)).unwrap().output, "Uuno\n");
}

#[test]
fn an_unknown_value_falls_to_voe_rahma_and_exits_with_one() {
    let run = run_spedescript(&with_x(7)).unwrap();
    assert_eq!(run.output, "Voe rähmä\n");
    assert_eq!(run.exit_code, 1);
}

#[test]
fn a_case_without_helvata_falls_through_like_cpp() {
    let source = "#include \"spedescriptlib.hpp\"\nsuottaapi x olla_vuan (1)\nsuottaapi olla\n  nimittain (x)\n    suattaapi_olla_etta (1)\n    suattaapi_olla_etta (2)\n      helvata (\"kaks\")\n  eheheh\neheheh\n";
    assert_eq!(run_spedescript(source).unwrap().output, "kaks\n");
}

#[test]
fn the_ast_keeps_the_switch_arms_in_order() {
    let program = parse_spedescript(TEST_CPP).unwrap();
    assert_eq!(program.declarations.len(), 3);
    let Statement::Nimittain { arms, .. } = &program.main[0] else {
        panic!("{program:?}")
    };
    let labels: Vec<Label> = arms.iter().map(|a| a.label).collect();
    assert_eq!(
        labels,
        vec![
            Label::SuattaapiOllaEtta(1),
            Label::SuattaapiOllaEtta(2),
            Label::VuanSuattaapiOlla
        ]
    );
}

#[test]
fn broken_programs_are_errors() {
    let helvata_outside =
        "#include \"spedescriptlib.hpp\"\nsuottaapi olla\n  helvata (1)\neheheh\n";
    assert!(run_spedescript(helvata_outside)
        .unwrap_err()
        .message
        .contains("nimittain"));
    assert!(
        run_spedescript(&TEST_CPP.replace("helvata (uuno_turhapuro)", "helvata (simo)")).is_err()
    );
    assert!(run_spedescript(&TEST_CPP.replace("#include \"spedescriptlib.hpp\"", "")).is_err());
    assert!(run_spedescript(&TEST_CPP.replace("eheheh\neheheh\n", "eheheh\n")).is_err());
    let deep = format!(
        "#include \"spedescriptlib.hpp\"\nsuottaapi olla\n{}{}eheheh\n",
        "nimittain (1) suattaapi_olla_etta (1) ".repeat(200),
        "eheheh ".repeat(200)
    );
    assert!(run_spedescript(&deep).is_err());
}
