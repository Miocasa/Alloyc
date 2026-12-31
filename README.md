# Alloyc

Alloyc - compiler for Alloy lang(my student project creating my own language have features of
modern languages like Kotlin and Rust).
Now it's translate to C, planing to write compiler after language finish translator

Current status: ⚠️ Under development ⚠️   
Project covered by "MIT non AI license", using AI restricted

## Compiling steps

- lexical analyzer, split source code to tokens and correct wrote numbers closed scopes and etc
- Syntax analyzer, tokens turns into syntax tree
- Semantic analyzer, check for types, definitions, borrow checker (thinking about it)
- Generate code, c code with borrow checker with safe heap management without garbage collector

[//]: # (- Generate LLVM IR, build intermediate representation and etc &#40;llvm do it by itself&#41;)

[//]: # (- Optimisation and codegen, optimizing LLVM IR, generating code and linking &#40;llvm do it by itself&#41;)

## Todo

- [ ] explain the syntax in main.alo

- [x] Lexical analyzer
- [ ] Syntax analyzer
- [ ] Semantic analyzer

## References

The compiler is very similar to [rustc](https://doc.rust-lang.org/beta/nightly-rustc/), especially its AST parser, as it
is being developed with rustc as a reference.


[//]: # (## Syntax description)

[//]: # (Rust/konlin like modern languages keywords and structures but with c memory control &#40;for safety little borrow)

[//]: # (checker or compile time allocation analyzer, no garbage collector by default&#41;)