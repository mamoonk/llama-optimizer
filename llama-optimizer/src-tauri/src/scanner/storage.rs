use crate::types::StorageInfo;

pub fn detect_storage() -> Vec<StorageInfo> {
    let mut drives = Vec::new();
    let disks = sysinfo::Disks::new_with_refreshed_list();

    for disk in &disks {
        let mount = disk.mount_point().to_string_lossy().to_string();
        let total = disk.total_space();
        let available = disk.available_space();
        let total_gb = total as f64 / 1_000_000_000.0;
        let available_gb = available as f64 / 1_000_000_000.0;
        let is_ssd = matches!(disk.kind(), sysinfo::DiskKind::SSD);
        let fs = disk.file_system().to_string_lossy().to_string();

        drives.push(StorageInfo {
            mount_point: mount,
            total_bytes: total,
            available_bytes: available,
            total_gb: (total_gb * 10.0).round() / 10.0,
            available_gb: (available_gb * 10.0).round() / 10.0,
            is_ssd,
            file_system: fs,
        });
    }

    drives
}
