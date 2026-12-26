use crate::runtime::runtime;
use futures::{future::FutureExt, pin_mut, stream::StreamExt};
use std::{num::NonZeroUsize, thread::available_parallelism};
use tokio::{
    sync::mpsc::{Receiver, channel},
    task::yield_now,
};

const PARALLELISM_MULTIPLIER: usize = 2;

#[ffi::bindgen]
async fn _pen_spawn(closure: ffi::Closure) -> ffi::Closure {
    ffi::future::to_closure(
        runtime()
            .spawn(ffi::future::from_closure::<_, ffi::Any>(closure))
            .map(Result::unwrap),
    )
}

#[ffi::bindgen]
async fn _pen_yield() {
    yield_now().await;
}

#[ffi::bindgen]
async fn _pen_race(list: ffi::List) -> ffi::List {
    let (sender, receiver) = channel(
        PARALLELISM_MULTIPLIER
            * available_parallelism()
                .unwrap_or(NonZeroUsize::new(1).unwrap())
                .get(),
    );

    runtime().spawn(async move {
        let list = ffi::future::stream::from_list(list);

        pin_mut!(list);

        while let Some(element) = list.next().await {
            synchronize(&element);

            let cloned_sender = sender.clone();

            runtime().spawn(async move {
                let list = ffi::future::stream::from_list(element.try_into().unwrap());

                pin_mut!(list);

                while let Some(element) = list.next().await {
                    synchronize(&element);

                    cloned_sender.send(element).await.unwrap_or_default();
                }
            });
        }
    });

    ffi::List::lazy(ffi::future::to_closure(convert_receiver_to_list(receiver)))
}

async fn convert_receiver_to_list(mut receiver: Receiver<ffi::Any>) -> ffi::List {
    if let Some(x) = receiver.recv().await {
        ffi::List::prepend(
            ffi::List::lazy(ffi::future::to_closure(convert_receiver_to_list(receiver))),
            x,
        )
    } else {
        ffi::List::new()
    }
}

// Lazy lists keep references to their elements in the current task after the
// elements move to other tasks. So the elements need synchronization first.
fn synchronize(value: &ffi::Any) {
    (value.type_information().synchronize_fn())(*value.payload())
}
