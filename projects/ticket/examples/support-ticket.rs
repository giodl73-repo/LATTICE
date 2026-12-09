use staircase::{fold, survive, Candidate};

fn main() {
    let candidates = vec![
        Candidate::new("reset-guide", 0.95),
        Candidate::new("reset-guide", 0.90),
        Candidate::new("prior-reset", 0.85),
        Candidate::new("shipping-policy", 0.10),
    ];
    let meet = survive(candidates, 0.80);
    let pack = fold(
        meet.survivors.iter().map(|candidate| candidate.id.clone()),
        2,
    );
    assert_eq!(pack.selected, ["reset-guide", "prior-reset"]);
    println!(
        "{} of {} references met the threshold. Selected {}.",
        meet.surviving_count(),
        meet.considered,
        pack.selected.join(", ")
    );
}
