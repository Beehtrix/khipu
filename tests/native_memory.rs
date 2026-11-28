#![allow(clippy::pedantic)] // reviewed; remaining lints are noise in this codebase
use std::process::Command;

use khipu::interpreter::Interpreter;
use khipu::lexer::lex;
use khipu::parser::Parser;

const ROUNDS: &str = "fn point(x, y) {\n    return { x: x, y: y }\n}\nfn grow(xs: list<number>, n: number) -> number {\n    push(xs, n)\n    return len(xs)\n}\nfn rounds(n: number) -> number {\n    let total = 0\n    for i in range(n) {\n        let label = \"round\"\n        let p = point(i, i + 1)\n        let xs = [1, 2]\n        total = total + grow(xs, p.x) + p.y\n        for k in range(3) {\n            total = total + xs[k % 2]\n        }\n    }\n    return total\n}";

fn resident_kb() -> u64 {
    let output = Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap()
}

#[test]
fn crossing_into_native_code_does_not_grow_memory() {
    let mut interpreter = Interpreter::new();
    let run = |interpreter: &mut Interpreter, source: &str| {
        let program = Parser::new(lex(source).unwrap()).parse_program().unwrap();
        interpreter.run(&program).unwrap();
    };
    run(&mut interpreter, ROUNDS);
    run(&mut interpreter, "rounds(50000)");
    let before = resident_kb();
    run(&mut interpreter, "rounds(500000)");
    let after = resident_kb();
    assert!(
        after < before + 8 * 1024,
        "resident memory grew from {before} KB to {after} KB over 500 000 rounds"
    );
}
