//! App domain layer: models, middleware, utilities, and HTTP server bootstrap.
//! Route tables live in `crate::routers`.

pub(crate) mod models {
    pub mod api_request;
    pub mod api_response;
}

pub(crate) mod error {
    pub mod app_error;
}

pub(crate) mod middleware {
    pub mod error_handler;
    pub mod logging;
}

pub(crate) mod utils {
    pub mod json_utils;
}

pub mod server;
pub mod di;

pub use server::App;
