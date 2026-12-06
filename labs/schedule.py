"""Exact unit-time resource scheduling for tiny single-resource DAGs."""
from itertools import product
from collections import deque


def exact(pred, capacity):
    """Search states consisting of operations done before the next cycle."""
    finish = (1 << len(pred)) - 1
    q = deque([(0, 0)])
    visited = {0}
    while q:
        done, cycle = q.popleft()
        if done == finish:
            return cycle
        ready = sum(1 << i for i, needs in enumerate(pred)
                    if not (done >> i) & 1 and not (needs & ~done))
        slot = ready
        while slot:
            if slot.bit_count() <= capacity:
                nxt = done | slot
                if nxt not in visited:
                    visited.add(nxt)
                    q.append((nxt, cycle + 1))
            slot = (slot - 1) & ready
    raise ValueError("no feasible schedule")


def exhaustive_oracle(pred, capacity):
    """Enumerate assignments of each operation's start to a cycle."""
    n = len(pred)
    for horizon in range(1, n + 1):
        for start in product(range(horizon), repeat=n):
            if any(start.count(t) > capacity for t in range(horizon)):
                continue
            if all(start[u] < start[v] for v, mask in enumerate(pred)
                   for u in range(n) if (mask >> u) & 1):
                return horizon
    raise ValueError("no feasible schedule")


def verify():
    possible = [(u, v) for v in range(4) for u in range(v)]
    count = 0
    for pattern in range(1 << len(possible)):
        deps = [0] * 4
        for j, (u, v) in enumerate(possible):
            if (pattern >> j) & 1:
                deps[v] |= 1 << u
        for capacity in (1, 2, 3):
            assert exact(deps, capacity) == exhaustive_oracle(deps, capacity)
            count += 1
    return count


if __name__ == "__main__":
    fork_join = [0, 0, 0b11]
    print(f"fork_join_capacity_1={exact(fork_join, 1)}")
    print(f"fork_join_capacity_2={exact(fork_join, 2)}")
    print(f"four_node_dag_capacity_checks={verify()}")
