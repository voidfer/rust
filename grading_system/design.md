Input → Validation → Business Logic → Storage → Output" describes the flow of data
CLI → Config → Engine → Workers → Results → Output describes the structure of the program.

# The grading system's data flow is
```
Student Name + Marks
        ↓
Validate Input
        ↓
Calculate Grade
        ↓
Store Student
        ↓
Display Results
```

# Its architecture
```
CLI
 ↓
Config
 ↓
Grading Engine
 ↓
Worker Functions
 ↓
Results
 ↓
Print
```

main.rs
    │
    ▼
CLI
    │
    ▼
Config
    │
    ▼
Engine
    │
    ├──────────────┐
    ▼              ▼
Worker 1      Worker 2
    │              │
    └──────┬───────┘
           ▼
        Results
           ▼
        Formatter
           ▼
        Print



# The architecture
                main.rs
                   │
                   ▼
              engine.rs
                   │
        ┌──────────┴──────────┐
        ▼                     ▼
   workers.rs           storage.rs
        │                     │
        └──────────┬──────────┘
                   ▼
             formatter.rs
