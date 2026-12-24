// Define a function pairing scores with truth and sorting them - Purpose: Both areas walk the scores in order
fn score_metrics_sorted(scores: &[f64], positives: &[bool]) -> Vec<(f64, bool)> {
    // Pair each score with its truth - Purpose: Keep them together
    let mut pairs: Vec<(f64, bool)> = scores.iter().copied().zip(positives.iter().copied()).collect();
    // Sort from the highest score - Purpose: Scores are finite, so the order is total
    pairs.sort_by(|left, right| right.0.partial_cmp(&left.0).unwrap_or(std::cmp::Ordering::Equal));
    // Return the pairs - Purpose: Hand them on
    pairs
}

// Define a function counting tied groups from the highest score - Purpose: Equal scores are handled together
fn score_metrics_groups(pairs: &[(f64, bool)]) -> Vec<(u64, u64)> {
    // Split at every change of score and count each side - Purpose: Positives and negatives per score
    pairs.chunk_by(|left, right| left.0 == right.0).map(|group| { let positive = group.iter().filter(|pair| pair.1).count() as u64; (positive, group.len() as u64 - positive) }).collect()
}

// Derive copying - Purpose: Three small numbers
#[derive(Clone, Copy)]
// Define the pair counts of one ranking - Purpose: Every tie rule follows from them
pub struct PairCounts {
    // Field holding won pairs - Purpose: Positive scored above negative
    won: u64,
    // Field holding tied pairs - Purpose: Positive scored level with negative
    tied: u64,
    // Field holding all pairs - Purpose: The denominator
    all: f64,
}

// Add behaviour to pair counts - Purpose: Apply a tie rule
impl PairCounts {
    // Define the area for one tie credit - Purpose: Half, one or zero for a tie
    pub fn pair_counts_area(self, tie_credit: f64) -> f64 {
        // Return the share of pairs ranked rightly - Purpose: Ties count by the credit
        (self.won as f64 + tie_credit * self.tied as f64) / self.all
    }
}

// Define a function counting the pairs of a ranking - Purpose: One sort and one walk
pub fn score_metrics_pair_counts(scores: &[f64], positives: &[bool]) -> Option<PairCounts> {
    // Group the sorted scores - Purpose: Ties are one group
    let groups = score_metrics_groups(&score_metrics_sorted(scores, positives));
    // Count all positives and negatives - Purpose: The number of pairs
    let (positive, negative) = groups.iter().fold((0u64, 0u64), |(a, b), &(p, n)| (a + p, b + n));
    // Require both kinds - Purpose: Otherwise there are no pairs
    if positive == 0 || negative == 0 { return None; }
    // Start the counts of won and tied pairs - Purpose: Whole numbers stay exact
    let (mut below, mut won, mut tied) = (negative, 0u64, 0u64);
    // Loop block: for each group from the top, count its pairs - Purpose: A positive beats every lower negative
    for (p, n) in groups {
        // Remove the group negatives from those below - Purpose: They are level, not below
        below -= n;
        // Add the won pairs - Purpose: Positive above negative
        won += p * below;
        // Add the tied pairs - Purpose: Positive level with negative
        tied += p * n;
    }
    // Return the counts - Purpose: Hand them on
    Some(PairCounts { won, tied, all: positive as f64 * negative as f64 })
}

// Define a function giving the area under the receiver operating characteristic curve - Purpose: The share of pairs ranked rightly
pub fn score_metrics_roc_auc(scores: &[f64], positives: &[bool], tie_credit: f64) -> Option<f64> {
    // Count the pairs and apply the credit - Purpose: Undefined without both kinds
    score_metrics_pair_counts(scores, positives).map(|counts| counts.pair_counts_area(tie_credit))
}

// Define a function giving the area under the precision-recall curve - Purpose: Step sum or trapezoid
pub fn score_metrics_precision_recall_area(scores: &[f64], positives: &[bool], trapezoid: bool) -> Option<f64> {
    // Count all positives - Purpose: The recall denominator
    let all = positives.iter().filter(|&&truth| truth).count() as u64;
    // Require a positive - Purpose: Recall is undefined without one
    if all == 0 { return None; }
    // Start at recall zero and precision one - Purpose: The usual first point of the curve
    let (mut hits, mut seen, mut area, mut last) = (0u64, 0u64, 0.0, 1.0);
    // Loop block: for each score from the top, add its slice - Purpose: One point per distinct score
    for (p, n) in score_metrics_groups(&score_metrics_sorted(scores, positives)) {
        // Count the rows at or above this score - Purpose: The new point
        hits += p;
        // Count all rows so far - Purpose: The precision denominator
        seen += p + n;
        // Compute precision here - Purpose: Right among predicted
        let precision = hits as f64 / seen as f64;
        // Add the slice of recall times its height - Purpose: Step or trapezoid
        area += p as f64 / all as f64 * if trapezoid { (precision + last) / 2.0 } else { precision };
        // Remember the precision - Purpose: The left edge of the next trapezoid
        last = precision;
    }
    // Return the area - Purpose: Hand it on
    Some(area)
}
