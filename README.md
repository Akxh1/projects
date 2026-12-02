<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:CE422B,50:F74C00,100:2B2B2B&height=230&section=header&text=Rust%20Book%20Projects&fontSize=52&fontColor=ffffff&animation=fadeIn&fontAlignY=38&desc=Learning%20Rust%20one%20small%20project%20at%20a%20time&descSize=18&descAlignY=58" alt="Rust Book Projects banner" width="100%"/>

<br/>

<img src="https://www.rust-lang.org/logos/rust-logo-512x512.png" alt="Official Rust logo" width="110" height="110"/>
&nbsp;&nbsp;&nbsp;
<img src="https://rustacean.net/assets/rustacean-flat-happy.png" alt="Ferris the Rustacean" height="110"/>

<a href="https://github.com/">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=22&duration=3000&pause=900&color=F74C00&center=true&vCenter=true&width=640&lines=cargo+new+--vcs+none+my-next-project;Own+it.+Borrow+it.+Ship+it.;Every+chapter+gets+a+hands-on+project;The+compiler+is+my+favourite+teacher" alt="Typing animation" />
</a>

<br/>

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Cargo](https://img.shields.io/badge/Cargo-packages-CE422B?style=for-the-badge&logo=rust&logoColor=white)
![The Book](https://img.shields.io/badge/The_Rust_Book-in_progress-F74C00?style=for-the-badge&logo=bookstack&logoColor=white)
![Status](https://img.shields.io/badge/status-growing-2ea44f?style=for-the-badge)

<img src="https://img.shields.io/badge/Rustacean-🦀-F74C00?style=flat-square&logo=rust&logoColor=white" alt="Rustacean"/>
<img src="https://img.shields.io/badge/Git-tracked-F05032?style=flat-square&logo=git&logoColor=white" alt="Git"/>
<img src="https://img.shields.io/badge/GitHub-hosted-181717?style=flat-square&logo=github&logoColor=white" alt="GitHub"/>
<img src="https://img.shields.io/badge/Markdown-docs-000000?style=flat-square&logo=markdown&logoColor=white" alt="Markdown"/>

[**📖 Read the Book**](https://doc.rust-lang.org/book/) ·
[**🚀 Quick start**](#-run-a-project) ·
[**➕ Add a project**](#-add-a-project) ·
[**📊 Progress**](#-progress)

</div>

---

## ✨ What is this? <img src="https://cdn.simpleicons.org/rust/F74C00" alt="" width="26" align="top"/>

A growing collection of **hands-on Rust projects** created while learning from
[*The Rust Programming Language*](https://doc.rust-lang.org/book/).

> 🧩 **Every project is its own Cargo package** — build, test and run each one on its own, with no cross-contamination.

<table>
<tr>
<td align="center" width="25%">📦<br/><b>Independent</b><br/><sub>One <code>Cargo.toml</code> per project</sub></td>
<td align="center" width="25%">🧪<br/><b>Testable</b><br/><sub><code>cargo test</code> in any folder</sub></td>
<td align="center" width="25%">🌱<br/><b>Growing</b><br/><sub>New exercise every chapter</sub></td>
<td align="center" width="25%">🧹<br/><b>Clean</b><br/><sub><code>target/</code> is git-ignored</sub></td>
</tr>
</table>

## 🧭 Contents

| | Section | | Section |
|---|---|---|---|
| 📊 | [Progress](#-progress) | 🚀 | [Run a project](#-run-a-project) |
| ➕ | [Add a project](#-add-a-project) | 📤 | [Publish progress](#-publish-progress) |
| 🗂️ | [Repository notes](#-repository-notes) | 🗺️ | [Learning roadmap](#-learning-roadmap) |

---

## 📊 Progress

Use this table to track learning progress. Add or update a row as you work through the book; project names and topics are intentionally kept here rather than in the repository overview.

| Project folder | Book chapter or topic | Status | Notes |
| --- | --- | :---: | --- |
| _your-first-project_ | _e.g. Ch. 1 – Getting Started_ | ⚪ Not started | _Add notes here_ |

**Status legend:** ⚪ `Not started` &nbsp;·&nbsp; 🟡 `In progress` &nbsp;·&nbsp; 🟢 `Complete`

<details>
<summary><b>💡 Copy-paste row templates</b> (click to expand)</summary>

<br/>

```markdown
| guessing_game | Ch. 2 – Programming a Guessing Game | 🟢 Complete | Used rand crate |
| ownership_demo | Ch. 4 – Understanding Ownership | 🟡 In progress | Slices next |
| minigrep | Ch. 12 – An I/O Project | ⚪ Not started | |
```

</details>

---

## 🗺️ Learning roadmap

A bird's-eye view of the book. Tick off chapters as you build their projects.

```mermaid
flowchart LR
    A([🚀 Start]) --> B[Basics<br/>Ch 1-3]
    B --> C[Ownership<br/>Ch 4]
    C --> D[Structs & Enums<br/>Ch 5-6]
    D --> E[Modules & Collections<br/>Ch 7-8]
    E --> F[Errors, Generics, Tests<br/>Ch 9-11]
    F --> G[minigrep<br/>Ch 12]
    G --> H[Idioms & Smart Pointers<br/>Ch 13-15]
    H --> I[Concurrency & Async<br/>Ch 16-17]
    I --> J[Advanced<br/>Ch 18-20]
    J --> K([🏁 Web Server<br/>Ch 21])

    style A fill:#2ea44f,color:#fff,stroke:none
    style K fill:#CE422B,color:#fff,stroke:none
    style C fill:#F74C00,color:#fff,stroke:none
```

<details>
<summary><b>📚 Chapter checklist</b> (click to expand)</summary>

<br/>

- [ ] **Ch 1** – Getting Started
- [ ] **Ch 2** – Programming a Guessing Game
- [ ] **Ch 3** – Common Programming Concepts
- [ ] **Ch 4** – Understanding Ownership 🔑
- [ ] **Ch 5** – Using Structs to Structure Related Data
- [ ] **Ch 6** – Enums and Pattern Matching
- [ ] **Ch 7** – Packages, Crates, and Modules
- [ ] **Ch 8** – Common Collections
- [ ] **Ch 9** – Error Handling
- [ ] **Ch 10** – Generic Types, Traits, and Lifetimes
- [ ] **Ch 11** – Writing Automated Tests
- [ ] **Ch 12** – An I/O Project: Building a Command Line Program
- [ ] **Ch 13** – Functional Language Features: Iterators and Closures
- [ ] **Ch 14** – More About Cargo and Crates.io
- [ ] **Ch 15** – Smart Pointers
- [ ] **Ch 16** – Fearless Concurrency
- [ ] **Ch 17** – Async and Await
- [ ] **Ch 18** – Object-Oriented Programming Features
- [ ] **Ch 19** – Patterns and Matching
- [ ] **Ch 20** – Advanced Features
- [ ] **Ch 21** – Final Project: A Multithreaded Web Server

</details>

---

## 🚀 Run a project <img src="https://rustacean.net/assets/rustacean-flat-happy.png" alt="" height="32" align="top"/>

Each project has its own `Cargo.toml`. Change into the project folder you want to work on, then run the relevant Cargo command:

<table>
<tr>
<td width="33%" align="center"><b>▶️ Run</b></td>
<td width="33%" align="center"><b>🧪 Test</b></td>
<td width="33%" align="center"><b>🔨 Build</b></td>
</tr>
<tr>
<td>

```bash
cargo run
```

</td>
<td>

```bash
cargo test
```

</td>
<td>

```bash
cargo build
```

</td>
</tr>
</table>

> [!NOTE]
> These commands operate on the package in the **current folder**. Building one project does not combine it with or change the other packages.

<details>
<summary><b>🏃 Full example</b></summary>

<br/>

```bash
cd projects/<project-name>
cargo run
```

</details>

---

## ➕ Add a project

From the `projects` folder, create a new package **without** initializing another Git repository:

```bash
cargo new --vcs none <project-name>
```

```mermaid
flowchart LR
    A["cargo new<br/>--vcs none"] --> B["✍️ Write the<br/>exercise"] --> C["📊 Add a row to<br/>Progress table"] --> D["📤 Commit<br/>& push"]
    style A fill:#CE422B,color:#fff,stroke:none
    style D fill:#2ea44f,color:#fff,stroke:none
```

Then open the new folder, write the exercise, and add it to the [progress table](#-progress). Keep each project's `Cargo.toml` and `Cargo.lock` with that project.

> [!TIP]
> `--vcs none` stops Cargo from creating a nested `.git` folder, which keeps the project tracked by the root repository.

---

## 📤 Publish progress

After adding or updating an exercise, review the changes and publish them from the `projects` folder:

```bash
git status
git add .
git commit -m "Add Rust Book exercise"
git push
```

Update the commit message to describe the progress you are publishing.

<details>
<summary><b>✍️ Commit message ideas</b></summary>

<br/>

| Situation | Example message |
| --- | --- |
| New project | `Add guessing_game (Ch. 2)` |
| Finished a chapter | `Complete ownership exercises (Ch. 4)` |
| Fixing something | `Fix off-by-one in slice example` |
| README update | `Update progress table` |

</details>

---

## 🗂️ Repository notes

<details open>
<summary><b>Click to collapse / expand</b></summary>

<br/>

- 🌳 The root Git repository is intended to track the **full collection**.
- 🧹 Rust build output is written to each package's `target/` directory and is ignored by the root `.gitignore`.
- 📦 Cargo packages remain independent: each has its own manifest and can be built or tested separately.
- ⚠️ For the root repository to track a project's files, that project folder must **not** contain its own `.git` repository. A nested Git repository has separate history and is not included as ordinary files by the root repository.

> [!WARNING]
> Remove nested Git metadata only if you are sure you do not need that project's separate Git history.

</details>

---

<div align="center">

<img src="https://rustacean.net/assets/rustacean-flat-gesture.png" alt="Ferris waving" height="120"/>

### Happy hacking!

<img src="https://cdn.simpleicons.org/rust/F74C00" alt="Rust" width="28"/>

<sub>Built while learning from <a href="https://doc.rust-lang.org/book/"><i>The Rust Programming Language</i></a></sub>

<br/>

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:2B2B2B,50:F74C00,100:CE422B&height=110&section=footer" alt="footer" width="100%"/>

</div>