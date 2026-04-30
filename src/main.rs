use sysinfo::{System, RefreshKind};

#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::_xgetbv;

fn main() {
    let mut sys = System::new_with_specifics(
        RefreshKind::new().with_cpu(sysinfo::CpuRefreshKind::everything()),
    );
    sys.refresh_cpu();

    let cpu_name = sys.cpus()
        .get(0)
        .map(|c| c.brand())
        .unwrap_or("Unknown CPU");

    // XGETBV
    let xgetbv_value: u64 = unsafe { _xgetbv(0) };

    let output = format!(
        "CPU: {}\nXGETBV(0) Result: 0x{:X}",
        cpu_name,
        xgetbv_value
    );

    println!("{}", output);

    std::fs::write("result.txt", &output)
        .expect("Failed to write file");
}