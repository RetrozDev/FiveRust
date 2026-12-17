//! Command system - Chat commands and console commands

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{info, debug, warn};
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use async_trait::async_trait;

/// Command context
#[derive(Debug, Clone)]
pub struct CommandContext {
    pub source: CommandSource,
    pub args: Vec<String>,
    pub raw: String,
    pub resource: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandSource {
    Console,
    Player(u32),  // Server ID
    Resource(String),
    Rcon(String),
    Internal,
}

impl CommandContext {
    pub fn new(source: CommandSource, args: Vec<String>, raw: String) -> Self {
        Self { source, args, raw, resource: None }
    }
    
    pub fn with_resource(mut self, resource: String) -> Self {
        self.resource = Some(resource);
        self
    }
    
    pub fn get_arg(&self, index: usize) -> Option<&str> {
        self.args.get(index).map(|s| s.as_str())
    }
    
    pub fn get_arg_parsed<T: std::str::FromStr>(&self, index: usize) -> Option<T> {
        self.args.get(index).and_then(|s| s.parse().ok())
    }
    
    pub fn reply(&self, message: &str) -> Result<()> {
        match &self.source {
            CommandSource::Player(id) => {
                // Send to player
                debug!("Reply to player {}: {}", id, message);
            }
            CommandSource::Console => {
                info!("[Console] {}", message);
            }
            CommandSource::Resource(name) => {
                debug!("[Resource {}] {}", name, message);
            }
            CommandSource::Rcon(addr) => {
                debug!("[RCON {}] {}", addr, message);
            }
            CommandSource::Internal => {
                debug!("[Internal] {}", message);
            }
        }
        Ok(())
    }
    
    pub fn error(&self, message: &str) -> Result<()> {
        self.reply(&format!("^1ERROR: {}", message))
    }
    
    pub fn success(&self, message: &str) -> Result<()> {
        self.reply(&format!("^2{}", message))
    }
}

/// Command trait
#[async_trait]
pub trait Command: Send + Sync {
    fn name(&self) -> &str;
    fn aliases(&self) -> &[String] { &[] }
    fn description(&self) -> Option<&str> { None }
    fn usage(&self) -> Option<&str> { None }
    fn admin_only(&self) -> bool { false }
    fn restricted(&self) -> bool { false }
    
    async fn execute(&self, ctx: CommandContext) -> Result<()>;
}

/// Command registration for macro-generated commands
pub struct CommandRegistration {
    name: String,
    admin: bool,
    description: Option<String>,
    usage: Option<String>,
    aliases: Vec<String>,
    handler: Box<dyn Fn(CommandContext) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>> + Send + Sync>,
}

impl CommandRegistration {
    pub fn new(
        name: String,
        admin: bool,
        description: Option<String>,
        usage: Option<String>,
        aliases: &[String],
        handler: impl Fn(CommandContext) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>> + Send + Sync + 'static,
    ) -> Self {
        Self {
            name,
            admin,
            description,
            usage,
            aliases: aliases.to_vec(),
            handler: Box::new(handler),
        }
    }
    
    pub fn name(&self) -> &str { &self.name }
    pub fn admin(&self) -> bool { self.admin }
    pub fn description(&self) -> Option<&str> { self.description.as_deref() }
    pub fn usage(&self) -> Option<&str> { self.usage.as_deref() }
    pub fn aliases(&self) -> &[String] { &self.aliases }
    
