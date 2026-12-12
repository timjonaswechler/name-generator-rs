//! Length-first sampling. Finite and eventually periodic support share one pool.
use super::*;
use crate::phonotactics::LengthSet;

#[derive(Clone)]
pub(super) enum Support {
    Finite(Vec<usize>),
    Periodic(LengthSet),
}
impl Support {
    fn contains(&self, n: usize) -> bool {
        match self {
            Self::Finite(v) => v.contains(&n),
            Self::Periodic(v) => v.contains(n),
        }
    }
    fn progressions(&self) -> Vec<(usize, usize, Option<usize>)> {
        match self {
            Self::Finite(v) => v.iter().map(|n| (*n, 1, Some(1))).collect(),
            Self::Periodic(v) => v.progressions(),
        }
    }
}
fn numeric(message: &str) -> Failure {
    Failure::new(
        SamplingErrorKind::Unsupported,
        "sampling.length_distribution",
        message,
    )
}
fn add(a: usize, b: usize) -> Result<usize, Failure> {
    a.checked_add(b)
        .ok_or_else(|| numeric("sampled syllable count exceeds integer representation"))
}
fn at(first: usize, step: usize, k: usize) -> Result<usize, Failure> {
    add(
        first,
        step.checked_mul(k)
            .ok_or_else(|| numeric("sampled syllable count exceeds integer representation"))?,
    )
}
struct Choice {
    first: usize,
    step: usize,
    count: Option<usize>,
    log_first: f64,
    log_ratio: f64,
}
impl Choice {
    fn point(n: usize, w: f64) -> Self {
        Self {
            first: n,
            step: 1,
            count: Some(1),
            log_first: w,
            log_ratio: 0.0,
        }
    }
    fn mass(&self) -> f64 {
        if self.count == Some(1) {
            return self.log_first;
        }
        let numerator = self
            .count
            .map_or(0.0, |n| (-((n as f64) * self.log_ratio).exp_m1()).ln());
        self.log_first + numerator - (-self.log_ratio.exp_m1()).ln()
    }
    fn draw<R: Rng + ?Sized>(&self, rng: &mut R, budget: &mut Budget) -> Result<usize, Failure> {
        let mut k = 0;
        loop {
            if self.count.is_some_and(|n| k == n - 1) {
                return at(self.first, self.step, k);
            }
            let log_continue = if let Some(n) = self.count {
                let left = n - k;
                self.log_ratio + (-(((left - 1) as f64) * self.log_ratio).exp_m1()).ln()
                    - (-((left as f64) * self.log_ratio).exp_m1()).ln()
            } else {
                self.log_ratio
            };
            // An unbounded-exponent uniform avoids a hidden 53-bit geometric length cap.
            if log_uniform(rng, budget)? >= log_continue {
                return at(self.first, self.step, k);
            }
            k = add(k, 1)?;
            charge(budget, "sampling.geometric_steps")?;
        }
    }
}
fn log_uniform<R: Rng + ?Sized>(rng: &mut R, budget: &mut Budget) -> Result<f64, Failure> {
    let mut zeros = 0usize;
    loop {
        charge(budget, "sampling.random_words")?;
        let word = rng.next_u64();
        let leading = word.leading_ones() as usize;
        zeros = add(zeros, leading)?;
        if leading == 64 {
            continue;
        }
        let available = 64 - leading;
        let mantissa = if available >= 53 {
            ((!word) << leading) >> 11
        } else {
            let needed = 53 - available;
            charge(budget, "sampling.random_words")?;
            let mask = u64::MAX >> (64 - available);
            (((!word) & mask) << needed) | (rng.next_u64() >> (64 - needed))
        };
        let value = (mantissa as f64) / (1u64 << 53) as f64;
        return Ok(-(zeros as f64) * std::f64::consts::LN_2 + value.ln());
    }
}
fn choose<R: Rng + ?Sized>(
    choices: &[Choice],
    rng: &mut R,
    budget: &mut Budget,
) -> Result<usize, Failure> {
    let mut suffix: Vec<_> = choices.iter().map(Choice::mass).collect();
    if suffix.iter().any(|v| !v.is_finite()) {
        return Err(numeric("nonfinite logarithmic length mass"));
    }
    for k in (0..suffix.len() - 1).rev() {
        let (a, b) = (suffix[k], suffix[k + 1]);
        let max = a.max(b);
        suffix[k] = max + ((a.min(b) - max).exp()).ln_1p();
    }
    for k in 0..choices.len() - 1 {
        let left = choices[k].mass();
        let right = suffix[k + 1];
        let small = left.min(right);
        let large = left.max(right);
        let log_small = small - large - ((small - large).exp()).ln_1p();
        let pick_small = log_uniform(rng, budget)? < log_small;
        if (left <= right && pick_small) || (left > right && !pick_small) {
            return Ok(k);
        }
    }
    Ok(choices.len() - 1)
}
fn choices(
    profile: &LengthProfile,
    support: &Support,
    finished: &BTreeSet<usize>,
    budget: &mut Budget,
) -> Result<Vec<Choice>, Failure> {
    let mut out = vec![];
    if let Support::Finite(ns) = support {
        for &n in ns {
            charge(budget, "sampling.length_masses")?;
            if !finished.contains(&n) {
                if let Some(w) = profile.log_weight(n) {
                    out.push(Choice::point(n, w));
                }
            }
        }
        return Ok(out);
    }
    if let LengthDomain::Values(ns) = profile.allowed() {
        for &n in ns {
            charge(budget, "sampling.length_masses")?;
            if !finished.contains(&n) && support.contains(n) {
                if let Some(w) = profile.log_weight(n) {
                    out.push(Choice::point(n, w));
                }
            }
        }
        return Ok(out);
    }
    for (&n, w) in profile.weights() {
        charge(budget, "sampling.length_masses")?;
        if w.is_enabled()
            && !finished.contains(&n)
            && support.contains(n)
            && profile.allowed().contains(n)
        {
            out.push(Choice::point(n, w.value().ln()));
        }
    }
    let LengthRest::Geometric {
        continuation,
        scale,
    } = profile.rest()
    else {
        return Ok(out);
    };
    if !scale.is_enabled() {
        return Ok(out);
    }
    let (min, max) = profile.allowed().bounds();
    let blocked: BTreeSet<_> = finished
        .iter()
        .chain(profile.weights().keys())
        .copied()
        .collect();
    for (first, step, count) in support.progressions() {
        charge(budget, "sampling.length_progressions")?;
        let lo = if first >= min {
            0
        } else {
            (min - first).div_ceil(step)
        };
        let mut end = count;
        if let Some(max) = max {
            if max < first {
                continue;
            }
            let n = (max - first) / step + 1;
            end = Some(end.map_or(n, |e| e.min(n)));
        }
        if end.is_some_and(|e| lo >= e) {
            continue;
        }
        let mut start = lo;
        let emit = |a: usize, b: Option<usize>, out: &mut Vec<Choice>| -> Result<(), Failure> {
            if b.is_some_and(|b| b <= a) {
                return Ok(());
            }
            let n = at(first, step, a)?;
            let r = continuation.value();
            out.push(Choice {
                first: n,
                step,
                count: b.map(|b| b - a),
                log_first: scale.value().ln() + (-r).ln_1p() + (n - 1) as f64 * r.ln(),
                log_ratio: step as f64 * r.ln(),
            });
            Ok(())
        };
        for n in blocked.range(at(first, step, lo)?..) {
            charge(budget, "sampling.length_exclusions")?;
            if (*n - first) % step != 0 {
                continue;
            }
            let k = (*n - first) / step;
            if end.is_some_and(|end| k >= end) {
                break;
            }
            emit(start, Some(k), &mut out)?;
            start = add(k, 1)?;
        }
        emit(start, end, &mut out)?;
    }
    Ok(out)
}

