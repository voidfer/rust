I like this approach. Instead of doing isolated DSA exercises, we'll evolve **one project** as you learn new concepts. That's much closer to how software grows in real life.

## Phase 1: Finish Rust

We'll first review:

* Error Handling
* Concurrency

Then we'll begin the DSA project.

---

# The DSA Project

**School Grading System**

We'll keep improving the same project as we learn new data structures.

### Stage 1 — Arrays & Vectors

Features:

```
========== SCHOOL ==========
1. Add Student
2. View Students
3. Find Highest Score
4. Find Lowest Score
5. Average Score
6. Exit
```

A student has:

```rust
Student
--------
Name
Marks
Grade
```

Example:

```
Enter name:
John

Enter marks:
78

Grade: B
```

Stored as

```rust
Student {
    name: "John",
    marks: 78,
    grade: 'B'
}
```

We'll use

```rust
Vec<Student>
```

This teaches

* Structs
* Vectors
* Loops
* Ownership
* References
* Functions
* Pattern matching
* Mutable borrowing

without making the project overwhelming.

---

## Stage 2 — Searching

Still using the same grading system.

We'll add

```
Search student by name
```

Now we learn

* Linear Search
* References
* String comparison
* Borrowing

---

## Stage 3 — Sorting

Add

```
Sort by Marks
Sort by Name
```

Learn

* Bubble Sort
* Selection Sort
* Insertion Sort

Then compare with

```rust
sort_by()
```

to understand why the standard library is preferred.

---

## Stage 4 — HashMaps

Instead of searching every student,

```
John -> Student
Mary -> Student
Peter -> Student
```

Now

```
Find John
```

becomes

```
O(1)
```

instead of

```
O(n)
```

This introduces hashing naturally.

---

## Stage 5 — Stacks

Suppose a teacher deletes a student.

```
Delete John
```

Push John onto

```
Undo Stack
```

Then

```
Undo Delete
```

pops him back.

Now you've learned stacks in a practical way.

---

## Stage 6 — Queues

Students line up for report cards.

```
John
Mary
Peter
Grace
```

Serve them

```
John leaves
Mary leaves
...
```

This is a queue.

---

## Stage 7 — Trees

Organize students by marks.

```
          70
        /    \
      55      89
     /  \    /  \
   ...
```

Now searching ranges becomes easier.

---

## Stage 8 — Graphs

Represent friendships.

```
John ---- Mary
 |          |
Peter ---- Grace
```

Or prerequisite relationships between courses.

---

## Stage 9 — Files

Instead of losing data after the program exits,

```
students.json
```

stores everything.

---

## Stage 10 — Error Handling

We'll make the program robust.

Instead of

```
Enter marks:
abc
```

causing a panic,

it prints

```
Invalid marks.
Please enter a number between 0 and 100.
```

You'll use

```rust
Result
Option
?
match
```

throughout the project.

---

## Stage 11 — Concurrency

A fun extension:

One thread

```
Reading students
```

Another thread

```
Calculating average
```

Another thread

```
Saving to file
```

You'll learn

* Threads
* Channels
* Arc
* Mutex

using a project you already understand.

---

# Why I like this roadmap

By the end, you won't just know individual DSA topics—you'll have built and evolved a single application from a simple `Vec<Student>` into a much richer system. That mirrors how real software develops over time and makes it easier to see why each data structure exists.

## Here's the order I'd follow

1. Review Rust Error Handling
2. Review Rust Concurrency
3. Build the grading system with `Vec<Student>`
4. Add searching
5. Add sorting
6. Add `HashMap`
7. Add stacks
8. Add queues
9. Add trees
10. Add files
11. Add concurrency
12. Add tests

After that, you'll be in a strong position to start Solana while continuing to strengthen your Rust through increasingly realistic projects.

