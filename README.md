# Mirror - 镜像摄像头应用

Mirror是一款基于Tauri和Vue.js开发的轻量级镜像摄像头应用，提供简洁的拍照、相册管理和镜像切换功能。设计初衷是为用户提供一个纯净、高效的摄像头使用体验，适用于视频会议、在线教学、自拍等多种场景。

## ✨ 功能特性

### 核心功能
- 📷 **实时摄像头预览**：支持高清晰度摄像头实时预览，自动适配摄像头分辨率
- 🔄 **镜像切换**：一键切换镜像/非镜像模式，满足不同场景需求
- 📸 **拍照功能**：快速拍摄照片并自动保存到本地指定目录
- 🖼️ **相册管理**：直观的相册界面，支持查看、删除和预览拍摄的照片
- ⌨️ **快捷键支持**：提供常用快捷键，提升操作效率
- 🖥️ **全屏模式**：沉浸式摄像头体验，隐藏所有UI元素

### 附加功能
- 🌓 **深色模式**：自动适配系统主题，支持手动切换
- 🎨 **简洁UI设计**：无干扰的纯净界面，专注于摄像头内容
- � **隐私保护**：仅在使用时访问摄像头，无后台运行
- 💾 **自动保存**：照片自动保存到本地，支持自定义保存路径
- 🔍 **照片预览**：支持放大查看照片细节

## 🛠️ 技术栈

| 类别 | 技术 | 版本 |
|------|------|------|
| 前端框架 | Vue.js | 3.x |
| 构建工具 | Vite | 5.x |
| 跨平台框架 | Tauri | 2.x |
| 后端语言 | Rust | 1.75+ |
| 前端语言 | JavaScript | ES2020+ |
| UI组件 | 原生HTML/CSS | - |

## 📦 安装与运行

### 环境要求

| 平台 | 环境要求 |
|------|----------|
| 通用 | Node.js >= 18.x, npm/pnpm, Rust >= 1.75 |
| Windows | Visual Studio 2022 (Build Tools) |
| macOS | Xcode 15+ |
| Linux | GCC >= 11, pkg-config, libwebkit2gtk-4.1-dev |

### 安装依赖

```bash
# 使用pnpm (推荐，速度更快)
pnpm install

# 或使用npm
npm install
```

### 运行开发版本

#### 网页版
```bash
pnpm dev
# 访问 http://localhost:5173
```

#### 桌面应用
```bash
# Windows/macOS/Linux
pnpm tauri dev
```

#### iOS (仅macOS)
```bash
# 列出可用的iOS模拟器
xcrun simctl list devices

# 运行iOS开发版本
pnpm tauri ios dev
```

### 构建生产版本

#### 网页版
```bash
# 构建网页版
pnpm build

# 预览生产构建
pnpm preview
```

#### 桌面应用
```bash
# 构建当前平台版本
pnpm tauri build

# 指定目标平台构建
# Windows
pnpm tauri build --target x86_64-pc-windows-msvc
# macOS
pnpm tauri build --target aarch64-apple-darwin
# Linux
pnpm tauri build --target x86_64-unknown-linux-gnu
```

#### iOS (仅macOS)
```bash
pnpm tauri ios build
```

## 📖 使用说明

### 基本操作
1. **启动应用**：运行应用后，系统会自动请求摄像头权限
2. **拍照**：点击中央的拍照按钮或按下`空格键`拍摄照片
3. **镜像切换**：点击右侧的镜像图标切换镜像/非镜像模式
4. **查看相册**：点击左侧的相册按钮打开相册界面
5. **全屏模式**：点击右上角的全屏按钮或按下`F11`进入/退出全屏
6. **退出相册**：点击相册界面的关闭按钮或点击背景区域
7. **删除照片**：在相册中点击照片右下角的删除按钮

### 高级功能
- **自定义保存路径**：在设置中修改照片保存位置
- **分辨率调整**：支持手动选择摄像头分辨率
- **帧率控制**：根据设备性能调整摄像头帧率

## 📁 项目结构

```
├── src/                    # 前端源代码
│   ├── App.vue             # 主应用组件，包含核心逻辑
│   ├── main.js             # 应用入口，初始化Vue和Tauri
│   ├── assets/             # 静态资源 (图标、样式等)
│   ├── components/         # 可复用组件
│   │   ├── CameraView.vue  # 摄像头预览组件
│   │   ├── PhotoAlbum.vue  # 相册组件
│   │   └── ControlPanel.vue # 控制面板组件
│   └── utils/              # 工具函数
│       ├── camera.js       # 摄像头相关工具
│       └── file.js         # 文件操作工具
├── src-tauri/              # Tauri配置和Rust代码
│   ├── src/                # Rust源代码
│   │   ├── main.rs         # Rust入口文件
│   │   ├── commands.rs     # Tauri命令定义
│   │   └── utils/          # Rust工具函数
│   ├── tauri.conf.json     # Tauri配置文件
│   ├── Cargo.toml          # Rust依赖配置
│   └── icons/              # 应用图标 (不同尺寸)
├── public/                 # 公共资源
├── index.html              # HTML入口文件
├── package.json            # 前端依赖配置
├── vite.config.js          # Vite配置
└── README.md               # 项目说明文档
```

## ⚙️ 配置说明

### Tauri配置 (`src-tauri/tauri.conf.json`)

