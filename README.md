# 肥牛监控

将 NAS 连接的电视用作监控大屏。应用读取 RTSP 视频源，支持 1、4、6、8、9、16 分屏及按组轮巡。首版只做实时预览，不录制视频。

## 操作

- 在管理页添加摄像头，填写名称、分组、位置和主码流。子码流可选，分屏时优先使用。
- 方向键选择画面，确认放大，返回恢复分屏。在第一行按上键暂停或恢复轮巡。
- 轮巡间隔默认 15 秒，可设为 3 至 3600 秒，设为 0 关闭。配置保存在应用私有目录，可能含摄像头凭据。

解码辅助程序依赖 FFmpeg 的 avformat、avcodec、avutil 和 swscale。构建需要 x86 Linux 的编译环境和开发库，跨平台时将 `FN_BUILD_CONTAINER` 指向已启动的 x86 Linux 开发容器。测试流可验证分屏和重连，真实并发路数取决于设备和码流。

## 构建 x86 调试包

安装 Rust、Zig 0.14.1 和 fnpack。将 [肥牛桌面](https://github.com/dawnings/fn-desktop) 放在同级目录 `../飞牛桌面`，UI 通过相对路径引用其中的 `shell` 库。

```sh
rustup target add x86_64-unknown-linux-musl x86_64-unknown-linux-gnu
bash scripts/build.sh x86_64/generic
bash scripts/package.sh x86_64/generic
```

产物位于 `dist/x86_64/generic/`。安装前先部署匹配的肥牛桌面。默认未签名包仅供调试。

GitHub 仓库为 [dawnings/fn-desktop-monitor](https://github.com/dawnings/fn-desktop-monitor)。应用 ID 为 `fn-desktop-monitor`。 参见[贡献规范](CONTRIBUTING.md)。
