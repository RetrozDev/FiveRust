//! Async runtime integration - Task management, timers, and utilities

use std::sync::Arc;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::{RwLock, mpsc, oneshot};
use tokio::task::JoinHandle;
use std::future::Future;
use std::pin::Pin;

/// Async runtime for resources
pub struct AsyncRuntime {
    tasks: Arc<RwLock<HashMap<u64, TaskInfo>>>,
    timers: Arc<RwLock<HashMap<u64, TimerInfo>>>,
    intervals: Arc<RwLock<HashMap<u64, IntervalInfo>>>,
    next_id: Arc<tokio::sync::Mutex<u64>>,
    shutdown_tx: Option<oneshot::Sender<()>>,
}

struct TaskInfo {
    id: u64,
    name: String,
    handle: JoinHandle<()>,
    created_at: Instant,
}

struct TimerInfo {
    id: u64,
    name: String,
    handle: JoinHandle<()>,
    fire_at: Instant,
}

struct IntervalInfo {
    id: u64,
    name: String,
    handle: JoinHandle<()>,
    interval: Duration,
}

impl AsyncRuntime {
    pub async fn new() -> Result<Self> {
        let (shutdown_tx, mut shutdown_rx) = oneshot::channel();
        
        let runtime = Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
            timers: Arc::new(RwLock::new(HashMap::new())),
            intervals: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(tokio::sync::Mutex::new(1)),
            shutdown_tx: Some(shutdown_tx),
        };
        
        // Spawn shutdown handler
        let tasks = runtime.tasks.clone();
        let timers = runtime.timers.clone();
        let intervals = runtime.intervals.clone();
        
        tokio::spawn(async move {
            shutdown_rx.await.ok();
            
            // Cancel all tasks
            let mut tasks_map = tasks.write().await;
            for (_, task) in tasks_map.drain() {
                task.handle.abort();
            }
            
            let mut timers_map = timers.write().await;
            for (_, timer) in timers_map.drain() {
                timer.handle.abort();
            }
            
            let mut intervals_map = intervals.write().await;
            for (_, interval) in intervals_map.drain() {
                interval.handle.abort();
            }
            
            info!("AsyncRuntime shutdown complete");
        });
        
