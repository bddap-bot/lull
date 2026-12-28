use std::task::Poll;

/// Lets whoever waits for a sound do something else before more of it is made.
pub async fn rest() {
    let mut rested = false;
    std::future::poll_fn(|_| {
        if std::mem::replace(&mut rested, true) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await
}
