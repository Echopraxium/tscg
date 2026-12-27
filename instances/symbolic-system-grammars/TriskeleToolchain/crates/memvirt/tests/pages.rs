// memvirt/tests/pages.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use memvirt::{branch::{Merge::{self, *}, Refusal, Shared}, heap::Fault};

#[test]
fn page_edges() {
    for len in [0usize, 1, 63, 64, 65, 128, 200] {
        let data: Vec<i64> = (0..len as i64).map(|v| v + 1).collect();
        let mut s = Shared::new();
        let x = s.add(Strict, data.clone());
        assert_eq!((s.get(x).to_vec(), s.get(x).len()), (data.clone(), len));
        let mut b = s.fork();
        // The end of the last page is not part of the object.
        for i in [len as i64, len as i64 + 1, 1000, -1, i64::MIN] {
            assert_eq!((b.load(x, i), b.store(x, i, 7)), (Err(Fault::OutOfBounds), Err(Fault::OutOfBounds)));
        }
        for i in 0..len as i64 { let v = b.load(x, i).unwrap(); b.store(x, i, v * 2).unwrap(); }
        s.join(b).unwrap();
        assert!(s.get(x).iter().zip(&data).all(|(a, b)| *a == b * 2));
        let mut b = s.fork();
        { let mut e = b.edit(x).unwrap(); for i in 0..len { e[i] += 1; } }
        assert_eq!(b.view(x).unwrap().chunks().map(<[i64]>::len).sum::<usize>(), len);
        s.join(b).unwrap();
        assert!(s.get(x).iter().zip(&data).all(|(a, b)| *a == b * 2 + 1));
    }
}

#[test]
#[should_panic(expected = "out of 65")]
fn editing_past_the_end_panics() {
    let mut s = Shared::new();
    let x = s.add(Sum, vec![0; 65]);
    s.fork().edit(x).unwrap()[65] = 1;
}

/// Merging by pages must give what a plain word-by-word merge gives.
#[test]
fn same_result_as_a_word_by_word_merge() {
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut rnd = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) as usize % n };
    let mut refused = 0;
    for case in 0..5000 {
        let rule: Merge = [Sum, Max, Union, Exclusive, Strict][case % 5];
        let len = 1 + rnd(200);
        let start: Vec<i64> = (0..len).map(|_| rnd(4) as i64).collect();
        let mut s = Shared::new();
        let o = s.add(rule, start.clone());
        let mut model = start.clone();
        let mut branches: Vec<_> = (0..3).map(|_| (s.fork(), start.clone(), vec![false; len])).collect();
        for (b, copy, touched) in &mut branches {
            let near = rnd(len); // often on the same words, to provoke conflicts
            for _ in 0..rnd(8) {
                let i = if rnd(2) == 0 { near.min(5) % len } else { rnd(len) };
                touched[i] = true;
                if rnd(2) == 0 { assert_eq!(b.load(o, i as i64), Ok(copy[i])); }
                else { copy[i] = rnd(4) as i64; b.store(o, i as i64, copy[i]).unwrap(); }
            }
        }
        for (b, theirs, touched) in branches {
            let bad: Vec<usize> = (0..len).filter(|&i| match rule {
                Exclusive => theirs[i] != start[i] && model[i] != start[i] && theirs[i] != model[i],
                Strict => touched[i] && model[i] != start[i],
                _ => false,
            }).collect();
            match s.join(b) {
                Ok(()) => {
                    assert!(bad.is_empty());
                    for i in 0..len {
                        model[i] = match rule {
                            Sum => model[i] + theirs[i] - start[i],
                            Max => model[i].max(theirs[i]),
                            Union => model[i] | theirs[i],
                            Exclusive | Strict => if theirs[i] != start[i] { theirs[i] } else { model[i] },
                        };
                    }
                }
                Err(Refusal::Conflicts(c)) => { assert_eq!(c.iter().map(|c| c.index).collect::<Vec<_>>(), bad); refused += 1; }
                Err(e) => panic!("{e:?}"),
            }
            assert_eq!(s.get(o).to_vec(), model, "{rule:?}");
        }
    }
    assert!(refused > 200, "weak test: {refused} refusals");
}
