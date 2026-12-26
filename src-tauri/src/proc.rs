//! 启动子进程时隐藏控制台窗口。
//!
//! 发行版是 Windows 窗口程序（`windows_subsystem = "windows"`），自己没有控制台。
//! 这时再启动 yt-dlp、ffmpeg、`reg`、`taskkill` 这类控制台程序，系统会给子进程
//! **新开一个黑窗口**。开发时的调试版自己带着控制台，子进程会挂在那个控制台上，
//! 所以这个问题只在安装后的版本里出现。
//!
//! `CREATE_NO_WINDOW` 让子进程在后台跑，stdout/stderr 仍可通过管道读取。
//! yt-dlp 自己再拉起的 ffmpeg 由 yt-dlp 负责隐藏，这里管不到、也不需要管。

/// 给 `std::process::Command` 加上隐藏窗口。非 Windows 上什么都不做。
pub fn hide_std(cmd: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

/// 给 `tokio::process::Command` 加上隐藏窗口。非 Windows 上什么都不做。
pub fn hide_tokio(cmd: &mut tokio::process::Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}
