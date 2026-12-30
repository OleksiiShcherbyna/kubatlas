# Contributing to Kubatlas

Thank you for wanting to help. A typing error, a clearer sentence, a new question or a whole course: all of it is welcome. Open an issue first if it is something large, so that nobody works twice.

## The one rule that is not up for discussion

**No questions from real exams.** Every candidate signs an agreement not to pass them on, and Kubatlas keeps to it. Write from the [official curriculum](https://github.com/cncf/curriculum), from the documentation or from your own work. If you build on somebody else's open material, its licence has to allow that, and `[source]` in the file names the author.

## Correct a text

All questions and practices are plain files in [content/tasks](content/tasks). Press the pencil on GitHub, change the words, send a pull request. English stands at the top, Russian and Ukrainian below under `[translation.ru]` and `[translation.uk]`. If you speak only one of the languages, change that one and say so: somebody else will do the rest.

## Add a question

One file is one question. The quickest way is to copy one, for example [kcna-ask-the-manual.toml](content/tasks/kcna/kcna-ask-the-manual.toml).

- Tell a situation from work instead of asking "What is X?"
- Four answers of about the same length. The wrong ones are mistakes that people really make.
- The explanation says why the right answer is right, and why one of the others is tempting.
- `[[doc]]` links to an official page where one can read on.

## Add a practice

A practice prepares something in the cluster, asks for a change and then looks at whether it **works**. [cka-friday-release.toml](content/tasks/cka/cka-friday-release.toml) is a short one to learn from.

- `setup` prepares, `solution` solves it, each `[[check]]` looks at one result and says in `why` what is missing.
- A check must fail before the solution and pass after it.
- Names and numbers go into `[params]`, so that every attempt is a little different.
- Use only the image `busybox:1.37`: the cluster has to work without the internet.
- Never damage the node, k3s or the network of the lab. What `setup` puts outside of its namespace, `cleanup` takes away.

## Try it

You need [Rust](https://rustup.rs), nothing more for questions and for the window:

```
cargo run --release -p kubatlas
cargo run -p kubatlas-cli -- lint
cargo test --workspace
```

`lint` finds missing translations, unknown topics and broken files. A practice is solved on a live cluster like this:

```
cargo run -p kubatlas-cli -- up
cargo run -p kubatlas-cli -- verify cka-friday-release
```

You need not do that yourself: GitHub solves every practice for every pull request.

## Change the program

Everything is in Rust, without `unsafe` and without `unwrap` outside of tests. Before you send it:

```
cargo fmt --all
cargo xtask check
```

`check` does all that your computer can find out by itself: format, clippy, tests, the texts, and every example of the Go lessons (with Go installed). It never touches a lab.

Every text in the window stands in three languages in [words.rs](crates/app/src/words.rs), every colour and size in [theme.rs](crates/app/src/theme.rs). The section [Build it yourself](README.md#build-it-yourself) in the README shows which part does what.

By sending a change you agree that it is published under the [Apache License 2.0](LICENSE), like the rest.
