/**
 * CI 循环验证 CLI：start / poll / status
 * path: scripts/ci-loop.mjs
 * version: 2.0.2
 */
import { loadConfig } from './ci-loop/config.mjs';
import { startLoop, statusOutput } from './ci-loop/orchestrate.mjs';
import { pollOnce } from './ci-loop/poll.mjs';

const command = process.argv[2] || 'status';
const shaArg = process.argv[3] || '';

async function main() {
  const config = await loadConfig();
  // 总开关：CI_LOOP_ENABLED=0 时整条链路（含 post-commit 启动的本进程）立即退出
  if (!config.enabled) {
    console.log('[ci-loop] CI_LOOP_ENABLED=0，已禁用');
    return;
  }
  if (command === 'start') {
    const result = await startLoop(config, shaArg);
    console.log(`[ci-loop] start → ${result.status || 'unknown'}${result.reason ? `：${result.reason}` : ''}`);
    return;
  }
  if (command === 'poll') {
    const result = await pollOnce(config, null);
    console.log(JSON.stringify(result));
    return;
  }
  if (command === 'status') {
    // 纯 JSON 输出，供 IDE 自动化代理直接解析
    console.log(JSON.stringify(await statusOutput(config), null, 2));
    return;
  }
  console.error(`[ci-loop] 未知子命令：${command}（支持 start / poll / status）`);
  process.exitCode = 2;
}

main().catch((e) => {
  console.error(`[ci-loop] 执行失败：${e.message}`);
  process.exitCode = 1;
});
