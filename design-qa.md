# Ramag 深色工作台原型设计验收

## 参考与范围

- 视觉参考：用户提供的 Diskloom 深色桌面应用截图。
- 交付文件：[docs/prototypes/ramag-diskloom.html](/Users/bruceblink/Project/ramag-platform/docs/prototypes/ramag-diskloom.html)。
- 交互范围：本地演示状态，不连接真实服务，不写入外部系统。

## 检查结果

- final result: passed
- 初始总览在真实浏览器窗口中打开，深色窗口、左侧工具导航、顶部搜索、资源使用环、只读状态和快速检查入口可见。
- 已检查 API 工作台的请求集合、参数/请求头/请求体页签和响应区。
- 已检查数据库的连接选择、对象树、SQL 编辑器和结果表。
- 已检查 Kafka 的主题、消息、消费者组页签和主题表。
- 已检查 MQTT 的主题与载荷表单、发布预览和消息流。
- 已检查 SSH / SFTP 的主机列表、终端和 SFTP 文件页签。
- 已检查容器的容器、镜像、卷页签和启停入口。
- 已检查剪贴板的历史搜索、筛选、内容预览和复制入口。
- 已检查搜索清除、收藏切换、只读检查忙碌状态、通知菜单、移动端导航入口和统一状态提示。
- 浏览器截图显示本地图标资源正常加载，布局在窄窗口下保持可滚动。

## 自动检查

- `python3 .../audit_project.py ... --mode strict`：通过，0 个错误，0 个警告。
- `node --check`：通过，内嵌脚本语法有效。
- `git diff --check`：通过。

## 未覆盖项

- 原型未连接真实 API、数据库、Kafka、MQTT、SSH、Docker 或剪贴板后端。
- 当前浏览器验收使用窄窗口。桌面宽窗口的断点规则已写入 CSS，但未使用真实窗口逐像素核对。
