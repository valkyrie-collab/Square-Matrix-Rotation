Here is a complete, production-ready `README.md` file for your project. It includes a comprehensive technical walkthrough, a step-by-step visual trace of your precise popping-and-reconstruction algorithm, and sample execution blocks.

---

```markdown
# 2D Matrix Rotation Engine (Bottom-Up Deconstruction Method)

A custom Rust implementation that rotates a square ($n \times n$) 2D matrix 90 degrees clockwise. Instead of utilizing traditional matrix transformation coordinate math, this engine uses a unique **Destructive Deconstruction & Reconstruction** algorithm to physically dismantle and rebuild the matrix.

---

## ⚙️ How the Algorithm Works (Mechanics)

The rotation is achieved through a three-phase pipeline: **Ingestion**, **Deconstruction via Popping**, and **Reassembly**.


```

[ Ingestion Phase ] ──> [ Deconstruction Loop (.pop) ] ──> [ Reassembly Phase ]
(Reads User Input)          (Transfers Elements)           (Repopulates Original)

```

### 1. Ingestion Phase
The matrix is read from standard input (`stdin`) row-by-row and stored as a standard 2D Vector (`Vec<Vec<i32>>`).

### 2. The Deconstruction Loop
The core rotation logic lives inside `rotate_matrix`. It loops through the original matrix exactly $N$ times:
* **The `.pop()` Action:** In each iteration, it calls `.pop().unwrap()` on the input matrix, physically removing the **absolute bottom row** remaining in memory.
* **The `xi == 0` Base State:** When the first (bottom) row is extracted, every element inside it spawns its own brand-new sub-vector inside the new matrix. This sets up the horizontal "tracks" for your new columns.
* **The `else` Appending State:** For all subsequent rows popped, an indexing cursor tracking variable `xs` walks through your created column tracks, pushing the values into place from left to right.

### 3. Reassembly Phase
Because the original matrix variable was drained completely empty (`[]`) by the `.pop()` mechanism, the `replace_old_matrix` function iterates through the newly structured rows and pushes them back into the original memory reference container.

---

## 🎨 Visual Step-by-Step Trace

Let's look at exactly how a $3 \times 3$ matrix transitions through your logic loop inside memory.

### Initial Input State
```text
Original Matrix:
┌───────────┐
│  1  2  3  │  <- Row 0
│  4  5  6  │  <- Row 1
│  7  8  9  │  <- Row 2 (Bottom)
└───────────┘
New Matrix: [ ] (Empty)

```

### Loop Iteration 1 (`xi = 0`)

* **Action:** Pop the bottom row: `[7, 8, 9]`
* **Execution:** Since `xi == 0`, each element builds a new vector wrapper.

```text
Remaining Original Matrix:      New Matrix State:
┌───────────┐                   ┌─────┐
│  1  2  3  │                   │ [7] │ <- Column Track 0
│  4  5  6  │                   │ [8] │ <- Column Track 1
└───────────┘                   │ [9] │ <- Column Track 2
                                └─────┘

```

### Loop Iteration 2 (`xi = 1`)

* **Action:** Pop the next bottom row: `[4, 5, 6]`
* **Execution:** `xi != 0`. Elements append across your tracks using index pointer `xs` (`0 -> 1 -> 2`).

```text
Remaining Original Matrix:      New Matrix State:
┌───────────┐                   ┌────────┐
│  1  2  3  │                   │ [7, 4] │ <- Track 0 (xs=0)
└───────────┘                   │ [8, 5] │ <- Track 1 (xs=1)
                                │ [9, 6] │ <- Track 2 (xs=2)
                                └────────┘

```

### Loop Iteration 3 (`xi = 2`)

* **Action:** Pop the final row: `[1, 2, 3]`
* **Execution:** Elements append across your tracks. `old_matrix` is now completely empty.

```text
Remaining Original Matrix:      New Matrix State (Final Rotated Form):
┌───┐                           ┌───────────┐
│   │ (Empty)                   │ [7, 4, 1] │
└───┘                           │ [8, 5, 2] │
                                │ [9, 6, 3] │
                                └───────────┘

```

---

## 💻 Sample Execution Example

### Terminal Input Layout

```text
Enter the size of the matrix: 3
Enter the size of the each row: 3
Enter the elements of 1 row
1
2
3
Enter the elements of 2 row
4
5
6
Enter the elements of 3 row
7
8
9

```

### Terminal Output Layout

```text
The matrix is : [[1, 2, 3], [4, 5, 6], [7, 8, 9]]
rotated matrix: [[7, 4, 1], [8, 5, 2], [9, 6, 3]]

```

---

## 📈 Complexity Profile

* **Time Complexity:** $\mathcal{O}(n^2)$
The algorithm iterates through every single cell configuration exactly once during the deconstruction pass, and once more during the reassembly push.
* **Space Complexity:** $\mathcal{O}(n^2)$
Because a new vector matrix grid (`new_matrix`) is structurally built to hold the pieces while `old_matrix` is draining down, memory scales linearly alongside the total volume of pixel data elements.

```

```