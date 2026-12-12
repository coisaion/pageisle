<p align="center">
  <img src="./app-icon.png" width="88" alt="PageIsle 石墨星图图标">
</p>

<h1 align="center">页屿 · PageIsle</h1>

<p align="center">
  <strong>让临时信息停留在视线边缘，而不打断你正在做的事。</strong>
</p>

<p align="center">
  一块轻量、始终置顶、随手可写、随时收起的 Windows 桌面便签。
</p>

<p align="center">
  <a href="https://github.com/coisaion/pageisle/releases/latest">
    <img alt="Windows EXE" src="https://img.shields.io/badge/Windows-EXE-191919?style=for-the-badge&logo=windows11&logoColor=white">
  </a>
  <a href="https://github.com/coisaion/pageisle/releases/latest">
    <img alt="npm package" src="https://img.shields.io/badge/npm-tarball-CB3837?style=for-the-badge&logo=npm&logoColor=white">
  </a>
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white">
  <img alt="Local first" src="https://img.shields.io/badge/local--first-private-7C9387?style=for-the-badge">
</p>

> 页屿不是资料库，而是一块留在桌面上的临时工作区。
>
> 把还没整理好的观察、线索和想法先放在这里，然后继续手上的事情。

## 界面预览

<table align="center">
  <tr>
    <td align="center" width="50%">
      <img src="./screenshots/notes.png" width="270" alt="页屿便签页面">
      <br>
      <sub>轻量便签，随手记录与折叠</sub>
    </td>
    <td align="center" width="50%">
      <img src="./screenshots/graph.png" width="270" alt="页屿关系图谱">
      <br>
      <sub>关系图谱，把零散信息连接起来</sub>
    </td>
  </tr>
</table>

<details>
<summary><strong>查看更多界面</strong></summary>
<br>

<table align="center">
  <tr>
    <td align="center" width="50%">
      <img src="./screenshots/settings.png" width="250" alt="页屿外观设置">
      <br>
      <sub>主题、材质、强调色与全局字号</sub>
    </td>
    <td align="center" width="50%">
      <img src="./screenshots/paper.png" width="250" alt="页屿纸张白主题">
      <br>
      <sub>纸张白外观</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="./screenshots/search.png" width="250" alt="页屿跨页面搜索">
      <br>
      <sub>跨页面快速搜索</sub>
    </td>
    <td align="center" width="50%">
      <img src="./screenshots/onboarding.png" width="250" alt="页屿首次启动引导">
      <br>
      <sub>无预置内容，从第一条便签开始</sub>
    </td>
  </tr>
  <tr>
    <td align="center" colspan="2">
      <img src="./screenshots/collapsed.png" width="280" alt="页屿折叠预览">
      <br>
      <sub>收起后仍保留最近内容摘要</sub>
    </td>
  </tr>
</table>
</details>

## 为什么是页屿

大多数笔记工具擅长整理，却不一定适合在事情发生的瞬间快速记录。

页屿把记录路径压缩成一个始终在场的小窗口：**打开、写下、收起，然后继续。**

## 核心能力

| 记录 | 连接 | 保持在场 |
| --- | --- | --- |
| 自由便签块，支持编辑、折叠摘要、删除与流畅拖动排序 | 节点拖动、直接连线、方向、强度和自动排布 | 始终置顶、系统托盘、随时隐藏 |
| 页面内搜索与完整撤销、重做 | 框选、多节点移动与关系编辑 | 标题栏折叠后显示最近内容 |
| 创建时间显示与全局字体缩放 | 节点和关系文字同步缩放 | 尺寸、位置与折叠状态自动保存 |

## 外观

- 烟熏黑、纸张白与自定义壁纸
- 雾青、冷灰蓝两套强调色
- 实色与毛玻璃材质
- 背景透明度独立调节，文字始终保持清晰
- `10–18px` 全局字号，拖动滑块即时预览

## 下载

### Windows

前往 [最新 Releases](https://github.com/coisaion/pageisle/releases/latest) 获取：

```text
PageIsle_x.y.z_x64-setup.exe
PageIsle_x.y.z_portable.zip
```

- **安装版**：创建开始菜单入口，数据保存在 Windows 应用数据目录。
- **便携版**：解压后直接运行 `PageIsle.exe`，数据保存在程序旁的 `data` 目录。

### npm

从 [Releases](https://github.com/coisaion/pageisle/releases/latest) 下载对应的 `pageisle-x.y.z.tgz`，然后执行：

```powershell
npm install -g .\pageisle-x.y.z.tgz
pageisle
```

## 快速上手

- 点击“新建便签块”开始记录
- 拖动便签左侧手柄调整顺序
- 点击便签右侧按钮折叠或删除
- 双击图谱节点文字编辑名称
- 从节点右侧连接点拖到另一个节点建立关系
- `Ctrl+Z` 撤销，`Ctrl+Y` 重做
- `Ctrl+K` 打开跨页面搜索
- 点击标题栏折叠按钮进入紧凑预览

## 数据与隐私

页屿不要求账号，不包含云端同步，也不会上传笔记内容。

- 安装版：数据保存在 Windows 应用数据目录
- 便携版：数据保存在 `PageIsle.exe` 旁的 `data` 目录
- 壁纸、页面内容和关系数据均只保存在本机

## 从源码运行

<details>
<summary>环境要求、开发与构建命令</summary>
<br>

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

输出到 `src-tauri/target/release/bundle/nsis/`。

### 构建便携版

```powershell
npm run build:portable
```

输出到 `dist-portable/PageIsle/`。
</details>

## 项目结构

```text
frontend/              单文件桌面界面
src-tauri/             Rust / Tauri 原生能力
  src/lib.rs           窗口、托盘、图标与持久化
scripts/               构建和开发脚本
screenshots/           README 页面预览
app-icon-source.svg    石墨星图矢量源
app-icon.png           README 与应用图标
```

**技术栈：** Tauri 2 · Rust · HTML · CSS · JavaScript · NSIS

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