pub(super) struct Pool {
    support: Support,
    finished: BTreeSet<usize>,
    walkers: BTreeMap<usize, walk::Walker>,
    order: Order,
}
impl Pool {
    pub(super) fn new(support: Support, order: Order) -> Self {
        Self {
            support,
            finished: BTreeSet::new(),
            walkers: BTreeMap::new(),
            order,
        }
    }
    pub(super) fn next<R: Rng + ?Sized>(
        &mut self,
        language: &CompletedLanguage,
        budget: &mut Budget,
        rng: &mut R,
    ) -> Result<Option<PronouncedWord>, Failure> {
        loop {
            charge(budget, "sampling.lengths")?;
            let choices = choices(language.lengths(), &self.support, &self.finished, budget)?;
            if choices.is_empty() {
                return Ok(None);
            }
            let n = if self.order == Order::Ordered {
                choices.iter().map(|c| c.first).min().unwrap()
            } else {
                choices[choose(&choices, rng, budget)?].draw(rng, budget)?
            };
            if let std::collections::btree_map::Entry::Vacant(e) = self.walkers.entry(n) {
                e.insert(walk::Walker::new(language, n, self.order, budget, rng)?);
            }
            if let Some(word) = self
                .walkers
                .get_mut(&n)
                .unwrap()
                .next(language, self.order, budget, rng)?
            {
                return Ok(Some(word));
            }
            self.walkers.remove(&n);
            self.finished.insert(n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Bits(std::collections::VecDeque<u64>);
    impl rand::RngCore for Bits {
        fn next_u64(&mut self) -> u64 {
            self.0.pop_front().expect("unexpected random word")
        }
        fn next_u32(&mut self) -> u32 {
            self.next_u64() as u32
        }
        fn fill_bytes(&mut self, _: &mut [u8]) {
            unreachable!()
        }
        fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), rand::Error> {
            unreachable!()
        }
    }
    #[test]
    fn positive_tail_has_no_float_uniform_length_cutoff() {
        let c = Choice {
            first: 1,
            step: 1,
            count: None,
            log_first: 0.5f64.ln(),
            log_ratio: 0.5f64.ln(),
        };
        let mut source = Bits(
            std::iter::repeat_n(0xc000_0000_0000_0000, 80)
                .chain([0])
                .collect(),
        );
        let mut b = Budget {
            limit: None,
            used: 0,
        };
        assert_eq!(c.draw(&mut source, &mut b).unwrap(), 81);
    }
    #[test]
    fn finite_geometric_mass_and_conditional_stop_match_the_finite_oracle() {
        let c = Choice {
            first: 3,
            step: 2,
            count: Some(2),
            log_first: (1.0f64 / 8.0).ln(),
            log_ratio: 0.25f64.ln(),
        };
        // Two masses, 1/8 and 1/32, sum to 5/32 independently of the sampler.
        assert!((c.mass().exp() - 5.0 / 32.0).abs() < 1e-14);
        let c = Choice {
            first: 1,
            step: 1,
            count: Some(2),
            log_first: 0.5f64.ln(),
            log_ratio: 0.5f64.ln(),
        };
        let mut b = Budget {
            limit: None,
            used: 0,
        };
        // Truncated (1/2,1/4) has continuation probability 1/3, not 1/2.
        assert_eq!(
            c.draw(&mut Bits([0x9999_9999_9999_9999].into()), &mut b)
                .unwrap(),
            1
        );
    }
    #[test]
    fn tiny_relative_component_mass_is_not_dropped_by_normalization() {
        let choices = [Choice::point(1, 0.0), Choice::point(3, -700.0)];
        let mut bits = vec![u64::MAX; 16];
        bits.push(0);
        let mut b = Budget {
            limit: None,
            used: 0,
        };
        assert_eq!(choose(&choices, &mut Bits(bits.into()), &mut b).unwrap(), 1);
    }
    #[test]
    fn a_pathological_random_source_can_be_stopped_by_the_work_budget() {
        let mut source = Bits(vec![u64::MAX; 20].into());
        let mut b = Budget {
            limit: Some(5),
            used: 0,
        };
        assert_eq!(
            log_uniform(&mut source, &mut b).unwrap_err().kind,
            SamplingErrorKind::SearchExhausted
        );
    }
    #[test]
    fn tiny_positive_continuation_can_be_reached_without_underflow() {
        let c = Choice {
            first: 1,
            step: 1001,
            count: None,
            log_first: 0.0,
            log_ratio: -700.0,
        };
        let mut bits = vec![u64::MAX; 16];
        bits.extend([0, 0]);
        let mut b = Budget {
            limit: None,
            used: 0,
        };
        assert_eq!(c.draw(&mut Bits(bits.into()), &mut b).unwrap(), 1002);
    }
}
