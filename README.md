# Crane compiler
Compiler made in Rust and Cranelift using JIT.
This project was my first time touching Rust as well as compilers so it sucks from both points of view.

## How it works
Lexer (converts symbols and words into tokens) ==> Parser (builds the AST) ==> Compiler (lowering to Cranelift)
