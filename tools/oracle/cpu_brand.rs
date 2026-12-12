use std::arch::x86_64::__cpuid;

pub fn cpu_brand() -> String {
    if __cpuid(0x8000_0000).eax < 0x8000_0004 {
        return "unknown".into();
    }
    let mut brand = Vec::with_capacity(48);
    for leaf in 0x8000_0002..=0x8000_0004 {
        let r = __cpuid(leaf);
        for word in [r.eax, r.ebx, r.ecx, r.edx] {
            brand.extend_from_slice(&word.to_le_bytes());
        }
    }
    let end = brand.iter().position(|&b| b == 0).unwrap_or(brand.len());
    String::from_utf8_lossy(&brand[..end]).into_owned()
}
