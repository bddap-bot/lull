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

/// Makes a sound without letting anybody else do anything.
#[cfg(test)]
pub fn at_once<T>(making: impl std::future::Future<Output = T>) -> T {
    let mut making = std::pin::pin!(making);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let Poll::Ready(made) = making.as_mut().poll(&mut context) {
            return made;
        }
    }
}
