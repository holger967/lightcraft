//! The priority of the threads that do LightCraft's bulk work: decoding, rendering, building previews, scanning.
//!
//! They run below normal priority ([`lightcraft_sysmem::lower_this_thread`], Windows), while the window's thread
//! keeps normal priority. On a machine with nothing else to do they get every cycle as before (an import of 199
//! D800E raws took 46 s either way), but other programs no longer wait behind them. At normal priority the same
//! import kept twenty-odd threads busy and the rest of the laptop stalled 100–240 ms at a time; lowered, the
//! worst was 20 ms.

/// Make rayon's global pool, on which the photos' parallel work runs, with threads below normal priority. Call
/// it at start-up, before anything uses rayon (afterwards the pool exists already and this changes nothing).
/// Returns whether the pool was made here.
pub fn init_global_pool() -> bool {
    match rayon::ThreadPoolBuilder::new().thread_name(|i| format!("lc-rayon-{i}")).start_handler(|_| lower()).build_global() {
        Ok(()) => true,
        Err(e) => {
            log::warn!("worker threads: rayon's pool was made before start-up could lower its priority: {e}");
            false
        }
    }
}

/// Run the calling thread below normal priority: the first thing a bulk-work thread does.
pub fn lower() {
    let _ = lightcraft_sysmem::lower_this_thread();
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_pool_with_lowered_threads_still_runs_its_work() {
        let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(2).start_handler(|_| super::lower()).build() else {
            return;
        };
        let sum: u64 = pool.install(|| {
            use rayon::prelude::*;
            (1..=1000u64).into_par_iter().sum()
        });
        assert_eq!(sum, 500_500);
    }
}
