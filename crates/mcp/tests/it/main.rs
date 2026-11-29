// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (the project rules).
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod automation_roots;
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod batch_budget;