        info!("AsyncRuntime initialized");
        Ok(runtime)
    }
    
    /// Spawn a named task
    pub async fn spawn<F>(&self, name: &str, future: F) -> Result<u64>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let id = {
            let mut next = self.next_id.lock().await;
            let id = *next;
            *next = next.wrapping_add(1);
            id
        };
        
        let task_name = name.to_string();
        let handle = tokio::spawn(async move {
            debug!("Task started: {}", task_name);
            future.await;
            debug!("Task finished: {}", task_name);
        });
        
        self.tasks.write().await.insert(id, TaskInfo {
            id,
            name: task_name,
            handle,
            created_at: Instant::now(),
        });
        
        Ok(id)
    }
    
    /// Spawn a blocking task
    pub async fn spawn_blocking<F, R>(&self, name: &str, func: F) -> Result<u64>
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        let id = {
            let mut next = self.next_id.lock().await;
            let id = *next;
            *next = next.wrapping_add(1);
            id
        };
        
        let task_name = name.to_string();
        let handle = tokio::task::spawn_blocking(move || {
            debug!("Blocking task started: {}", task_name);
            let _ = func();
            debug!("Blocking task finished: {}", task_name);
        });
        
        self.tasks.write().await.insert(id, TaskInfo {
            id,
            name: task_name,
            handle,
            created_at: Instant::now(),
        });
        
        Ok(id)
    }
    
    /// Cancel a task
    pub async fn cancel_task(&self, id: u64) -> Result<bool> {
        if let Some(task) = self.tasks.write().await.remove(&id) {
            task.handle.abort();
            Ok(true)
        } else {
            Ok(false)
        }
    }
    
    /// Wait for a task to complete
    pub async fn wait_task(&self, id: u64) -> Result<()> {
        if let Some(task) = self.tasks.write().await.remove(&id) {
            task.handle.await?;
            Ok(())
        } else {
            Err(anyhow::anyhow!("Task not found: {}", id))
        }
    }
    
    /// Create a timer (one-shot)
    pub async fn set_timer<F>(&self, name: &str, delay: Duration, callback: F) -> Result<u64>
    where
        F: FnOnce() + Send + 'static,
    {
        let id = {
            let mut next = self.next_id.lock().await;
            let id = *next;
            *next = next.wrapping_add(1);
            id
        };
        
        let timer_name = name.to_string();
        let fire_at = Instant::now() + delay;
        
        let handle = tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            debug!("Timer fired: {}", timer_name);
            callback();
        });
        
        self.timers.write().await.insert(id, TimerInfo {
            id,
            name: timer_name,
            handle,
            fire_at,
        });
        
        Ok(id)
    }
    
    /// Create an interval (repeating)
    pub async fn set_interval<F>(&self, name: &str, interval: Duration, callback: F) -> Result<u64>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let id = {
            let mut next = self.next_id.lock().await;
            let id = *next;
            *next = next.wrapping_add(1);
            id
        };
        
        let interval_name = name.to_string();
        let callback = Arc::new(callback);
        let interval_duration = interval;
        
        let handle = tokio::spawn(async move {
            let mut tick = tokio::time::interval(interval_duration);
            debug!("Interval started: {}", interval_name);
            
            loop {
                tick.tick().await;
                callback();
            }
        });
        
        self.intervals.write().await.insert(id, IntervalInfo {
            id,
            name: interval_name,
            handle,
            interval,
        });
        
        Ok(id)
    }
    
    /// Cancel a timer
    pub async fn cancel_timer(&self, id: u64) -> Result<bool> {
        if let Some(timer) = self.timers.write().await.remove(&id) {
            timer.handle.abort();
            Ok(true)
        } else {
            Ok(false)
        }
    }
    
    /// Cancel an interval
    pub async fn cancel_interval(&self, id: u64) -> Result<bool> {
        if let Some(interval) = self.intervals.write().await.remove(&id) {
            interval.handle.abort();
            Ok(true)
        } else {
            Ok(false)
        }
    }
    
    /// Get task info
    pub async fn get_task_info(&self, id: u64) -> Option<TaskInfoView> {
        self.tasks.read().await.get(&id).map(|t| TaskInfoView {
            id: t.id,
            name: t.name.clone(),
            running: !t.handle.is_finished(),
            elapsed: t.created_at.elapsed(),
        })
    }
    
    /// List all tasks
    pub async fn list_tasks(&self) -> Vec<TaskInfoView> {
        self.tasks.read().await.values().map(|t| TaskInfoView {
            id: t.id,
            name: t.name.clone(),
            running: !t.handle.is_finished(),
            elapsed: t.created_at.elapsed(),
        }).collect()
    }
    
    /// List all intervals
    pub async fn list_intervals(&self) -> Vec<IntervalInfoView> {
        self.intervals.read().await.values().map(|i| IntervalInfoView {
            id: i.id,
            name: i.name.clone(),
            running: !i.handle.is_finished(),
            interval: i.interval,
        }).collect()
    }
    
    /// Shutdown runtime
    pub async fn shutdown(&self) -> Result<()> {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        info!("AsyncRuntime shut down");
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskInfoView {
    pub id: u64,
    pub name: String,
    pub running: bool,
    pub elapsed: Duration,
}

#[derive(Debug, Clone, Serialize)]
pub struct IntervalInfoView {
    pub id: u64,
    pub name: String,
    pub running: bool,
    pub interval: Duration,
}

/// Async utilities
pub mod util {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::future::Future;
    use std::pin::Pin;
    
    /// Wait for a condition with timeout
    pub async fn wait_for<F, Fut>(condition: F, timeout: Duration, poll_interval: Duration) -> Result<()>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = bool>,
    {
        let start = Instant::now();
        
        loop {
            if condition().await {
                return Ok(());
            }
            
            if start.elapsed() >= timeout {
                return Err(anyhow::anyhow!("Timeout waiting for condition"));
            }
            
            tokio::time::sleep(poll_interval).await;
        }
    }
    
    /// Retry with exponential backoff
    pub async fn retry<F, Fut, T, E>(mut f: F, max_retries: u32, base_delay: Duration) -> Result<T, E>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T, E>>,
        E: std::fmt::Debug,
    {
        let mut delay = base_delay;
        
        for attempt in 0..=max_retries {
            match f().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    if attempt == max_retries {
                        return Err(e);
                    }
                    warn!("Attempt {} failed: {:?}, retrying in {:?}", attempt + 1, e, delay);
                    tokio::time::sleep(delay).await;
                    delay = delay.mul_f32(2.0);
                }
            }
        }
        
        unreachable!()
    }
    
    /// Run with timeout
    pub async fn timeout<F, T>(future: F, duration: Duration) -> Result<T>
    where
        F: Future<Output = Result<T>>,
    {
        tokio::time::timeout(duration, future).await
            .map_err(|_| anyhow::anyhow!("Operation timed out"))?
    }
    
    /// Parallel execution with limit
    pub async fn parallel_limit<F, Fut, T>(items: Vec<T>, limit: usize, f: F) -> Vec<Result<()>>
    where
        F: Fn(T) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<()>> + Send,
        T: Send + 'static,
    {
        let semaphore = Arc::new(tokio::sync::Semaphore::new(limit));
        let mut handles = Vec::new();
        
        for item in items {
            let permit = semaphore.clone().acquire_owned().await.unwrap();
            let f = f.clone();
            
            handles.push(tokio::spawn(async move {
                let result = f(item).await;
                drop(permit);
                result
            }));
        }
        
        let mut results = Vec::new();
        for handle in handles {
            results.push(handle.await.unwrap_or_else(|e| Err(anyhow::anyhow!("Join error: {}", e))));
        }
        
        results
    }
    
    /// Debounce function calls
    pub fn debounce<F>(f: F, delay: Duration) -> DebouncedFn<F>
    where
        F: Fn() + Send + Sync + 'static,
    {
        DebouncedFn {
            f: Arc::new(f),
            delay,
            last_call: Arc::new(tokio::sync::Mutex::new(None::<Instant>)),
            pending: Arc::new(AtomicBool::new(false)),
        }
    }
    
    pub struct DebouncedFn<F> {
        f: Arc<F>,
        delay: Duration,
        last_call: Arc<tokio::sync::Mutex<Option<Instant>>>,
        pending: Arc<AtomicBool>,
    }
    
    impl<F> DebouncedFn<F>
    where
        F: Fn() + Send + Sync + 'static,
    {
        pub fn call(&self) {
            let f = self.f.clone();
            let delay = self.delay;
            let last_call = self.last_call.clone();
            let pending = self.pending.clone();
            
            if pending.swap(true, Ordering::SeqCst) {
                return; // Already pending
            }
            
            tokio::spawn(async move {
                let mut last = last_call.lock().await;
                *last = Some(Instant::now());
                drop(last);
                
                tokio::time::sleep(delay).await;
                
                let mut last = last_call.lock().await;
                if let Some(t) = *last {
                    if t.elapsed() >= delay {
                        *last = None;
                        pending.store(false, Ordering::SeqCst);
                        f();
                        return;
                    }
                }
                *last = None;
                pending.store(false, Ordering::SeqCst);
            });
        }
    }
    
    /// Throttle function calls
    pub fn throttle<F>(f: F, limit: Duration) -> ThrottledFn<F>
    where
        F: Fn() + Send + Sync + 'static,
    {
        ThrottledFn {
            f: Arc::new(f),
            limit,
            last_call: Arc::new(tokio::sync::Mutex::new(None::<Instant>)),
        }
    }
    
    pub struct ThrottledFn<F> {
        f: Arc<F>,
        limit: Duration,
        last_call: Arc<tokio::sync::Mutex<Option<Instant>>>,
    }
    
    impl<F> ThrottledFn<F>
    where
        F: Fn() + Send + Sync + 'static,
    {
        pub fn call(&self) {
            let f = self.f.clone();
            let limit = self.limit;
            let last_call = self.last_call.clone();
            
            tokio::spawn(async move {
                let mut last = last_call.lock().await;
                let now = Instant::now();
                
                if let Some(t) = *last {
                    if now.duration_since(t) < limit {
                        return;
                    }
                }
                
                *last = Some(now);
                drop(last);
                f();
            });
        }
    }
}

