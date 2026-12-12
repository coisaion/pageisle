<p align="center">
  <img src="app-icon.png" width="112" alt="PageIsle icon">
</p>

<h1 align="center">页屿 PageIsle</h1>

<p align="center">
  <strong>让临时信息停留在视线边缘，而不打断你正在做的事。</strong>
</p>

<p align="center">
  <a href="https://github.com/coisaion/pageisle/releases/latest">
    <img alt="Windows EXE" src="https://img.shields.io/badge/Windows-EXE-191919?style=for-the-badge&logo=windows11&logoColor=white">
  </a>
  <a href="https://github.com/coisaion/pageisle/releases/download/v0.1.0/pageisle-0.1.0.tgz">
    <img alt="npm" src="https://img.shields.io/badge/npm-install-CB3837?style=for-the-badge&logo=npm&logoColor=white">
  </a>
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white">
  <img alt="Local first" src="https://img.shields.io/badge/local--first-private-7C9387?style=for-the-badge">
</p>

页屿是一块始终待命、随手可写、随时收起的 Windows 桌面便签。  
无需切换应用，不必建立复杂目录，让观察、推演和灵感留在屏幕边缘。

## 为什么是页屿

传统笔记工具更适合整理，而不是在事情发生的瞬间快速记录。  
页屿把记录路径压缩成一个小窗口：打开、写下、收起，然后继续手上的工作。

## 界面预览

<p align="center">
  <img src="screenshots/notes.png" width="420" alt="页屿便签页">
  <img src="screenshots/graph.png" width="420" alt="页屿关系图谱">
</p>

<p align="center">
  <img src="screenshots/paper.png" width="420" alt="页屿纸张白主题">
  <img src="screenshots/search.png" width="420" alt="页屿全局搜索">
</p>

<p align="center">
  <img src="screenshots/settings.png" width="420" alt="页屿外观设置">
  <img src="screenshots/collapsed.png" width="320" alt="页屿折叠预览">
</p>

## 功能

- 始终置顶、系统托盘、随时隐藏
- 自由便签块：编辑、折叠摘要、删除和平滑拖动排序
- 关系图谱：节点拖动、直接连线、方向、强度、框选和自动排布
- 完整撤销/重做与跨页面搜索
- 烟熏黑、纸张白、毛玻璃和自定义壁纸
- 可调背景透明度，文字始终保持清晰
- 开机自动启动
- 窗口尺寸、位置、折叠状态自动保存
- 安装版与便携版
- 数据完全保存在本机

## 下载

### Windows EXE

从 GitHub Releases 获取最新 Windows 安装包：

[下载 PageIsle for Windows](https://github.com/coisaion/pageisle/releases/latest)

发布文件：

```text
PageIsle_0.1.0_x64-setup.exe
PageIsle_0.1.0_portable.zip
```

安装版会创建开始菜单入口。便携版解压后直接运行 `PageIsle.exe`，记录保存在程序旁的 `data` 目录。

### npm

```powershell
npm install -g https://github.com/coisaion/pageisle/releases/download/v0.1.0/pageisle-0.1.0.tgz
pageisle
```

[下载 npm tarball](https://github.com/coisaion/pageisle/releases/download/v0.1.0/pageisle-0.1.0.tgz)

## 使用方式

- 点击便签块右侧按钮进行折叠或删除
- 拖动便签块左侧手柄调整顺序
- 双击图谱节点文字编辑名称
- 从节点右侧连接点拖到另一个节点建立关系
- `Ctrl+Z` 撤销，`Ctrl+Y` 重做
- `Ctrl+K` 打开跨页面搜索
- 点击标题栏折叠按钮进入紧凑预览

## 数据与隐私

页屿不要求账号，不包含云端同步，也不会上传笔记内容。

- 安装版：数据保存在 Windows 应用数据目录
- 便携版：数据保存在 `PageIsle.exe` 旁的 `data` 目录
- 壁纸与页面内容均保存在本地

## 从源码运行

### 环境要求

- Windows 11
- Node.js
- Rust MSVC toolchain
- Visual Studio C++ Build Tools
- Microsoft Edge WebView2 Runtime

### 开发

```powershell
npm install
npm run dev
```

### 构建安装包

```powershell
npm run build
```

安装包输出到：

```text
src-tauri/target/release/bundle/nsis/
```

### 构建便携版

```powershell
npm run build:portable
```

便携版输出到：

```text
dist-portable/PageIsle/
```

## 项目结构

```text
frontend/              桌面界面
src-tauri/             Rust / Tauri 原生能力
  src/lib.rs           窗口、托盘、数据与开机启动
scripts/               构建、便携版与开发脚本
screenshots/           README 界面截图
app-icon.png           原始应用图标
```

## 技术栈

Tauri 2、Rust、HTML、CSS、JavaScript、NSIS。

## 当前限制

- 仅支持 Windows
- 安装包尚未代码签名，Windows SmartScreen 可能显示“未知发布者”
- 暂不支持云同步和多设备同步

## Roadmap

- 数据导入、导出与自动备份
- 全局唤起快捷键
- 自动更新
- 代码签名
- 更完整的图谱能力

## License

项目尚未声明开源许可证。添加 `LICENSE` 文件前，默认保留所有权利。
