use macroquad::miniquad::date;
use std::future::{poll_fn, Future};
use std::pin::pin;

/// Makes something over as many frames as it needs, for so many seconds of each.
pub async fn slowly<T>(share: f64, making: impl Future<Output = T>) -> T {
    let mut making = pin!(making);
    poll_fn(|context| {
        let began = date::now();
        loop {
            let made = making.as_mut().poll(context);
            if made.is_ready() || date::now() - began > share {
                return made;
            }
        }
    })
    .await
}