    pub async fn execute(&self, ctx: CommandContext) -> Result<()> {
        (self.handler)(ctx).await
    }
}

/// Command registry
pub struct CommandRegistry {
    commands: Arc<RwLock<HashMap<String, Arc<dyn Command>>>>,
    registrations: Arc<RwLock<Vec<CommandRegistration>>>,
    admin_check: Arc<dyn Fn(&CommandSource) -> bool + Send + Sync>,
}

impl CommandRegistry {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            commands: Arc::new(RwLock::new(HashMap::new())),
            registrations: Arc::new(RwLock::new(Vec::new())),
            admin_check: Arc::new(|_| false),
        })
    }
    
    pub fn set_admin_check(&mut self, check: impl Fn(&CommandSource) -> bool + Send + Sync + 'static) {
        self.admin_check = Arc::new(check);
    }
    
    pub async fn register<C: Command + 'static>(&self, command: C) -> Result<()> {
        let name = command.name().to_lowercase();
        let cmd = Arc::new(command);
        
        self.commands.write().await.insert(name.clone(), cmd.clone());
        
        for alias in command.aliases() {
            self.commands.write().await.insert(alias.to_lowercase(), cmd.clone());
        }
        
        info!("Registered command: {}", name);
        Ok(())
    }
    
    pub async fn register_macro(&self, reg: CommandRegistration) -> Result<()> {
        self.registrations.write().await.push(reg);
        Ok(())
    }
    
    pub async fn execute(&self, ctx: CommandContext) -> Result<bool> {
        let name = ctx.args.first().map(|s| s.to_lowercase());
        
        if let Some(name) = name {
            // Check registrations first
            let registrations = self.registrations.read().await;
            for reg in registrations.iter() {
                if reg.name() == name || reg.aliases().contains(&name) {
                    if reg.admin() && !(self.admin_check)(&ctx.source) {
                        ctx.error("Admin only command")?;
                        return Ok(true);
                    }
                    
                    reg.execute(ctx).await?;
                    return Ok(true);
                }
            }
            
            // Check dynamic commands
            let commands = self.commands.read().await;
            if let Some(cmd) = commands.get(&name) {
                if cmd.admin_only() && !(self.admin_check)(&ctx.source) {
                    ctx.error("Admin only command")?;
                    return Ok(true);
                }
                
                cmd.execute(ctx).await?;
                return Ok(true);
            }
        }
        
        Ok(false)
    }
    
    pub async fn get_help(&self, name: Option<&str>) -> String {
        let mut output = String::new();
        
        if let Some(name) = name {
            let commands = self.commands.read().await;
            let registrations = self.registrations.read().await;
            
            if let Some(cmd) = commands.get(&name.to_lowercase()) {
                output.push_str(&format!("^3/{}^7", cmd.name()));
                if let Some(desc) = cmd.description() {
                    output.push_str(&format!(" - {}", desc));
                }
                if let Some(usage) = cmd.usage() {
                    output.push_str(&format!("\nUsage: /{} {}", cmd.name(), usage));
                }
                if !cmd.aliases().is_empty() {
                    output.push_str(&format!("\nAliases: {}", cmd.aliases().join(", ")));
                }
            } else {
                for reg in registrations.iter() {
                    if reg.name() == name || reg.aliases().contains(&name.to_string()) {
                        output.push_str(&format!("^3/{}^7", reg.name()));
                        if let Some(desc) = reg.description() {
                            output.push_str(&format!(" - {}", desc));
                        }
                        if let Some(usage) = reg.usage() {
                            output.push_str(&format!("\nUsage: /{} {}", reg.name(), usage));
                        }
                        if !reg.aliases().is_empty() {
                            output.push_str(&format!("\nAliases: {}", reg.aliases().join(", ")));
                        }
                        break;
                    }
                }
            }
        } else {
            output.push_str("^3Available commands:^7\n");
            
            let commands = self.commands.read().await;
            let registrations = self.registrations.read().await;
            
            let mut all_commands: Vec<(&str, Option<&str>, bool)> = Vec::new();
            
            for cmd in commands.values() {
                all_commands.push((cmd.name(), cmd.description(), cmd.admin_only()));
            }
            
            for reg in registrations.iter() {
                all_commands.push((reg.name(), reg.description(), reg.admin()));
            }
            
            all_commands.sort_by_key(|c| c.0);
            
            for (name, desc, admin) in all_commands {
                let prefix = if admin { "^1" } else { "^3" };
                output.push_str(&format!("  {}/{}^7", prefix, name));
                if let Some(desc) = desc {
                    output.push_str(&format!(" - {}", desc));
                }
                output.push('\n');
            }
        }
        
        output
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        self.commands.write().await.clear();
        self.registrations.write().await.clear();
        info!("CommandRegistry shut down");
        Ok(())
    }
}

