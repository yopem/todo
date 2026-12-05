mod inertia;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use inertia::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
