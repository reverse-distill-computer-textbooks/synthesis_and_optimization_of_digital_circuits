use std::collections::VecDeque;
fn exact(pred: &[usize], capacity: u32) -> usize {
    let finish = (1usize << pred.len()) - 1;
    let mut queue = VecDeque::from([(0usize, 0usize)]);
    let mut seen = vec![false; finish + 1];
    seen[0] = true;
    while let Some((done, cycle)) = queue.pop_front() {
        if done == finish { return cycle; }
        let ready = pred.iter().enumerate().fold(0usize, |r, (i, &p)| {
            if done & (1 << i) == 0 && p & !done == 0 { r | (1 << i) } else { r }
        });
        let mut slot = ready;
        while slot != 0 {
            if slot.count_ones() <= capacity {
                let nxt = done | slot;
                if !seen[nxt] {
                    seen[nxt] = true;
                    queue.push_back((nxt, cycle + 1));
                }
            }
            slot = (slot - 1) & ready;
        }
    }
    panic!("no feasible schedule");
}
fn exhaustive_oracle(pred: &[usize], capacity: u32) -> usize {
    let n = pred.len();
    for horizon in 1..=n {
        for mut code in 0..horizon.pow(n as u32) {
            let mut start = vec![0; n];
            let mut counts = vec![0u32; horizon];
            for time in &mut start {
                *time = code % horizon;
                code /= horizon;
                counts[*time] += 1;
            }
            if counts.iter().any(|&a| a > capacity) { continue; }
            let legal = pred.iter().enumerate().all(|(v, &p)| {
                (0..n).all(|u| p & (1 << u) == 0 || start[u] < start[v])
            });
            if legal { return horizon; }
        }
    }
    panic!("no feasible schedule");
}
fn verify() -> usize {
    let possible: Vec<_> = (0..4).flat_map(|v| (0..v).map(move |u| (u, v))).collect();
    let mut count = 0;
    for pattern in 0..(1 << possible.len()) {
        let mut deps = [0usize; 4];
        for (i, &(u, v)) in possible.iter().enumerate() {
            if pattern & (1 << i) != 0 { deps[v] |= 1 << u; }
        }
        for capacity in [1, 2, 3] {
            assert_eq!(exact(&deps, capacity), exhaustive_oracle(&deps, capacity));
            count += 1;
        }
    }
    count
}
fn main() {
    let fork_join = [0, 0, 0b11];
    println!("fork_join_capacity_1={}", exact(&fork_join, 1));
    println!("fork_join_capacity_2={}", exact(&fork_join, 2));
    println!("four_node_dag_capacity_checks={}", verify());
}
