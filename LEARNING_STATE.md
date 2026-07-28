# LEARNING_STATE.md

> **Mini Rathole From Scratch - 项目状态文件（Single Source of Truth）**
>
> 本文件是整个项目唯一的状态来源（SSOT）。
>
> 它用于记录当前项目的真实开发状态，而不是教程或 AI Prompt。
>
> 每次开始新的学习之前，请优先阅读本文件，再结合最新代码和 Git Commit 继续开发。

---

# 项目基本信息

## 项目名称

Mini Rathole From Scratch

---

## 当前版本（Current Version）

```text
v0.1.0
```

---

## 当前阶段（Current Phase）

```text
Phase 1：Rust 网络基础
```

---

## 当前课程（Current Lesson）

```text
02_tokio_runtime
```

---

## 最新 Commit（Latest Commit）

```text
lesson01:init workspace Completed
```

---

# Project Checkpoint

> 每次开始新的学习之前，仅需查看本章节即可快速恢复整个项目上下文。

| 项目 | 当前状态                         |
|------|------------------------------|
| Current Phase | Phase 1                      |
| Current Lesson | 02_tokio_runtime             |
| Current Version | v0.1.0                       |
| Latest Commit | lesson01:init workspace Completed |
| 最近完成 | 项目初始化                        |
| 当前目标 | tokio_runtime                |
| Architecture Status | ✅ Stable                     |
| Build Status | ⏳ Not Started                |
| Refactor Required | No                           |
| Open Issues | None                         |
| Next Lesson | 03_tcp_listener             |

---

# 当前完成情况（Progress）

## Phase 1：Rust 网络基础

| Lesson | Status   |
|----------|----------|
| 01_workspace | Completed     |
| 02_tokio_runtime | Developing  |
| 03_tcp_listener | Planning |
| 04_tcp_stream | Planning |
| 05_async_split | Planning |
| 06_config | Planning |
| 07_echo_server | Planning |

---

## Phase 2：控制连接

| Lesson | Status |
|----------|------------|
| 08_control_connection | Planning |
| 09_protocol | Planning |
| 10_heartbeat | Planning |
| 11_reconnect | Planning |
| 12_authentication | Planning |

---

## Phase 3：数据代理

| Lesson | Status |
|----------|------------|
| 13_tcp_proxy | Planning |
| 14_bidirectional_copy | Planning |
| 15_service_manager | Planning |
| 16_multi_service | Planning |
| 17_port_mapping | Planning |

---

## Phase 4：高级功能

| Lesson | Status |
|----------|------------|
| 18_udp_proxy | Planning |
| 19_tls | Planning |
| 20_hot_reload | Planning |
| 21_logging | Planning |
| 22_graceful_shutdown | Planning |
| 23_error_handling | Planning |
| 24_performance_optimization | Planning |

---

## Phase 5：架构复盘

| Lesson | Status |
|----------|------------|
| 25_compare_with_rathole | Planning |
| 26_architecture_review | Planning |
| 27_refactor_v2 | Planning |
| 28_engineering_summary | Planning |

---

# 当前模块状态（Module Status）

| Module | Status |
|----------|-------------|
| Workspace | Planning |
| Common | Planning |
| Server | Planning |
| Client | Planning |
| Config | Planning |
| Protocol | Planning |
| Control Channel | Planning |
| Heartbeat | Planning |
| Service Manager | Planning |
| TCP Proxy | Planning |
| UDP Proxy | Planning |
| TLS | Planning |
| Logger | Planning |
| Graceful Shutdown | Planning |

状态说明：

| 状态 | 含义 |
|------|------|
| Planning | 尚未开始 |
| Developing | 开发中 |
| Completed | 已完成 |
| Refactoring | 重构中 |
| Testing | 测试中 |

---

# 当前项目目录

```text
mini-rathole-from-scratch/

├── README.md
├── LEARNING_STATE.md
├── PROMPT.md
│
├── docs/
│   ├── 01_workspace.md
│   ├── 02_tokio_runtime.md
│   └── ...
│
├── diagrams/
│
├── configs/
│
├── examples/
│
├── crates/
│   ├── common/
│   ├── server/
│   └── client/
│
├── Cargo.toml
└── .gitignore
```

