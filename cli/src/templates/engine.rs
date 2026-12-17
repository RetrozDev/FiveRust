//! Template Engine - Advanced template processing with dynamic placeholders

use std::collections::HashMap;
use anyhow::Result;
use tera::{Tera, Context, Value};
use chrono::{DateTime, Utc, Local};
use serde_json::json;

/// Dynamic placeholder registry
pub struct PlaceholderRegistry {
    placeholders: HashMap<String, PlaceholderFn>,
    colors: HashMap<String, String>,
}

type PlaceholderFn = Box<dyn Fn(&HashMap<String, Value>) -> String + Send + Sync>;

impl PlaceholderRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            placeholders: HashMap::new(),
            colors: HashMap::new(),
        };
        
        registry.register_builtins();
        registry
    }

    fn register_builtins(&mut self) {
        // Colors
        self.colors = [
            ("reset", "\x1b[0m"),
            ("black", "\x1b[30m"),
            ("red", "\x1b[31m"),
            ("green", "\x1b[32m"),
            ("yellow", "\x1b[33m"),
            ("blue", "\x1b[34m"),
            ("magenta", "\x1b[35m"),
            ("cyan", "\x1b[36m"),
            ("white", "\x1b[37m"),
            ("bright_black", "\x1b[90m"),
            ("bright_red", "\x1b[91m"),
            ("bright_green", "\x1b[92m"),
            ("bright_yellow", "\x1b[93m"),
            ("bright_blue", "\x1b[94m"),
            ("bright_magenta", "\x1b[95m"),
            ("bright_cyan", "\x1b[96m"),
            ("bright_white", "\x1b[97m"),
            ("bg_black", "\x1b[40m"),
            ("bg_red", "\x1b[41m"),
            ("bg_green", "\x1b[42m"),
            ("bg_yellow", "\x1b[43m"),
            ("bg_blue", "\x1b[44m"),
            ("bg_magenta", "\x1b[45m"),
            ("bg_cyan", "\x1b[46m"),
            ("bg_white", "\x1b[47m"),
            ("bold", "\x1b[1m"),
            ("dim", "\x1b[2m"),
            ("italic", "\x1b[3m"),
            ("underline", "\x1b[4m"),
            ("blink", "\x1b[5m"),
            ("reverse", "\x1b[7m"),
            ("hidden", "\x1b[8m"),
        ].into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();

        // Register color placeholders
        for (name, code) in &self.colors {
            self.register(name.clone(), move |_| code.clone());
        }

        // Time placeholders
        self.register("now", |_| Utc::now().to_rfc3339());
        self.register("today", |_| Local::now().format("%Y-%m-%d").to_string());
        self.register("time", |_| Local::now().format("%H:%M:%S").to_string());
        self.register("timestamp", |_| Utc::now().timestamp().to_string());
        self.register("unix", |_| Utc::now().timestamp().to_string());
        self.register("iso_date", |_| Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string());
        self.register("rfc3339", |_| Utc::now().to_rfc3339());
        
        // Date components
        self.register("year", |_| Local::now().format("%Y").to_string());
        self.register("month", |_| Local::now().format("%m").to_string());
        self.register("day", |_| Local::now().format("%d").to_string());
        self.register("hour", |_| Local::now().format("%H").to_string());
        self.register("minute", |_| Local::now().format("%M").to_string());
        self.register("second", |_| Local::now().format("%S").to_string());
        self.register("weekday", |_| Local::now().format("%A").to_string());
        self.register("weekday_short", |_| Local::now().format("%a").to_string());
        self.register("month_name", |_| Local::now().format("%B").to_string());
        self.register("month_short", |_| Local::now().format("%b").to_string());

        // Random placeholders
        self.register("uuid", |_| uuid::Uuid::new_v4().to_string());
        self.register("uuid_short", |_| {
            let uuid = uuid::Uuid::new_v4();
            uuid.to_string()[..8].to_string()
        });
        self.register("random_int", |ctx| {
            let min = ctx.get("min").and_then(|v| v.as_i64()).unwrap_or(0);
            let max = ctx.get("max").and_then(|v| v.as_i64()).unwrap_or(100);
            use rand::Rng;
            rand::thread_rng().gen_range(min..=max).to_string()
        });
        self.register("random_float", |ctx| {
            let min = ctx.get("min").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let max = ctx.get("max").and_then(|v| v.as_f64()).unwrap_or(1.0);
            use rand::Rng;
            rand::thread_rng().gen_range(min..max).to_string()
        });
        self.register("random_hex", |ctx| {
            let len = ctx.get("len").and_then(|v| v.as_u64()).unwrap_or(8) as usize;
            use rand::Rng;
            const CHARS: &[u8] = b"0123456789abcdef";
            rand::thread_rng()
                .sample_iter(&rand::distributions::Uniform::new(0, CHARS.len()))
                .take(len)
                .map(|i| CHARS[i] as char)
                .collect::<String>()
        });
        self.register("random_string", |ctx| {
            let len = ctx.get("len").and_then(|v| v.as_u64()).unwrap_or(10) as usize;
            use rand::Rng;
            const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
            rand::thread_rng()
                .sample_iter(&rand::distributions::Uniform::new(0, CHARS.len()))
                .take(len)
                .map(|i| CHARS[i] as char)
                .collect::<String>()
        });
        self.register("random_color", |_| {
            use rand::Rng;
            format!("#{:06x}", rand::thread_rng().gen_range(0..0xFFFFFF))
        });

        // Environment placeholders
        self.register("env", |ctx| {
            let key = ctx.get("key").and_then(|v| v.as_str()).unwrap_or("");
            std::env::var(key).unwrap_or_default()
        });
        self.register("hostname", |_| {
            hostname::get().unwrap_or_default().to_string_lossy().to_string()
        });
        self.register("username", |_| {
            std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_default()
        });
        self.register("cwd", |_| {
            std::env::current_dir().unwrap_or_default().display().to_string()
        });
        self.register("os", |_| std::env::consts::OS.to_string());
        self.register("arch", |_| std::env::consts::ARCH.to_string());

        // Version placeholders
        self.register("version", |_| env!("CARGO_PKG_VERSION").to_string());
        self.register("git_hash", |_| env!("VERGEN_GIT_SHA").to_string());
        self.register("build_date", |_| env!("VERGEN_BUILD_TIMESTAMP").to_string());
        self.register("rust_version", |_| env!("VERGEN_RUSTC_SEMVER").to_string());

        // Project placeholders (set via context)
        self.register("project_name", |ctx| ctx.get("project_name").and_then(|v| v.as_str()).unwrap_or("").to_string());
        self.register("project_author", |ctx| ctx.get("project_author").and_then(|v| v.as_str()).unwrap_or("").to_string());
        self.register("project_description", |ctx| ctx.get("project_description").and_then(|v| v.as_str()).unwrap_or("").to_string());
        self.register("project_game", |ctx| ctx.get("project_game").and_then(|v| v.as_str()).unwrap_or("gta5").to_string());
        self.register("project_license", |ctx| ctx.get("project_license").and_then(|v| v.as_str()).unwrap_or("MIT").to_string());
        self.register("project_repo", |ctx| ctx.get("project_repo").and_then(|v| v.as_str()).unwrap_or("").to_string());

        // FiveM specific
        self.register("fx_version", |_| "cerulean".to_string());
        self.register("api_version", |_| "1.0.0".to_string());

        // Runtime placeholders (need server/client context)
        self.register("player_count", |ctx| {
            ctx.get("player_count").and_then(|v| v.as_u64()).unwrap_or(0).to_string()
        });
        self.register("max_players", |ctx| {
            ctx.get("max_players").and_then(|v| v.as_u64()).unwrap_or(32).to_string()
        });
        self.register("server_name", |ctx| {
            ctx.get("server_name").and_then(|v| v.as_str()).unwrap_or("FiveRust Server").to_string()
        });
        self.register("server_ip", |ctx| {
            ctx.get("server_ip").and_then(|v| v.as_str()).unwrap_or("0.0.0.0").to_string()
        });
        self.register("server_port", |ctx| {
            ctx.get("server_port").and_then(|v| v.as_u64()).unwrap_or(30120).to_string()
        });

        // Formatting helpers
        self.register("upper", |ctx| {
            ctx.get("value").and_then(|v| v.as_str()).unwrap_or("").to_uppercase()
        });
        self.register("lower", |ctx| {
            ctx.get("value").and_then(|v| v.as_str()).unwrap_or("").to_lowercase()
        });
        self.register("trim", |ctx| {
            ctx.get("value").and_then(|v| v.as_str()).unwrap_or("").trim().to_string()
        });
        self.register("slug", |ctx| {
            let s = ctx.get("value").and_then(|v| v.as_str()).unwrap_or("");
            slug::slugify(s)
        });
        self.register("snake_case", |ctx| {
            let s = ctx.get("value").and_then(|v| v.as_str()).unwrap_or("");
            heck::AsSnakeCase(s).to_string()
        });
        self.register("camel_case", |ctx| {
            let s = ctx.get("value").and_then(|v| v.as_str()).unwrap_or("");
            heck::AsLowerCamelCase(s).to_string()
        });
        self.register("pascal_case", |ctx| {
            let s = ctx.get("value").and_then(|v| v.as_str()).unwrap_or("");
            heck::AsUpperCamelCase(s).to_string()
        });
        self.register("kebab_case", |ctx| {
            let s = ctx.get("value").and_then(|v| v.as_str()).unwrap_or("");
            heck::AsKebabCase(s).to_string()
        });
        self.register("title_case", |ctx| {
            let s = ctx.get("value").and_then(|v| v.as_str()).unwrap_or("");
            heck::AsTitleCase(s).to_string()
        });
    }

    /// Register a custom placeholder
    pub fn register<F>(&mut self, name: String, func: F)
    where
        F: Fn(&HashMap<String, Value>) -> String + Send + Sync + 'static,
    {
        self.placeholders.insert(name, Box::new(func));
    }

    /// Get placeholder value
    pub fn get(&self, name: &str, context: &HashMap<String, Value>) -> Option<String> {
        // Check colors first
        if let Some(color) = self.colors.get(name) {
            return Some(color.clone());
        }
        
        // Check custom placeholders
        if let Some(func) = self.placeholders.get(name) {
            return Some(func(context));
        }
        
        None
    }

    /// Process text with placeholders
    pub fn process(&self, text: &str, context: &HashMap<String, Value>) -> String {
        let mut result = text.to_string();
        
        // Find all {placeholder} patterns
        let regex = regex::Regex::new(r"\{([a-zA-Z_][a-zA-Z0-9_:]*)\}").unwrap();
        
        for cap in regex.captures_iter(text) {
            let full = cap.get(0).unwrap().as_str();
            let name = cap.get(1).unwrap().as_str();
            
            // Handle nested placeholders like {random_int:min=1,max=10}
            let (placeholder_name, args_str) = if let Some(idx) = name.find(':') {
                (&name[..idx], &name[idx+1..])
            } else {
                (name, "")
            };
            
            // Build context with args
            let mut merged_ctx = context.clone();
            if !args_str.is_empty() {
                for pair in args_str.split(',') {
                    if let Some((k, v)) = pair.split_once('=') {
                        // Try to parse as number, bool, or string
                        let value: Value = if let Ok(n) = v.parse::<i64>() {
                            json!(n)
                        } else if let Ok(n) = v.parse::<f64>() {
                            json!(n)
                        } else if v == "true" {
                            json!(true)
                        } else if v == "false" {
                            json!(false)
                        } else {
                            json!(v)
                        };
                        merged_ctx.insert(k.trim().to_string(), value);
                    }
                }
            }
            
            if let Some(replacement) = self.get(placeholder_name, &merged_ctx) {
                result = result.replace(full, &replacement);
            }
        }
        
        result
    }
}

