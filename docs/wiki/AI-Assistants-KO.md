# AI 어시스턴트 (MCP)

`basecreator --mcp`는 표준 입력과 출력에서 [Model Context Protocol](https://modelcontextprotocol.io) 서버를 실행합니다. MCP를 지원하는
AI 어시스턴트(Claude Desktop, Claude Code 등)가 이를 통해 그림을 만들고 바꾸며, BaseCreator, LightCreator, MillCreator, PenCreator가
여는 프로젝트(`.cre`)로 저장할 수 있습니다. 창은 열리지 않으며, 암호로 보호된 프로젝트는 열지도 덮어쓰지도 않습니다. 웹 서버를 켤 필요는 없습니다.

도구: `new_drawing`, `open_project`, `save_project`, `describe`, `picture`, `add_rectangle`, `add_ellipse`, `add_polyline`, `add_text`, `add_svg`, `move_shapes`, `rotate_shapes`, `scale_shapes`, `set_layer`, `delete_shapes`, `list_fonts`. 길이는 밀리미터이며, 작업 영역의 왼쪽 위에서 x는 오른쪽, y는 아래쪽입니다. 레이어는 0~63입니다.
`picture`는 윤곽선의 PNG 그림을 주어 어시스턴트가 그린 것을 볼 수 있게 합니다.

Claude Code: `claude mcp add basecreator -- basecreator --mcp` (프로그램이 `PATH`에 없으면 전체 경로로). Claude Desktop의 `claude_desktop_config.json`:

```json
{ "mcpServers": { "basecreator": { "command": "/path/to/basecreator", "args": ["--mcp"] } } }
```

**끄기**: *설정 → 프로그램 옵션…*(*Program options…*), 웹 서버 아래의 *MCP 서버*(*MCP server*, 처음에는 켜짐). 끄면 `basecreator --mcp`는
시작되지 않으며(이유를 알려 줌), 이미 실행 중인 서버는 그때부터 모든 도구를 거부합니다.
