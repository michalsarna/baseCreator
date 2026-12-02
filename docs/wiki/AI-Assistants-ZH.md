# AI 助手（MCP）

`basecreator --mcp` 在标准输入和输出上运行一个 [Model Context Protocol](https://modelcontextprotocol.io) 服务器：支持 MCP 的 AI 助手
（Claude Desktop、Claude Code 等）可以用它创建和修改图纸，并保存为 BaseCreator、LightCreator、MillCreator 和 PenCreator 都能打开的项目
（`.cre`）。不会打开任何窗口，受密码保护的项目既不会被打开也不会被覆盖。不需要开启 Web 服务器。

工具：`new_drawing`, `open_project`, `save_project`, `describe`, `picture`, `add_rectangle`, `add_ellipse`, `add_polyline`, `add_text`, `add_svg`, `move_shapes`, `rotate_shapes`, `scale_shapes`, `set_layer`, `delete_shapes`, `list_fonts`。长度单位为毫米，x 向右、y 向下，从工作区左上角算起；图层为 0 到 63。`picture` 给出轮廓的 PNG 图片，让助手看到自己画了什么。

Claude Code：`claude mcp add basecreator -- basecreator --mcp`（程序不在 `PATH` 中时写完整路径）。Claude Desktop，在 `claude_desktop_config.json` 中：

```json
{ "mcpServers": { "basecreator": { "command": "/path/to/basecreator", "args": ["--mcp"] } } }
```

**关闭**：*设置 → 程序选项…*（*Program options…*），Web 服务器下方的 *MCP 服务器*（*MCP server*，默认开启）。关闭后 `basecreator --mcp`
不会启动（会说明原因），已在运行的服务器从此拒绝所有工具调用。