/// Channel utilities
pub mod channel {
    use super::*;
    use tokio::sync::{mpsc, oneshot, broadcast};
    
    /// Create a bounded MPSC channel
    pub fn bounded<T>(capacity: usize) -> (mpsc::Sender<T>, mpsc::Receiver<T>) {
        mpsc::channel(capacity)
    }
    
    /// Create an unbounded MPSC channel
    pub fn unbounded<T>() -> (mpsc::UnboundedSender<T>, mpsc::UnboundedReceiver<T>) {
        mpsc::unbounded_channel()
    }
    
    /// Create a oneshot channel
    pub fn oneshot<T>() -> (oneshot::Sender<T>, oneshot::Receiver<T>) {
        oneshot::channel()
    }
    
    /// Create a broadcast channel
    pub fn broadcast<T>(capacity: usize) -> (broadcast::Sender<T>, broadcast::Receiver<T>) {
        broadcast::channel(capacity)
    }
    
    /// Select over multiple receivers
    pub async fn select<T>(receivers: Vec<mpsc::Receiver<T>>) -> Option<T> {
        let mut futures = Vec::new();
        for mut rx in receivers {
            futures.push(Box::pin(async move { rx.recv().await }));
        }
        
        let results = futures::future::select_all(futures).await;
        results.0
    }
}

