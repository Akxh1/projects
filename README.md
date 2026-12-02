# Rust Book Projects

A growing collection of hands-on Rust projects created while learning from [The Rust Programming Language](https://doc.rust-lang.org/book/). Each project is a separate Cargo package, so it can be built, tested, and run on its own.

## Contents

- [Progress](#progress)
- [Run a project](#run-a-project)
- [Add a project](#add-a-project)
- [Publish progress](#publish-progress)
- [Repository notes](#repository-notes)

## Progress

Use this table to track learning progress. Add or update a row as you work through the book; project names and topics are intentionally kept here rather than in the repository overview.

| Project folder | Book chapter or topic | Status | Notes |
| --- | --- | --- | --- |

Status ideas: `Not started`, `In progress`, or `Complete`.

## Run a project

Each project has its own `Cargo.toml`. Change into the project folder you want to work on, then run the relevant Cargo command:

```text
cargo run
cargo test
cargo build
```

These commands operate on the package in the current folder. Building one project does not combine it with or change the other packages.

## Add a project

From the `projects` folder, create a new package without initializing another Git repository:

```text
cargo new --vcs none <project-name>
```

Then open the new folder, write the exercise, and add it to the progress table. Keep each project's `Cargo.toml` and `Cargo.lock` with that project.

## Publish progress

After adding or updating an exercise, review the changes and publish them from the `projects` folder:

```text
git status
git add .
git commit -m "Add Rust Book exercise"
git push
```

Update the commit message to describe the progress you are publishing.

## Repository notes

- The root Git repository is intended to track the full collection.
- Rust build output is written to each package's `target/` directory and is ignored by the root `.gitignore`.
- Cargo packages remain independent: each has its own manifest and can be built or tested separately.
- For the root repository to track a project's files, that project folder must not contain its own `.git` repository. A nested Git repository has separate history and is not included as ordinary files by the root repository. Remove nested Git metadata only if you are sure you do not need that project's separate Git history.
