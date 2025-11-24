# Stack Todo (CLI)

A simple **stack-based** todo list for focused workers.

Only the **top tasks** matter right now — this tool helps you avoid getting overwhelmed.

Tasks are stored in a plain file:
`~/.stack_todo`

---

## Features

| Command | Description |
|--------|-------------|
| `todo list` | Show the **top 5** tasks (most recent first) |
| `todo list all` | Show **all** tasks |
| `todo push "<task>"` | Push a new task on top of the stack |
| `todo pop` | Pop the top task and show the remaining top 5 |

Tasks behave like a **Last-In-First-Out** stack:
- Most recent task = most urgent / most present
- Removing tasks feels rewarding

---

## Install

```bash
cargo build --release
cp target/release/todo ~/.local/bin/
# Ensure ~/.local/bin is in your PATH
````

---

## Usage

```bash
$ todo push "do work A"
Pushed: do work A

$ todo push "do work B"
Pushed: do work B

$ todo list
Top 5 tasks:
1. do work B
2. do work A

$ todo pop
Done: do work B

Remaining (top 5):
1. do work A

$ todo list all
All tasks (top first):
1. do work A
```

---

## File Format

Stored as plain text: one task per line.
Top of the stack = last line in the file.

Example:

```text
do work A
do work B
```

---

## Why a stack?

A giant todo list is overwhelming.
This tool focuses attention on **right now**:

* Resist the urge to scroll endlessly
* Stop priorities shifting randomly
* Get dopamine rewards by popping tasks

---

## Future Ideas

* `todo edit`
* `todo clear`
* Deadlines and reminders (optional)
* Desktop/mobile sync (optional)

PRs welcome!

---

## License

MIT

---

Stay focused. Pop tasks. Keep moving forward.