impl Default for PlaceholderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Enhanced template engine with placeholders
pub struct TemplateEngine {
    tera: Tera,
    placeholders: PlaceholderRegistry,
}

impl TemplateEngine {
    pub fn new(template_dir: &str) -> Result<Self> {
        let tera = Tera::new(template_dir)?;
        let placeholders = PlaceholderRegistry::new();
        
        Ok(Self { tera, placeholders })
    }

    /// Render template with placeholder processing
    pub fn render(&self, name: &str, context: &Context) -> Result<String> {
        // First render with Tera
        let rendered = self.tera.render(name, context)?;
        
        // Convert context to HashMap for placeholder processing
        let ctx_map: HashMap<String, Value> = context.clone().into_json().as_object()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        
        // Process dynamic placeholders
        let processed = self.placeholders.process(&rendered, &ctx_map);
        
        Ok(processed)
    }

    /// Render string template with placeholder processing
    pub fn render_str(&self, template: &str, context: &Context) -> Result<String> {
        // First render with Tera
        let rendered = self.tera.render_str(template, context)?;
        
        // Convert context to HashMap
        let ctx_map: HashMap<String, Value> = context.clone().into_json().as_object()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        
        // Process dynamic placeholders
        let processed = self.placeholders.process(&rendered, &ctx_map);
        
        Ok(processed)
    }

