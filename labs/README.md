# Exact resource-constrained scheduling

These paired labs explore Chapter 5 with tiny acyclic dependency graphs, unit-duration operations, and one homogeneous resource type. They are not general-purpose high-level synthesis or placement and routing.

```sh
python3 labs/schedule.py > /tmp/de-micheli-python.txt
rustc --edition=2021 labs/schedule.rs -o /tmp/de-micheli-lab
/tmp/de-micheli-lab > /tmp/de-micheli-rust.txt
diff -u /tmp/de-micheli-python.txt /tmp/de-micheli-rust.txt
```

The main method performs breadth-first search over the bit mask of completed operations. A next-cycle batch must be a nonempty subset of the ready operations and respect capacity. Batches advance one cycle, so the first all-complete state gives minimum makespan. With no release dates or changing resources, waiting while all potential progress is unchanged cannot improve an optimum. The independent oracle assigns start cycles directly and enumerates legal assignments in increasing horizon order.

The test covers 64 four-node DAGs in fixed topological order and resource capacities one, two and three, for 192 comparisons. The public example has two independent tasks that both feed a third; capacity one takes 3 cycles and capacity two takes 2 cycles.

## Edition and source map

- Giovanni De Micheli, *Synthesis and Optimization of Digital Circuits*, McGraw-Hill, 1994, ISBN 9780070163331. [Author’s book page](https://si2.epfl.ch/~demichel/publications/mcgraw/index.html) · [Author’s chapter slides](https://si2.epfl.ch/demichel/publications/mcgraw/powerpoint/index.html).
- The [library-hosted publisher contents scan](https://external.dandelon.com/download/attachments/dandelon/ids/DE004951CEB8EFA590010C1257D6A002B1D14.pdf) identifies a Tata McGraw-Hill printing. Its 11 chapters agree with the [1994 edition’s ISBN-matched catalog](https://campusstore.miamioh.edu/synthesis-optimization-digital-circuits/bk/9780070163331); the guide follows that section order. Prose, examples and code are original.
