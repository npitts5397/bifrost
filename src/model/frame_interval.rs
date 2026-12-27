use chrono::{DateTime, Duration, Utc};

/// Running average of the time between frames in a stream.
pub struct FrameInterval {
    average: Duration,
    last_frame: Option<DateTime<Utc>>,
}

impl FrameInterval {
    const MIN: Duration = Duration::milliseconds(10);
    const MAX: Duration = Duration::seconds(1);

    /// Each frame moves the average by 1/8 of the difference, so it settles
    /// within a second or two without following the jitter of single frames.
    const WEIGHT: i32 = 8;

    /// The estimate is used until enough frames have been measured.
    #[must_use]
    pub fn new(estimate: Duration) -> Self {
        Self {
            average: estimate.clamp(Self::MIN, Self::MAX),
            last_frame: None,
        }
    }

    #[must_use]
    pub const fn average(&self) -> Duration {
        self.average
    }

    /// Register a frame sent at `now`, and return the updated average.
    pub fn update(&mut self, now: DateTime<Utc>) -> Duration {
        if let Some(last_frame) = self.last_frame.replace(now) {
            // Limit the effect of a single long gap (e.g. a network hiccup),
            // while still adapting to a stream that has become slower.
            let gap = (now - last_frame).clamp(Duration::zero(), self.average * 2);

            self.average += (gap - self.average) / Self::WEIGHT;
            self.average = self.average.clamp(Self::MIN, Self::MAX);
        }

        self.average
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Duration, Utc};

    use super::FrameInterval;

    /// Send frames with the given gaps (in ms), and return the final average (in ms)
    fn run(interval: &mut FrameInterval, now: &mut DateTime<Utc>, gaps: &[i64]) -> i64 {
        for gap in gaps {
            *now += Duration::milliseconds(*gap);
            interval.update(*now);
        }
        interval.average().num_milliseconds()
    }

    fn start(estimate: i64) -> (FrameInterval, DateTime<Utc>) {
        let now = DateTime::UNIX_EPOCH;
        let mut interval = FrameInterval::new(Duration::milliseconds(estimate));
        interval.update(now);
        (interval, now)
    }

    #[test]
    fn first_frame_uses_estimate() {
        let (interval, _) = start(50);
        assert_eq!(interval.average(), Duration::milliseconds(50));
    }

    #[test]
    fn adapts_to_slower_and_faster_streams() {
        let (mut interval, mut now) = start(50);

        let slower = run(&mut interval, &mut now, &[200; 60]);
        assert!((198..=200).contains(&slower), "{slower}");

        let faster = run(&mut interval, &mut now, &[40; 60]);
        assert!((40..=42).contains(&faster), "{faster}");
    }

    #[test]
    fn averages_uneven_gaps() {
        let (mut interval, mut now) = start(50);

        let average = run(&mut interval, &mut now, &[33, 67].repeat(30));
        assert!((47..=53).contains(&average), "{average}");
    }

    #[test]
    fn long_gap_has_limited_effect() {
        let (mut interval, mut now) = start(64);

        assert_eq!(run(&mut interval, &mut now, &[60_000]), 72);
    }

    #[test]
    fn stays_within_limits() {
        let (mut interval, mut now) = start(50);

        assert_eq!(run(&mut interval, &mut now, &[0; 60]), 10);
        assert_eq!(run(&mut interval, &mut now, &[-100]), 10);
        assert_eq!(run(&mut interval, &mut now, &[60_000; 60]), 1000);
    }
}