目录发生变化时，请同步更新。

---

# 当前系统架构

```text
             ┌──────────────┐
             │    Client    │
             └──────┬───────┘
                    │
          Control Connection
                    │
             ┌──────┴───────┐
             │    Server    │
             └──────────────┘
```

随着项目推进，请持续更新本架构图。

---

# 当前技术栈

| 分类 | 当前方案 |
|------|----------|
| Language | Rust Stable |
| Workspace | Cargo Workspace |
| Async Runtime | Tokio（计划） |
| Network | TCP |
| Protocol | Binary Protocol（计划） |
| Config | TOML（计划） |
| Logger | tracing（计划） |
| Error Handling | anyhow + thiserror（计划） |

---

# 当前设计原则（Design Philosophy）

整个项目始终坚持以下设计原则：

- 理解优先，而不是复制源码。
- 每个模块都必须知道为什么存在。
- 一个模块只负责一个职责。
- 高内聚，低耦合。
- 架构优先于功能。
- 先保证正确，再优化性能。
- 每次只学习一个核心知识点。
- 每个设计都应该能够解释为什么这样设计。
- 每完成一个阶段，主动回顾架构是否需要重构。

---

# 当前待办事项（TODO）

```text
暂无
```

---

# 当前问题（Issues）

```text
暂无
```

---

# 下一课程（Next Lesson）

```text
02_tokio_runtime

学习目标：

- Tokio Runtime
- async / await
- #[tokio::main]
- 第一个异步 TCP Server
```

---

# 学习路线（Roadmap）

## Phase 1：Rust 网络基础

```text
01_workspace
02_tokio_runtime
03_tcp_listener
04_tcp_stream
05_async_split
06_config
07_echo_server
```

---

## Phase 2：控制连接

```text
08_control_connection
09_protocol
10_heartbeat
11_reconnect
12_authentication
```

---

## Phase 3：数据代理

```text
13_tcp_proxy
14_bidirectional_copy
15_service_manager
16_multi_service
17_port_mapping
```

---

## Phase 4：高级功能

```text
18_udp_proxy
19_tls
20_hot_reload
21_logging
22_graceful_shutdown
23_error_handling
24_performance_optimization
```

---

## Phase 5：架构复盘

```text
25_compare_with_rathole
26_architecture_review
27_refactor_v2
28_engineering_summary
```

---

# 项目里程碑（Milestones）

| Milestone | 目标 |
|------------|---------------------------|
| Milestone 1 | 完成 Rust Workspace |
| Milestone 2 | 完成 TCP 网络通信 |
| Milestone 3 | 完成控制连接 |
| Milestone 4 | 完成 TCP Proxy |
| Milestone 5 | 完成 UDP + TLS |
| Milestone 6 | 完成 Mini Rathole V1 |
| Milestone 7 | 官方源码分析 |
| Milestone 8 | 架构优化与总结 |

---

# 学习成果（Deliverables）

项目最终应包含：

- 完整 Rust Workspace
- 完整 Git Commit History
- 每日课程文档（docs/*.md）
- 架构设计文档
- 完整 Mini Rathole 实现
- 官方源码分析
- Rust 网络编程教程

---

# 文件职责

| 文件 | 用途 | 更新频率 |
|------|------|----------|
| README.md | 项目介绍 | 极少修改 |
| LEARNING_STATE.md | 项目状态 | 每次学习结束后更新 |
| PROMPT.md | AI 协作规范 | 基本不修改 |
| docs/*.md | 每日课程 | 持续新增 |

---

> **维护原则**
>
> - README.md 负责介绍项目。
> - LEARNING_STATE.md 负责描述项目当前状态。
> - PROMPT.md 负责规范 AI 的协作方式。
> - docs/ 负责沉淀每天的学习内容。
>
> **LEARNING_STATE.md 永远是整个项目的唯一真实状态来源（SSOT）。**

