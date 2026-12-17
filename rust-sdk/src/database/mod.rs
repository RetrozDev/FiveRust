//! Database integration - SQLx with connection pooling

use std::sync::Arc;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;
use sqlx::{Pool, Postgres, MySql, Sqlite, Row, Execute, QueryBuilder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

/// Database configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub driver: DatabaseDriver,
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout: Duration,
    pub idle_timeout: Duration,
    pub max_lifetime: Duration,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseDriver {
    Postgres,
    MySql,
    Sqlite,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            driver: DatabaseDriver::Sqlite,
            url: "sqlite:fiverust.db".to_string(),
            max_connections: 10,
            min_connections: 1,
            acquire_timeout: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(600),
            max_lifetime: Duration::from_secs(1800),
        }
    }
}

/// Database manager
pub struct DatabaseManager {
    pool: Option<DatabasePool>,
    config: DatabaseConfig,
    migrations: Arc<RwLock<Vec<Migration>>>,
}

enum DatabasePool {
    Postgres(Pool<Postgres>),
    MySql(Pool<MySql>),
    Sqlite(Pool<Sqlite>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Migration {
    pub version: i64,
    pub name: String,
    pub sql: String,
    pub checksum: String,
}

impl DatabaseManager {
    pub async fn new(config: DatabaseConfig) -> Result<Self> {
        info!("Initializing database: {}", config.driver);
        
        let pool = match config.driver {
            DatabaseDriver::Postgres => {
                let pool = sqlx::postgres::PgPoolOptions::new()
                    .max_connections(config.max_connections)
                    .min_connections(config.min_connections)
                    .acquire_timeout(config.acquire_timeout)
                    .idle_timeout(config.idle_timeout)
                    .max_lifetime(config.max_lifetime)
                    .connect(&config.url)
                    .await?;
                DatabasePool::Postgres(pool)
            }
            DatabaseDriver::MySql => {
                let pool = sqlx::mysql::MySqlPoolOptions::new()
                    .max_connections(config.max_connections)
                    .min_connections(config.min_connections)
                    .acquire_timeout(config.acquire_timeout)
                    .idle_timeout(config.idle_timeout)
                    .max_lifetime(config.max_lifetime)
                    .connect(&config.url)
                    .await?;
                DatabasePool::MySql(pool)
            }
            DatabaseDriver::Sqlite => {
                let pool = sqlx::sqlite::SqlitePoolOptions::new()
                    .max_connections(config.max_connections)
                    .acquire_timeout(config.acquire_timeout)
                    .connect(&config.url)
                    .await?;
                DatabasePool::Sqlite(pool)
            }
        };
        
        let manager = Self {
            pool: Some(pool),
            config,
            migrations: Arc::new(RwLock::new(Vec::new())),
        };
        
        // Run migrations
        manager.run_migrations().await?;
        
        info!("Database initialized");
        Ok(manager)
    }
    
    /// Add migration
    pub async fn add_migration(&self, migration: Migration) -> Result<()> {
        self.migrations.write().await.push(migration);
        Ok(())
    }
    
    /// Run pending migrations
    async fn run_migrations(&self) -> Result<()> {
        let migrations = self.migrations.read().await;
        
        for migration in migrations.iter() {
            self.execute(&migration.sql).await?;
            debug!("Applied migration: {} (v{})", migration.name, migration.version);
        }
        
        Ok(())
    }
    
    /// Execute raw SQL
    pub async fn execute(&self, sql: &str) -> Result<u64> {
        match &self.pool {
            Some(DatabasePool::Postgres(pool)) => {
                let result = sqlx::query(sql).execute(pool).await?;
                Ok(result.rows_affected())
            }
            Some(DatabasePool::MySql(pool)) => {
                let result = sqlx::query(sql).execute(pool).await?;
                Ok(result.rows_affected())
            }
            Some(DatabasePool::Sqlite(pool)) => {
                let result = sqlx::query(sql).execute(pool).await?;
                Ok(result.rows_affected())
            }
            None => Err(anyhow::anyhow!("Database not initialized")),
        }
    }
    
    /// Query single row
    pub async fn query_one(&self, sql: &str) -> Result<Option<DatabaseRow>> {
        match &self.pool {
            Some(DatabasePool::Postgres(pool)) => {
                let row = sqlx::query(sql).fetch_optional(pool).await?;
                Ok(row.map(DatabaseRow::Postgres))
            }
            Some(DatabasePool::MySql(pool)) => {
                let row = sqlx::query(sql).fetch_optional(pool).await?;
                Ok(row.map(DatabaseRow::MySql))
            }
            Some(DatabasePool::Sqlite(pool)) => {
                let row = sqlx::query(sql).fetch_optional(pool).await?;
                Ok(row.map(DatabaseRow::Sqlite))
            }
            None => Err(anyhow::anyhow!("Database not initialized")),
        }
    }
    
    /// Query multiple rows
    pub async fn query(&self, sql: &str) -> Result<Vec<DatabaseRow>> {
        match &self.pool {
            Some(DatabasePool::Postgres(pool)) => {
                let rows = sqlx::query(sql).fetch_all(pool).await?;
                Ok(rows.into_iter().map(DatabaseRow::Postgres).collect())
            }
            Some(DatabasePool::MySql(pool)) => {
                let rows = sqlx::query(sql).fetch_all(pool).await?;
                Ok(rows.into_iter().map(DatabaseRow::MySql).collect())
            }
            Some(DatabasePool::Sqlite(pool)) => {
                let rows = sqlx::query(sql).fetch_all(pool).await?;
                Ok(rows.into_iter().map(DatabaseRow::Sqlite).collect())
            }
            None => Err(anyhow::anyhow!("Database not initialized")),
        }
    }
    
    /// Query with parameters
    pub async fn query_with<'q, A>(&self, sql: &str, args: A) -> Result<Vec<DatabaseRow>>
    where
        A: sqlx::Arguments + Send,
    {
        match &self.pool {
            Some(DatabasePool::Postgres(pool)) => {
                let query = sqlx::query_with(sql, args);
                let rows = query.fetch_all(pool).await?;
                Ok(rows.into_iter().map(DatabaseRow::Postgres).collect())
            }
            Some(DatabasePool::MySql(pool)) => {
                let query = sqlx::query_with(sql, args);
                let rows = query.fetch_all(pool).await?;
                Ok(rows.into_iter().map(DatabaseRow::MySql).collect())
            }
            Some(DatabasePool::Sqlite(pool)) => {
                let query = sqlx::query_with(sql, args);
                let rows = query.fetch_all(pool).await?;
                Ok(rows.into_iter().map(DatabaseRow::Sqlite).collect())
            }
            None => Err(anyhow::anyhow!("Database not initialized")),
        }
    }
    
    /// Transaction
    pub async fn transaction<F, T>(&self, f: F) -> Result<T>
    where
        F: for<'c> FnOnce(&'c mut DatabaseTransaction) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T>> + Send + 'c>>,
    {
        match &self.pool {
            Some(DatabasePool::Postgres(pool)) => {
                let mut tx = pool.begin().await?;
                let mut dtx = DatabaseTransaction::Postgres(tx);
                let result = f(&mut dtx).await?;
                dtx.commit().await?;
                Ok(result)
            }
            Some(DatabasePool::MySql(pool)) => {
                let mut tx = pool.begin().await?;
                let mut dtx = DatabaseTransaction::MySql(tx);
                let result = f(&mut dtx).await?;
                dtx.commit().await?;
                Ok(result)
            }
            Some(DatabasePool::Sqlite(pool)) => {
                let mut tx = pool.begin().await?;
                let mut dtx = DatabaseTransaction::Sqlite(tx);
                let result = f(&mut dtx).await?;
                dtx.commit().await?;
                Ok(result)
            }
            None => Err(anyhow::anyhow!("Database not initialized")),
        }
    }
    
    /// Get pool for direct access
    pub fn pool(&self) -> Option<&DatabasePool> {
        self.pool.as_ref()
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        if let Some(pool) = &self.pool {
            match pool {
                DatabasePool::Postgres(p) => p.close().await,
                DatabasePool::MySql(p) => p.close().await,
                DatabasePool::Sqlite(p) => p.close().await,
            }
        }
        info!("DatabaseManager shut down");
        Ok(())
    }
}

/// Database row wrapper
pub enum DatabaseRow {
    Postgres(sqlx::postgres::PgRow),
    MySql(sqlx::mysql::MySqlRow),
    Sqlite(sqlx::sqlite::SqliteRow),
}

impl DatabaseRow {
    pub fn get<T: sqlx::Decode<'_, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>>(&self, index: usize) -> Result<T> {
        match self {
            DatabaseRow::Postgres(row) => Ok(row.try_get(index)?),
            DatabaseRow::MySql(row) => Ok(row.try_get(index)?),
            DatabaseRow::Sqlite(row) => Ok(row.try_get(index)?),
        }
    }
    
