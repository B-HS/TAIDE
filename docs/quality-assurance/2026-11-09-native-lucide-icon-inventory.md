# lucide 아이콘 원본·native 대조표 (commands-ui-98)

> 생성: 저장소 루트에서 `bun docs/utils/2026-11-09-lucide-icon-inventory.mjs [node_modules 경로]` (2026-11-09, 경로를 주지 않으면 저장소의 `node_modules`). 직접 고치지 말고 스크립트를 다시 실행합니다.
> 원본: `src`의 비검사 .ts/.tsx 중 `lucide-react`를 import하는 파일 91개, import 이름 159개, lucide 파일 151종.
> native 보유(파일 기준): SVG 또는 path 이식 151종 / 151종. native SVG는 lucide 파일 이름 또는 옛 이름(import 이름의 kebab, 예: `FileJson` → `file-json.svg`, `History` → `history.svg`)으로 찾습니다. 소유 영역은 import한 원본 파일 경로로 추정한 값이고, 타입 import(`LucideProps` 등)는 뺐습니다.

| 원본 import 이름 | lucide 파일 | native | 원본 소유 영역(추정) | 원본 파일 수 |
| --- | --- | --- | --- | ---: |
| Activity | activity | SVG (status) | shell | 1 |
| AppWindow | app-window | SVG (project-icons) | shell | 2 |
| Archive | archive | SVG (icons) | git | 2 |
| ArrowDown | arrow-down | SVG (icons) | git | 1 |
| ArrowLeft | arrow-left | SVG (icons) | shell | 1 |
| ArrowLeftToLine | arrow-left-to-line | SVG (icons) | shell | 1 |
| ArrowUp | arrow-up | SVG (icons) | git | 1 |
| Banknote | banknote | SVG (project-icons) | shell | 1 |
| Bell | bell | SVG (icons) | settings | 1 |
| Binary | binary | SVG (project-icons) | shell | 1 |
| BookMarked | book-marked | SVG (problems) | shell | 1 |
| BookOpen | book-open | SVG (project-icons) | shell | 1 |
| BookText | book-text | SVG (problems) | shell | 1 |
| Bot | bot | SVG (project-icons) | shell | 1 |
| Box | box | SVG (icons) | explorer-search, shell | 2 |
| Braces | braces | SVG (icons) | explorer-search, shell | 3 |
| Brain | brain | SVG (project-icons) | shell | 1 |
| Brush | brush | SVG (project-icons) | shell | 1 |
| Bug | bug | SVG (project-icons) | shell | 1 |
| CaseSensitive | case-sensitive | SVG (icons) | explorer-search | 1 |
| Check | check | SVG (icons) | git, settings | 6 |
| CheckIcon | check | SVG (icons) | commands-ui | 3 |
| ChevronDown | chevron-down | path 이식: UI/settings-view.rs, UI/settings-code-view.rs `CHEVRON_POINTS`, UI/shell.rs `CHEVRON_DOWN_POINTS` (lucide `m6 9 6 6 6-6`) | settings, shell | 4 |
| ChevronLeft | chevron-left | SVG (icons) | preview | 2 |
| ChevronRight | chevron-right | SVG (problems) | commands-ui, editor, explorer-search, git, preview, shell | 9 |
| ChevronRightIcon | chevron-right | SVG (problems) | commands-ui | 2 |
| ChevronsDownUp | chevrons-down-up | path 이식: APP/explorer_toolbar.rs `explorer.collapseAll` | explorer-search | 1 |
| Circle | circle | SVG (icons) | explorer-search | 1 |
| CircleIcon | circle | SVG (icons) | commands-ui | 2 |
| CheckCircle2 | circle-check | SVG (problems) | settings, shell | 6 |
| CircleCheck | circle-check | SVG (problems) | explorer-search, shell | 2 |
| CircleX | circle-x | SVG (problems) | explorer-search, shell | 2 |
| XCircle | circle-x | SVG (problems) | settings, shell | 6 |
| ClipboardList | clipboard-list | SVG (project-icons) | shell | 1 |
| ClipboardPaste | clipboard-paste | SVG (icons) | explorer-search, terminal-agent | 2 |
| Clock | clock | SVG (icons) | shell | 1 |
| Cloud | cloud | SVG (project-icons) | shell | 1 |
| Code | code | SVG (project-icons) | shell | 1 |
| CodeXml | code-xml | SVG (project-icons) | shell | 1 |
| Coffee | coffee | SVG (problems) | shell | 1 |
| Cog | cog | SVG (problems) | shell | 1 |
| Columns2 | columns-2 | SVG (icons) | editor, explorer-search | 2 |
| Component | component | SVG (problems) | explorer-search, shell | 2 |
| Container | container | SVG (problems) | shell | 2 |
| Copy | copy | SVG (themes) | explorer-search, settings, terminal-agent | 5 |
| CornerDownLeft | corner-down-left | SVG (icons) | commands-ui | 1 |
| Cpu | cpu | SVG (project-icons) | shell | 1 |
| CreditCard | credit-card | SVG (project-icons) | shell | 1 |
| Database | database | SVG (project-icons) | shell | 1 |
| Dices | dices | SVG (project-icons) | shell | 1 |
| Eraser | eraser | SVG (icons) | terminal-agent | 1 |
| ExternalLink | external-link | SVG (icons) | preview, settings | 2 |
| EyeOff | eye-off | SVG (icons) | explorer-search | 1 |
| File | file | SVG (problems) | commands-ui, explorer-search, git, shell | 4 |
| FileArchive | file-archive | SVG (problems) | shell | 1 |
| FileJson | file-braces | SVG (problems, themes) | settings, shell | 2 |
| FileCode | file-code | SVG (problems) | shell | 1 |
| FileCog | file-cog | SVG (problems) | shell | 1 |
| FileDiff | file-diff | SVG (icons) | editor, explorer-search | 2 |
| FileWarning | file-exclamation-point | SVG (icons) | preview | 4 |
| FilePlus | file-plus | SVG (icons) | explorer-search, shell | 3 |
| FileQuestion | file-question-mark | SVG (icons) | preview | 1 |
| FileSearch2 | file-search-corner | SVG (icons) | editor, explorer-search | 2 |
| FileText | file-text | SVG (problems) | shell | 3 |
| Flag | flag | SVG (project-icons) | shell | 1 |
| FlaskConical | flask-conical | SVG (icons) | shell | 2 |
| Folder | folder | SVG (icons) | shell | 2 |
| FolderCode | folder-code | SVG (icons) | shell | 1 |
| FolderInput | folder-input | SVG (icons) | shell | 2 |
| FolderOpen | folder-open | SVG (icons, snippets) | explorer-search, settings, shell | 9 |
| FolderPlus | folder-plus | SVG (icons) | explorer-search | 2 |
| FolderTree | folder-tree | SVG (icons) | explorer-search, shell | 2 |
| Gamepad2 | gamepad-2 | SVG (project-icons) | shell | 1 |
| GitBranch | git-branch | SVG (problems) | explorer-search, git, shell | 6 |
| GitCompare | git-compare | SVG (icons) | explorer-search, shell, terminal-agent | 4 |
| GitFork | git-fork | SVG (icons) | shell | 2 |
| Globe | globe | SVG (problems) | explorer-search, shell | 3 |
| HardDrive | hard-drive | SVG (project-icons) | shell | 1 |
| Hash | hash | SVG (icons) | explorer-search | 2 |
| Heart | heart | SVG (project-icons) | shell | 1 |
| Image | image | SVG (problems) | shell | 2 |
| Import | import | SVG (icons) | shell | 2 |
| Info | info | SVG (problems, toasts) | editor, explorer-search | 2 |
| Key | key | SVG (problems) | shell | 1 |
| Keyboard | keyboard | SVG (keybindings) | settings, shell | 3 |
| LayoutDashboard | layout-dashboard | SVG (project-icons) | shell | 1 |
| Lightbulb | lightbulb | SVG (problems) | explorer-search | 1 |
| ListTree | list-tree | SVG (icons) | explorer-search | 2 |
| Loader2 | loader-circle | SVG (icons) | commands-ui, explorer-search, git, preview, settings | 9 |
| Lock | lock | SVG (problems) | shell | 1 |
| Microscope | microscope | SVG (project-icons) | shell | 1 |
| Minus | minus | SVG (icons) | git, shell | 2 |
| Monitor | monitor | SVG (project-icons) | shell | 1 |
| Music | music | SVG (icons) | preview | 1 |
| Network | network | SVG (project-icons) | shell | 1 |
| Newspaper | newspaper | SVG (project-icons) | shell | 1 |
| NotebookPen | notebook-pen | SVG (project-icons) | shell | 1 |
| Package | package | SVG (problems) | explorer-search, shell | 3 |
| Palette | palette | SVG (problems) | shell | 2 |
| PanelBottom | panel-bottom | SVG (icons) | shell | 1 |
| PanelLeft | panel-left | SVG (icons) | shell | 1 |
| PanelRight | panel-right | SVG (icons) | shell | 1 |
| PanelTop | panel-top | SVG (icons) | shell | 1 |
| PanelsTopLeft | panels-top-left | SVG (project-icons) | shell | 1 |
| Parentheses | parentheses | SVG (icons) | explorer-search | 1 |
| PenTool | pen-tool | SVG (project-icons) | shell | 1 |
| Pencil | pencil | SVG (themes) | explorer-search, settings, shell | 4 |
| PiggyBank | piggy-bank | SVG (project-icons) | shell | 1 |
| Pin | pin | SVG (icons) | shell | 2 |
| PinOff | pin-off | SVG (icons) | shell | 1 |
| Plug | plug | SVG (status) | shell | 1 |
| PlugZap | plug-zap | SVG (status) | shell | 1 |
| Plus | plus | SVG (icons, snippets) | git, settings, shell | 6 |
| RefreshCw | refresh-cw | SVG (icons) | explorer-search, git, shell | 3 |
| Regex | regex | SVG (icons) | explorer-search | 1 |
| ReplaceAll | replace-all | SVG (icons) | explorer-search | 1 |
| Rocket | rocket | SVG (project-icons) | shell | 1 |
| RotateCcw | rotate-ccw | SVG (icons, keybindings) | git, settings, shell | 5 |
| History | rotate-ccw-clock | SVG (icons) | explorer-search, shell | 3 |
| Scale | scale | SVG (problems) | shell | 1 |
| Scissors | scissors | SVG (icons) | explorer-search | 1 |
| Search | search | SVG (icons) | explorer-search | 4 |
| SearchIcon | search | SVG (icons) | commands-ui | 1 |
| Server | server | SVG (project-icons) | shell | 1 |
| Settings | settings | SVG (icons) | editor, shell | 2 |
| Settings2 | settings-2 | SVG (problems) | shell | 1 |
| Shapes | shapes | SVG (project-icons) | shell | 1 |
| ShieldCheck | shield-check | SVG (project-icons) | shell | 1 |
| Smartphone | smartphone | SVG (project-icons) | shell | 1 |
| Sparkles | sparkles | SVG (icons) | editor, git, shell | 4 |
| SquareDashedMousePointer | square-dashed-mouse-pointer | SVG (icons) | terminal-agent | 1 |
| SquareFunction | square-function | SVG (icons) | explorer-search | 1 |
| SquareTerminal | square-terminal | SVG (icons) | explorer-search, shell, terminal-agent | 3 |
| Star | star | SVG (project-icons) | shell | 1 |
| Swords | swords | SVG (project-icons) | shell | 1 |
| Table2 | table-2 | SVG (project-icons) | shell | 1 |
| TableProperties | table-properties | SVG (icons) | preview | 1 |
| TabletSmartphone | tablet-smartphone | SVG (project-icons) | shell | 1 |
| Tag | tag | SVG (icons) | git | 1 |
| Tags | tags | SVG (icons) | git | 1 |
| Terminal | terminal | SVG (problems) | commands-ui, editor, shell | 7 |
| TestTube | test-tube | SVG (project-icons) | shell | 1 |
| Trash2 | trash-2 | SVG (icons, snippets) | explorer-search, git, settings, shell, terminal-agent | 5 |
| AlertTriangle | triangle-alert | SVG (keybindings, problems) | commands-ui, editor, preview | 3 |
| TriangleAlert | triangle-alert | SVG (keybindings, problems) | editor, explorer-search, settings, shell | 9 |
| Type | type | SVG (icons) | shell | 1 |
| Undo2 | undo-2 | SVG (icons) | git | 1 |
| Unlink | unlink | SVG (keybindings) | settings | 1 |
| Unplug | unplug | SVG (status) | shell | 1 |
| Variable | variable | SVG (icons) | explorer-search | 1 |
| Wallet | wallet | SVG (project-icons) | shell | 1 |
| WandSparkles | wand-sparkles | SVG (project-icons) | shell | 1 |
| Watch | watch | SVG (project-icons) | shell | 1 |
| WholeWord | whole-word | SVG (icons) | explorer-search | 1 |
| X | x | SVG (keybindings, problems) | explorer-search, git, settings, shell | 8 |
| XIcon | x | SVG (keybindings, problems) | commands-ui | 1 |
| Zap | zap | SVG (project-icons) | shell | 1 |
| ZoomIn | zoom-in | SVG (icons) | preview | 1 |
| ZoomOut | zoom-out | SVG (icons) | preview | 1 |
