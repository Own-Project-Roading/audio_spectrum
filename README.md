# Audio Spectrum Visualizer

一个基于 Rust + egui 开发的实时音频频谱可视化应用程序。

## 功能特性

- **实时频谱展示**：监听系统播放的音频，转换为柱状频谱图
- **峰值拖尾**：每个频率柱显示峰值保持和衰减效果
- **背景辉光**：频谱柱带有多层辉光光晕效果
- **自定义颜色**：可自定义柱底色、柱顶色、峰值色、辉光色
- **纯色/图片背景**：支持纯色背景或图片背景（支持多张图片自动轮播）
- **全屏显示**：支持一键全屏切换
- **跨平台**：支持 Windows / macOS / Linux

## 文件结构

```
src/
├── main.rs          # 程序入口，窗口配置
├── app.rs           # 主应用逻辑，UI 循环
├── audio.rs         # 音频捕获 + FFT 处理
├── renderer.rs      # 频谱渲染（柱状图、辉光、峰值）
├── bg_images.rs     # 背景图片管理与轮播
├── settings.rs      # 配置数据结构
└── settings_panel.rs # 设置面板 UI
```

## 构建环境要求

- Rust 1.70+（推荐最新稳定版）
- 系统音频支持（ALSA/PulseAudio/WASAPI/CoreAudio）

### Linux 额外依赖

```bash
sudo apt install libasound2-dev pkg-config
# Wayland 支持（可选）
sudo apt install libxkbcommon-dev
```

### macOS

需要授予麦克风权限（系统音频监听需要 Loopback 等虚拟音频驱动）。

### Windows

建议开启"立体声混音"（Stereo Mix）设备以捕获系统播放音频。

## 构建与运行

```bash
# 调试构建
cargo run

# 发布构建（性能更好）
cargo build --release
./target/release/audio_spectrum
```

## 使用说明

1. 点击 **▶ 开始监听** 开始捕获音频并展示频谱
2. 播放任意音乐/视频，频谱实时响应
3. 点击 **⛶ 全屏** 切换全屏模式
4. 点击 **⚙ 设置** 打开设置面板：
   - 调整频谱柱/峰值/辉光颜色
   - 切换纯色或图片背景
   - 添加多张背景图片并设置轮播间隔
5. 点击 **⏹ 停止监听** 暂停捕获

## 技术说明

| 模块       | 技术                           |
| ---------- | ------------------------------ |
| GUI 框架   | egui 0.29 + eframe 0.29        |
| 音频捕获   | cpal 0.15（跨平台音频）        |
| FFT 分析   | rustfft 6（2048点 Hanning 窗） |
| 频谱映射   | 对数频率映射，128 个 bin       |
| 图片加载   | image 0.25                     |
| 文件对话框 | rfd 0.14                       |

## 版本发布：

已添加Github Action构建配置，会自动为各平台构建程序。

```bash
git tag v1.0
git push origin v1.0
```
