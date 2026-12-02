default:
    @just --list

check:
    cargo check

lint flags='':
    cargo clippy {{ flags }}

run day:
    cargo run --release -- {{ day }}

alias r := run

run-accept day:
    cargo run --release -- {{ day }} --accept

alias ra := run-accept

example day:
    cargo run --release -- {{ day }} --example

alias ex := example

example-accept day:
    cargo run --release -- {{ day }} --example --accept

alias exa := example-accept

download-input day:
    ./download-input.sh {{ day }}

alias dl := download-input

bench *args:
    cargo bench --bench solvers -- {{ args }}

bench-report:
    xdg-open target/criterion/report/index.html

alias b := bench
alias br := bench-report
