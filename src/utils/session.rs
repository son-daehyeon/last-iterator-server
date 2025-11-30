use redis::AsyncCommands;
use uuid::Uuid;

use crate::errors::{AppError, Result};

#[derive(Clone)]
pub struct SessionManager {
    redis_client: redis::Client,
    expiry_seconds: u64,
}

impl SessionManager {
    pub fn new(redis_url: &str, expiry_seconds: u64) -> Result<Self> {
        let redis_client = redis::Client::open(redis_url)?;
        Ok(Self {
            redis_client,
            expiry_seconds,
        })
    }

    pub async fn create_session(&self, user_id: Uuid) -> Result<String> {
        let session_id = Uuid::new_v4().to_string();
        let key = format!("session:{}", session_id);

        let mut conn = self.redis_client.get_multiplexed_async_connection().await?;

        conn.set_ex::<_, _, ()>(&key, user_id.to_string(), self.expiry_seconds as u64).await?;

        Ok(session_id)
    }

    pub async fn get_user_id(&self, session_id: &str) -> Result<Uuid> {
        let key = format!("session:{}", session_id);
        let mut conn = self.redis_client.get_multiplexed_async_connection().await?;

        let user_id_str: Option<String> = conn.get(&key).await?;
        let user_id_str = user_id_str.ok_or(AppError::SessionNotFound)?;

        let user_id = Uuid::parse_str(&user_id_str)
            .map_err(|_| AppError::Internal)?;

        Ok(user_id)
    }

    pub async fn delete_session(&self, session_id: &str) -> Result<()> {
        let key = format!("session:{}", session_id);
        let mut conn = self.redis_client.get_multiplexed_async_connection().await?;

        conn.del::<_, ()>(&key).await?;
        Ok(())
    }

    pub async fn refresh_session(&self, session_id: &str) -> Result<()> {
        let key = format!("session:{}", session_id);
        let mut conn = self.redis_client.get_multiplexed_async_connection().await?;

        let exists: bool = conn.exists(&key).await?;
        if !exists {
            return Err(AppError::SessionNotFound);
        }

        conn.expire::<_, ()>(&key, self.expiry_seconds as i64).await?;
        Ok(())
    }
}
