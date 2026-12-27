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
  { en: "Smooth's settings", zhCn: 'Smooth 的设置', zhTw: 'Smooth 的設定' },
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