    /// Register custom placeholder
    pub fn register_placeholder<F>(&mut self, name: String, func: F)
    where
        F: Fn(&HashMap<String, Value>) -> String + Send + Sync + 'static,
    {
        self.placeholders.register(name, func);
    }

    /// Get placeholder registry for direct access
    pub fn placeholders(&self) -> &PlaceholderRegistry {
        &self.placeholders
    }
}

/// Example usage in templates:
/// 
/// ```lua
/// -- In fxmanifest.lua template:
/// resource_name '{project_name}'
/// resource_version '{version}'
/// resource_author '{project_author}'
/// -- Color output in console:
/// print('{green}Server started{reset} on {cyan}{server_ip}:{server_port}{reset}')
/// print('{bold}{red}Error:{reset} {error_message}')
/// -- Dynamic values:
/// max_players '{max_players}'
/// current_players '{player_count}'
/// -- Time:
/// build_date '{iso_date}'
/// -- Random:
/// session_id '{uuid_short}'
/// -- Formatting:
/// resource_slug '{slug:value={project_name}}'
/// ```
/// 
/// In Rust code:
/// ```rust
/// let mut engine = TemplateEngine::new("templates/**/*")?;
/// let mut context = Context::new();
/// context.insert("project_name", "my_resource");
/// context.insert("project_author", "Me");
/// context.insert("server_ip", "127.0.0.1");
/// context.insert("server_port", 30120);
/// context.insert("max_players", 64);
/// context.insert("player_count", 12);
/// 
/// let result = engine.render("resource/fxmanifest.lua", &context)?;
/// ```

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_placeholders() {
        let registry = PlaceholderRegistry::new();
        let ctx = HashMap::new();
        
        assert_eq!(registry.get("red", &ctx), Some("\x1b[31m".to_string()));
        assert_eq!(registry.get("green", &ctx), Some("\x1b[32m".to_string()));
        assert_eq!(registry.get("reset", &ctx), Some("\x1b[0m".to_string()));
        assert_eq!(registry.get("bold", &ctx), Some("\x1b[1m".to_string()));
    }

    #[test]
    fn test_time_placeholders() {
        let registry = PlaceholderRegistry::new();
        let ctx = HashMap::new();
        
        let now = registry.get("now", &ctx).unwrap();
        assert!(!now.is_empty());
        
        let year = registry.get("year", &ctx).unwrap();
        assert_eq!(year.len(), 4);
        
        let timestamp = registry.get("timestamp", &ctx).unwrap();
        assert!(timestamp.parse::<i64>().is_ok());
    }

    #[test]
    fn test_random_placeholders() {
        let registry = PlaceholderRegistry::new();
        let ctx = HashMap::new();
        
        let uuid = registry.get("uuid", &ctx).unwrap();
        assert_eq!(uuid.len(), 36);
        assert!(uuid.contains('-'));
        
        let hex = registry.get("random_hex", &ctx).unwrap();
        assert_eq!(hex.len(), 8);
    }

    #[test]
    fn test_formatting_placeholders() {
        let registry = PlaceholderRegistry::new();
        let mut ctx = HashMap::new();
        ctx.insert("value".to_string(), json!("Hello World"));
        
        assert_eq!(registry.get("upper", &ctx), Some("HELLO WORLD".to_string()));
        assert_eq!(registry.get("lower", &ctx), Some("hello world".to_string()));
        assert_eq!(registry.get("snake_case", &ctx), Some("hello_world".to_string()));
        assert_eq!(registry.get("kebab_case", &ctx), Some("hello-world".to_string()));
        assert_eq!(registry.get("pascal_case", &ctx), Some("HelloWorld".to_string()));
    }

    #[test]
    fn test_argument_placeholders() {
        let registry = PlaceholderRegistry::new();
        let ctx = HashMap::new();
        
        // random_int with args
        let result = registry.process("{random_int:min=1,max=10}", &ctx);
        let num: i64 = result.parse().unwrap();
        assert!(num >= 1 && num <= 10);
        
        // slug with args
        let mut ctx2 = HashMap::new();
        ctx2.insert("value".to_string(), json!("My Resource Name"));
        let result = registry.process("{slug:value={value}}", &ctx2);
        assert_eq!(result, "my-resource-name");
    }

    #[test]
    fn test_full_processing() {
        let registry = PlaceholderRegistry::new();
        let mut ctx = HashMap::new();
        ctx.insert("project_name".to_string(), json!("MyResource"));
        ctx.insert("server_ip".to_string(), json!("127.0.0.1"));
        ctx.insert("server_port".to_string(), json!(30120));
        
        let template = r#"
{green}Starting {project_name}{reset}
Server: {cyan}{server_ip}:{server_port}{reset}
Build: {iso_date}
"#;
        
        let result = registry.process(template, &ctx);
        assert!(result.contains("\x1b[32mStarting MyResource\x1b[0m"));
        assert!(result.contains("\x1b[36m127.0.0.1:30120\x1b[0m"));
    }
}