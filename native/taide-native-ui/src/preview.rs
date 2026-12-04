use taide_model::error::AppError;

#[derive(Debug)]
pub enum Failure {
    Read(AppError),
    Decode(AppError),
}

pub fn invalid(message: impl Into<String>) -> AppError {
    AppError::InvalidArgument(message.into())
}
