# crafted

This project follows the second part of the "Crafting Interpreters" book. It implements the Lox programming language's Interpreter in Rust. Check out [Crafting Interpreters](https://craftinginterpreters.com) by Robert Nystorm.

## Getting Started

Clone the repository.

```sh
$ git clone https://github.com/Dev-Siri/crafted
```

Make sure you have the Rust toolchain installed on your system. Run:

```sh
$ cargo build --release
```

To build the production version, or run the REPL directly with `cargo run`:

```sh
$ cargo run --release
```

To input a `.l` (lox) file, pass it in the args:

```sh
$ cargo run main.l --release
```

## License

This project is [MIT](LICENSE) licensed.