/// Built-in commands
pub mod builtin {
    use super::*;
    
    pub struct HelpCommand;
    
    #[async_trait]
    impl Command for HelpCommand {
        fn name(&self) -> &str { "help" }
        fn aliases(&self) -> &[String] { &["h".into(), "?".into()] }
        fn description(&self) -> Option<&str> { Some("Show help for commands") }
        fn usage(&self) -> Option<&str> { Some("[command]") }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            // This would call registry.get_help
            ctx.reply("Use /help [command] for help")?;
            Ok(())
        }
    }
    
    pub struct ResourcesCommand;
    
    #[async_trait]
    impl Command for ResourcesCommand {
        fn name(&self) -> &str { "resources" }
        fn aliases(&self) -> &[String] { &["res".into()] }
        fn description(&self) -> Option<&str> { Some("List loaded resources") }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            ctx.reply("Resources: (not implemented)")?;
            Ok(())
        }
    }
    
    pub struct RestartCommand;
    
    #[async_trait]
    impl Command for RestartCommand {
        fn name(&self) -> &str { "restart" }
        fn description(&self) -> Option<&str> { Some("Restart a resource") }
        fn usage(&self) -> Option<&str> { Some("<resource>") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            if let Some(resource) = ctx.get_arg(1) {
                ctx.reply(&format!("Restarting {}", resource))?;
            } else {
                ctx.error("Usage: /restart <resource>")?;
            }
            Ok(())
        }
    }
    
    pub struct StopCommand;
    
    #[async_trait]
    impl Command for StopCommand {
        fn name(&self) -> &str { "stop" }
        fn description(&self) -> Option<&str> { Some("Stop a resource") }
        fn usage(&self) -> Option<&str> { Some("<resource>") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            if let Some(resource) = ctx.get_arg(1) {
                ctx.reply(&format!("Stopping {}", resource))?;
            } else {
                ctx.error("Usage: /stop <resource>")?;
            }
            Ok(())
        }
    }
    
    pub struct StartCommand;
    
    #[async_trait]
    impl Command for StartCommand {
        fn name(&self) -> &str { "start" }
        fn description(&self) -> Option<&str> { Some("Start a resource") }
        fn usage(&self) -> Option<&str> { Some("<resource>") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            if let Some(resource) = ctx.get_arg(1) {
                ctx.reply(&format!("Starting {}", resource))?;
            } else {
                ctx.error("Usage: /start <resource>")?;
            }
            Ok(())
        }
    }
    
    pub struct RefreshCommand;
    
    #[async_trait]
    impl Command for RefreshCommand {
        fn name(&self) -> &str { "refresh" }
        fn description(&self) -> Option<&str> { Some("Refresh resource list") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            ctx.reply("Refreshing resources...")?;
            Ok(())
        }
    }
    
    pub struct VersionCommand;
    
    #[async_trait]
    impl Command for VersionCommand {
        fn name(&self) -> &str { "version" }
        fn aliases(&self) -> &[String] { &["v".into(), "ver".into()] }
        fn description(&self) -> Option<&str> { Some("Show FiveRust version") }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            ctx.reply(&format!("FiveRust v{}", env!("CARGO_PKG_VERSION")))?;
            Ok(())
        }
    }
    
    pub struct PlayersCommand;
    
    #[async_trait]
    impl Command for PlayersCommand {
        fn name(&self) -> &str { "players" }
        fn aliases(&self) -> &[String] { &["pl".into(), "playerlist".into()] }
        fn description(&self) -> Option<&str> { Some("List connected players") }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            ctx.reply("Players: (not implemented)")?;
            Ok(())
        }
    }
    
    pub struct KickCommand;
    
    #[async_trait]
    impl Command for KickCommand {
        fn name(&self) -> &str { "kick" }
        fn description(&self) -> Option<&str> { Some("Kick a player") }
        fn usage(&self) -> Option<&str> { Some("<player> [reason]") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            if let Some(player) = ctx.get_arg(1) {
                let reason = ctx.args.get(2..).map(|a| a.join(" ")).unwrap_or_default();
                ctx.reply(&format!("Kicked {} ({})", player, reason))?;
            } else {
                ctx.error("Usage: /kick <player> [reason]")?;
            }
            Ok(())
        }
    }
    
    pub struct BanCommand;
    
    #[async_trait]
    impl Command for BanCommand {
        fn name(&self) -> &str { "ban" }
        fn description(&self) -> Option<&str> { Some("Ban a player") }
        fn usage(&self) -> Option<&str> { Some("<player> [reason]") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            if let Some(player) = ctx.get_arg(1) {
                let reason = ctx.args.get(2..).map(|a| a.join(" ")).unwrap_or_default();
                ctx.reply(&format!("Banned {} ({})", player, reason))?;
            } else {
                ctx.error("Usage: /ban <player> [reason]")?;
            }
            Ok(())
        }
    }
    
    pub struct SayCommand;
    
    #[async_trait]
    impl Command for SayCommand {
        fn name(&self) -> &str { "say" }
        fn description(&self) -> Option<&str> { Some("Send message as server") }
        fn usage(&self) -> Option<&str> { Some("<message>") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            let message = ctx.args.get(1..).map(|a| a.join(" ")).unwrap_or_default();
            if !message.is_empty() {
                ctx.reply(&format!("[Server] {}", message))?;
            } else {
                ctx.error("Usage: /say <message>")?;
            }
            Ok(())
        }
    }
    
    pub struct TimeCommand;
    
    #[async_trait]
    impl Command for TimeCommand {
        fn name(&self) -> &str { "time" }
        fn description(&self) -> Option<&str> { Some("Set game time") }
        fn usage(&self) -> Option<&str> { Some("<hour> <minute>") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            let hour = ctx.get_arg_parsed(1).unwrap_or(12);
            let minute = ctx.get_arg_parsed(2).unwrap_or(0);
            ctx.reply(&format!("Set time to {:02}:{:02}", hour, minute))?;
            Ok(())
        }
    }
    
    pub struct WeatherCommand;
    
    #[async_trait]
    impl Command for WeatherCommand {
        fn name(&self) -> &str { "weather" }
        fn aliases(&self) -> &[String] { &["w".into()] }
        fn description(&self) -> Option<&str> { Some("Set weather") }
        fn usage(&self) -> Option<&str> { Some("<type>") }
        fn admin_only(&self) -> bool { true }
        
        async fn execute(&self, ctx: CommandContext) -> Result<()> {
            if let Some(weather) = ctx.get_arg(1) {
                ctx.reply(&format!("Set weather to {}", weather))?;
            } else {
                ctx.error("Usage: /weather <type>")?;
            }
            Ok(())
        }
    }
    
    pub fn register_all(registry: &CommandRegistry) -> Result<()> {
        let commands: Vec<Box<dyn Command>> = vec![
            Box::new(HelpCommand),
            Box::new(ResourcesCommand),
            Box::new(RestartCommand),
            Box::new(StopCommand),
            Box::new(StartCommand),
            Box::new(RefreshCommand),
            Box::new(VersionCommand),
            Box::new(PlayersCommand),
            Box::new(KickCommand),
            Box::new(BanCommand),
            Box::new(SayCommand),
            Box::new(TimeCommand),
            Box::new(WeatherCommand),
        ];
        
        for cmd in commands {
            registry.register(cmd).await?;
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::builtin::*;
    
    #[tokio::test]
    async fn test_command_registry() {
        let registry = CommandRegistry::new().await.unwrap();
        register_all(&registry).await.unwrap();
        
        let ctx = CommandContext::new(CommandSource::Console, vec!["help".to_string()], "/help".to_string());
        let handled = registry.execute(ctx).await.unwrap();
        assert!(handled);
    }
}