| 配置项 | 说明 | 默认值 |
|--------|------|--------|
| `productName` | 应用名称 | Mirror |
| `app.windows.title` | 窗口标题 | Mirror |
| `app.windows.width` | 窗口宽度 | 800 |
| `app.windows.height` | 窗口高度 | 600 |
| `app.security.csp` | 内容安全策略 | 限制外部资源加载 |
| `bundle.identifier` | 应用唯一标识 | com.mirror.app |

### 摄像头配置

应用支持通过URL参数配置摄像头：
- `?deviceId=xxx`：指定使用的摄像头设备ID
- `?mirror=true`：默认开启镜像模式
- `?resolution=1920x1080`：指定摄像头分辨率

## 🖥️ 跨平台支持

### 支持平台

| 平台 | 支持程度 | 构建命令 |
|------|----------|----------|
| Windows | ✅ 完全支持 | `pnpm tauri build` |
| macOS | ✅ 完全支持 | `pnpm tauri build` |
| Linux | ✅ 完全支持 | `pnpm tauri build` |
| iOS | ✅ 支持开发 | `pnpm tauri ios dev` |
| Web | ✅ 支持 | `pnpm build` |

### 平台特有说明

#### Windows
- 支持Windows 10/11
- 构建产物：`.exe` 安装包
- 需要管理员权限安装

#### macOS
- 支持macOS 13+ (Ventura)
- 构建产物：`.dmg` 安装包
- 需要Xcode签名

#### Linux
- 支持Ubuntu 22.04+, Fedora 38+
- 构建产物：`.appimage` 或 `.deb` 包
- 需要安装依赖库

#### iOS
- 支持iOS 16+
- 仅支持开发模式，需要Apple开发者账号

## 🤔 常见问题

### 1. 未检测到摄像头
- **解决方案**：
  - 确保摄像头已正确连接并开启
  - 检查系统设置中是否已授予应用摄像头权限
  - 尝试关闭其他占用摄像头的应用
  - 点击应用内的"重试"按钮重新检测

### 2. 摄像头画面卡顿
- **解决方案**：
  - 降低摄像头分辨率
  - 关闭其他占用系统资源的应用
  - 更新摄像头驱动程序
  - 检查USB连接线是否松动

### 3. 照片无法保存
- **解决方案**：
  - 检查应用是否有文件系统写入权限
  - 确保保存路径存在且可写
  - 检查磁盘空间是否充足

### 4. 镜像功能不工作
- **解决方案**：
  - 确保摄像头驱动支持镜像功能
  - 尝试重新启动应用
  - 检查Tauri版本是否兼容

### 5. 应用崩溃
- **解决方案**：
  - 更新到最新版本
  - 检查系统是否满足最低要求
  - 查看日志文件获取详细错误信息

## ⌨️ 快捷键

| 快捷键 | 功能 |
|--------|------|
| `空格键` | 拍摄照片 |
| `F11` | 切换全屏模式 |
| `ESC` | 退出全屏 / 关闭相册 |
| `M` | 切换镜像模式 |
| `A` | 打开/关闭相册 |
| `D` | 删除当前选中的照片 |

## 🚀 开发说明

### 开发流程

1. **克隆仓库**：`git clone <仓库地址>`
2. **安装依赖**：`pnpm install`
3. **运行开发版**：`pnpm tauri dev`
4. **编写代码**：遵循项目代码规范
5. **测试**：确保功能正常
6. **提交代码**：创建分支并提交PR

### 代码规范

- 前端：遵循Vue 3 Composition API规范
- Rust：遵循Rust官方代码规范
- 提交信息：使用Conventional Commits规范

### 调试技巧

- **前端调试**：使用浏览器开发者工具 (F12)
- **Rust调试**：使用VS Code的Rust扩展或GDB
- **Tauri日志**：在应用中使用`console.log()`，日志会输出到终端

### 测试

```bash
# 运行前端测试
pnpm test

# 运行Rust测试
cd src-tauri && cargo test
```

## 📝 许可证

MIT License - 详见 [LICENSE](LICENSE) 文件

## 🤝 贡献指南

欢迎大家参与项目贡献！以下是贡献流程：

1. **Fork** 本仓库
2. **创建特性分支**：`git checkout -b feature/AmazingFeature`
3. **提交更改**：`git commit -m 'Add some AmazingFeature'`
4. **推送到分支**：`git push origin feature/AmazingFeature`
5. **打开Pull Request**

### 贡献规范

- 确保代码符合项目代码规范
- 添加必要的测试用例
- 更新相关文档
- 提交信息清晰明了

## 📞 联系方式

如有问题或建议，欢迎通过以下方式联系：

- **GitHub Issues**：[提交Issue](https://github.com/yourusername/mirror/issues)
- **邮件**：contact@mirror.app
- **Discord**：[加入Discord社区](https://discord.gg/mirrorapp)

## 📄 更新日志

### v3.0.0 (2025-01-11)
- ✨ 全新设计的UI界面
- 📱 优化移动端适配
- 🔄 改进镜像切换算法
- 📸 提升拍照质量
- 🖼️ 重构相册功能
- 🚀 性能优化

### v2.0.0 (2024-10-05)
- 🎉 迁移到Tauri 2.0
- 🔒 增强隐私保护
- 💾 优化文件管理
- 🎨 改进UI设计

### v1.0.0 (2024-06-15)
- 🚀 初始版本发布
- 📷 基本拍照功能
- 🔄 镜像切换功能
- 🖼️ 简单相册管理

## 🙏 致谢

感谢所有为Mirror项目做出贡献的开发者和用户！

---

© 2025 Mirror App. All rights reserved.