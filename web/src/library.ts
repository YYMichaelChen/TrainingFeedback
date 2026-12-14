const template = {
  格式: '动作指导 v1',
  动作名称: '',
  类别: '',
  体位: '',
  主要部位: [''],
  次要部位: [],
  目的: '',
  起始姿势: '',
  动作步骤: ['', ''],
  呼吸: '',
  计数: '',
  节奏: '',
  预期感受: [''],
  常见错误: [''],
  停止条件: [''],
  降低难度: [''],
  增加难度: [''],
  器械: [],
  适用范围: '',
  注意事项: '',
};

export const templates = {
  json: JSON.stringify(template, null, 2),
  md: Object.entries(template).map(([key, value]) => {
    if (key === '格式') return `# ${value}`;
    const body = Array.isArray(value) ? (value.length ? value.map(() => '- ').join('\n') : '[]') : '';
    return `## ${key}\n${body}`;
  }).join('\n\n'),
};

export type GuideFormat = keyof typeof templates;

export const guideRules = '类别填「主动作」或「辅助动作」。体位选仰卧、俯卧、侧卧、四点支撑、坐姿、跪姿、站姿、混合体位或体位未注明。仅次要部位和器械可用 [] 表示无，其余文字和列表均须填写。';

export function rewritePrompt(format: GuideFormat) {
  const syntax = format === 'json'
    ? '只输出一个合法的 JSON 对象，保持字段类型，列表每项为字符串。'
    : '只输出 Markdown，保留一级标题和所有二级标题。每个文本字段写一行，列表每项独占一行，以「- 」开头。';
  return `请将我提供的单个动作指导整理成下面的模板。保留原意、步骤顺序、计数口径和安全限制，不要自行补充训练剂量或虚构缺失信息。若信息不足，先列出缺项向我提问，暂不输出文件。\n${guideRules}\n信息完整后，${syntax}保留格式标识，字段不得增加、删除、改名或重复。按实际条目数填写列表。不要输出代码围栏、解释、图片或路径。\n\n模板：\n${templates[format]}\n\n待整理的动作指导：\n`;
}

export async function fileBytes(file: File, maxBytes?: number): Promise<number[]> {
  if (maxBytes !== undefined && file.size > maxBytes) {
    throw new Error(`文件超过 ${Math.floor(maxBytes / (1024 * 1024))} MiB 上限。`);
  }
  return Array.from(new Uint8Array(await file.arrayBuffer()));
}
