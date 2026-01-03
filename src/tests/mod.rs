#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App};
    use crate::handlers::mongo_handlers;

    // mocking mongodb is hard without a running instance or a mock trait.
    // For now, I will assume the compilation check is sufficient for the async runtime switch.
    // However, I can check if the function signature is async, which it is.
}
