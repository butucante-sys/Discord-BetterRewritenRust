use std::time::Duration;

// Healthy Windows frames chain through GPUI; the pump only recovers stalls.
pub const STALLED_MS: u64 = 100;
const IDLE_MS: u64 = 2000;
const RETRY_TICK: Duration = Duration::from_millis(16);
const IDLE_TICK: Duration = Duration::from_millis(250);

pub const fn next_check_delay(still_ms: u64) -> Duration {
   if still_ms < STALLED_MS {
      Duration::from_millis(STALLED_MS - still_ms)
   } else if still_ms >= IDLE_MS {
      IDLE_TICK
   } else {
      RETRY_TICK
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn healthy_frames_sleep_until_the_stall_deadline() {
      for elapsed in 0..STALLED_MS {
         let delay = next_check_delay(elapsed);
         assert!(!delay.is_zero());
         assert_eq!(delay.as_millis() + u128::from(elapsed), u128::from(STALLED_MS));
      }
   }

   #[test]
   fn stalled_and_hidden_windows_keep_their_existing_retry_rates() {
      assert_eq!(next_check_delay(STALLED_MS), RETRY_TICK);
      assert_eq!(next_check_delay(IDLE_MS - 1), RETRY_TICK);
      assert_eq!(next_check_delay(IDLE_MS), IDLE_TICK);
      assert_eq!(next_check_delay(u64::MAX), IDLE_TICK);
   }

   #[test]
   fn regular_frames_need_fewer_watchdog_wakeups() {
      fn wakeups(adaptive: bool) -> u32 {
         let mut now = 0_u64;
         let mut wakes = 0;
         while now < 5000 {
            // Simulate regular 16 ms frames without sleeping or touching Discord.
            let last_frame = now / 16 * 16;
            let delay = if adaptive {
               next_check_delay(now - last_frame)
            } else {
               RETRY_TICK
            };
            now += u64::try_from(delay.as_millis()).unwrap();
            wakes += 1;
         }
         wakes
      }
      let before = wakeups(false);
      let after = wakeups(true);
      println!("five-second scheduler simulation: {before} wakes before, {after} after");
      assert!(after * 5 < before);
   }
}