/// Future extensions
pub mod future {
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll};
    use std::time::Duration;
    
    /// Future that completes after a delay
    pub struct Delay {
        deadline: tokio::time::Instant,
    }
    
    impl Delay {
        pub fn new(duration: Duration) -> Self {
            Self {
                deadline: tokio::time::Instant::now() + duration,
            }
        }
    }
    
    impl Future for Delay {
        type Output = ();
        
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            if tokio::time::Instant::now() >= self.deadline {
                Poll::Ready(())
            } else {
                // Register waker for when deadline passes
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }
    }
    
    /// Future that yields control
    pub struct YieldNow {
        yielded: bool,
    }
    
    impl YieldNow {
        pub fn new() -> Self {
            Self { yielded: false }
        }
    }
    
    impl Future for YieldNow {
        type Output = ();
        
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            if self.yielded {
                Poll::Ready(())
            } else {
                self.yielded = true;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::util::*;
    
    #[tokio::test]
    async fn test_async_runtime() {
        let runtime = AsyncRuntime::new().await.unwrap();
        
        let id = runtime.spawn("test", async {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }).await.unwrap();
        
        runtime.wait_task(id).await.unwrap();
        
        runtime.shutdown().await.unwrap();
    }
    
    #[tokio::test]
    async fn test_retry() {
        let mut attempts = 0;
        let result = retry(|| async {
            attempts += 1;
            if attempts < 3 {
                Err("fail")
            } else {
                Ok("success")
            }
        }, 5, Duration::from_millis(1)).await;
        
        assert_eq!(result.unwrap(), "success");
        assert_eq!(attempts, 3);
    }
}