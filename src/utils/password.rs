use bcrypt::{hash, verify, DEFAULT_COST};

use crate::errors::{AppError, Result};

#[derive(Clone)]
pub struct PasswordHasher {
    cost: u32,
}

impl PasswordHasher {
    pub fn new() -> Self {
        Self {
            cost: DEFAULT_COST,
        }
    }

    pub fn hash_password(&self, password: &str) -> Result<String> {
        hash(password, self.cost).map_err(|_| AppError::Internal)
    }

    pub fn verify_password(&self, password: &str, password_hash: &str) -> Result<bool> {
        verify(password, password_hash).map_err(|_| AppError::Internal)
    }
}

impl Default for PasswordHasher {
    fn default() -> Self {
        Self::new()
    }
}
