use std::error::Error;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum NetworkResponseState<T> {
    Loading,
    Error(Arc<dyn Error + Send + Sync>),
    Success(Option<T>),
}

impl<T: PartialEq> PartialEq for NetworkResponseState<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Loading, Self::Loading) => true,
            // Errors are equal only when they are the same instance.
            (Self::Error(error), Self::Error(other_error)) => Arc::ptr_eq(error, other_error),
            (Self::Success(result), Self::Success(other_result)) => result == other_result,
            (Self::Loading, _) | (Self::Error(_), _) | (Self::Success(_), _) => false,
        }
    }
}
