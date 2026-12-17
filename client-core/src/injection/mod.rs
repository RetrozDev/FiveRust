//! DLL Injection into GTA V process

pub mod manual_map;
pub mod veihandler;
pub mod loader;

use std::sync::Arc;
use std::path::PathBuf;
use anyhow::Result;
use tracing::{info, debug, warn};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, WPARAM, BOOL};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_ALL_ACCESS};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32First, Process32Next, TH32CS_SNAPPROCESS, PROCESSENTRY32};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId};

use crate::hooking::HookManager;

/// Injection configuration
#[derive(Debug, Clone)]
pub struct InjectionConfig {
    pub method: InjectionMethod,
    pub target_process: String,
    pub target_window_class: Option<String>,
    pub target_window_title: Option<String>,
    pub dll_path: PathBuf,
    pub entry_point: Option<String>,
    pub wait_for_process: bool,
    pub wait_timeout_ms: u32,
    pub hide_console: bool,
    pub elevate_privileges: bool,
}

impl Default for InjectionConfig {
    fn default() -> Self {
        Self {
            method: InjectionMethod::ManualMap,
            target_process: "GTA5.exe".to_string(),
            target_window_class: Some("grcWindow".to_string()),
            target_window_title: Some("Grand Theft Auto V".to_string()),
            dll_path: PathBuf::from("fiverust_client.dll"),
            entry_point: Some("DllMain".to_string()),
            wait_for_process: true,
            wait_timeout_ms: 30000,
            hide_console: true,
            elevate_privileges: true,
        }
    }
}

/// Injection method
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjectionMethod {
    /// Manual mapping (reflective injection) - stealthiest
    ManualMap,
    /// LoadLibrary via remote thread - standard
    LoadLibrary,
    /// Thread hijacking - advanced
    ThreadHijack,
    /// VeH (Vectored Exception Handler) - for anti-debug
    VeH,
}

/// Main injector
pub struct Injector {
    config: InjectionConfig,
    hook_manager: Arc<HookManager>,
    process_handle: Option<HANDLE>,
    process_id: Option<u32>,
    base_address: Option<usize>,
    injected: bool,
}

impl Injector {
    pub async fn new(config: InjectionConfig, hook_manager: &Arc<HookManager>) -> Result<Self> {
        Ok(Self {
            config,
            hook_manager: hook_manager.clone(),
            process_handle: None,
            process_id: None,
            base_address: None,
            injected: false,
        })
    }

    /// Find GTA V process
    pub async fn find_process(&mut self) -> Result<u32> {
        info!("Searching for GTA V process: {}", self.config.target_process);
        
        // Try window first
        if let Some(class) = &self.config.target_window_class {
            if let Some(title) = &self.config.target_window_title {
                if let Ok(hwnd) = Self::find_window(class, title) {
                    let mut pid = 0;
                    unsafe {
                        GetWindowThreadProcessId(hwnd, &mut pid);
                    }
                    if pid != 0 {
                        info!("Found GTA V via window: PID {}", pid);
                        return Ok(pid);
                    }
                }
            }
        }
        
        // Fallback: snapshot
        if self.config.wait_for_process {
            let start = std::time::Instant::now();
            let timeout = std::time::Duration::from_millis(self.config.wait_timeout_ms as u64);
            
            loop {
                if let Ok(pid) = Self::find_by_name(&self.config.target_process) {
                    info!("Found GTA V via snapshot: PID {}", pid);
                    return Ok(pid);
                }
                
                if start.elapsed() > timeout {
                    return Err(anyhow::anyhow!("Timeout waiting for GTA V process"));
                }
                
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
        }
        
        Self::find_by_name(&self.config.target_process)
    }

    fn find_window(class: &str, title: &str) -> Result<HWND> {
        use windows::core::PCWSTR;
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        
        let class_wide: Vec<u16> = OsStr::new(class).encode_wide().chain(Some(0)).collect();
        let title_wide: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
        
        let hwnd = unsafe {
            FindWindowW(PCWSTR(class_wide.as_ptr()), PCWSTR(title_wide.as_ptr()))
        };
        
        if hwnd.0 == 0 {
            Err(anyhow::anyhow!("Window not found"))
        } else {
            Ok(hwnd)
        }
    }

    fn find_by_name(name: &str) -> Result<u32> {
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;
            
            let mut entry = PROCESSENTRY32 {
                dwSize: std::mem::size_of::<PROCESSENTRY32>() as u32,
                ..Default::default()
            };
            
            if Process32First(snapshot, &mut entry).is_ok() {
                loop {
                    let process_name = String::from_utf16_lossy(
                        &entry.szExeFile[..entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len())]
                    );
                    
                    if process_name.eq_ignore_ascii_case(name) {
                        return Ok(entry.th32ProcessID);
                    }
                    
                    if Process32Next(snapshot, &mut entry).is_err() {
                        break;
                    }
                }
            }
        }
        
