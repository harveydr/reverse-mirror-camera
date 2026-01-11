# Mirror - 镜像摄像头应用

Mirror是一款基于Tauri和Vue.js开发的轻量级镜像摄像头应用，提供简洁的拍照、相册管理和镜像切换功能。

## 功能特性

- 📷 **实时摄像头预览**：支持高清晰度摄像头实时预览
- 🔄 **镜像切换**：一键切换镜像/非镜像模式
- 📸 **拍照功能**：快速拍摄照片并自动保存到本地
- 🖼️ **相册管理**：查看和管理拍摄的照片
- ⌨️ **快捷键支持**：空格键拍照，ESC键退出全屏
- 📱 **响应式设计**：适配不同屏幕尺寸
- 🖥️ **全屏模式**：沉浸式摄像头体验

## 技术栈

- **前端框架**：Vue.js 3
- **构建工具**：Vite
- **跨平台框架**：Tauri
- **语言**：JavaScript / Rust
- **UI组件**：原生HTML/CSS (无第三方UI库)

## 安装与运行

### 环境要求

- Node.js >= 18.x
- npm或pnpm
- Rust (用于Tauri开发)
- Xcode (仅iOS开发)

### 安装依赖

```bash
# 使用pnpm (推荐)
pnpm install

# 或使用npm
npm install
```

### 运行开发版本

```bash
# 网页版开发模式
pnpm dev

# Tauri桌面应用开发模式
pnpm tauri dev
```

### 构建生产版本

```bash
# 构建网页版
pnpm build

# 构建桌面应用
pnpm tauri build
```

## 使用说明

1. **启动应用**：运行开发或生产版本后，应用会自动请求摄像头权限
2. **拍照**：点击中央的拍照按钮或按下空格键拍摄照片
3. **镜像切换**：点击右侧的镜像图标切换镜像/非镜像模式
4. **查看相册**：点击左侧的相册按钮查看已拍摄的照片
5. **全屏模式**：点击右上角的全屏按钮进入/退出全屏
6. **退出相册**：点击相册界面的关闭按钮或背景区域

## 项目结构

```
├── src/                    # 前端源代码
│   ├── App.vue             # 主应用组件
│   ├── main.js             # 应用入口
│   └── assets/             # 静态资源
├── src-tauri/              # Tauri配置和Rust代码
│   ├── src/                # Rust源代码
│   ├── tauri.conf.json     # Tauri配置文件
│   ├── Cargo.toml          # Rust依赖配置
│   └── icons/              # 应用图标
├── public/                 # 公共资源
├── index.html              # HTML入口文件
├── package.json            # 前端依赖配置
├── vite.config.js          # Vite配置
└── README.md               # 项目说明文档
```

## 配置说明

### Tauri配置 (`src-tauri/tauri.conf.json`)

- **应用名称**：通过`productName`设置
- **窗口配置**：在`app.windows`中设置窗口标题、大小等
- **安全策略**：在`app.security.csp`中配置内容安全策略
- **图标设置**：在`bundle.icon`中指定应用图标路径

### 摄像头权限

应用需要摄像头权限才能正常工作，首次启动时会自动请求权限。

## 跨平台支持

### 桌面平台

- **Windows**：通过Tauri构建.exe安装包
- **macOS**：通过Tauri构建.dmg安装包
- **Linux**：通过Tauri构建.appimage或.deb安装包

### iOS平台

```bash
# 列出可用的iOS模拟器
xcrun simctl list devices

# 运行iOS开发版本 (自动选择iPhone 17模拟器)
echo 7 | pnpm tauri ios dev
```

### 网页版

```bash
# 构建网页版
pnpm build

# 预览网页版
pnpm preview
```

## 常见问题

### 1. 未检测到摄像头

- 确保摄像头已连接并正常工作
- 检查系统设置中是否已授予应用摄像头权限
- 尝试点击"重试"按钮重新检测摄像头

### 2. 照片无法预览

- 确保Tauri配置中的CSP允许data:协议：`img-src 'self' data:`

### 3. 镜像功能不工作

- 确保摄像头驱动支持镜像功能
- 尝试重新启动应用

## 快捷键

| 快捷键 | 功能 |
|--------|------|
| 空格键 | 拍照 |
| ESC | 退出全屏 |

## 开发说明

### 调试

- 前端调试：使用浏览器开发者工具
- Tauri调试：使用Rust调试器或Tauri日志

### 日志

应用在关键操作处会输出调试日志，可通过浏览器控制台查看。

## 许可证

MIT License

## 贡献

欢迎提交Issue和Pull Request！

## 联系方式

如有问题或建议，请通过以下方式联系：
- Email: [请替换为实际邮箱地址]
- GitHub: [请替换为实际GitHub仓库地址]

---

© 2025 Mirror App. All rights reserved.