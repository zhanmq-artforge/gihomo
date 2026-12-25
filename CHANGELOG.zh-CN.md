# 更新日志 (Changelog)

本项目的每一次重要变更与版本发布均会记录在此文件中。

格式参考自 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
并且本项目严格遵循 [语义化版本 (Semantic Versioning)](https://semver.org/lang/zh-CN/) 规范。

[English](CHANGELOG.md) | [简体中文](CHANGELOG.zh-CN.md)

---

## [1.4.0] - 2026-12-25

### 安全加固与内核生命周期
* **TUN 特权辅助程序加固 ([#11](https://github.com/zhanmq-artforge/gihomo/issues/11), [#21](https://github.com/zhanmq-artforge/gihomo/pull/21))**：以直传 argv 的 `pkexec` + `gihomo-tun-helper` 替代 shell 字符串拼接，并收敛 Polkit 动作与规则至最小权限。
* **内核监督与日志读取保护 ([#12](https://github.com/zhanmq-artforge/gihomo/issues/12), [#21](https://github.com/zhanmq-artforge/gihomo/pull/21))**：新增基于管道 EOF 的 `--supervise-kernel` 监督模式与 `pid:starttime` 进程身份校验，并采用有界末尾寻道读取日志。
* **本地 DNS 监听收敛 ([#13](https://github.com/zhanmq-artforge/gihomo/issues/13), [#21](https://github.com/zhanmq-artforge/gihomo/pull/21))**：将内嵌 Mihomo DNS 监听器绑定限制为 `127.0.0.1:1053`。

### 桌面集成、系统代理与托盘
* **事件驱动系统代理 ([#13](https://github.com/zhanmq-artforge/gihomo/issues/13), [#22](https://github.com/zhanmq-artforge/gihomo/pull/22))**：改为基于 `glib::MainLoop` 的事件驱动 GNOME 系统代理同步，支持退出时还原快照与 `ignore-hosts` 合并。
* **SNI 系统托盘健壮性 ([#15](https://github.com/zhanmq-artforge/gihomo/issues/15), [#22](https://github.com/zhanmq-artforge/gihomo/pull/22))**：增加 `StatusNotifierWatcher` D-Bus 监听、无托盘环境下的优雅退出兜底、错误图标修复以及基于可执行文件路径的图标解析。

### 配置架构、日志级别与国际化
* **原子写入与配置单一事实源 ([#14](https://github.com/zhanmq-artforge/gihomo/issues/14), [#24](https://github.com/zhanmq-artforge/gihomo/pull/24), [#26](https://github.com/zhanmq-artforge/gihomo/pull/26))**：在存储、控制密钥（`0o600`）、`config.json` 与自启动文件中统一使用同目录临时文件 + `sync_all` + `rename` 原子写入；将 `gschema.xml` 精确收敛为窗口几何状态并在关闭/隐藏/unmap 时持久化；HTTP `USER_AGENT` 版本改为引用 `env!("CARGO_PKG_VERSION")`。
* **可配置端口与自定义内核路径 ([#14](https://github.com/zhanmq-artforge/gihomo/issues/14), [#24](https://github.com/zhanmq-artforge/gihomo/pull/24), [#26](https://github.com/zhanmq-artforge/gihomo/pull/26))**：新增 `mixed-port` 与 `controller-port` 的 `AdwSpinRow` 编辑与应用（含冲突校验与内核重启），并支持浏览/重置自定义 Mihomo 二进制路径及刷新 TUN 权限状态。
* **Release 默认日志级别与锁收敛 ([#18](https://github.com/zhanmq-artforge/gihomo/issues/18), [#24](https://github.com/zhanmq-artforge/gihomo/pull/24))**：release 构建默认日志级别收敛为 `info`（依赖为 `warn`，仍遵循 `RUST_LOG`）；在所有 `i18n.rs` setter 中缩小 `I18N` 写锁持有范围，同时完整保留零重启中英即时热切换能力。

### GNOME HIG 与无障碍
* **Libadwaita / GNOME HIG ([#16](https://github.com/zhanmq-artforge/gihomo/issues/16), [#25](https://github.com/zhanmq-artforge/gihomo/pull/25))**：新增 `AdwAboutDialog`、侧栏 `HeaderBar` 主菜单（`F10`）、全局 `GAction` 与 `GtkShortcutsWindow`（`Ctrl+Q`、`Ctrl+W`、`Ctrl+,`、`Ctrl+F`、`Ctrl+R`、`Ctrl+?`），以 `gtk4::FileLauncher` 替换 `launch_default_for_uri`，并将日志导出改为异步 `gtk4::FileDialog::save()`。
* **GTK4 无障碍语义 ([#17](https://github.com/zhanmq-artforge/gihomo/issues/17), [#25](https://github.com/zhanmq-artforge/gihomo/pull/25))**：为所有纯图标按钮补齐随语言同步的 `accessible::Property::Label`，为状态徽章、流量读数与进度条添加 `LabelledBy`/`Description`，并为侧栏分隔线设置 `AccessibleRole::Separator`。

### 打包、元数据与 CI
* **打包与桌面元数据规范化 ([#19](https://github.com/zhanmq-artforge/gihomo/issues/19), [#21](https://github.com/zhanmq-artforge/gihomo/pull/21), [#23](https://github.com/zhanmq-artforge/gihomo/pull/23))**：MSRV 提升至 `1.80`，补齐 RPM `%caps` 与 `%post` 钩子、Arch `gihomo.install`、带 `zh_CN`/`Keywords`/`StartMinimized` 动作的 `.desktop.in`、AppStream `<branding>`/`<recommends>`/`<requires>`，以及基于 `glib::KeyFile` 与原子写入的自启动管理。
* **CI 质量门禁与 Flatpak 清单 ([#20](https://github.com/zhanmq-artforge/gihomo/issues/20), [#23](https://github.com/zhanmq-artforge/gihomo/pull/23))**：新增严格 `shellcheck`、`scripts/check-metadata.sh`（版本、MSRV 与 Polkit XML 一致性校验）、`--strict --pedantic` AppStream 校验以及说明沙箱与 TUN 边界的 GNOME 47 Flatpak 清单。

## [1.3.3] - 2026-11-10

### 🪵 内核日志生命周期管理与滚动清理

#### ⏰ 基于时间的日志保留策略与自动滚动
* **多档位保留周期配置**：
  * 在 **设置 -> 运行日志** 中新增基于时间的日志保留策略：`2 小时`、`1 天`（默认值）、`3 天`、`7 天` 与 `不限制`；
  * 后台维护任务每 5 分钟以及内核启动时自动执行滚动维护，主动清理过期归档日志，彻底解决长期运行下日志无限膨胀问题。
* **50MB 单文件滚动与全局安全上限**：
  * 当活跃日志 `mihomo.log` 超过 50MB 时自动切分归档为带时间戳的文件，确保内核后台输出不中断；
  * 内置 500MB 全局安全上限兜底机制，即使设置为“不限制”，超大超旧归档文件也会被安全截断清理。

#### ⚡ 256KB 末尾寻道与一键清空
* **日志总占用展示与一键清空**：
  * 设置页清晰展示当前日志目录实际磁盘占用，并支持一键清空全部日志与快捷打开日志目录；
* **O(1) 恒定内存末尾寻道**：
  * 将日志读取从全文件读取改为末尾 256KB 寻道切片加载，彻底避免打开超大日志文件时的内存暴涨与界面假死。

### 🔔 通知流水线专项优化与防堆积工程化治理

#### 🚀 单例 Toast 打断调度与彻底杜绝队列堆积
* **新事件即时打断旧通知 (`dismiss()`)**：
  * 在主窗口通知监听机制中引入活动气泡追踪与主动 `dismiss()` 机制；
  * 彻底打破 Libadwaita 原生的 FIFO 线性排队阻塞逻辑，消除高频连续操作（如批量测速后紧接着更新订阅、重启内核、刷新节点）时底部消息持续排队数十秒的“鞭尸”现象，始终保持屏幕上仅展示最新的当前状态。
* **分级展示超时收敛**：
  * 将常规操作成功提示的展示时长从系统默认的 3~5 秒精简至轻快利落的 **2 秒** (`set_timeout(2)`)；
  * 瞬态过程通知仅保留 1 秒短窗口，错误异常保留 4 秒并置为高优先级。

#### 🛡️ 连续高频去重与源头无效通知降噪
* **1.5 秒滑动窗口防抖去重**：
  * 自动拦截 1.5 秒内连续收到的同内容重复通知，彻底杜绝快速连击按钮导致的连续弹窗。
* **订阅重新载入静默激活**：
  * 新增 `activate_subscription_silent` 静默激活通道，在更新活动订阅或导入首个订阅等内部重新合成场景下，消除先弹“已激活订阅”紧接着又弹“订阅更新完成”的冗余冲突提示。
* **单组测速去燥**：
  * 移除单策略组测速时的中间态瞬态 Toast，由按钮自身的即地禁用态提供反馈，仅保留测速完成的终态提示。

## [1.3.2] - 2026-11-10

### 🚀 全部节点并发测速去重与打包发布增强

#### ⚡ 最小策略组覆盖算法 (解决跨组重复测速)
* **并发测速跨组节点去重 ([#10](https://github.com/zhanmq-artforge/gihomo/issues/10))**：
  * 在 `gihomo-core` 中引入贪心集合覆盖算法 (`calculate_minimal_group_coverage`)，自动计算覆盖全部唯一真实代理节点的最小策略组集合；
  * 彻底解决多个策略组（如 `GLOBAL`、`节点选择`、`自动选择`、分流规则组等）包含相同节点时导致的重复测速风暴；
  * 自动剔除 `Direct`、`Reject`、`Selector`、`URLTest`、`Fallback` 等虚拟系统节点，仅对真实出站代理发起延迟检测；
  * 策略组较多的大型订阅全量测速耗时直降 80%~90%。

#### 🔔 通知与界面拓扑刷新收敛
* **单次生命周期通知与单次刷新**：
  * 取消逐个策略组弹出通知的刷屏现象，收敛为统一的起始提示（`"正在并发测试全部节点延迟 (共 X 个)..."`）与完成提示（`"全部 X 个节点测速完成"`）；
  * 代理视图拓扑拉取 (`fetch_proxies()`) 从原先每测完一个组刷新一次收敛为全部测速完成后单次刷新，杜绝界面连续重绘抖动与冗余 API 调用。

#### 📦 CI/CD 与自动化 RPM 包构建
* **GitHub Actions RPM 打包发布**：
  * 在 release 工作流中通过 `taiki-e/install-action` 集成 `cargo-generate-rpm`，支持 `x86_64` (amd64) 与 `aarch64` (arm64) 双架构 RPM 自动构建与上传；
  * 在 `Cargo.toml` 中配置 RPM 安装与卸载脚本钩子，自动化完成 GSettings 模式编译、桌面数据库更新、图标缓存更新以及 Mihomo 内核 `setcap` 特权授权。

## [1.3.1] - 2026-11-10

### ⚡ 内存常驻占用专项优化与主动堆内存回收

#### ⚡ 异步运行时线程池轻量化
* **Tokio 工作线程池收敛**：
  * 将 Tokio 多线程异步运行时工作线程数显式约束为 2（`worker_threads(2)`），彻底告别默认占用机器全核（16 线程）带来的额外开销；
  * 削减大量操作系统线程栈资源，并从根源上杜绝 Linux glibc 分配器因过多工作线程产生的独立分配区（Arena）碎片堆积。

#### 🧹 原生系统堆内存主动清理 (`malloc_trim`)
* **按需即时内存回收**：
  * 在基础设施层封装受控的 `trim_memory()` 系统调用，在 Linux (glibc) 环境下主动调用 `malloc_trim(0)`，强制将空闲堆内存归还给 Linux 内核；
  * **托盘隐藏即时回收**：当主窗口关闭或最小化隐藏至系统托盘时立即触发，使应用退至后台常驻时的物理内存大幅回落；
  * **日志清空即时回收**：在日志视图清空控制台历史条目后立即触发内存规整；
  * **后台低频静默心跳**：后台启动每 5 分钟执行一次的低频维护任务，周期性消除长时间运行产生的微小内存碎片。

#### 🚀 运算性能与微分配优化
* **URL 百分号解码零分配**：
  * 在解析订阅节点链接的 `%XX` 十六进制编码时，使用栈切片解码替代原本的临时 `format!` 字符串分配，实现纯零堆分配处理；
* **控制流守卫扁平化**：
  * 在开机自启、内核管理等模块中全面采用 `let ... else` 提前返回守卫，展平多层条件嵌套。

## [1.3.0] - 2026-11-09

### 🚀 VLESS 全特性解析与通用订阅标准化引擎

#### 🌐 核心协议解析增强
* **完整支持 VLESS 高级特性**：
  * **VLESS 加密套件**：全面支持 `encryption` 参数（包括后量子密码学 `mlkem768x25519plus` 及 `none` 等），映射生成 Mihomo 节点的 `encryption` 配置项。
  * **Reality 增强**：支持 `spx`（`spider-x`）爬虫路径参数，与 `pbk`（`public-key`）、`sid`（`short-id`）完整配合。
  * **SNI 多级回退**：SNI 字段支持在 `sni`、`servername` 与 `peer` 参数间自动回退。
  * **跳过证书校验**：支持 `insecure=1` 及 `allowInsecure=true` 映射为 `skip-cert-verify: true`。
  * **多传输层与 UDP 选项**：
    * 新增 `xhttp` / `splithttp` 传输协议解析（生成 `network: xhttp` 及 `xhttp-opts: { path, host, mode }`）。
    * 新增 `h2` / `http` 传输支持（生成 `network: h2` 及 `h2-opts`）。
    * 新增 TCP HTTP 伪装报头解析（`headerType=http` 映射生成 `tcp-opts.request`）。
    * 新增 `packetEncoding=xudp` 映射生成 `packet-encoding: xudp` 及 ALPN 列表解析。
* **RFC 3986 高健壮性 URL 解析**：
  * 在 URL 解析前主动剥离 `#` 锚点片段，彻底消除包含竖线 `|`、Emoji、中文及未转义空格导致的合法节点链接解析失败问题。
* **弹性 Base64 订阅源自适应解码**：
  * 批量链接与订阅源解析自动兼容标准 Base64、URL-Safe Base64 及末尾缺补位符（padding）格式。

#### 🔄 通用订阅内容标准化引擎
* **全格式自适应订阅管线 (`normalize_subscription_to_yaml`)**：
  * 新增通用订阅标准化处理器，无缝兼容标准 Clash YAML、Base64 编码节点源及纯文本分享链接，并自动拼装为合法的 Mihomo 运行配置。
  * 深度集成至远程订阅拉取、本地订阅导入、自动更新及编辑订阅等全流程。
* **机场多客户端兼容 User-Agent**：
  * 升级订阅请求 User-Agent 报头（`Elephant Network/v2.1.0 ClashMeta; Clash.Meta; mihomo; art.artforge.Gihomo/1.3.0`），确保各大机场下发全部节点与最新配置。

#### 🛡️ 架构与资源轻量化优化
* **零额外堆分配优化**：
  * 协议及传输层类型匹配全面采用 `eq_ignore_ascii_case()`，避免运行时多余的 `to_lowercase()` 字符串堆分配。
  * Map 检索消除无意义的 `Value::String` 临时构造，直接借用 `&str`。
  * 订阅回退逻辑改用 `unwrap_or(content)` 移交所有权，避免大文本多余克隆。
* **API 文档与契约严谨化**：
  * 为核心库所有返回 `Result` 的公开 API 补充规范的 `# Errors` 错误条件说明文档。
  * 为纯计算函数标注 `#[must_use]`。
* **工程质量验证**：
  * `cargo fmt --check` 全量通过。
  * `cargo clippy --all-targets -- -D warnings` 零告警通过。

## [1.2.0] - 2026-10-27

### ⚡ 节点测速图标重构与 Google Rust 规范全套工程落地

#### ⚡ 节点列表与全局测速体验优化
* **统一采用闪电（`thunderbolt-symbolic`）测速图标**：
  * **单节点测速**：由原先容易与数据传输混淆的 `network-transmit-receive-symbolic`（双向箭头）改为 GNOME 原生自带的标准闪电图标 `thunderbolt-symbolic`，与主流代理客户端习惯深度契合。
  * **全局并发测速**：顶部工具栏测速按钮同步升级为 `thunderbolt-symbolic`，彻底消除同图异义困扰。

#### 🛡️ Google Rust 风格指南（Google Rust Style Guide）落地
* **P0 优先级（安全、健壮性与错误处理）**：
  * **错误体系强化**：为 `CoreError`、`InfraError`、`AppError` 全面标注 `#[must_use]` 与 `#[non_exhaustive]`，并在模块与变体上补充完整 RustDoc 注释；将 `InfraError::DownloadFailed(u16, String)` 元组变体优化为具名字段 `{ status, message }`。
  * **解析层强类型错误迁移**：将 `gihomo-core` 解析模块中所有 7 个协议解析函数的返回类型由 `Result<T, String>` 重构为结构化 `Result<T, CoreError>`。
  * **并发锁毒化（Poisoning）防护**：针对全局多语言状态 `I18N: RwLock<I18nState>` 的所有读写访问封装安全恢复机制（`read_i18n()` / `write_i18n()`），杜绝因局部恐慌导致应用全局死锁崩溃。
* **P1 优先级（API 契约、类型设计与命名规范）**：
  * **接口演进保护**：为跨包导出的关键枚举与结构体（`SubscriptionSource`、`KernelStatus`、`RemoteSubscriptionDownload`）标注 `#[non_exhaustive]`，为 `KernelStatus` 显式实现标准 `Display` 特征。
  * **消除布尔盲区**：在托盘模块中将易混淆的布尔参数重构为状态枚举 `TrayIconState`（`Active` / `Idle` / `Offline`）。
  * **具名结构体返回**：将批量链接解析函数的匿名元组返回重构为具名结构体 `ParsedShareLinks`。
  * **标准 Getter 命名重构**：全面重命名 `InfraService`、`MihomoApiClient` 与 `AppService` 的 Getter，移除冗余的 `get_` 前缀（如 `subscriptions()`、`proxies()`、`kernel_version()`、`rules()` 等），严格遵循 Rust API 惯用命名准则。
* **P2 优先级（代码组织、模块清晰度与引用管理）**：
  * **废弃宽泛 prelude 与 glob 引用**：移除 `gihomo-ui` 的自定义 `prelude`，各模块及视图改为显式精准导入；统一使用 `i18n::tr(...)` 模块限定调用，避免短标识符命名冲突。
  * **消除硬编码与魔数**：为后台线程创建超时、窗口默认尺寸等提取显式常量。
* **P3 优先级（模块文档与算法微调）**：
  * **模块级文档**：为所有 4 个子 Crate 及核心模块补充 `//!` 级架构设计与职责说明文档。
  * **日志读取算法优化**：重构内核日志逆序抽取算法，避免无谓的中间 `Vec` 分配与多次反转。
  * **单元测试断言上下文**：为所有测试断言补充明确的失败排查说明。

## [1.1.1] - 2026-10-08

### 🎨 界面细节精细化与仪表盘交互优化

#### ⚡ 节点列表页面选择操作
* **节点选择按钮图标化**：将节点列表中原先的文字按钮（“选择”）改为 Libadwaita 原生扁平圆形图标按钮（`object-select-symbolic`，`["flat", "circular"]`），与左侧单节点测速图标按钮在几何轮廓与视觉风格上完全对齐，并配备悬浮 Tooltip 提示。

#### 📊 仪表盘布局与信息密度优化
* **分组描述改为悬停提示**：移除“快捷控制”、“流量统计”和“当前激活配置”三个卡片分组标题下方的静态文本标签，将说明文字迁移至鼠标悬停提示（Tooltip），大幅压缩纵向空白挤压，界面更为清爽干练。
* **活动订阅展示最后更新时间**：活动订阅标题下方不再展示与下拉框重复的“当前使用: <订阅名>”，而是直接展示该订阅的实际最后更新时间（`YYYY-MM-DD HH:MM:SS`），若尚未更新则显示“未更新”。
* **仪表盘一键刷新激活订阅**：移除下拉框左侧重复的绿色打勾胶囊标签，替换为专属的**【刷新订阅图标按钮】**（`view-refresh-symbolic`）与加载微动画（Spinner）。支持在仪表盘就地拉取更新当前激活的订阅，无需跳转至订阅管理页面。

## [1.1.0] - 2026-10-02

### 🚀 架构优化、单实例生命周期与 UI/UX 体验演进

#### 🛡️ GTK4 / GIO 单实例生命周期与后台常驻守护加固
* **D-Bus 单实例严谨控制与主次激活代理**：基于 `gio::Application::register` 实现原生 D-Bus 应用实例控制。当应用已在后台运行时，再次从应用菜单或终端启动的次实例会通过 D-Bus 激活主实例窗口，次实例不再初始化任何后台资源。
* **无损次实例退出保护**：彻底修复原先次实例退出时误调 `service.shutdown()` 进而导致主实例 Mihomo 内核被连带误杀的致命缺陷。次实例检测到自身为 remote 实例后优雅激活主实例并直接秒退，确保主实例后台进程与内核持续常驻。
* **确定性后台托盘与服务拉起机制**：将状态栏托盘 (`ksni`)、内核自启与订阅定时更新的启动收拢至 `GihomoApplication::start_background_tasks` 并引入幂等防护。主实例在注入 `AppService` 时即刻确定性拉起托盘，杜绝因 `startup()` 钩子时序导致的状态栏图标偶发丢失。
* **窗口与托盘双向状态实时同步**：主窗口实现 `MainWindow::resync_runtime_state()` 并绑定窗口显隐通知（`notify::visible`）与应用重激活事件。在托盘中切换订阅或模式后重新唤出主窗口时，仪表盘的内核状态、代理开关与当前订阅配置均能即时获取最新状态并刷新。
* **内核心跳检测与重载兜底策略**：解耦 WebSocket 流量管道断连与内核进程状态通知，避免重载时的短暂断流被误判为「内核已停止」；在切换订阅配置触发热重载失败时自动回退到内核进程级安全重启。

#### 🔔 系统托盘快捷切换订阅
* **托盘快捷切换订阅子菜单**：在状态栏托盘右键菜单中新增「切换订阅」专属子菜单，动态枚举用户所有已配置的订阅列表。
* **即时激活与打勾标识**：当前正在生效的活动订阅项自动显示勾选标记（`✓`），点击任意订阅项即可在后台即时完成配置合并、内核重载与节点更新，无需打开主窗口。
* **托盘 Tooltip 悬停显示当前订阅**：托盘悬浮 Tooltip 同步展示当前活动订阅名称（如 `系统代理: 运行中 | TUN 模式: 已停止 | 分流模式: rule | 当前订阅: 机场A`）。

#### 🧭 侧边栏导航依使用频次分层与 1px 细线视觉隔离
* **高频优先的三大梯队组织**：重排侧边栏项，按用户日常最高频心智与业务流组织为三大梯队：
  * **第一梯队（日常核心）**：仪表盘 $\to$ 节点代理 $\to$ 订阅管理（从第 6 位大幅前移至第 3 位，方便快速切换与更新机场）。
  * **第二梯队（监控排查）**：连接监控 $\to$ 分流规则 $\to$ 实时日志。
  * **第三梯队（系统通用）**：应用设置。
* **原生 1px 极简淡分割线**：在梯队之间引入基于 CSS 深度优化的 1 像素高半透明水平分割线，彻底抹除 GTK4 容器默认圆角外框，完全融入 GNOME 原生设计规范。

#### ⚡ 节点代理页自适应重排与交互革新
* **单节点独立测速**：在每个节点的操作栏前新增单节点专属测速图标按钮（`network-transmit-receive-symbolic`），支持快速单独探测特定节点延迟。
* **通栏自适应操作工具栏**：将搜索框、批量测速 `[⚡]` 与刷新 `[🔄]` 固定为专属独立行，搜索框随内容区等宽自适应拉伸（`hexpand: true`），与分流规则页设计达成 100% 统一，彻底消除拉伸窗口时的跳行顿挫。
* **策略组头部与节点行断点自适应下沉**：
  * **策略组卡片**：在窄屏断点（`≤ 560px`）下，将已选节点与延迟徽章下沉换行至策略组名称正下方（缩进 24px 精准对齐文字），长节点名自适应末尾省略截断，彻底解决 360px 宽度下右侧内容被挤压截断的 Bug。
  * **节点单行**：在窄屏下自动将节点类型 Badge 与延迟徽章换行展示于节点名下方。
* **卡片头部降噪与极简净化**：移除策略组卡片标题右侧突兀冗余的英文类型 Badge（`Selector` / `URLTest` / `Fallback`），将策略类型技术说明与中文翻译统一收纳在标题悬停 Tooltip 浮窗中。
* **全应用标准断点统一**：内容视口自适应阈值严格规范统一为 `max-width: 560px`。

#### 📦 打包、元数据与文档同步
* 在 `Cargo.toml`、`Cargo.lock`、Debian 打包脚本（`scripts/package-deb.sh`）与 RPM 打包规范（`packaging/rpm/gihomo.spec` / `scripts/package-rpm.sh`）中统一升级版本至 `1.1.0`。
* 全面同步 `docs/` 核心架构设计规范、编码规范、AppStream 元数据与项目 README，校准 7 大核心视图、领域模型与存储规范。

## [1.0.2] - 2026-10-01

### ⚡ 架构优化、安全加固、高并发性能与 UI/UX 体验演进

#### 🛡️ 安全与协议合规
* **外部控制器安全回环绑定**：生成配置强制将 `external-controller` 绑定至 `127.0.0.1` 本地回环地址，彻底杜绝暴露在 `0.0.0.0` 带来的局域网未授权劫持风险。
* **HTTP 304 (Not Modified) 缓存支持**：订阅更新返回 304 状态码时不再误报为错误，自动保留本地已有配置并刷新元数据（ETag、流量限额与更新时间戳），避免不必要的内核重新加载。
* **纯 Rust 内核发现机制**：使用标准库 `std::env::split_paths` 直接检索系统 PATH，提升内核定位性能并彻底摆脱对外部 `which` 子进程调用的依赖。

#### 🚀 内存防爆与高并发性能优化
* **日志控制台无限内存增长防护**：引入 `MAX_BUFFER_LINES = 3000` 滚动裁剪机制，自动剔除最旧日志行；使用 `VecDeque` 替代 `Vec` 实现 $O(1)$ 高效出队；针对高频 WebSocket 消息引入批量排队写入与 200ms 搜索防抖。
* **连接监控分批懒加载 (防爆保护)**：引入 `CONN_PAGE_SIZE = 80` 分批懒加载机制与 `[加载更多连接... (剩余 X 条)]` 胶囊按钮，彻底根除高并发连接场景（如 BT/PT 下载或海量网络请求）下渲染数千条连接导致 GTK4 界面假死的性能瓶颈。
* **代理组原地增量更新 (In-Place Diff Update)**：重构代理节点刷新逻辑，结构匹配时原地更新延迟徽章与选中状态，彻底消除列表重构导致的滚动条跳动与界面闪烁。
* **搜索防抖全面覆盖**：在连接监控、规则列表、日志搜索中统一引入 200ms 防抖计时器，避免连续输入时瞬时触发海量正则计算与界面卡顿。
* **实时流量速率纠偏**：实时监控图表直接消费内核 WebSocket 瞬时速率数据，彻底解决因计算累计流量差值引起的频繁跳 0 与曲线抖动。

#### 🎨 GNOME HIG 规范化与 UI / UX 重构
* **节点选择视图规范化**：
  * 将策略组标题栏抽离为独立的原生 Header（主标题、多行自动换行副标题、测速与刷新按钮），彻底废除卡片内嵌伪装标题。
  * 策略组切换全面拥抱 Libadwaita 原生规范，采用原生 `gtk::DropDown` 控件，彻底清除所有自定义 CSS 注入，恢复系统级原生视觉一致性。
  * 单连接断开支持原地局部移除，无需全量重刷视图。
* **内核日志控制台双行工具栏与一键导出**：
  * 顶部工具栏重构为规范的双行布局：
    * 第一行：日志级别下拉框（全部/信息/警告/错误/调试） + 关键词过滤搜索框。
    * 第二行：紧凑图标工具栏（纯图标按钮，鼠标悬停 Tooltip 提示）：
      * `[⬇️ 锁定滚动]`（滚动状态切换）
      * `[📋 复制]`（带打勾反馈动画与 Toast 提示）
      * `[💾 导出]`（一键导出日志到用户 Downloads 目录 `~/Downloads/gihomo-kernel-YYYYMMDD-HHMMSS.log`，带打勾反馈与 Toast 提示）
      * `[🗑️ 清空]`（清空内存缓存与界面）
  * 复制与导出操作集成对勾微动效反馈，彻底精简移除冗余的右键菜单。
* **添加/编辑订阅弹窗 GNOME HIG 全面规范化**：
  * **现代自适应浮层 (`adw::Dialog`)**：彻底废除写死 `520x580` 独立大窗口（`adw::Window`），升级为原生现代 `adw::Dialog` 自适应浮层（`content_width: 360`）。
  * **标准 HeaderBar 交互**：将原底部操作条重构为顶部 HeaderBar 左上角 `[取消]`、右上角 `[添加]` / `[保存]`（自动校验输入有效性并置灰/激活，支持 Enter 键快捷提交）。
  * **360px 极窄视口自适应与截断修复**：
    * 为节点导入长文本提示添加 `ellipsize(End)`，彻底解决单行超长 Label 撑大容器最小自然宽度导致弹窗右侧被截断的 Bug。
    * 将节点导入区域“从剪贴板粘贴”长文本按钮改造为紧凑图标按钮（`edit-paste-symbolic`），附带 Tooltip 提示。
    * 本地文件路径 ActionRow 增加 `subtitle_lines(1)` 自动省略，避免长路径破坏布局。

#### 📦 打包与工程构建
* 在 `Cargo.toml`、`Cargo.lock` 和 Debian 打包脚本（`scripts/package-deb.sh`）中统一升级版本至 `1.0.2`。
* 验证构建产物生成 `dist/gihomo_1.0.2_amd64.deb`。

## [1.0.1] - 2026-09-30

### 🛠️ 维护更新与交互优化

#### 📋 内核日志控制台右键菜单定制
* **精简原生右键菜单**：通过 GTK4 捕获阶段点击手势屏蔽富文本编辑器默认冗杂且不可用的右键菜单项（剪切、粘贴、撤销、重做、删除等），重构为终端控制台专属的极简右键菜单：
  * **复制**：若已划词选中则精确复制选中文本，未选中则默认复制控制台全部日志。
  * **全选**：一键快速选中控制台当前所有日志内容。
  * **清空控制台**：清空日志内存缓存与控制台文本视图。
* **顶栏工具精简**：从顶部工具栏移除独立的清空按钮，彻底杜绝在点击复制按钮时可能产生的误触清空风险。

#### 🌐 设置页面与多语言 (i18n) 增强
* **语言与主题下拉选项净化**：去除语言和主题色彩下拉框中冗余的母语对照括号（如 `(System Default)`、`(Simplified Chinese)`、`(Light)`、`(Dark)`），采用纯净规范的原生术语（跟随系统 / 浅色模式 / 深色模式）。
* **语言重载防递归保护**：为语言下拉框增加 `is_updating_lang` 重入保护，杜绝动态刷新选项模型时触发的循环递归信号。
* **Pango 标记解析修复**：修复由于未转义的 `&` 字符导致 Libadwaita `PreferencesGroup` 和 `ActionRow` 标题解析失败并静默回退中文的问题（`外观与界面语言`、`网络与核心端口`、`Mihomo 内核与特权` 等），确保界面语言切换为英文时完全生效。

## [1.0.0] - 2026-09-30

### 🚀 Gihomo 1.0.0 正式版发布 (General Availability)

Gihomo 是专为 Linux 与 GNOME 桌面环境打造的极致轻量（常驻仅约 200MB 内存）、优雅、现代且高性能的原生 Mihomo (Clash.Meta) 客户端，基于纯 Rust 与 GTK4 / Libadwaita 构建，严格遵循 Clean Architecture（整洁架构）分层设计。

#### 🎨 官方 GNOME HIG / Libadwaita 自适应分栏导航架构
* **GNOME 官方标准导航架构**：主界面基于 `AdwNavigationSplitView` + 独立 `AdwNavigationPage` 架构，根除全局尺寸锁死问题，最小适配宽度下探至 360px。
* **严格居中 HeaderBar 设计**：全部 7 个核心页面（仪表盘、节点、分流、连接、日志、订阅、设置）均内聚专属 `AdwHeaderBar` 并开启 `CenteringPolicy::Strict` 绝对居中策略。
* **顶栏操作收敛与界面降噪**：顶栏操作按钮（刷新、添加订阅、清空/复制日志、断开全部连接等）统一收敛至 `HeaderBar.pack_end`，连接断开图标更新为语义更清晰的断开图标（`network-offline-symbolic`）。
* **全视口自适应体验升级**：内置 `< 720px` 响应式断点（Breakpoint），自动折叠侧边栏并启用 `<` 返回上一级导航；节点列表、分流规则、连接监控及订阅信息在窄屏视口下自动换行或居中重排。

#### 🌐 完整国际化 (i18n) 与免重启即时热重载
* 完整支持 **简体中文 (`zh-CN`)** 与 **English (`en-US`)**，在设置中即时热切换生效，界面即刻刷新无需重启。
* 采用 `tokio::sync::broadcast` 广播事件总线机制，彻底解决多组件争抢事件队列导致的切换失效 Bug。
* 覆盖全项目文本国际化：包括全部页面元素、下拉菜单、Tooltip 浮窗、弹窗对话框以及后台异步通知 Toast 消息的智能映射。

#### ⚡ 内嵌式原生内核监管与退出安全保障
* 基于 Tokio 多线程异步运行时直接监管原生 Mihomo 子进程生命周期，彻底摆脱外部容器与虚拟机依赖。
* 支持内核多级自动发现：打包内置路径 (`/usr/lib/gihomo/bin/mihomo`) $\to$ 用户本地目录 (`~/.local/share/art.artforge.Gihomo/bin/mihomo`) $\to$ 系统 `$PATH`。
* 引入 Linux `PR_SET_PDEATHSIG` 特性与直接 `libc::kill` POSIX 信号绑定，父进程异常终止时子进程自动退出，彻底避免僵尸孤儿进程与端口冲突。
* 统筹 Teardown 清理钩子：应用退出时自动复位 GNOME 系统代理为直连模式，保障系统网络不中断。

#### 🛡️ 免密码极速 TUN 模式与系统代理
* 利用 Linux File Capabilities (`CAP_NET_ADMIN` + `CAP_NET_BIND_SERVICE`)，无需以 root 身份运行客户端即可创建并管理 TUN 虚拟网卡。
* FreeDesktop Polkit 鉴权集成，授权配置 `systemd-resolved` D-Bus 接口接管全局 DNS，彻底免除重复输入 sudo 密码的弹窗打扰。
* 深度集成 GNOME GSettings，一键接管/还原系统全局 HTTP/SOCKS 代理。

#### 📑 三合一多维度配置与订阅管理
* **远程订阅 (Remote URL)**：支持机场订阅异步拉取、ETag 智能缓存、`Subscription-UserInfo` 流量配额解析（上传、下载、总量与到期时间）。
* **单节点与分享链接批量导入 (Share Links)**：纯本地离线解析 Shadowsocks (`ss://`)、VMess (`vmess://`)、VLESS (`vless://` 含 Reality)、Trojan (`trojan://`) 与 Hysteria 2 (`hysteria2://`, `hy2://`)，支持剪贴板自动嗅探与实时渲染预览，自动生成高可用本地 Profile。
* **本地文件导入 (Local YAML)**：支持直接导入既有完整配置文件。
* **定时自动更新调度器**：原生 `adw::ComboRow` 下拉选择周期（不自动更新、30分钟、1/2/6/12/24小时），后台静默定时调度全量订阅增量刷新并热重载。
* **保真深度合成**：自动保留配置中的域名嗅探（sniffer）、自定义 hosts、geox 加速镜像及自定义 DNS 分流策略。

#### 📊 实时仪表盘与流量监控
* WebSocket 高频直连内核控制器流，毫秒级仪表盘呈现上行/下行实时速率仪表盘与会话累计消耗流量。
* 系统托盘图标动态 Tooltip 展示实时网络流速。

#### 🎯 策略组与单节点独立测速
* 实时渲染全部代理策略组（Proxy Groups），支持选择组切换、Fallback 组与 URL-Test 自动测速组状态追踪。
* 细粒度节点测速：不仅支持策略组一键全量并发测速，还支持对列表中任意单节点进行独立延迟测速，提供色彩分级 Badge 反馈（绿色 < 400ms、橙色 400-1000ms、红色超时）。

#### 🔍 分流规则检索与外部规则集管理
* 全局分流规则即时检索：支持按域名后缀、IP-CIDR、GeoIP、目标策略或进程名即时模糊过滤。
* 虚拟滚动性能优化，轻松承载上万条分流规则极速滚动不卡顿。
* 外部规则集（Rule Providers）在线状态检测与一键手动拉取更新。

#### 🌐 实时连接监控与控制 (Connections View)
* 实时追踪系统当前所有活跃的 TCP/UDP 连接会话，统计传输流速与累计流量。
* 深入透视连接元数据：关联源应用进程名、目标域名/IP 与端口、入站类型、命中规则与完整代理链路径。
* 支持连接关键词即时过滤、单连接精确主动关闭，以及带二次警示确认（`adw::AlertDialog`）的全局连接一键断开。

#### 📜 内核实时日志与诊断控制台 (Logs View)
* 双源无缝平滑衔接：启动自动预加载本地历史文件（`mihomo.log` 最近 200 行），无缝衔接 WebSocket 实时推送。
* 支持日志级别分类筛选（全部 / 信息 / 警告 / 错误 / 调试）与关键词即时检索过滤。
* 等宽字体控制台与专业色彩语法高亮，配备锁定滚动到底部（Auto Scroll）、一键复制到剪贴板及清空显示。

#### 🔔 原生 D-Bus 系统托盘与后台常驻守护
* 基于纯 Rust `ksni` 接入 Linux 桌面标准的 StatusNotifierItem (SNI) D-Bus 协议，原生兼容 GNOME (AppIndicator)、KDE Plasma、XFCE 及 Sway。
* 快捷托盘右键菜单：打开主面板、系统代理开关、TUN 模式开关、代理模式切换（规则/全局/直连）及安全退出。
* 单击托盘图标唤醒置顶窗口，关闭窗口自动隐藏至托盘后台常驻（`gio::ApplicationHoldGuard`），支持开机自启（`--minimized`）。

#### 🌍 Geo 数据库管理
* GeoIP 与 GeoSite 数据库存在性、体积与更新时间看板，支持官方及镜像加速源一键在线更新并热重载。
