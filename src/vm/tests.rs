use crate::testing::run_files;
use crate::value::Value;

const GEOMETRY: &str = "let pi = 3\nfn area(r) {\n  return pi * r * r\n}\n";

#[test]
fn imports_a_whole_module() {
    let result = run_files(
        "whole",
        &[
            ("geometry.kp", GEOMETRY),
            (
                "main.kp",
                "import geometry from \"geometry.kp\"\ngeometry.area(2) + geometry.pi",
            ),
        ],
    );
    assert!(matches!(result.unwrap(), Some(Value::Number(n)) if n == 15.0));
}

#[test]
fn imports_chosen_names() {
    let result = run_files(
        "names",
        &[
            ("geometry.kp", GEOMETRY),
            (
                "main.kp",
                "import { area, pi } from \"geometry.kp\"\narea(1) + pi",
            ),
        ],
    );
    assert!(matches!(result.unwrap(), Some(Value::Number(n)) if n == 6.0));
}

#[test]
fn runs_each_module_once() {
    let main =
        "import a from \"state.kp\"\nimport b from \"state.kp\"\na.box.count = 5\nb.box.count";
    let result = run_files(
        "once",
        &[("state.kp", "let box = { count: 0 }\n"), ("main.kp", main)],
    );
    assert!(matches!(result.unwrap(), Some(Value::Number(n)) if n == 5.0));
}

#[test]
fn resolves_paths_from_the_importing_file() {
    let result = run_files(
        "nested",
        &[
            ("helper.kp", "let answer = 42\n"),
            (
                "middle.kp",
                "import { answer } from \"helper.kp\"\nlet doubled = answer * 2\n",
            ),
            ("main.kp", "import { doubled } from \"middle.kp\"\ndoubled"),
        ],
    );
    assert!(matches!(result.unwrap(), Some(Value::Number(n)) if n == 84.0));
}

#[test]
fn reports_module_mistakes() {
    let missing_name = run_files(
        "missing-name",
        &[
            ("geometry.kp", GEOMETRY),
            ("main.kp", "import { volume } from \"geometry.kp\""),
        ],
    );
    assert_eq!(
        missing_name.unwrap_err().message,
        "geometry.kp has no 'volume'"
    );

    let missing_file = run_files(
        "missing-file",
        &[("main.kp", "\nimport nope from \"nope.kp\"")],
    );
    let error = missing_file.unwrap_err();
    assert_eq!(
        (error.line, error.message.as_str()),
        (2, "cannot find nope.kp")
    );

    let broken = run_files(
        "broken",
        &[
            ("broken.kp", "let a = 1\nlet b = nope\n"),
            ("main.kp", "import broken from \"broken.kp\""),
        ],
    );
    let error = broken.unwrap_err();
    assert_eq!(
        (error.line, error.message.as_str()),
        (2, "'nope' is not defined")
    );
    assert!(error.file.unwrap().ends_with("broken.kp"));

    let looped = run_files(
        "loop",
        &[
            ("a.kp", "import b from \"b.kp\"\n"),
            ("b.kp", "import a from \"a.kp\"\n"),
            ("main.kp", "import a from \"a.kp\""),
        ],
    );
    assert!(
        looped
            .unwrap_err()
            .message
            .contains("a.kp is part of an import loop")
    );
}
