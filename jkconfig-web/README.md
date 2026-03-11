# jkconfig-web

基于 Web UI 的配置编辑器，使用 JSON Schema 驱动的表单生成。

## 功能特性

- 🌐 纯 Web UI 界面，基于 React + Material UI
- 📝 JSON Schema 驱动的动态表单生成
- 💾 支持 TOML 和 JSON 配置文件
- 🔒 单个二进制文件，内置嵌入的前端资源
- 🤖 **自动前端构建** - `build.rs` 自动执行 npm 构建
- 🚀 RESTful API 设计

## 与 jkconfig 的区别

| 特性 | jkconfig | jkconfig-web |
|------|----------|--------------|
| UI 框架 | Cursive TUI | React + Material UI |
| 运行模式 | 终端 TUI / Web | 纯 Web |
| 前端资源 | 外部文件 | rust-embed 嵌入 |
| 前端构建 | 手动 | 自动 (build.rs) |
| 主要用途 | 终端环境 | Web 浏览器 |

## 快速开始

### 一键构建（推荐）

```bash
# build.rs 会自动执行 npm install && npm run build
cargo build -p jkconfig-web
```

> **注意**: 首次构建需要安装 Node.js 和 npm。构建过程会自动：
> 1. 检测前端源文件变化
> 2. 执行 `npm ci` 安装依赖
> 3. 执行 `npm run build` 构建前端
> 4. 嵌入构建产物到二进制文件

### 跳过前端构建

如果已有前端资源或想加快构建速度：

```bash
SKIP_FRONTEND=1 cargo build -p jkconfig-web
```

### 手动构建前端（开发时）

```bash
cd web
npm install
npm run build
cd ..
cargo build -p jkconfig-web
```

## 运行

```bash
# 使用默认配置
cargo run -p jkconfig-web

# 指定配置文件
cargo run -p jkconfig-web -- --config my-config.toml --schema my-schema.json

# 指定端口
cargo run -p jkconfig-web -- --port 8080
```

启动后访问 `http://localhost:3000`

## 前端开发模式

开发时可使用 Vite 开发服务器：

```bash
cd web
npm run dev
```

后端开发时可跳过前端构建：

```bash
SKIP_FRONTEND=1 cargo run -p jkconfig-web
```

## API 端点

| 端点 | 方法 | 描述 |
|------|------|------|
| `/` | GET | 返回 SPA 主页 |
| `/api/config` | GET | 获取当前配置 |
| `/api/config` | POST | 更新配置（内存） |
| `/api/config/save` | POST | 保存配置到文件 |
| `/api/schema` | GET | 获取 JSON Schema |
| `/api/health` | GET | 健康检查 |
| `/assets/*` | GET | 静态资源 |

## 配置文件格式

### TOML 示例

```toml
[database]
host = "localhost"
port = 5432
name = "mydb"

[server]
host = "0.0.0.0"
port = 8080
```

### Schema 示例

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "应用配置",
  "type": "object",
  "properties": {
    "database": {
      "type": "object",
      "title": "数据库配置",
      "properties": {
        "host": { "type": "string", "default": "localhost" },
        "port": { "type": "integer", "default": 5432 }
      }
    }
  }
}
```

## 环境变量

| 变量 | 描述 |
|------|------|
| `SKIP_FRONTEND` | 跳过前端构建，使用现有资源 |

## 许可证

MIT OR Apache-2.0