        Err(anyhow::anyhow!("Process not found"))
    }

    /// Inject into target process
    pub async fn inject(&mut self) -> Result<()> {
        if self.injected {
            warn!("Already injected");
            return Ok(());
        }
        
        let pid = self.find_process().await?;
        self.process_id = Some(pid);
        
        info!("Injecting into PID {} using {:?}", pid, self.config.method);
        
        // Open process
        let handle = unsafe {
            OpenProcess(PROCESS_ALL_ACCESS, false, pid)?
        };
        self.process_handle = Some(handle);
        
        // Get module base
        self.base_address = Some(Self::get_module_base(handle, "GTA5.exe")?);
        info!("GTA5.exe base: 0x{:X}", self.base_address.unwrap());
        
        // Perform injection based on method
        match self.config.method {
            InjectionMethod::ManualMap => {
                self.manual_map_inject().await?;
            }
            InjectionMethod::LoadLibrary => {
                self.load_library_inject().await?;
            }
            InjectionMethod::ThreadHijack => {
                self.thread_hijack_inject().await?;
            }
            InjectionMethod::VeH => {
                self.veh_inject().await?;
            }
        }
        
        // Initialize hooks after injection
        self.hook_manager.initialize().await?;
        
        self.injected = true;
        info!("Injection complete");
        Ok(())
    }

    /// Manual mapping injection (reflective DLL injection)
    async fn manual_map_inject(&self) -> Result<()> {
        use manual_map::ManualMapper;
        
        let mapper = ManualMapper::new(
            self.process_handle.unwrap(),
            &self.config.dll_path,
            self.config.entry_point.as_deref(),
        )?;
        
        mapper.map().await?;
        Ok(())
    }

    /// LoadLibrary injection
    async fn load_library_inject(&self) -> Result<()> {
        use windows::Win32::System::Memory::{VirtualAllocEx, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE};
        use windows::Win32::System::Threading::CreateRemoteThread;
        use windows::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows::core::PCWSTR;
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        
        let handle = self.process_handle.unwrap();
        
        // Allocate memory for DLL path
        let dll_path = self.config.dll_path.to_string_lossy().to_string();
        let dll_path_wide: Vec<u16> = OsStr::new(&dll_path).encode_wide().chain(Some(0)).collect();
        let path_size = dll_path_wide.len() * 2;
        
        let remote_path = unsafe {
            VirtualAllocEx(handle, None, path_size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)?
        };
        
        unsafe {
            use windows::Win32::System::Memory::WriteProcessMemory;
            WriteProcessMemory(handle, remote_path, dll_path_wide.as_ptr() as _, path_size, None)?;
        }
        
        // Get LoadLibraryW address
        let kernel32 = unsafe { GetModuleHandleW(PCWSTR("kernel32.dll\0".encode_utf16().collect::<Vec<u16>>().as_ptr()))? };
        let load_library = unsafe {
            windows::Win32::System::LibraryLoader::GetProcAddress(kernel32, "LoadLibraryW\0")?
        };
        
        // Create remote thread
        let _thread = unsafe {
            CreateRemoteThread(
                handle,
                None,
                0,
                Some(std::mem::transmute(load_library)),
                Some(remote_path),
                0,
                None,
            )?
        };
        
        Ok(())
    }

    /// Thread hijacking injection
    async fn thread_hijack_inject(&self) -> Result<()> {
        // Implementation for thread hijacking
        // Suspend thread, modify context, resume
        Err(anyhow::anyhow!("Thread hijacking not yet implemented"))
    }

    /// VeH injection
    async fn veh_inject(&self) -> Result<()> {
        use veihandler::VeHInjector;
        
        let injector = VeHInjector::new(
            self.process_handle.unwrap(),
            &self.config.dll_path,
        )?;
        
        injector.inject().await?;
        Ok(())
    }

    /// Get module base address
    fn get_module_base(handle: HANDLE, module_name: &str) -> Result<usize> {
        use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Module32First, Module32Next, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32, MODULEENTRY32};
        
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, self.process_id.unwrap())?;
            
            let mut entry = MODULEENTRY32 {
                dwSize: std::mem::size_of::<MODULEENTRY32>() as u32,
                ..Default::default()
            };
            
            if Module32First(snapshot, &mut entry).is_ok() {
                loop {
                    let name = String::from_utf16_lossy(
                        &entry.szModule[..entry.szModule.iter().position(|&c| c == 0).unwrap_or(entry.szModule.len())]
                    );
                    
                    if name.eq_ignore_ascii_case(module_name) {
                        return Ok(entry.modBaseAddr as usize);
                    }
                    
                    if Module32Next(snapshot, &mut entry).is_err() {
                        break;
                    }
                }
            }
        }
        
        Err(anyhow::anyhow!("Module not found: {}", module_name))
    }

    /// Eject from process
    pub async fn eject(&mut self) -> Result<()> {
        if !self.injected {
            return Ok(());
        }
        
        info!("Ejecting from process...");
        
        // Unhook everything
        self.hook_manager.unhook_all().await?;
        
        // Close handle
        if let Some(handle) = self.process_handle.take() {
            unsafe {
                windows::Win32::Foundation::CloseHandle(handle)?;
            }
        }
        
        self.injected = false;
        info!("Ejected successfully");
        Ok(())
    }

    pub fn process_id(&self) -> Option<u32> {
        self.process_id
    }

    pub fn base_address(&self) -> Option<usize> {
        self.base_address
    }

    pub fn is_injected(&self) -> bool {
        self.injected
    }
}