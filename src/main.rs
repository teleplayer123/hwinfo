use sysinfo::{
    System, CpuExt, DiskExt, SystemExt, ComponentExt
};

fn main() {
    // 1. Initialize the System struct, loading *all* information.
    let mut sys = System::new_all();
    
    // Refresh all information to ensure data is up-to-date.
    // This is crucial for CPU usage, memory, and disk stats.
    sys.refresh_all();
    
    println!("--- 💻 Comprehensive System Hardware Report ---");

    // --- 1. System & OS Information ---
    println!("\n## 🌐 System & OS Information");
    println!("--------------------------------------");
    println!("  System Name:    {:?}", sys.name());
    println!("  Kernel Version: {:?}", sys.kernel_version());
    println!("  OS Version:     {:?}", sys.os_version());
    println!("  Host Name:      {:?}", sys.host_name());
    println!("  Architecture:   {}", std::env::consts::ARCH);
    
    // --- 2. CPU Information (Expanded) ---
    let cpus = sys.cpus();
    println!("\n## 🧠 Processor (CPU) Information");
    println!("--------------------------------------");
    println!("  Total Cores: {}", cpus.len());
    
    if let Some(main_cpu) = cpus.first() {
        println!("  Vendor ID: {}", main_cpu.vendor_id());
        println!("  Brand: {}", main_cpu.brand());
        println!("  Frequency: {} MHz", main_cpu.frequency());
        println!("  Global Usage: {:.2}%", main_cpu.cpu_usage());
    }
    
    // --- 3. Memory Information (Expanded) ---
    println!("\n## 💾 Memory (RAM) & Swap");
    println!("--------------------------------------");
    // Convert bytes to GiB for better readability
    const GIB: u64 = 1024 * 1024 * 1024;
    println!("  Total RAM:   {:.2} GiB", sys.total_memory() as f64 / GIB as f64);
    println!("  Used RAM:    {:.2} GiB", sys.used_memory() as f64 / GIB as f64);
    println!("  Total Swap:  {:.2} GiB", sys.total_swap() as f64 / GIB as f64);
    println!("  Used Swap:   {:.2} GiB", sys.used_swap() as f64 / GIB as f64);
    
    // --- 4. Disk Information ---
    println!("\n## 💿 Disk Drives");
    println!("--------------------------------------");
    if sys.disks().is_empty() {
        println!("  No disk information available.");
    } else {
        for disk in sys.disks() {
            println!("  - Name: {:?} ({:?})", disk.name(), disk.file_system());
            println!("    Type: {:?}", disk.kind());
            println!("    Mount Point: {:?}", disk.mount_point());
            println!("    Total Space: {:.2} GiB", disk.total_space() as f64 / GIB as f64);
            println!("    Available:   {:.2} GiB", disk.available_space() as f64 / GIB as f64);
        }
    }
    
    // --- 5. Temperature Sensors (Components) ---
    println!("\n## 🔥 Temperature Sensors");
    println!("--------------------------------------");
    if sys.components().is_empty() {
        println!("  No temperature component information available (common on virtual/containerized systems).");
    } else {
        // Temperature is in Celsius
        for component in sys.components() {
            println!("  - {:<15}: {:.1}°C (Max: {:.1}°C)", 
                     component.label(), 
                     component.temperature(), 
                     component.max()
            );
        }
    }
}