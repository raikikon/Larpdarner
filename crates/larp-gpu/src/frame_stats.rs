//! Live F10 rates, sampled independently of the optional F9 panel.
//! Output counts come from successful presents or Streamline's reported
//! presentations since its previous state query, never the requested multiplier.

use std::sync::Mutex;
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(1);
const STALE: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug)]
pub struct Rates {
    pub real: f64,
    pub generated: Option<f64>,
    pub output: Option<f64>,
}

#[derive(Default)]
struct Meter {
    start: Option<Instant>,
    last_frame: Option<Instant>,
    rendered: u64,
    presented: u64,
    unknown: bool,
    rates: Option<Rates>,
}

impl Meter {
    fn output(&mut self, count: Option<u32>) {
        match count {
            Some(count) => self.presented += u64::from(count),
            None => self.unknown = true,
        }
    }

    fn frame(&mut self, now: Instant) {
        if self
            .last_frame
            .is_none_or(|last| now.duration_since(last) > STALE)
        {
            *self = Self {
                start: Some(now),
                last_frame: Some(now),
                ..Self::default()
            };
            return;
        }
        self.last_frame = Some(now);
        self.rendered += 1;
        let elapsed = now.duration_since(self.start.unwrap());
        if elapsed < WINDOW {
            return;
        }
        let seconds = elapsed.as_secs_f64();
        self.rates = Some(Rates {
            real: self.rendered as f64 / seconds,
            // Subtract over the whole sample: Streamline can report zero
            // frames now and a batch later because presentation is asynchronous.
            generated: (!self.unknown)
                .then(|| self.presented.saturating_sub(self.rendered) as f64 / seconds),
            output: (!self.unknown).then(|| self.presented as f64 / seconds),
        });
        self.start = Some(now);
        self.rendered = 0;
        self.presented = 0;
        self.unknown = false;
    }

    fn snapshot(&self, now: Instant) -> Option<Rates> {
        self.last_frame
            .filter(|last| now.duration_since(*last) <= STALE)
            .and(self.rates)
    }
}

static METER: Mutex<Meter> = Mutex::new(Meter {
    start: None,
    last_frame: None,
    rendered: 0,
    presented: 0,
    unknown: false,
    rates: None,
});

/// Actual output frames; `None` means the backend could not report them.
pub(crate) fn output(count: Option<u32>) {
    METER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .output(count);
}

/// Exactly once per title frame, after its present path has run.
pub(crate) fn rendered() {
    METER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .frame(Instant::now());
}

pub fn snapshot() -> Option<Rates> {
    METER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .snapshot(Instant::now())
}

pub fn menu_text() -> String {
    let rates = snapshot();
    let number = |n: Option<f64>| n.map_or_else(|| "--".to_owned(), |n| format!("{n:.1}"));
    format!(
        "Real: {} FPS | Generated: {} FPS | Output: {} FPS",
        number(rates.map(|r| r.real)),
        number(rates.and_then(|r| r.generated)),
        number(rates.and_then(|r| r.output))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(outputs: &[Option<u32>]) -> (Meter, Instant) {
        let start = Instant::now();
        let mut meter = Meter::default();
        meter.frame(start);
        for (i, &output) in outputs.iter().enumerate() {
            meter.output(output);
            meter.frame(start + Duration::from_secs_f64((i + 1) as f64 / outputs.len() as f64));
        }
        (meter, start + WINDOW)
    }

    #[test]
    fn real_and_generated_rates_use_observed_output() {
        for multiplier in [1, 2, 4] {
            let (meter, now) = sample(&vec![Some(multiplier); 60]);
            let rates = meter.snapshot(now).unwrap();
            assert_eq!(rates.real, 60.0);
            assert_eq!(rates.generated, Some(60.0 * f64::from(multiplier - 1)));
            assert_eq!(rates.output, Some(60.0 * f64::from(multiplier)));
        }
    }

    #[test]
    fn asynchronous_batches_and_zero_output_are_not_inflated() {
        let (meter, now) = sample(&[Some(0), Some(8)]);
        assert_eq!(meter.snapshot(now).unwrap().generated, Some(6.0));
        let (meter, now) = sample(&[Some(0), Some(0)]);
        let rates = meter.snapshot(now).unwrap();
        assert_eq!(rates.generated, Some(0.0));
        assert_eq!(rates.output, Some(0.0));
    }

    #[test]
    fn missing_telemetry_and_stale_samples_are_not_guessed() {
        let (mut meter, now) = sample(&[Some(4), None]);
        let rates = meter.snapshot(now).unwrap();
        assert_eq!(rates.real, 2.0);
        assert!(rates.generated.is_none() && rates.output.is_none());
        assert!(meter.snapshot(now + STALE + WINDOW).is_none());
        meter.frame(now + STALE + WINDOW);
        assert!(meter.snapshot(now + STALE + WINDOW).is_none());
    }
}
