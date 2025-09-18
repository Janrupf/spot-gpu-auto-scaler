#[derive(thiserror::Error, Debug)]
pub enum SgasError {
    #[error("rackspace API error: {0}")]
    RackspaceApiError(Box<dyn std::error::Error + Send + Sync>),
}

impl<T> From<rackspace_openapi::apis::Error<T>> for SgasError where T: Send + Sync + std::fmt::Debug + 'static {
    fn from(e: rackspace_openapi::apis::Error<T>) -> Self {
        SgasError::RackspaceApiError(Box::new(e))
    }
}