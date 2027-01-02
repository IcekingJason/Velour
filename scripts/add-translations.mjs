// Adds new interface texts to every language file.
//
// English is the key. A language with no translation yet gets the English text, so that every file has the same
// keys (the tests check this) and the text still reads; better words can replace it a line at a time later.
//
//   node scripts/add-translations.mjs
//
// Keep this table in step when a fork adds `tr("…")` texts: put the English key, and Chinese for both scripts.
import { readFileSync, writeFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const dir = join(dirname(fileURLToPath(import.meta.url)), '..', 'crates', 'core', 'src', 'lang');

/** @type {{ en: string, zhCn: string, zhTw: string }[]} */
const NEW_TEXTS = [
  { en: 'The answer made no sense', zhCn: '返回的内容无法解析', zhTw: '回應內容無法解析' },
  { en: 'A quote', zhCn: '一言', zhTw: '一言' },
  { en: 'Suggestion', zhCn: '联想词', zhTw: '聯想詞' },
  { en: 'Run in PowerShell', zhCn: '在 PowerShell 中运行', zhTw: '在 PowerShell 中執行' },
  { en: 'PowerShell', zhCn: 'PowerShell', zhTw: 'PowerShell' },
  { en: 'Copy the command', zhCn: '复制命令', zhTw: '複製命令' },
  { en: 'Convert', zhCn: '换算', zhTw: '換算' },
  { en: 'Quick launch', zhCn: '快捷启动', zhTw: '快速啟動' },
  { en: 'Site', zhCn: '网站', zhTw: '網站' },
  { en: 'Copy the link', zhCn: '复制链接', zhTw: '複製連結' },
  { en: 'Set alias…', zhCn: '设置别名…', zhTw: '設定別名…' },
  { en: 'Move left', zhCn: '左移', zhTw: '左移' },
  { en: 'Move right', zhCn: '右移', zhTw: '右移' },
  { en: 'Remove from Start', zhCn: '从「开始」移除', zhTw: '從「開始」移除' },
  { en: 'Loading…', zhCn: '加载中…', zhTw: '載入中…' },
  { en: 'Enter opens or copies', zhCn: '回车打开或复制', zhTw: 'Enter 開啟或複製' },
  { en: 'Nothing to show', zhCn: '没有可显示的内容', zhTw: '沒有可顯示的內容' },
  { en: 'It printed nothing', zhCn: '命令没有输出', zhTw: '命令沒有輸出' },
  { en: 'Running…', zhCn: '正在运行…', zhTw: '正在執行…' },
  { en: 'Done', zhCn: '已完成', zhTw: '已完成' },
  { en: 'Failed', zhCn: '失败', zhTw: '失敗' },
  { en: 'Enter copies the message', zhCn: '回车复制这条消息', zhTw: 'Enter 複製這則訊息' },
  { en: 'Enter copies the output', zhCn: '回车复制输出内容', zhTw: 'Enter 複製輸出內容' },
  { en: 'Run again', zhCn: '再次运行', zhTw: '再次執行' },
  { en: 'Search files with Everything: +report', zhCn: '用 Everything 搜索文件：+report', zhTw: '用 Everything 搜尋檔案：+report' },
  { en: 'Alias, e.g. rs', zhCn: '别名，例如 rs', zhTw: '別名，例如 rs' },
  { en: 'No files yet', zhCn: '还没有找到文件', zhTw: '尚未找到檔案' },
  { en: 'Type after : to search the web', zhCn: '在 : 后输入内容以搜索网页', zhTw: '在 : 後輸入內容以搜尋網頁' },
  { en: 'Enter for another quote', zhCn: '回车获取另一条', zhTw: 'Enter 取得另一則' },
  { en: 'Enter copies the quote', zhCn: '回车复制这句话', zhTw: 'Enter 複製這句話' },
  { en: 'Use Everything', zhCn: '使用 Everything 搜索文件', zhTw: '使用 Everything 搜尋檔案' },
  { en: 'When Everything is installed, it searches the whole disk; “+” asks for files only', zhCn: '安装了 Everything 时会搜索整个磁盘；“+” 只搜索文件', zhTw: '安裝了 Everything 時會搜尋整個磁碟；「+」只搜尋檔案' },
  { en: 'Web suggestions', zhCn: '网页联想词', zhTw: '網頁聯想詞' },
  { en: 'After “:” Bing says what people type next', zhCn: '在“:”后由 Bing 提示大家还在搜什么', zhTw: '在「:」後由 Bing 提示大家還在搜什麼' },
  {
    en: 'Signs: “+” finds files only, “:” asks the web, “>” runs a command in PowerShell, “@alias” opens a pinned tile.',
    zhCn: '符号：“+”只找文件，“:”搜索网页，“>”在 PowerShell 中运行命令，“@别名”打开固定的磁贴。',
    zhTw: '符號：「+」只找檔案，「:」搜尋網頁，「>」在 PowerShell 中執行命令，「@別名」開啟固定的磚塊。',
  },
  {
    en: 'Type “10 km to mi” or “100 c to f” to convert units; type “一言” for a quote.',
    zhCn: '输入“10 km to mi”或“100 c to f”换算单位；输入“一言”获取一句话。',
    zhTw: '輸入「10 km to mi」或「100 c to f」換算單位；輸入「一言」取得一句話。',
  },
  // Search panel polish and the kept things it searches (to-dos, stash, notifications, controls).
  { en: 'Tomorrow', zhCn: '明天', zhTw: '明天' },
  { en: 'Text', zhCn: '文本', zhTw: '文字' },
  { en: 'Turn on', zhCn: '开启', zhTw: '開啟' },
  { en: 'Turn off', zhCn: '关闭', zhTw: '關閉' },
  { en: 'Switch', zhCn: '切换', zhTw: '切換' },
  { en: 'Stop', zhCn: '停止', zhTw: '停止' },
  { en: 'Mark as done', zhCn: '标记为已完成', zhTw: '標記為已完成' },
  { en: 'Mark as not done', zhCn: '标记为未完成', zhTw: '標記為未完成' },
  { en: 'Control', zhCn: '控制项', zhTw: '控制項' },
  { en: 'Files only', zhCn: '仅文件', zhTw: '僅檔案' },
  { en: 'Open to-do list', zhCn: '打开待办列表', zhTw: '開啟待辦清單' },
  {
    en: 'Also finds to-dos, copied things, notifications and controls.',
    zhCn: '也能搜索待办、暂存内容、通知和控制项。',
    zhTw: '也能搜尋待辦、暫存內容、通知與控制項。',
  },
  // Compact single-column Search panel (after the Windows 11 Search of late 2026).
  { en: 'Dark mode', zhCn: '深色模式', zhTw: '深色模式' },
  { en: 'More actions', zhCn: '更多操作', zhTw: '更多動作' },
  {
    en: 'Signs: + files · : web · > PowerShell · @alias tile',
    zhCn: '符号：+ 文件 · : 网页 · > PowerShell · @alias 磁贴',
    zhTw: '符號：+ 檔案 · : 網頁 · > PowerShell · @alias 磚塊',
  },
  // Trigger page of the empty Search panel (after SuperDuperUltraLauncher's trigger tiles).
  { en: 'Sites', zhCn: '网站', zhTw: '網站' },
  { en: 'Files', zhCn: '文件', zhTw: '檔案' },
  { en: 'Controls', zhCn: '控制项', zhTw: '控制項' },
  { en: 'By name, tag or domain', zhCn: '按名称、标签或域名', zhTw: '依名稱、標籤或網域' },
  { en: 'Everything & the Windows index', zhCn: 'Everything 与 Windows 索引', zhTw: 'Everything 與 Windows 索引' },
  { en: 'Units and measures', zhCn: '单位与度量', zhTw: '單位與度量' },
  { en: 'Search with suggestions', zhCn: '带联想词的搜索', zhTw: '帶聯想詞的搜尋' },
  { en: 'Run and copy output', zhCn: '运行并复制输出', zhTw: '執行並複製輸出' },
  { en: 'Wi-Fi, sound, dark mode', zhCn: 'Wi-Fi、声音、深色模式', zhTw: 'Wi-Fi、聲音、深色模式' },
  { en: 'Tick off a task', zhCn: '勾选一条待办', zhTw: '勾選一則待辦' },
  { en: 'What you copied', zhCn: '复制过的内容', zhTw: '複製過的內容' },
  { en: 'What you missed', zhCn: '错过的通知', zhTw: '錯過的通知' },
  { en: 'One quote to copy', zhCn: '一句话，可复制', zhTw: '一句話，可複製' },
  { en: 'Pinned apps, recents', zhCn: '固定应用与最近文件', zhTw: '固定應用程式與最近檔案' },
  { en: 'Wi-Fi, sound & more', zhCn: 'Wi-Fi、声音等', zhTw: 'Wi-Fi、聲音等' },
  // SDUL calculator mode replacing the built-in quote module.
  { en: 'Calculator', zhCn: '计算器', zhTw: '計算機' },
  { en: '=2+2*3, sqrt(16)', zhCn: '=2+2*3, sqrt(16)', zhTw: '=2+2*3, sqrt(16)' },
  { en: 'Everything & Windows index', zhCn: 'Everything 与 Windows 索引', zhTw: 'Everything 與 Windows 索引' },
  {
    en: 'Type “10 km to mi” or “100 c to f” to convert units; type “=2+2*3” to calculate.',
    zhCn: '输入“10 km to mi”或“100 c to f”换算单位；输入“=2+2*3”直接计算。',
    zhTw: '輸入「10 km to mi」或「100 c to f」換算單位；輸入「=2+2*3」直接計算。',
  },
  // Trigger tiles insert only their sign; the panel waits for what goes after it. New panel tiles.
  { en: 'Type a file name after +', zhCn: '在 + 后输入文件名', zhTw: '在 + 後輸入檔案名稱' },
  { en: 'Type a command to run in PowerShell', zhCn: '输入要在 PowerShell 中运行的命令', zhTw: '輸入要在 PowerShell 中執行的命令' },
  { en: 'Type a sum: 2+2*3, sqrt(16)', zhCn: '输入算式：2+2*3、sqrt(16)', zhTw: '輸入算式：2+2*3、sqrt(16)' },
  { en: 'Music, timer, calendar', zhCn: '音乐、计时器、日历', zhTw: '音樂、計時器、日曆' },
  { en: 'Start a focus session', zhCn: '开始一次专注', zhTw: '開始一次專注' },
  { en: "Velour's settings", zhCn: 'Velour 的设置', zhTw: 'Velour 的設定' },
  // Pluggable file indexers (Windows, Everything, Arke) and web engines of the user's own.
  { en: 'Find files with', zhCn: '文件搜索方式', zhTw: '檔案搜尋方式' },
  {
    en: 'Searches the whole disk through Everything; needs Everything installed and running',
    zhCn: '通过 Everything 搜索整个磁盘；需要安装并运行 Everything',
    zhTw: '透過 Everything 搜尋整個磁碟；需要安裝並執行 Everything',
  },
  {
    en: 'Everything was not found on this computer; the Windows index is used instead',
    zhCn: '此电脑上未找到 Everything；将改用 Windows 索引',
    zhTw: '此電腦上找不到 Everything；將改用 Windows 索引',
  },
  {
    en: 'Asks Arke through its integration API; needs Arke running with whole-computer search on',
    zhCn: '通过 Arke 的集成 API 查询；需要 Arke 正在运行并开启全盘搜索',
    zhTw: '透過 Arke 的整合 API 查詢；需要 Arke 正在執行並開啟全盤搜尋',
  },
  {
    en: 'Arke was not found on this computer; the Windows index is used instead',
    zhCn: '此电脑上未找到 Arke；将改用 Windows 索引',
    zhTw: '此電腦上找不到 Arke；將改用 Windows 索引',
  },
  { en: 'Own search engines', zhCn: '自定义搜索引擎', zhTw: '自訂搜尋引擎' },
  { en: 'Keyword', zhCn: '关键词', zhTw: '關鍵字' },
  { en: 'First word to type, e.g. gh', zhCn: '输入的第一个词，例如 gh', zhTw: '輸入的第一個詞，例如 gh' },
  { en: 'Name', zhCn: '名称', zhTw: '名稱' },
  { en: 'Shown on the row; empty uses the keyword', zhCn: '显示在结果行上；留空则使用关键词', zhTw: '顯示在結果列上；留空則使用關鍵字' },
  { en: 'Address', zhCn: '地址', zhTw: '位址' },
  { en: 'Words go where {query} or %s stands', zhCn: '搜索词会替换 {query} 或 %s', zhTw: '搜尋詞會取代 {query} 或 %s' },
  {
    en: 'Type the keyword, a space, then the words: “gh rust”. Fill keyword and address, then press Enter.',
    zhCn: '输入关键词、空格，再输入内容，例如“gh rust”。填好关键词和地址后按回车添加。',
    zhTw: '輸入關鍵字、空格，再輸入內容，例如「gh rust」。填好關鍵字和位址後按 Enter 新增。',
  },
  { en: 'That keyword is already in use', zhCn: '该关键词已被使用', zhTw: '該關鍵字已被使用' },
  {
    en: 'The keyword must be one word and cannot start with a sign like + or :',
    zhCn: '关键词必须是一个词，且不能以 + 或 : 这类符号开头',
    zhTw: '關鍵字必須是一個詞，且不能以 + 或 : 這類符號開頭',
  },
  { en: 'The address must start with http:// or https://', zhCn: '地址必须以 http:// 或 https:// 开头', zhTw: '位址必須以 http:// 或 https:// 開頭' },
  { en: 'Type a sum to calculate it, “timer 10” to start a timer.', zhCn: '输入算式即可计算，输入“计时 10”可启动计时器。', zhTw: '輸入算式即可計算，輸入「計時 10」可啟動計時器。' },
  { en: 'Windows index, Everything or Arke', zhCn: 'Windows 索引、Everything 或 Arke', zhTw: 'Windows 索引、Everything 或 Arke' },
  {
    en: 'Files appear on their own while typing, and after “+” only files',
    zhCn: '输入时会自动显示文件；输入“+”后只显示文件',
    zhTw: '輸入時會自動顯示檔案；輸入「+」後只顯示檔案',
  },
  // OpenCode Go limits, asked through the key or sign-in OpenCode keeps on this PC.
  { en: 'Asks OpenCode for your limits with the key on this PC', zhCn: '使用保存在本机的密钥向 OpenCode 查询额度', zhTw: '使用儲存在本機的金鑰向 OpenCode 查詢額度' },
  { en: 'Not found. Sign in to OpenCode Go to see its limits', zhCn: '未找到。登录 OpenCode Go 后即可查看额度', zhTw: '未找到。登入 OpenCode Go 後即可查看額度' },
  // Appearance: Monet accent from six colour families, custom date patterns, centred floating panels, new clipboard page.
  { en: 'Automatic; Monet blends six colours', zhCn: '自动跟随壁纸；莫奈混合六种主色', zhTw: '自動跟隨桌布；莫奈混合六種主色' },
  { en: 'Monet', zhCn: '莫奈取色', zhTw: '莫奈取色' },
  { en: 'Date format', zhCn: '日期格式', zhTw: '日期格式' },
  {
    en: 'Empty follows the language; tokens yyyy, MMM, dd, dddd',
    zhCn: '留空则跟随界面语言；可用 yyyy、MMM、dd、dddd 等格式符',
    zhTw: '留空則跟隨介面語言；可用 yyyy、MMM、dd、dddd 等格式符',
  },
  { en: 'Center core feature panels', zhCn: '居中核心功能面板', zhTw: '置中核心功能面板' },
  { en: 'Pill idle', zhCn: '胶囊待机', zhTw: '膠囊待機' },
  {
    en: 'Start, Home, search and the others open over the middle of the bar',
    zhCn: '开始菜单、主页、搜索等面板在任务栏正中上方打开',
    zhTw: '開始功能表、首頁、搜尋等面板在工作列正中央上方開啟',
  },
  // Plain copy: file search, the search panel's one-line hints, and the user's own engines. One thought per line.
  { en: 'Type a file name', zhCn: '输入文件名', zhTw: '輸入檔案名稱' },
  { en: 'No files found', zhCn: '没有找到文件', zhTw: '沒有找到檔案' },
  { en: 'Type what to search for', zhCn: '输入搜索内容', zhTw: '輸入搜尋內容' },
  { en: 'Type a PowerShell command', zhCn: '输入 PowerShell 命令', zhTw: '輸入 PowerShell 命令' },
  { en: 'Type a sum', zhCn: '输入算式', zhTw: '輸入算式' },
  { en: 'File search', zhCn: '文件搜索', zhTw: '檔案搜尋' },
  { en: 'Needs Everything running', zhCn: '需要开着 Everything', zhTw: '需要開著 Everything' },
  { en: 'Everything not found; using Windows Search', zhCn: '没找到 Everything，改用 Windows 搜索', zhTw: '沒找到 Everything，改用 Windows 搜尋' },
  {
    en: 'Needs Arke running with full-disk search on',
    zhCn: '需要开着 Arke 并开启全盘搜索',
    zhTw: '需要開著 Arke 並開啟全盤搜尋',
  },
  { en: 'Arke not found; using Windows Search', zhCn: '没找到 Arke，改用 Windows 搜索', zhTw: '沒找到 Arke，改用 Windows 搜尋' },
  { en: 'Search suggestions', zhCn: '搜索建议', zhTw: '搜尋建議' },
  { en: 'Your search engines', zhCn: '你的搜索引擎', zhTw: '你的搜尋引擎' },
  { en: 'Name (optional)', zhCn: '名称（可选）', zhTw: '名稱（可選）' },
  { en: '{query} stands for what you type', zhCn: '用 {query} 代表搜索词', zhTw: '用 {query} 代表搜尋詞' },
  { en: 'Type the keyword, a space, then the words.', zhCn: '输入关键词，空一格，再输入内容。', zhTw: '輸入關鍵字，空一格，再輸入內容。' },
  {
    en: 'Keyword must be one word without a leading sign',
    zhCn: '关键词只能是一个词，开头不能是符号',
    zhTw: '關鍵字只能是一個詞，開頭不能是符號',
  },
  { en: 'That keyword is already taken', zhCn: '这个关键词已经用过了', zhTw: '這個關鍵字已經用過了' },
  { en: 'Address must start with http:// or https://', zhCn: '网址要以 http:// 或 https:// 开头', zhTw: '網址要以 http:// 或 https:// 開頭' },
  // AI limits: rolling, week and month as three concentric rings on the bar.
  { en: 'Rolling', zhCn: '滚动', zhTw: '滾動' },
  { en: 'Three rings', zhCn: '三环', zhTw: '三環' },
  { en: 'Most used', zhCn: '用最多', zhTw: '用最多' },
  { en: 'Three rings: rolling, week and month', zhCn: '三环：滚动、周、月', zhTw: '三環：滾動、週、月' },
  // Quick settings: four new controls, and the IME and input layout group.
  { en: 'Mobile hotspot', zhCn: '移动热点', zhTw: '行動熱點' },
  { en: 'HDR', zhCn: 'HDR', zhTw: 'HDR' },
  { en: 'Colour profile', zhCn: '颜色配置文件', zhTw: '色彩設定檔' },
  { en: 'Touch keyboard', zhCn: '触摸键盘', zhTw: '觸控鍵盤' },
  { en: 'IME and input layout', zhCn: '输入法和输入布局', zhTw: '輸入法與輸入配置' },
  { en: 'IME mode', zhCn: '输入法模式', zhTw: '輸入法模式' },
  { en: 'Native input', zhCn: '本地语言输入', zhTw: '本地語言輸入' },
  { en: 'Direct input', zhCn: '直接输入', zhTw: '直接輸入' },
  { en: 'Language settings', zhCn: '语言设置', zhTw: '語言設定' },
  { en: 'No input layouts', zhCn: '没有输入布局', zhTw: '沒有輸入配置' },
  { en: 'More layouts…', zhCn: '更多布局…', zhTw: '更多配置…' },
  // Quick settings: the colour profile page.
  { en: 'This display', zhCn: '此显示器', zhTw: '此顯示器' },
  { en: 'Installed profiles', zhCn: '已安装的配置文件', zhTw: '已安裝的設定檔' },
  { en: 'Color Management', zhCn: '颜色管理', zhTw: '色彩管理' },
  { en: 'No colour profiles', zhCn: '没有颜色配置文件', zhTw: '沒有色彩設定檔' },
  { en: "HDR is on: choosing sets this display's HDR profile", zhCn: 'HDR 已开启：选择将设置此显示器的 HDR 配置文件', zhTw: 'HDR 已開啟：選擇將設定此顯示器的 HDR 設定檔' },
  { en: "HDR is off: choosing sets this display's SDR profile", zhCn: 'HDR 已关闭：选择将设置此显示器的 SDR 配置文件', zhTw: 'HDR 已關閉：選擇將設定此顯示器的 SDR 設定檔' },
  // Start: letter quick navigation, filled folder cards and background device rings.
  { en: 'Other scripts', zhCn: '其他文字', zhTw: '其他文字' },
  // Search history and multiple custom engines.
  { en: 'Search history', zhCn: '搜索历史', zhTw: '搜尋記錄' },
  {
    en: 'Keeps the last 50 searches and shows the latest six',
    zhCn: '保留最近 50 条搜索，并在搜索页显示最近 6 条',
    zhTw: '保留最近 50 筆搜尋，並在搜尋頁顯示最近 6 筆',
  },
  { en: 'Recent searches', zhCn: '最近搜索', zhTw: '最近搜尋' },
  { en: 'Clear history', zhCn: '清除搜索历史', zhTw: '清除搜尋記錄' },
  { en: 'Add search engine', zhCn: '添加搜索引擎', zhTw: '新增搜尋引擎' },
  { en: 'Add', zhCn: '添加', zhTw: '新增' },
  {
    en: 'You can add more than one; each uses its own keyword',
    zhCn: '可以添加多个，每个使用自己的关键词',
    zhTw: '可以新增多個，每個使用自己的關鍵詞',
  },
  // Wallpaper Monet tint and component shadow settings, applied result history wording, stale limits refresh.
  { en: 'Wallpaper tint', zhCn: '壁纸色调', zhTw: '桌面色調' },
  {
    en: 'How much wallpaper Monet colour tints the glass',
    zhCn: '壁纸莫奈色对玻璃着色的影响程度',
    zhTw: '桌布莫內色對玻璃著色的影響程度',
  },
  { en: 'Shadow', zhCn: '阴影', zhTw: '陰影' },
  {
    en: 'How strong the shadow under the bar and panels is',
    zhCn: '任务栏和面板下方阴影的强弱',
    zhTw: '工作列和面板下方陰影的強弱',
  },
  { en: 'Updated {}', zhCn: '更新于 {}', zhTw: '更新於 {}' },
  {
    en: 'Keeps the last 50 applied results and shows the latest six',
    zhCn: '保留最近 50 条应用过的结果，并在搜索页显示最近 6 条',
    zhTw: '保留最近 50 筆套用過的結果，並在搜尋頁顯示最近 6 筆',
  },
  // Optional high-priority autostart: ordinary Run entry or a logon task with higher priority (no admin rights).
  { en: 'Standard', zhCn: '标准', zhTw: '標準' },
  { en: 'High priority', zhCn: '高优先级', zhTw: '高優先級' },
  {
    en: 'Starts early with higher process priority',
    zhCn: '通过登录任务提前启动并提高进程优先级',
    zhTw: '透過登入工作提前啟動並提高處理程序優先級',
  },
  // Compact pill: live activity as a short capsule with an icon, short text or picture, and one action.
  { en: 'Compact pill', zhCn: '紧凑胶囊', zhTw: '緊湊膠囊' },
  {
    en: 'Live activity as a short capsule as high as the round bar buttons, with an icon, short text or picture, and one action',
    zhCn: '实时活动显示为与圆形栏按钮等高的短胶囊，含图标、短文字或图片及一个操作',
    zhTw: '即時活動顯示為與圓形列按鈕等高的短膠囊，含圖示、短文字或圖片及一個操作',
  },
  { en: 'Waiting', zhCn: '等待中', zhTw: '等待中' },
  { en: 'Full pill', zhCn: '完整胶囊', zhTw: '完整膠囊' },
  { en: 'Compact capsule', zhCn: '紧凑胶囊', zhTw: '緊湊膠囊' },
  { en: 'An upright bar already shows the pill in short form.', zhCn: '竖向任务栏的胶囊已经以简短形式显示。', zhTw: '垂直工作列的膠囊已經以簡短形式顯示。' },
  { en: 'Music in the pill', zhCn: '胶囊中的音乐', zhTw: '膠囊中的音樂' },
  {
    en: 'Full shows the title, lyrics and controls; compact shows a short capsule with an icon, a short text or picture',
    zhCn: '完整模式显示标题、歌词和操作；紧凑模式显示为带图标、短文字或图片的短胶囊',
    zhTw: '完整模式顯示標題、歌詞與操作；緊湊模式顯示為含圖示、短文字或圖片的短膠囊',
  },
  {
    en: 'The compact pill shows the album cover and live wave; keys, the progress line and lyrics belong to the full pill.',
    zhCn: '紧凑胶囊显示专辑封面和实时频谱；按键、进度线和歌词仅在完整胶囊中显示。',
    zhTw: '緊湊膠囊顯示專輯封面與即時頻譜；按鍵、進度線與歌詞僅在完整膠囊中顯示。',
  },
  // File search fallback notices, custom sites and opt-in browser bookmark sync.
  { en: '{} is not running; using Windows Search', zhCn: '{} 未在运行，已改用 Windows 搜索', zhTw: '{} 未在執行，已改用 Windows 搜尋' },
  { en: '{} was not found; using Windows Search', zhCn: '未找到 {}，已改用 Windows 搜索', zhTw: '找不到 {}，已改用 Windows 搜尋' },
  { en: 'Windows Search is not running; searching folders directly', zhCn: 'Windows 搜索未在运行，已直接搜索常用文件夹', zhTw: 'Windows 搜尋未在執行，已直接搜尋常用資料夾' },
  { en: '{} is not running; searching folders directly', zhCn: '{} 未在运行，已直接搜索常用文件夹', zhTw: '{} 未在執行，已直接搜尋常用資料夾' },
  { en: '{} was not found; searching folders directly', zhCn: '未找到 {}，已直接搜索常用文件夹', zhTw: '找不到 {}，已直接搜尋常用資料夾' },
  { en: 'File search is off in Settings', zhCn: '文件搜索已在设置中关闭', zhTw: '檔案搜尋已在設定中關閉' },
  { en: 'Live activity', zhCn: '实时活动', zhTw: '即時活動' },
  { en: 'Bookmark', zhCn: '书签', zhTw: '書籤' },
  { en: 'Manage', zhCn: '管理', zhTw: '管理' },
  { en: 'Your sites', zhCn: '你的网站', zhTw: '你的網站' },
  {
    en: "Type a site's name, alias or domain in Search to open it. Your own sites stay on this PC.",
    zhCn: '在搜索中输入网站名称、别名或域名即可打开。你自己添加的网站只保存在本机。',
    zhTw: '在搜尋中輸入網站名稱、別名或網域名稱即可開啟。你自己新增的網站只保存在本機。',
  },
  { en: 'Aliases (optional)', zhCn: '别名（可选）', zhTw: '別名（選填）' },
  { en: 'Separated by commas; a site opens by name, alias or domain', zhCn: '用逗号分隔；可通过名称、别名或域名打开网站', zhTw: '以逗號分隔；可透過名稱、別名或網域名稱開啟網站' },
  { en: 'Add site', zhCn: '添加网站', zhTw: '新增網站' },
  { en: 'Opens at its address when you type its name, alias or domain', zhCn: '输入名称、别名或域名时打开该网站', zhTw: '輸入名稱、別名或網域名稱時開啟該網站' },
  { en: 'That site is already there', zhCn: '这个网站已经添加过了', zhTw: '這個網站已經新增過了' },
  { en: 'Browser bookmarks', zhCn: '浏览器书签', zhTw: '瀏覽器書籤' },
  { en: 'Sync browser bookmarks', zhCn: '同步浏览器书签', zhTw: '同步瀏覽器書籤' },
  {
    en: 'Reads favorites from Edge, Chrome, Firefox and others on this PC; off by default, nothing is sent anywhere',
    zhCn: '读取本机 Edge、Chrome、Firefox 等浏览器的收藏夹；默认关闭，不会发送到任何地方',
    zhTw: '讀取本機 Edge、Chrome、Firefox 等瀏覽器的我的最愛；預設關閉，不會傳送到任何地方',
  },
  { en: 'No browser bookmarks found yet.', zhCn: '尚未找到浏览器书签。', zhTw: '尚未找到瀏覽器書籤。' },
  { en: 'Browser bookmarks synced: {}', zhCn: '已同步浏览器书签：{} 条', zhTw: '已同步瀏覽器書籤：{} 條' },
  {
    en: 'Each browser is off by default. Turn on only the browsers you want Velour to read bookmarks from; nothing leaves this PC.',
    zhCn: '每个浏览器默认关闭。只打开你允许 Velour 读取书签的浏览器；所有内容都不会离开本机。',
    zhTw: '每個瀏覽器預設關閉。只開啟你允許 Velour 讀取書籤的瀏覽器；所有內容都不會離開本機。',
  },
  // Virtual desktops: the icon-only island and its overview panel.
  { en: 'Icon only', zhCn: '仅图标', zhTw: '僅圖示' },
  { en: 'Current', zhCn: '当前', zhTw: '目前' },
  { en: 'Close current desktop', zhCn: '关闭当前桌面', zhTw: '關閉目前桌面' },
  // Live status: the capsule on Home opens a panel with the permissions in use and every agent.
  { en: 'Live status', zhCn: '实时状态', zhTw: '即時狀態' },
  { en: 'See live status', zhCn: '查看实时状态', zhTw: '檢視即時狀態' },
  { en: '+{} more', zhCn: '另有 {} 个', zhTw: '另有 {} 個' },
  { en: 'Permissions', zhCn: '权限', zhTw: '權限' },
  { en: '{} in use', zhCn: '{} 项正在使用', zhTw: '{} 項正在使用' },
  { en: 'In use now', zhCn: '使用中', zhTw: '使用中' },
  { en: 'Screen sharing', zhCn: '屏幕共享', zhTw: '螢幕分享' },
  { en: 'No permissions in use', zhCn: '当前没有应用在使用权限', zhTw: '目前沒有應用程式在使用權限' },
  { en: 'No agents are running', zhCn: '当前没有智能体在运行', zhTw: '目前沒有智慧體在執行' },
  { en: 'Open in {}', zhCn: '在 {} 中打开', zhTw: '在 {} 中開啟' },
  // Fused islands: one capsule per row of the bar.
  { en: 'Fuse islands in each row', zhCn: '同区岛屿融合', zhTw: '同區島嶼融合' },
  {
    en: 'The islands on each side share one capsule: left, middle and right',
    zhCn: '同一侧的岛屿共用一颗胶囊：左岛、中岛、右岛',
    zhTw: '同一側的島嶼共用一顆膠囊：左島、中島、右島',
  },
];

/** @param {string} code @param {{ en: string, zhCn: string, zhTw: string }} t */
function translation(code, t) {
  if (code === 'zh-cn') return t.zhCn;
  if (code === 'zh-tw') return t.zhTw;
  return t.en; // a readable placeholder until somebody writes better words
}

let changed = 0;
for (const file of readdirSync(dir).filter((f) => f.endsWith('.txt') && f !== 'en.txt')) {
  const code = file.replace(/\.txt$/, '');
  const path = join(dir, file);
  const text = readFileSync(path, 'utf8');
  const keys = new Set(
    text
      .split('\n')
      .filter((l) => l && !l.startsWith('@'))
      .map((l) => l.split(' = ')[0]),
  );
  const add = [];
  for (const t of NEW_TEXTS) {
    if (keys.has(t.en)) continue;
    if (t.en.includes('\n') || t.en.includes(' = ')) throw new Error(`bad key: ${t.en}`);
    add.push(`${t.en} = ${translation(code, t)}`);
    keys.add(t.en);
  }
  if (add.length === 0) continue;
  const sep = text.endsWith('\n') || text.length === 0 ? '' : '\n';
  writeFileSync(path, text + sep + add.join('\n') + '\n', 'utf8');
  changed += add.length;
  console.log(`${file}: +${add.length}`);
}
console.log(`added ${changed} lines`);
