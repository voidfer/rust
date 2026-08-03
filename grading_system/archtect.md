`models.rs` and `config.rs` are a little different from the other files because they are **supporting modules**, not feature modules.

When adding a feature, I would think about them like this:

```text
                main.rs
                   │
          creates Config
                   │
                   ▼
              engine.rs
          (controls the feature)
            │            │
            ▼            ▼
      workers.rs    storage.rs
            │            │
            └──────┬─────┘
                   ▼
             formatter.rs

models.rs  ← shared data used everywhere
config.rs  ← application settings used where needed
```

## Where does `models.rs` fit?

`models.rs` is usually written **before** any feature that needs that data.

It defines your application's data.

For example,

```rust
pub struct Student {
    pub name: String,
    pub marks: u32,
    pub grade: char,
}
```

Every other module uses `Student`.

```
workers.rs
    ↓
creates Student

storage.rs
    ↓
stores Student

formatter.rs
    ↓
prints Student

engine.rs
    ↓
passes Student around
```

It doesn't contain logic.

It only describes **what a Student is**.

Think of it as the blueprint.

---

## Where does `config.rs` fit?

`config.rs` is even more independent.

It isn't tied to a feature.

Its purpose is to store **application configuration**.

For example

```rust
pub struct Config {
    pub max_marks: u32,
}
```

Instead of hardcoding

```rust
90..=100 => 'A'
```

you could use configuration values.

Or suppose later you want

```
Maximum marks = 50
```

You would change

```rust
Config {
    max_marks: 50,
}
```

instead of searching your code.

---

## Why does `main.rs` create Config?

Your current code is

```rust
fn main() {
    let config = Config::new();

    run(config);
}
```

This is good because

* `main` starts the program
* loads configuration
* hands it to the engine

After that, `main` is finished.

---

## What does `engine.rs` do with Config?

Right now

```rust
pub fn run(_config: Config)
```

Notice the underscore.

```rust
_config
```

Rust is telling us

> "You received this value, but you're not using it."

At the moment, your configuration isn't doing anything.

Later you might write

```rust
let student =
    workers::create_student(name, marks, &config);
```

or

```rust
workers::validate_marks(marks, config.max_marks);
```

Then `Config` becomes useful.

---

# So when implementing a feature, where do these files come in?

Suppose we add **Highest Student**.

### Step 0 – Do we need a new model?

Ask:

> Do I need new data?

If no

```
models.rs
```

doesn't change.

If yes

```rust
pub struct Student {
    ...
    pub age: u32,
}
```

then update `models.rs` first.

---

### Step 1

Write the control flow.

```rust
engine.rs

"5" => {
    let student = workers::highest_student(storage.students());

    formatter::print_highest(student);
}
```

---

### Step 2

Implement the business logic.

```rust
workers.rs

pub fn highest_student(...)
```

---

### Step 3

If storage needs new operations

```rust
storage.rs

pub fn remove_student(...)
```

or

```rust
pub fn find_student(...)
```

---

### Step 4

Display the result.

```rust
formatter.rs

print_highest(...)
```

---

### Step 5

Ask if configuration is needed.

For example,

```
Honor Roll
```

requires

```
minimum marks = 85
```

Instead of

```rust
if marks >= 85
```

you could have

```rust
pub struct Config {
    pub honor_roll_mark: u32,
}
```

Now `workers` receives

```rust
workers::honor_roll(storage.students(), &config)
```

---

# Another example

Suppose you add

```
Reject marks above maximum
```

### config.rs

```rust
pub struct Config {
    pub max_marks: u32,
}
```

---

### engine.rs

```rust
let student =
    workers::create_student(
        name,
        marks,
        &config,
    );
```

---

### workers.rs

```rust
pub fn create_student(
    name: String,
    marks: u32,
    config: &Config,
) -> Result<Student, String> {

    if marks > config.max_marks {
        return Err("Marks too high".into());
    }

    let grade = calculate_grade(marks);

    Ok(Student {
        name,
        marks,
        grade,
    })
}
```

---

### formatter.rs

```rust
match student {
    Ok(student) => println!("Added"),
    Err(err) => println!("{err}"),
}
```

Notice that `config.rs` wasn't part of the feature flow itself—it **influenced** the business logic by providing values instead of hardcoded numbers.

## A practical way to think about your modules

| Module         | Responsibility                                                                | Changes when...                                                |
| -------------- | ----------------------------------------------------------------------------- | -------------------------------------------------------------- |
| `models.rs`    | Defines the application's data structures (`Student`, `Teacher`, etc.)        | You need new fields or new types.                              |
| `config.rs`    | Defines application settings (`max_marks`, file paths, limits, feature flags) | A feature needs configurable values instead of hardcoded ones. |
| `engine.rs`    | Coordinates the feature by calling other modules                              | Almost every new feature starts here.                          |
| `workers.rs`   | Implements business rules and calculations                                    | The feature requires processing or validation.                 |
| `storage.rs`   | Stores and retrieves data                                                     | The feature needs new ways to add, remove, or search data.     |
| `formatter.rs` | Presents results to the user                                                  | The feature needs new output.                                  |
| `main.rs`      | Starts the application and creates shared objects like `Config`               | Rarely changes after the initial setup.                        |

A useful rule of thumb is:

* **`models.rs` answers:** *What data does my program work with?*
* **`config.rs` answers:** *What settings control how my program behaves?*
* **`engine.rs` answers:** *What should happen when the user chooses this feature?*
* **`workers.rs` answers:** *How is the work actually done?*
* **`storage.rs` answers:** *Where is the data kept and how do I access it?*
* **`formatter.rs` answers:** *How should the result be displayed?*

