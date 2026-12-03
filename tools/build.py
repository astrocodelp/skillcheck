#!/usr/bin/env python3
"""Build ../index.html from the snippets in ../snippets and the lesson data below.

Code shown on the page is read from the snippet files, so it is byte-identical
to what check.sh compiles. Run:  python3 tools/build.py
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
LEARN = os.path.dirname(HERE)
SNIP = os.path.join(LEARN, "snippets")


def read(slug, rel="src/main.rs"):
    with open(os.path.join(SNIP, slug, rel), encoding="utf-8") as f:
        return f.read()


def used(*pairs):
    out = []
    for repo, steps in pairs:
        if isinstance(steps, str):
            out.append(f"{repo} {steps}")
        else:
            word = "step" if len(steps) == 1 else "steps"
            out.append(f"{repo} {word} " + ", ".join(str(s) for s in steps))
    return "; ".join(out)


def C(line, tok, text):
    return {"line": line, "tok": tok, "text": text}


def O(t, why=None, ok=False):
    d = {"t": t}
    if ok:
        d["ok"] = True
    else:
        d["why"] = why
    return d


BOOK = "https://doc.rust-lang.org/stable/book/"
LESSONS = []


def lesson(**kw):
    LESSONS.append(kw)


# 1 ------------------------------------------------------------------
lesson(
    id="cargo", short="Cargo", title="Cargo in 60 seconds",
    used=used(("skillcheck", [0]), ("walrus-pin", [0])),
    explain="Cargo is package manager, build tool, test runner and formatter in one command. `Cargo.toml` is your `package.json`: name, edition and version ranges. `Cargo.lock` is the lockfile with exact versions; commit it for a binary. Build output goes to `target/`, which you never commit.",
    ts={"caption": "package.json", "lang": "json", "code": '{\n  "dependencies": {\n    "zod": "^3.23.0"\n  }\n}\n'},
    plates=[
        {"label": "Cargo.toml (illustration)", "lang": "toml", "code": '[package]\nname = "cargo-tour"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nserde = "1"                  # any 1.x release\nclap = { version = "4", features = ["derive"] }\n',
         "callouts": [
             C(4, 'edition = "2024"', "The language edition, not the compiler version. New projects use 2024."),
             C(7, 'serde = "1"', "Means `^1`: Cargo may pick any 1.x release. `Cargo.lock` records which one it picked."),
             C(8, 'features', "Opt-in parts of a crate. `derive` turns on the derive macros."),
         ]},
        {"label": "The commands you will type", "lang": "sh", "code": "cargo new tool        # create a project\ncargo add serde       # add a dependency to Cargo.toml\ncargo build           # compile into target/debug\ncargo run -- --help   # build, then run with arguments\ncargo test            # run the tests\ncargo fmt             # format the code\ncargo clippy --all-targets -- -D warnings   # lint, warnings are errors\n"},
        {"label": "src/main.rs", "lang": "rust", "file": ("01-cargo", "src/main.rs"),
         "callouts": [C(3, 'env!("CARGO_PKG_NAME")', "Read from `Cargo.toml` while the program compiles. `env!` is a macro, hence the `!`.")]},
    ],
    challenge={"prompt": "Which file pins the exact version of every dependency?", "mono": True,
        "options": [
            O("Cargo.toml", "It holds ranges such as `\"1\"`, which allow any 1.x release."),
            O("Cargo.lock", ok=True),
            O("rust-toolchain.toml", "That pins the compiler version, not your crates."),
            O("target/", "That is build output. It is recreated and never committed."),
        ],
        "explain": "`Cargo.lock` records the exact resolved version of every crate. `Cargo.toml` only states ranges. Commit the lockfile for a binary so every machine builds the same thing."},
    link=("The Cargo chapter of the Rust Book", BOOK + "ch01-03-hello-cargo.html"),
    run="cd snippets/01-cargo && cargo run", pg=False,
)

# 2 ------------------------------------------------------------------
lesson(
    id="ownership", short="Ownership", title="Ownership and moves",
    used=used(("skillcheck", [2]), ("walrus-pin", [1, 5])),
    explain="Every value has one owner. Passing a `String` by value moves it, and the old name is dead: the compiler stops you from using it, so there is no double free and no garbage collector. TypeScript copies strings freely, so this feels strange at first. Use `.clone()` when you really need a second copy.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'function consume(s: string): number {\n  return s.length;\n}\n\nconst name = "walrus";\nconst n = consume(name);\nconsole.log(n, name); // fine: nothing was "moved"\n'},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("02-ownership", "src/main.rs"),
        "callouts": [
            C(1, "s: String", "The parameter owns the `String`. The caller gives it up."),
            C(7, "name.clone()", "A real copy of the heap data. Visible in the code, so you notice the cost."),
            C(8, "consume(name)", "`name` moves into the function. After this line it cannot be used."),
            C(9, "{backup}", "`backup` is still valid: it owns its own copy."),
        ]}],
    challenge={"prompt": "Does this compile?", "code": ("02-ownership", "fail/src/main.rs", "Challenge code"),
        "options": [
            O("Yes, it prints 6 walrus", "A `String` has one owner. Passing it by value moved it, so `name` is gone."),
            O("No: E0382, borrow of moved value", ok=True),
            O("No: E0499, two mutable borrows", "There are no borrows here, only a move."),
            O("No: E0106, missing lifetime", "Nothing returns a reference, so no lifetime is needed."),
        ],
        "error": "error[E0382]: borrow of moved value: `name`",
        "explain": "`consume(name)` takes ownership, so `name` is moved and the next line cannot read it. Fix it by passing `&name` and taking `&str`, by cloning first, or by returning the `String` back."},
    link=("Ownership in the Rust Book", BOOK + "ch04-01-what-is-ownership.html"),
    run="cd snippets/02-ownership && cargo run", pg=True,
)

# 3 ------------------------------------------------------------------
lesson(
    id="borrowing", short="Borrowing", title="Borrowing: &T and &mut T",
    used=used(("skillcheck", [1, 3]), ("walrus-pin", [1])),
    explain="A reference lets you use a value without owning it. You may have many `&T` readers or exactly one `&mut T` writer, never both at once. That rule removes data races and invalidated iterators at compile time. A borrow ends at its last use, not at the end of the block.",
    ts={"caption": "TypeScript", "lang": "ts", "code": "const scores = [1, 2, 3];\nconst a = scores;\nconst b = scores;\na.push(4);\nb.push(5); // two writers on one array: allowed\n"},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("03-borrowing", "src/main.rs"),
        "callouts": [
            C(4, "&scores[0]", "A shared borrow: read only, and others may read at the same time."),
            C(5, "{first}", "Last use of `first`. The borrow ends here, not at the closing brace."),
            C(6, "scores.push(4)", "Needs `&mut`. Allowed because no shared borrow is still alive."),
            C(10, "&mut scores", "A second mutable borrow is fine: the first one, `a`, is finished."),
        ]}],
    challenge={"prompt": "Does this compile?", "code": ("03-borrowing", "fail/src/main.rs", "Challenge code"),
        "options": [
            O("Yes, it prints [1, 2, 3, 4, 5]", "`a` is still used after `b` exists, so both mutable borrows are alive together."),
            O("No: E0499, two mutable borrows", ok=True),
            O("No: E0382, borrow of moved value", "Nothing is moved. `&mut scores` borrows."),
            O("No: E0502, mutable and shared borrow", "E0502 mixes `&` and `&mut`. Both borrows here are `&mut`."),
        ],
        "error": "error[E0499]: cannot borrow `scores` as mutable more than once at a time",
        "explain": "Only one `&mut` may be alive at a time, so nobody can read or change the data under your feet. `a` is used again after `b` is created, which keeps both borrows alive."},
    link=("References and borrowing in the Rust Book", BOOK + "ch04-02-references-and-borrowing.html"),
    run="cd snippets/03-borrowing && cargo run", pg=True,
)

# 4 ------------------------------------------------------------------
lesson(
    id="strings", short="String and &str", title="String vs &str, and slices",
    used=used(("skillcheck", [1, 5]), ("walrus-pin", [1])),
    explain="`String` owns heap text; `&str` is a borrowed view of text that lives elsewhere. A literal is a `&str`, and `&owned[..5]` is one too, with no copy. Take `&str` in parameters: a `&String` converts to it automatically (deref coercion), so callers can pass either. Slice ranges are bytes, so cut on character boundaries.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'function shout(s: string) {\n  return s.toUpperCase();\n}\n\nconst owned = "hello world";\nshout(owned);\nshout("literal");\nshout(owned.slice(0, 5)); // slice copies\n'},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("04-str-slices", "src/main.rs"),
        "callouts": [
            C(1, "s: &str", "A borrowed view. Accepts literals, slices and `&String`."),
            C(7, "&owned", "`&String` becomes `&str` automatically (deref coercion)."),
            C(9, "&owned[..5]", "A slice is a pointer plus a length into `owned`. Nothing is copied."),
        ]}],
    challenge={"prompt": "What does the program above print?", "mono": True,
        "options": [
            O("HELLO WORLD\nLITERAL\nHELLO", ok=True),
            O("Compile error: expected `&str`, found `&String`", "Deref coercion turns `&String` into `&str` at function calls."),
            O("HELLO WORLD\nLITERAL\nHELLO WORLD", "`&owned[..5]` is the first five bytes only: `hello`."),
            O("hello world\nliteral\nhello", "`to_uppercase` returns a new `String` in capitals."),
        ],
        "explain": "`&String` coerces to `&str` where a function expects `&str`, so one signature takes owned strings, literals and slices. `&owned[..5]` borrows five bytes without copying."},
    link=("Slices in the Rust Book", BOOK + "ch04-03-slices.html"),
    run="cd snippets/04-str-slices && cargo run", pg=True,
)

# 5 ------------------------------------------------------------------
lesson(
    id="lifetimes", short="Lifetimes", title="Lifetimes in a return type",
    used=used(("skillcheck", [1]), ("walrus-pin", [2])),
    explain="A lifetime names how long a borrow stays valid. It costs nothing at runtime: it is the compiler checking that a returned reference points at data that still exists. When a result borrows from a particular input, write the same `'a` on both. TypeScript's garbage collector keeps strings alive for you, so you never write this there.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'function splitPair(src: string, sep: string): [string, string] | undefined {\n  const i = src.indexOf(sep);\n  if (i < 0) return undefined;\n  return [src.slice(0, i), src.slice(i + sep.length)];\n}\n'},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("05-lifetimes", "src/main.rs"),
        "callouts": [
            C(1, "<'a>", "Declares a lifetime parameter named `a`."),
            C(1, "src: &'a str", "`src` is a borrow that lasts for `'a`."),
            C(1, "Option<(&'a str, &'a str)>", "Both halves of the result borrow from `src`, and not from `sep`."),
            C(3, "&src[..i]", "Slicing copies nothing. These point into `src`."),
            C(8, "split_pair(&line", "`key` and `value` are valid only while `line` is alive."),
        ]}],
    challenge={"prompt": "This version does not compile. Why does the compiler need `'a`?", "code": ("05-lifetimes", "fail/src/main.rs", "Challenge code"),
        "options": [
            O("Two input references: it cannot tell which one the result borrows from", ok=True),
            O("`Option` cannot hold references", "It can: `Option<&str>` is everywhere in std."),
            O("A tuple cannot contain `&str`", "Tuples hold any types, borrowed or owned."),
            O("`find` needs a `mut` receiver", "`find` takes `&self`. The problem is the signature."),
        ],
        "error": "error[E0106]: missing lifetime specifiers",
        "explain": "With exactly one input reference the compiler fills in the lifetime for you (elision). With two it refuses to guess. `'a` says the result borrows from `src`, so `sep` may be dropped while the result is still in use."},
    link=("Validating references with lifetimes", BOOK + "ch10-03-lifetime-syntax.html"),
    run="cd snippets/05-lifetimes && cargo run", pg=True,
)

# 6 ------------------------------------------------------------------
lesson(
    id="option-result", short="Option and Result", title="Option, Result and ?",
    used=used(("skillcheck", [2]), ("walrus-pin", [3])),
    explain="Rust has no `null` and no exceptions. `Option<T>` means a value may be missing; `Result<T, E>` means an operation may fail, and the type says so. `?` returns early on `None` or `Err`, converting the error type on the way. `ok_or` turns an `Option` into a `Result` by supplying the error.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'function parsePort(s: string): number {\n  const word = s.trim().split(/\\s+/)[0];\n  if (!word) throw new Error("no input");\n  const port = Number(word);\n  if (!Number.isInteger(port) || port > 65535) throw new Error("bad port");\n  return port; // the signature hides that this can throw\n}\n'},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("06-option-result", "src/main.rs"),
        "callouts": [
            C(1, "Option<&str>", "May be missing: `None` for blank input. No `null`."),
            C(6, 'ok_or("no input")?', "`ok_or` makes the `Option` a `Result`. `?` returns the `Err` early, converted to `String`."),
            C(7, "map_err", "Changes the error type so it fits the function's `Result`."),
            C(8, "Ok(port)", "The success value, wrapped. The last expression, so no `return`."),
        ]}],
    challenge={"prompt": "This function returns `Result<u16, String>`. Which replacement for `.unwrap()` is idiomatic?",
        "inline": "let port = word.parse::<u16>().unwrap();", "mono": True,
        "options": [
            O('.expect("bad port")', "It still panics. Bad user input is not a bug in your program."),
            O(".map_err(|e| e.to_string())?", ok=True),
            O(".unwrap_or(0)", "It hides the failure behind a made-up port 0."),
            O(".ok().unwrap()", "It throws the error away and still panics."),
        ],
        "explain": "`?` returns early with the error, converted to the function's error type, and `map_err` adapts the parse error into a `String`. Keep panics for bugs, and let callers decide what to do with failures."},
    link=("Recoverable errors with Result", BOOK + "ch09-02-recoverable-errors-with-result.html"),
    run="cd snippets/06-option-result && cargo run", pg=True,
)

# 7 ------------------------------------------------------------------
lesson(
    id="thiserror", short="thiserror", title="Custom errors with thiserror",
    used=used(("skillcheck", [2]), ("walrus-pin", [3])),
    explain="Library code returns its own error enum. The `thiserror` crate writes the boring parts: `#[error(\"...\")]` generates `Display`, and `#[from]` generates the `From` impl that lets `?` convert a foreign error. Think of it as a typed `class ConfigError extends Error`, with one variant per failure.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'class ConfigError extends Error {\n  constructor(\n    readonly kind: "io" | "port" | "missing",\n    message: string,\n    options?: { cause?: unknown },\n  ) {\n    super(message, options);\n  }\n}\n'},
    plates=[{"label": "src/main.rs (needs the thiserror crate)", "lang": "rust", "file": ("07-thiserror", "src/main.rs"),
        "callouts": [
            C(5, '#[error("cannot read {path}")]', "Generates `Display`. `{path}` prints the field."),
            C(8, "source: std::io::Error", "A field named `source` is reported as the error's cause."),
            C(11, "#[from]", "Writes `impl From<ParseIntError> for ConfigError`."),
            C(20, "parse()?", "`?` converts the error using that `From` impl."),
            C(24, "map_err", "Plain `?` cannot add the path, so build the variant by hand."),
        ]}],
    challenge={"prompt": "You want `?` on a `ParseIntError` to produce a `ConfigError` automatically. What do you add?", "mono": True,
        "options": [
            O("#[from] on the variant's field", ok=True),
            O("#[derive(From)] on the enum", "There is no such derive. thiserror offers `#[from]` on a field."),
            O('#[error("...")] on the variant', "That only sets the `Display` message. The conversion needs a `From` impl."),
            O("impl Drop for ConfigError", "`Drop` runs cleanup code. It has nothing to do with conversion."),
        ],
        "explain": "`?` calls `From::from` on the error. `#[from]` makes thiserror write `impl From<ParseIntError> for ConfigError` and marks the field as the error's source."},
    link=("thiserror on docs.rs", "https://docs.rs/thiserror/latest/thiserror/"),
    run="cd snippets/07-thiserror && cargo run", pg=False,
)

# 8 ------------------------------------------------------------------
lesson(
    id="structs", short="Structs", title="Structs, impl blocks and methods",
    used=used(("skillcheck", [2]), ("walrus-pin", [1])),
    explain="A `struct` holds data and an `impl` block holds its methods. The first parameter says how a method uses the value: `&self` reads, `&mut self` changes, `self` consumes it. Functions without `self`, like `new`, are called as `Type::new()`. There is no `this` and no inheritance.",
    ts={"caption": "TypeScript", "lang": "ts", "code": "class Counter {\n  constructor(public name: string, public hits = 0) {}\n  hit() { this.hits++; }\n  label() { return `${this.name}: ${this.hits}`; }\n}\n"},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("08-structs", "src/main.rs"),
        "callouts": [
            C(6, "impl Counter", "Methods live here, apart from the data definition."),
            C(7, "fn new(", "No `self`: an associated function, called as `Counter::new(...)`."),
            C(11, "&mut self", "Borrows mutably: may change fields, and the caller keeps the value."),
            C(15, "&self", "Borrows read-only."),
            C(19, "fn finish(self)", "Takes ownership. The caller cannot use the value afterwards."),
        ]}],
    challenge={"prompt": "Does this compile?", "code": ("08-structs", "fail/src/main.rs", "Challenge code"),
        "options": [
            O("Yes, it prints page: 0 0", "`finish(self)` consumes the counter, so `c.label()` runs on a moved value."),
            O("No: E0382, borrow of moved value", ok=True),
            O("No: E0596, cannot borrow as mutable", "Nothing here needs `mut`: neither method takes `&mut self`."),
            O("No: E0507, cannot move out of a reference", "`c` is an owned value, not a reference, so moving it is allowed once."),
        ],
        "error": "error[E0382]: borrow of moved value: `c`",
        "explain": "`fn finish(self)` takes the value itself, so the caller gives it up. Use `self` for methods that finish or convert a value, like `into_*` methods, and `&self` for everything that only looks."},
    link=("Method syntax in the Rust Book", BOOK + "ch05-03-method-syntax.html"),
    run="cd snippets/08-structs && cargo run", pg=True,
)

# 9 ------------------------------------------------------------------
lesson(
    id="enums", short="Enums", title="Enums with data, and match",
    used=used(("skillcheck", [2]), ("walrus-pin", [2])),
    explain="Rust enums carry data per variant, like a TypeScript discriminated union with a built-in tag. `match` must cover every variant, so adding one makes the compiler list every place you forgot. Patterns bind the fields: `Event::Click { x, y }` gives you `x` and `y`.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'type Event =\n  | { kind: "click"; x: number; y: number }\n  | { kind: "key"; key: string }\n  | { kind: "resize"; w: number; h: number };\n\nfunction describe(e: Event): string {\n  switch (e.kind) {\n    case "click": return `click at ${e.x},${e.y}`;\n    case "key": return `key ${e.key}`;\n    case "resize": return `resize ${e.w}x${e.h}`;\n  }\n}\n'},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("09-enums", "src/main.rs"),
        "callouts": [
            C(2, "Click { x: i32, y: i32 }", "Named fields, like an object."),
            C(3, "Key(char)", "A tuple variant. One enum, three different shapes."),
            C(8, "match e", "Must cover every variant, or it does not compile."),
            C(9, "Event::Click { x, y }", "The pattern binds the fields to `x` and `y`."),
        ]}],
    challenge={"prompt": "Someone adds a `Scroll(i32)` variant to `Event`. Does this compile?", "code": ("09-enums", "fail/src/main.rs", "Challenge code"),
        "options": [
            O("Yes, with a warning", "A missing arm is a hard error, not a warning."),
            O("No: E0004, non-exhaustive patterns", ok=True),
            O("No: E0023, wrong number of fields", "The existing patterns still match their variants correctly."),
            O("No: E0308, mismatched types", "All arms return `String`. The problem is a missing arm."),
        ],
        "error": "error[E0004]: non-exhaustive patterns: `&Event::Scroll(_)` not covered",
        "explain": "`match` must handle every variant. The compiler now points at each `match` that needs a `Scroll` arm. Avoid a catch-all `_` arm if you want those errors."},
    link=("Defining an enum in the Rust Book", BOOK + "ch06-01-defining-an-enum.html"),
    run="cd snippets/09-enums && cargo run", pg=True,
)

# 10 -----------------------------------------------------------------
lesson(
    id="traits", short="Traits", title="Traits and Box<dyn Trait>",
    used=used(("skillcheck", [3, 6])),
    explain="A trait is a set of methods a type promises to have, like a TypeScript interface. Different types have different sizes, so a list of mixed shapes needs pointers: `Box<dyn Shape>` is a fixed-size pointer to any `Shape`, with method calls looked up at runtime. Default methods work like inherited ones, minus the inherited data.",
    ts={"caption": "TypeScript", "lang": "ts", "code": "interface Shape {\n  area(): number;\n}\n\n// objects are always references, so a mixed array just works\nconst shapes: Shape[] = [new Square(2), new Circle(1)];\nfor (const s of shapes) console.log(s.area());\n"},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("10-traits", "src/main.rs"),
        "callouts": [
            C(3, "trait Shape", "A promise: any type with `area` can be a `Shape`."),
            C(5, "fn name(&self)", "A default method. Implementors may override it."),
            C(13, "impl Shape for Square", "`Square` keeps its own data. The trait adds behaviour."),
            C(29, "Vec<Box<dyn Shape>>", "Each element is a same-sized pointer to some `Shape`."),
            C(31, "s.area()", "Which `area` runs is looked up at runtime (dynamic dispatch)."),
        ]}],
    challenge={"prompt": "Why does this not compile?", "code": ("10-traits", "fail/src/main.rs", "Challenge code"),
        "options": [
            O("`dyn Shape` has no fixed size, so a `Vec` cannot lay out its elements", ok=True),
            O("Traits cannot be used as types", "They can, behind a pointer: `&dyn Shape` or `Box<dyn Shape>`."),
            O("`Vec` only holds `Copy` types", "`Vec<String>` is fine. `Vec` holds any sized type."),
            O("`area` takes `&self`", "`&self` methods are what make a trait object usable."),
        ],
        "error": "error[E0277]: the size for values of type `(dyn Shape + 'static)` cannot be known at compilation time",
        "explain": "A `Vec` stores its elements back to back, so each must have the same known size. `Box<dyn Shape>` is a pointer, which always has the same size, and it points at the real value on the heap."},
    link=("Trait objects in the Rust Book", BOOK + "ch18-02-trait-objects.html"),
    run="cd snippets/10-traits && cargo run", pg=True,
)

# 11 -----------------------------------------------------------------
lesson(
    id="iterators", short="Iterators", title="Iterators and closures",
    used=used(("skillcheck", [3, 4, 5, 6])),
    explain="Iterator chains are lazy: `filter` and `map` do nothing until a consumer such as `count`, `collect` or `all` pulls values through. A closure is written `|x| expr`. Compare `array.filter(...).length` in TypeScript, but with no intermediate array. `collect` needs a target type, often written on the binding.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'const text = "alpha\\n\\nbeta\\n  \\ngamma";\n\nconst nonEmpty = text.split("\\n").filter((l) => l.trim() !== "").length;\nconst lens = text.split("\\n").map((l) => l.length);\nconst valid = [..."abc-123"].every((c) => /[a-z0-9-]/.test(c));\n'},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("11-iterators", "src/main.rs"),
        "callouts": [
            C(4, ".filter(|l| !l.trim().is_empty())", "A closure: `|l|` is the parameter list. Nothing runs yet."),
            C(4, ".count()", "A consumer. The work happens here."),
            C(5, ".collect()", "Consumes the iterator into a `Vec`. The type on the binding picks the collection."),
            C(8, ".all(", "Stops at the first `false`."),
        ]}],
    challenge={"prompt": "What does the program above print?", "mono": True,
        "options": [
            O("3 [5, 0, 4, 2, 5] true", ok=True),
            O("3 [5, 4, 5] true", "`lines()` keeps empty and blank lines, so `lens` has five entries."),
            O("5 [5, 0, 4, 2, 5] true", "`filter` drops the two blank lines before `count` runs."),
            O("3 [5, 0, 4, 2, 5] false", "Lowercase letters, digits and `-` are all allowed, so `all` returns true."),
        ],
        "explain": "`lines()` yields five lines, two of them blank. `filter` plus `count` sees three non-blank lines, `map` measures all five in bytes, and every character in `abc-123` passes the test."},
    link=("Iterators in the Rust Book", BOOK + "ch13-02-iterators.html"),
    run="cd snippets/11-iterators && cargo run", pg=True,
)

# 12 -----------------------------------------------------------------
lesson(
    id="modules", short="Modules", title="Modules, pub and pub use",
    used=used(("skillcheck", [4, 5])),
    explain="Items are private to their module by default, and `pub` only makes an item as visible as its module is. A `pub const` inside a private `mod` is unreachable from other crates, so if nothing uses it, `dead_code` fires. `pub use` re-exports it at a path you choose, like `export { X } from \"./x\"`. This hit the skillcheck scaffold: `MAX_BODY_LINES` failed `clippy -D warnings` until it was re-exported.",
    ts={"caption": "TypeScript", "lang": "ts", "code": '// index.ts\nexport { MAX_BODY_LINES } from "./limits";\n'},
    plates=[{"label": "src/lib.rs (main.rs calls modules_demo::MAX_BODY_LINES)", "lang": "rust", "file": ("12-modules", "src/lib.rs"),
        "callouts": [
            C(1, "#![deny(dead_code)]", "A stand-in for CI's `clippy -D warnings`: the warning becomes an error."),
            C(3, "mod limits", "A private module. Code outside this file cannot name `limits::`."),
            C(4, "pub const", "Public only as far as `limits` is visible, so outside the crate it is unreachable."),
            C(7, "pub use limits::MAX_BODY_LINES;", "Re-export at the crate root. It is public API now, and no longer dead."),
        ]}],
    challenge={"prompt": "Delete the `pub use` line and the build fails with: constant `MAX_BODY_LINES` is never used. Which fix is idiomatic?",
        "code": ("12-modules", "fail/src/lib.rs", "Challenge code"), "mono": True,
        "options": [
            O("#[allow(dead_code)] on the const", "That only silences the lint. The const is still unreachable for everyone else."),
            O("pub use limits::MAX_BODY_LINES;", ok=True),
            O("Delete the const", "You wanted it public, so deleting it loses the feature."),
            O("pub mod limits", "It compiles, but it publishes the module layout as API. A re-export keeps `limits` private."),
        ],
        "explain": "A `pub` item in a private module is dead code to the compiler unless something re-exports it. `pub use` at the crate root makes it part of the public API and keeps your module layout private."},
    link=("Re-exporting with pub use", BOOK + "ch07-04-bringing-paths-into-scope-with-the-use-keyword.html"),
    run="cd snippets/12-modules && cargo run", pg=False,
)

# 13 -----------------------------------------------------------------
lesson(
    id="tests", short="Tests", title="Tests and #[ignore]",
    used=used(("skillcheck", [1, 8]), ("walrus-pin", [1, 5])),
    explain="Unit tests sit next to the code in a `#[cfg(test)]` module, so they compile only for `cargo test`. Mark a function `#[test]` and check with `assert_eq!`. `#[ignore = \"reason\"]` skips a test until you ask for it. That is how both repos hide the tests of steps you have not done yet.",
    ts={"caption": "TypeScript (Jest or Vitest)", "lang": "ts", "code": 'test("adds ten percent", () => {\n  expect(addTax(200, 10)).toBe(220);\n});\n\ntest.skip("later", () => {\n  // not yet\n});\n'},
    plates=[{"label": "src/main.rs", "lang": "rust", "file": ("13-tests", "src/main.rs"),
        "callouts": [
            C(9, "#[cfg(test)]", "Compiled only under `cargo test`."),
            C(11, "use super::*;", "Brings the parent module's items into scope."),
            C(13, "#[test]", "Marks a test. It passes unless it panics."),
            C(15, "assert_eq!", "Panics and prints both values if they differ."),
            C(19, '#[ignore = "needs the real network"]', "Skipped by default. The text is shown in the test report."),
        ]}],
    challenge={"prompt": "Which command runs only the ignored tests?", "mono": True,
        "options": [
            O("cargo test -- --ignored", ok=True),
            O("cargo test --ignored", "Cargo has no such flag. Flags for the test binary go after `--`."),
            O("cargo test -- --include-ignored", "That runs every test, ignored ones included."),
            O("cargo test ignored", "That filters by name: tests whose name contains `ignored`."),
        ],
        "explain": "Everything after `--` goes to the test binary. `--ignored` runs only ignored tests; `--include-ignored` runs all of them. This is how you check a step: remove its `#[ignore]` lines, then run the tests."},
    link=("Controlling how tests are run", BOOK + "ch11-02-running-tests.html"),
    run="cd snippets/13-tests && cargo test -- --ignored", pg=True,
)

# 14 -----------------------------------------------------------------
lesson(
    id="serde", short="Serde", title="Serde and externally tagged enums",
    used=used(("skillcheck", [7]), ("walrus-pin", [2])),
    explain="`#[derive(Deserialize)]` writes the JSON parser for your types, and a wrong shape becomes an `Err` instead of a surprise `undefined`. `rename_all = \"camelCase\"` maps `item_id` to `itemId`. An enum is externally tagged by default: the variant name is the single key, as in `{\"created\": {...}}`.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'type Reply = {\n  created?: { itemId: string; sizeBytes: number };\n  existing?: { itemId: string };\n};\n\n// a cast, not a check: wrong JSON slips through\nconst reply = JSON.parse(text) as Reply;\n'},
    plates=[{"label": "src/main.rs (needs serde and serde_json)", "lang": "rust", "file": ("14-serde", "src/main.rs"),
        "callouts": [
            C(3, "#[derive(Debug, Deserialize)]", "Writes the parsing code at compile time."),
            C(4, "rename_all", "On an enum it renames the variants: `Created` becomes `created`."),
            C(6, "Created(Created)", "The variant name is the JSON key. Its value is the inner object."),
            C(11, "rename_all", "On a struct it renames the fields: `item_id` becomes `itemId`."),
            C(27, "from_str::<Reply>(text)?", "A malformed or unexpected shape is an `Err`."),
        ]}],
    challenge={"prompt": "Which JSON does `serde_json::from_str::<Reply>` accept as a `Created`?", "mono": True,
        "options": [
            O('{"created": {"itemId": "a1", "sizeBytes": 3}}', ok=True),
            O('{"type": "created", "itemId": "a1", "sizeBytes": 3}', 'That is the internally tagged form. It needs `#[serde(tag = "type")]`.'),
            O('{"Created": {"item_id": "a1", "size_bytes": 3}}', "`rename_all` renamed the variant and the fields, so the Rust names are not accepted."),
            O('["created", {"itemId": "a1", "sizeBytes": 3}]', "Arrays map to tuples, not to externally tagged enums."),
        ],
        "explain": "Externally tagged means one key, the variant name, whose value holds the data. `rename_all` changes the names serde expects in JSON, not the Rust names."},
    link=("Serde enum representations", "https://serde.rs/enum-representations.html"),
    run="cd snippets/14-serde && cargo run", pg=False,
)

# 15 -----------------------------------------------------------------
lesson(
    id="async", short="Async", title="async/await with tokio",
    used="walrus-pin async primer, steps 3, 4, 5",
    explain="An `async fn` returns a future, a description of work, and does not run it. Unlike a JavaScript Promise, it is lazy: nothing happens until you `.await` it or hand it to a runtime such as tokio. `join!` runs futures at the same time. Never call `std::thread::sleep` in async code: it blocks the thread and stalls every other task. Use `tokio::time::sleep`.",
    ts={"caption": "TypeScript", "lang": "ts", "code": 'async function work(name: string, ms: number) {\n  await sleep(ms);\n  console.log(`${name} finished`);\n}\n\nconst lazy = work("lazy", 10); // already running\nawait Promise.all([work("slow", 80), work("fast", 20)]);\nconsole.log("done");\n'},
    plates=[{"label": "src/main.rs (needs tokio)", "lang": "rust", "file": ("15-async", "src/main.rs"),
        "callouts": [
            C(4, "async fn work", "Calling it returns a future. Nothing runs yet."),
            C(5, ".await", "Pauses this task and lets the runtime run others."),
            C(9, "#[tokio::main]", "Builds a runtime and runs `main` on it."),
            C(11, "let _lazy", "Created, never awaited, never run: no `lazy finished` line."),
            C(12, "tokio::join!", "Runs both at once. Total time is about 80 ms, not 100."),
        ]}],
    challenge={"prompt": "What does the program above print?", "mono": True,
        "options": [
            O("fast finished\nslow finished\ndone", ok=True),
            O("lazy finished\nfast finished\nslow finished\ndone", "`work(\"lazy\", 10)` only creates a future. Nobody awaits it, so it never runs."),
            O("slow finished\nfast finished\ndone", "The sleeps overlap, so the shorter one finishes first."),
            O("done", "`join!` waits for both futures, so their lines print before `done`."),
        ],
        "explain": "Calling an async fn without `.await` does nothing: it just returns a future. `join!` polls the other two together, so `fast` (20 ms) finishes before `slow` (80 ms)."},
    link=("Futures and the async syntax", BOOK + "ch17-01-futures-and-syntax.html"),
    run="cd snippets/15-async && cargo run", pg=False,
)

# --------------------------------------------------------------------
assert len(LESSONS) == 15


def finish():
    data = []
    for i, L in enumerate(LESSONS):
        n = i + 1
        plates = []
        letters = "abcdefgh"
        for pi, p in enumerate(L["plates"]):
            if "file" in p:
                slug, rel = p["file"]
                code = read(slug, rel)
            else:
                code = p["code"]
            lines = code.rstrip("\n").split("\n")
            for c in p.get("callouts", []):
                assert 1 <= c["line"] <= len(lines), (L["id"], c)
                assert c["tok"] in lines[c["line"] - 1], (L["id"], c["tok"], lines[c["line"] - 1])
            tag = f"Plate {n}" + (letters[pi] if len(L["plates"]) > 1 else "")
            plates.append({"caption": f"{tag}: {p['label']}", "lang": p["lang"], "code": code,
                           "callouts": p.get("callouts", [])})
        ch = dict(L["challenge"])
        if "code" in ch:
            slug, rel, cap = ch["code"]
            ch["code"] = {"caption": cap + " (" + rel.replace("fail/", "fail/") + ")", "lang": "rust", "code": read(slug, rel)}
        assert sum(1 for o in ch["options"] if o.get("ok")) == 1, L["id"]
        words = len(re.sub(r"`", "", L["explain"]).split())
        assert words < 70, (L["id"], words)
        ts = L.get("ts")
        d = {
            "id": L["id"], "n": n, "short": L["short"], "title": L["title"], "used": L["used"],
            "explain": L["explain"],
            "ts": {"caption": ts["caption"], "lang": ts["lang"], "code": ts["code"]} if ts else None,
            "plates": plates, "challenge": ch,
            "link": {"text": L["link"][0], "url": L["link"][1]},
            "run": L["run"], "pg": L["pg"],
        }
        if L["pg"]:
            d["pgCode"] = plates[0]["code"]
        data.append(d)
    return data


def main():
    data = finish()
    with open(os.path.join(HERE, "template.html"), encoding="utf-8") as f:
        tpl = f.read()
    blob = json.dumps(data, ensure_ascii=False, indent=1)
    blob = blob.replace("</", "<\\/").replace("<!--", "<\\!--").replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")
    assert "__DATA__" in tpl
    out = tpl.replace("__DATA__", blob)
    with open(os.path.join(LEARN, "index.html"), "w", encoding="utf-8") as f:
        f.write(out)
    print("wrote index.html", len(out), "bytes;", len(data), "lessons")


if __name__ == "__main__":
    main()
