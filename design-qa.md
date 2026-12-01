# Ramag 深色工作台原型设计验收

## 参考与范围

- 视觉参考：用户提供的 Diskloom 深色桌面应用截图。
- 交付文件：[docs/prototypes/ramag-diskloom.html](/Users/bruceblink/Project/ramag-platform/docs/prototypes/ramag-diskloom.html)。
- 交互范围：本地演示状态，不连接真实服务，不写入外部系统。
- 实际功能映射：根据 `ramag-bin` 与 `ramag-tool-*` 的当前注册入口，原型覆盖 API 测试、数据库客户端、Kafka、MQTT、SSH 管理、版本管理、云存储、容器管理、系统监控和剪贴板。
- 总览范围：已移除与当前工具无关的资源使用环图和快速检查区域，总览直接展示真实工具卡片与最近活动。

## 检查结果

- final result: passed
- 初始总览在真实浏览器窗口中打开，深色窗口、左侧工具导航、顶部搜索、真实工具卡片和最近活动可见。
- 已检查 API 工作台的请求集合、参数/请求头/请求体页签和响应区。
- 已检查数据库的连接选择、对象树、SQL 编辑器和结果表。
- 已检查 Kafka 的主题、消息、消费者组页签和主题表。
- 已检查 MQTT 的主题与载荷表单、发布预览和消息流。
- 已检查 SSH / SFTP 的主机列表、终端和 SFTP 文件页签。
- 已检查容器的容器、镜像、卷页签和启停入口。
- 已检查剪贴板的历史搜索、筛选、内容预览和复制入口。
- 已检查数据库客户端的 SQL 查询、Redis Key、MongoDB 查询和数据同步入口。
- 已检查 Kafka 的概览、Topics、消息、消费者组、Schema Registry、Kafka Connect、ksqlDB、ACL 和配置页签。
- 已检查 MQTT 的配置、状态、发布、订阅、本地服务和 Mosquitto 管理页签。
- 已检查 SSH 的终端、SFTP 文件、传输队列和端口转发页签。
- 已检查 Git 的工作区变更、提交历史和比较入口。
- 已检查云存储的账号、对象浏览、挂载点和传输队列入口。
- 已检查容器的概览、容器、镜像、网络、数据卷、日志和镜像仓库页签。
- 已检查系统监控的 Summary、CPU、Memory、GPU、Disks、Network、Energy、Thermals、Processes 和 Settings 页签。
- 已检查搜索清除、收藏切换、通知菜单、移动端导航入口和统一状态提示。
- 已检查每个真实工具的正常、加载、空状态和错误状态切换。
- 已检查宽屏桌面预览开关，宽屏布局使用固定侧栏、扩展主内容区和五列工具网格。
- 浏览器截图显示本地图标资源正常加载，布局在窄窗口下保持可滚动。
- 浏览器截图显示宽屏桌面预览可以切换，窄窗口中通过横向滚动保持桌面布局可访问。

## 自动检查

- `python3 .../audit_project.py ... --mode strict`：通过，0 个错误，0 个警告。
- `node --check`：通过，内嵌脚本语法有效。
- `git diff --check`：通过。

## Rust UI 实现切片

- `crates/ramag-ui/src/pulse_ui.rs` 和 `theme.rs` 使用最新原型的蓝黑深色表面与选中状态。
- `crates/ramag-ui/src/home_view.rs` 的首页标题改为“工具总览”，工具卡片继续使用真实注册工具、搜索、分类、网格／列表和拖拽排序。
- `cargo test -p ramag-ui --lib`：209 项通过。
- `cargo clippy -p ramag-ui --all-targets -- -D warnings`：通过。
- `cargo build -p ramag-bin`：未完成。当前 stable rustc 为 `1.100.0`，workspace 的 `rust-version` 和 `ramag-infra-git`、`ramag-infra-tunnel` 要求 `1.100.1`。

## 未覆盖项

- 原型未连接真实 API、数据库、Kafka、MQTT、SSH、Docker 或剪贴板后端。
- 当前浏览器验收使用窄窗口。桌面宽窗口的断点规则已写入 CSS，但未使用真实窗口逐像素核对。
- 当前页面数据仍然是模拟数据，真实连接状态、查询结果、Git 操作和资源列表需要接入 Rust 服务后才能显示生产结果。