    pub fn get_by_name<T: sqlx::Decode<'_, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>>(&self, name: &str) -> Result<T> {
        match self {
            DatabaseRow::Postgres(row) => Ok(row.try_get(name)?),
            DatabaseRow::MySql(row) => Ok(row.try_get(name)?),
            DatabaseRow::Sqlite(row) => Ok(row.try_get(name)?),
        }
    }
}

/// Database transaction wrapper
pub enum DatabaseTransaction {
    Postgres(sqlx::Transaction<'static, Postgres>),
    MySql(sqlx::Transaction<'static, MySql>),
    Sqlite(sqlx::Transaction<'static, Sqlite>),
}

impl DatabaseTransaction {
    pub async fn execute(&mut self, sql: &str) -> Result<u64> {
        match self {
            DatabaseTransaction::Postgres(tx) => {
                let result = sqlx::query(sql).execute(&mut **tx).await?;
                Ok(result.rows_affected())
            }
            DatabaseTransaction::MySql(tx) => {
                let result = sqlx::query(sql).execute(&mut **tx).await?;
                Ok(result.rows_affected())
            }
            DatabaseTransaction::Sqlite(tx) => {
                let result = sqlx::query(sql).execute(&mut **tx).await?;
                Ok(result.rows_affected())
            }
        }
    }
    
    pub async fn commit(self) -> Result<()> {
        match self {
            DatabaseTransaction::Postgres(tx) => tx.commit().await?,
            DatabaseTransaction::MySql(tx) => tx.commit().await?,
            DatabaseTransaction::Sqlite(tx) => tx.commit().await?,
        }
        Ok(())
    }
    
    pub async fn rollback(self) -> Result<()> {
        match self {
            DatabaseTransaction::Postgres(tx) => tx.rollback().await?,
            DatabaseTransaction::MySql(tx) => tx.rollback().await?,
            DatabaseTransaction::Sqlite(tx) => tx.rollback().await?,
        }
        Ok(())
    }
}

/// Repository pattern for common operations
pub mod repository {
    use super::*;
    use async_trait::async_trait;
    
    #[async_trait]
    pub trait Repository<T, ID> {
        async fn find_by_id(&self, id: ID) -> Result<Option<T>>;
        async fn find_all(&self) -> Result<Vec<T>>;
        async fn save(&self, entity: &T) -> Result<T>;
        async fn delete(&self, id: ID) -> Result<bool>;
        async fn exists(&self, id: ID) -> Result<bool>;
    }
    
    pub struct SqlRepository<T> {
        db: Arc<DatabaseManager>,
        table: String,
        _phantom: std::marker::PhantomData<T>,
    }
    
    impl<T> SqlRepository<T>
    where
        T: for<'de> Deserialize<'de> + Serialize + Send + Sync + 'static,
    {
        pub fn new(db: Arc<DatabaseManager>, table: &str) -> Self {
            Self {
                db,
                table: table.to_string(),
                _phantom: std::marker::PhantomData,
            }
        }
    }
    
    #[async_trait]
    impl<T, ID> Repository<T, ID> for SqlRepository<T>
    where
        T: for<'de> Deserialize<'de> + Serialize + Send + Sync + 'static,
        ID: Serialize + Send + Sync + 'static,
    {
        async fn find_by_id(&self, id: ID) -> Result<Option<T>> {
            let sql = format!("SELECT * FROM {} WHERE id = ?", self.table);
            let rows = self.db.query_with(&sql, vec![id]).await?;
            Ok(rows.first().and_then(|r| serde_json::from_value(r.into()).ok()))
        }
        
        async fn find_all(&self) -> Result<Vec<T>> {
            let sql = format!("SELECT * FROM {}", self.table);
            let rows = self.db.query(&sql).await?;
            rows.into_iter()
                .filter_map(|r| serde_json::from_value(r.into()).ok())
                .collect::<Vec<T>>()
                .into()
        }
        
        async fn save(&self, entity: &T) -> Result<T> {
            // Upsert logic
            Ok(entity.clone())
        }
        
        async fn delete(&self, id: ID) -> Result<bool> {
            let sql = format!("DELETE FROM {} WHERE id = ?", self.table);
            let affected = self.db.query_with(&sql, vec![id]).await?;
            Ok(!affected.is_empty())
        }
        
        async fn exists(&self, id: ID) -> Result<bool> {
            self.find_by_id(id).await.map(|o| o.is_some())
        }
    }
}

/// Common database models
pub mod models {
    use super::*;
    use chrono::{DateTime, Utc};
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Player {
        pub id: i64,
        pub identifier: String,
        pub name: String,
        pub money: i64,
        pub bank: i64,
        pub job: Option<String>,
        pub job_grade: i32,
        pub position: Option<serde_json::Value>,
        pub inventory: Option<serde_json::Value>,
        pub metadata: Option<serde_json::Value>,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
        pub last_seen: DateTime<Utc>,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Vehicle {
        pub id: i64,
        pub plate: String,
        pub model: String,
        pub owner: Option<i64>,
        pub position: Option<serde_json::Value>,
        pub properties: Option<serde_json::Value>,
        pub garage: Option<String>,
        pub fuel: f32,
        pub engine_health: f32,
        pub body_health: f32,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Item {
        pub id: i64,
        pub name: String,
        pub label: String,
        pub weight: f32,
        pub rare: bool,
        pub can_remove: bool,
        pub metadata: Option<serde_json::Value>,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PlayerInventory {
        pub id: i64,
        pub player_id: i64,
        pub item_id: i64,
        pub count: i32,
        pub slot: i32,
        pub metadata: Option<serde_json::Value>,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Job {
        pub id: i64,
        pub name: String,
        pub label: String,
        pub grades: serde_json::Value,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct LogEntry {
        pub id: i64,
        pub level: String,
        pub message: String,
        pub context: Option<serde_json::Value>,
        pub player_id: Option<i64>,
        pub resource: Option<String>,
        pub created_at: DateTime<Utc>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_database() {
        let config = DatabaseConfig::default();
        let db = DatabaseManager::new(config).await.unwrap();
        
        db.execute("CREATE TABLE IF NOT EXISTS test (id INTEGER PRIMARY KEY, name TEXT)").await.unwrap();
        db.execute("INSERT INTO test (name) VALUES ('test')").await.unwrap();
        
        let rows = db.query("SELECT * FROM test").await.unwrap();
        assert!(!rows.is_empty());
        
        db.shutdown().await.unwrap();
    }
}