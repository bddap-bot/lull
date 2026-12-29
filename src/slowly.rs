use macroquad::miniquad::date;
use std::cell::Cell;
use std::future::{poll_fn, Future};
use std::pin::pin;

thread_local! {
    /// Seconds ever spent in here, by all that is being made.
    static SPENT: Cell<f64> = const { Cell::new(0.) };
}

/// Makes something over as many frames as it needs, in so great a share of each: a device whose
/// frames are long has the more to do in one. What is spent in here makes no frame longer in
/// that reckoning, or each share would stretch the next.
pub async fn slowly<T>(share: f64, making: impl Future<Output = T>) -> T {
    let mut making = pin!(making);
    let mut last = (date::now(), SPENT.get());
    poll_fn(|context| {
        let began = date::now();
        let frame = began - last.0 - (SPENT.get() - last.1);
        last = (began, SPENT.get());
        let spare = share * frame.clamp(1. / 60., 0.2);
        loop {
            let made = making.as_mut().poll(context);
            let spent = date::now() - began;
            if made.is_ready() || spent > spare {
                SPENT.set(SPENT.get() + spent);
                return made;
            }
        }
    })
    .await
}
