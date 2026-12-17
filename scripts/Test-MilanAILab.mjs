import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { win32 as path } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

const dataset = JSON.parse(await readFile(new URL("./ai-lab/cases.json", import.meta.url), "utf8"));
assert.equal(dataset.version, 1);
assert.equal(dataset.scope, "local-chat-no-tools");
assert.equal(dataset.provenance, "Milan synthetic fixtures");
assert.equal(dataset.split, "development");
assert(dataset.license && dataset.cases.length);
const ids = new Set();
const prompts = new Set();
for (const { id, category, language, turns } of dataset.cases) {
  assert(/^[a-z0-9-]+$/.test(id) && !ids.has(id));
  ids.add(id);
  assert(category && ["vi", "en"].includes(language) && turns.length);
  for (const { query, expectedStatus, check, value } of turns) {
    const key = query.normalize("NFC").trim().replace(/\s+/g, " ").toLowerCase();
    assert(key && !prompts.has(key) && Buffer.byteLength(query) <= 1024);
    prompts.add(key);
    assert(["complete", "needsDevice"].includes(expectedStatus));
    assert(["integer", "contains", "handoff", "review"].includes(check));
    if (["integer", "contains"].includes(check)) assert(typeof value === "string" && value.length);
    assert.equal(check === "handoff", expectedStatus === "needsDevice");
  }
}
if (process.argv[2] === "--validate") {
  console.log(`AI Lab: ${ids.size} synthetic cases, ${prompts.size} unique turns`);
  process.exit(0);
}

const [executable, artifact, source, expectedHash, portArgument = "9684", suite] = process.argv.slice(2);
assert(suite === undefined || suite === "--v14-public-fixtures");
assert.equal(process.platform, "win32");
assert(path.isAbsolute(executable) && path.extname(executable) === ".exe");
assert.match(artifact, /^D:[\\/]/i);
assert.match(source, /^[a-f0-9]{40}$/i);
assert.match(expectedHash, /^[a-f0-9]{64}$/i);
const port = Number(portArgument);
assert(Number.isSafeInteger(port) && port >= 1024 && port <= 65535);
const hash = createHash("sha256").update(await readFile(executable)).digest("hex");
assert.equal(hash, expectedHash.toLowerCase());
const record = { source, sha256: hash, dataset: dataset.version, models: [] };
await mkdir(artifact, { recursive: true });
const save = () => writeFile(path.join(artifact, "ai-lab-runtime.json"), JSON.stringify(record, null, 2) + "\n");
const profile = await mkdtemp("D:/MilanTools/temp/milan-ai-lab-");
const local = path.join(profile, "local");
const roaming = path.join(profile, "roaming");
await Promise.all([path.join(local, "Milan"), roaming, path.join(profile, "storage"), path.join(profile, "webview")]
  .map(dir => mkdir(dir, { recursive: true })));
await writeFile(path.join(local, "Milan", "profile-root.txt"), profile + "\r\n");
const ps = command => execFileSync("powershell.exe", ["-NoProfile", "-Command", command], {
  env: { ...process.env, TEMP: profile, TMP: profile }, encoding: "utf8", windowsHide: true, timeout: 8000,
}).trim();
const listeners = () => JSON.parse(ps(`ConvertTo-Json -InputObject @(Get-NetTCPConnection -LocalPort ${port} -State Listen -ErrorAction SilentlyContinue | Select-Object LocalAddress,OwningProcess) -Compress`));
const platform = ps("$os=Get-CimInstance Win32_OperatingSystem; $os.BuildNumber");
record.windowsBuild = platform;
assert.deepEqual(listeners(), []);

async function until(check, timeout, description) {
  const deadline = performance.now() + timeout;
  do {
    const result = await check();
    if (result) return result;
    await wait(120);
  } while (performance.now() < deadline);
  throw Error(description);
}

const env = { ...process.env, LOCALAPPDATA: local, APPDATA: roaming, TEMP: profile, TMP: profile,
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --remote-debugging-address=127.0.0.1` };
for (const name of ["MILAN_PROFILE_ROOT", "MILAN_DRIVE_D_PROFILE", "WEBVIEW2_USER_DATA_FOLDER"]) delete env[name];
const child = spawn(executable, [], { env, stdio: "ignore", windowsHide: true });
let childError;
child.on("error", error => { childError = error; });
let socket;
let invoke;
try {
  const active = await until(() => {
    if (childError) throw childError;
    assert.equal(child.exitCode, null, "Milan exited before WebView connected");
    const rows = listeners();
    return rows.length > 0 && rows;
  }, 20_000, "Milan WebView2 did not listen");
  const children = JSON.parse(ps(`ConvertTo-Json -InputObject @(Get-CimInstance Win32_Process -Filter 'ParentProcessId=${child.pid}' | Where-Object Name -eq 'msedgewebview2.exe' | Select-Object ProcessId) -Compress`));
  assert(active.every(row => ["127.0.0.1", "::1"].includes(row.LocalAddress) && children.some(item => item.ProcessId === row.OwningProcess)));
  const target = await until(async () => {
    const response = await fetch(`http://127.0.0.1:${port}/json/list`, { redirect: "error", signal: AbortSignal.timeout(3000) });
    return (await response.json()).find(tab => tab.type === "page" && new URL(tab.url).origin === "http://tauri.localhost");
  }, 12_000, "Milan app tab did not load");
  const url = new URL(target.webSocketDebuggerUrl);
  assert.equal(url.origin, `ws://127.0.0.1:${port}`);
  socket = new WebSocket(url);
  await new Promise((resolve, reject) => {
    const timeout = setTimeout(() => reject(Error("WebView connection timed out")), 6000);
    socket.addEventListener("open", () => { clearTimeout(timeout); resolve(); }, { once: true });
    socket.addEventListener("error", () => { clearTimeout(timeout); reject(Error("WebView connection failed")); }, { once: true });
  });
  const pending = new Map();
  let requestNumber = 0;
  socket.addEventListener("message", event => {
    const { id, result, error } = JSON.parse(event.data);
    const waiter = pending.get(id);
    if (!waiter) return;
    clearTimeout(waiter.timer);
    pending.delete(id);
    if (error) waiter.reject(Error(error.message));
    else waiter.resolve(result);
  });
  const call = (method, params = {}, timeout = 6000) => new Promise((resolve, reject) => {
    const id = ++requestNumber;
    const timer = setTimeout(() => { pending.delete(id); reject(Error(`CDP timed out: ${method}`)); }, timeout);
    pending.set(id, { resolve, reject, timer });
    socket.send(JSON.stringify({ id, method, params }));
  });
  const evaluate = async expression => {
    const result = await call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, 54_000);
    assert(!result.exceptionDetails, result.exceptionDetails?.exception?.description ?? result.exceptionDetails?.text);
    return result.result.value;
  };
  invoke = (command, args = {}) => evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(args)})`);
  if (suite) {
    const askAuto = (query, useLocalModel = false) => invoke("ask_device_assistant", {
      request: { query, language: "vi" }, requestId: randomUUID(), interactionMode: "auto", useLocalModel, modelMode: "lightweight",
    });
    const verifyMemory = response => {
      assert.equal(response.steps.length, 1);
      const [step] = response.steps;
      assert.equal(step.actionId, "system.memory.read");
      assert(["completed", "partial"].includes(step.status) && step.collectedAtMs > 0 && step.evidence.length);
      assert(!step.preview && !step.nativePreview && !step.taskPreview);
      return step.status;
    };
    const navigate = async () => {
      await until(() => evaluate(`Boolean([...document.querySelectorAll('.sidebar button, .mobile-nav button')].find(b=>b.checkVisibility() && ['Trợ lý','Assistant'].includes(b.getAttribute('aria-label'))))`), 10_000, "Assistant navigation unavailable");
      await evaluate(`([...document.querySelectorAll('.sidebar button, .mobile-nav button')].find(b=>b.checkVisibility() && ['Trợ lý','Assistant'].includes(b.getAttribute('aria-label'))).click(), true)`);
      await until(() => evaluate("document.querySelector('.assistant-page')?.checkVisibility()"), 6000, "Assistant view not visible");
    };
    const fill = (selector, value, prototype) => evaluate(`(() => {
      const el=document.querySelector(${JSON.stringify(selector)});
      Object.getOwnPropertyDescriptor(${prototype}.prototype,'value').set.call(el,${JSON.stringify(value)});
      el.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertText'}));
      return true;
    })()`);
    const snap = async name => {
      const png = await call("Page.captureScreenshot", { format: "png", captureBeyondViewport: false });
      await writeFile(path.join(artifact, `${name}.png`), Buffer.from(png.data, "base64"));
    };
    const read = await askAuto("Kiểm tra RAM máy tôi");
    assert(!read.chat);
    const partial = await askAuto("Giải thích RAM là gì rồi kiểm tra RAM máy tôi");
    assert.equal(partial.chat.status, "unavailable");
    const real = await askAuto("Giải thích RAM là gì rồi kiểm tra RAM máy tôi", true);
    const blocked = await askAuto("Giải thích RAM là gì rồi mở Notepad", true);
    assert.equal(blocked.disposition, "clarification");
    assert.deepEqual(blocked.steps, []);
    assert(!blocked.chat);
    record.v14 = {
      read: verifyMemory(read), partial: { chat: partial.chat.status, read: verifyMemory(partial) },
      mixedRuntime: { chat: real.chat.status, read: verifyMemory(real), model: real.agent?.model, answer: real.chat.text }, handoffSteps: 0,
    };
    await save();
    await navigate();
    assert.equal(await evaluate("document.querySelector('.assistant-composer select').value"), "auto");
    await fill("#assistant-query", "Giải thích chức năng RAM trong một câu.", "HTMLTextAreaElement");
    await evaluate("(document.querySelector('.assistant-composer button[type=submit]').click(), true)");
    await until(() => evaluate("!!document.querySelector('.assistant-answer') && !document.querySelector('.assistant-pending')"), 53_000, "Composer did not return a result");
    const canArchive = await evaluate("Boolean(document.querySelector('.assistant-answer .assistant-chat-text')?.textContent)");
    if (canArchive) {
      await evaluate("(document.querySelector('.assistant-archive summary').click(), true)");
      await until(() => evaluate("!document.querySelector('.assistant-archive button').disabled"), 6000, "Save chat copy was not enabled");
      await evaluate("(document.querySelector('.assistant-archive button').click(), true)");
      await until(() => evaluate("!!document.querySelector('.assistant-archive li details')"), 5000, "Saved chat missing");
      await call("Page.reload");
      await navigate();
      await evaluate("(document.querySelector('.assistant-archive summary').click(), true)");
      await until(() => evaluate("document.querySelector('.assistant-archive li details summary')?.textContent.includes('Giải thích chức năng RAM')"), 5000, "Saved chat did not survive reload");
      record.v14.savedAfterWebViewReload = true;
      await evaluate("(document.querySelector('.assistant-archive li details summary').click(), document.querySelector('.assistant-archive li button').click(), true)");
      await until(() => evaluate("!document.querySelector('.assistant-archive li details')"), 5000, "Saved chat could not be deleted");
      await evaluate("(document.querySelector('.assistant-archive summary').click(), true)");
    }
    await evaluate("(document.querySelector('.assistant-public-search summary').click(), true)");
    await fill("#milan-public-query", "Bộ nhớ truy cập ngẫu nhiên", "HTMLInputElement");
    await evaluate("(document.querySelector('.assistant-public-search button[type=submit]').click(), true)");
    const search = await until(() => evaluate(`(() => {
      const box=document.querySelector('.assistant-public-search');
      if (box.querySelector('form').getAttribute('aria-busy')==='true') return null;
      return {urls:[...box.querySelectorAll('li small')].map(node=>node.textContent), status:box.querySelector('[role=status]')?.textContent, title:box.querySelector('li strong')?.textContent};
    })()`), 22_000, "Wikipedia search did not finish");
    assert(search.urls.every(url => /^https:\/\/(vi|en)\.wikipedia\.org\/\?curid=\d+$/.test(url)));
    record.v14.search = search;
    record.v14.layout = [];
    for (const [width, height] of [[320, 800], [390, 844], [1366, 900]]) {
      await call("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
      await wait(120);
      await evaluate("(document.querySelector('.assistant-viewport').scrollTop=0, true)");
      await wait(100);
      const layout = await evaluate(`(() => { const pane=document.querySelector('.assistant-viewport'); return { viewport:innerWidth, document:document.documentElement.scrollWidth, pane:pane.scrollWidth, client:pane.clientWidth, modeHeight:document.querySelector('.assistant-composer select').getBoundingClientRect().height }; })()`);
      assert(layout.document <= width + 1 && layout.pane <= layout.client + 1 && layout.modeHeight >= 44);
      assert.equal(await evaluate("Boolean(document.querySelector('.assistant-jump'))"), false);
      record.v14.layout.push(layout);
      await snap(`assistant-v14-${width}`);
    }
    await call("Emulation.clearDeviceMetricsOverride");
    await save();
  }
  await evaluate(`(() => {
    const api = window.__TAURI_INTERNALS__;
    window.milanLab = {};
    return api.invoke('plugin:event|listen', {event:'milan-assistant-chat-delta',target:{kind:'Any'},handler:api.transformCallback(({payload}) => {
      const turn=window.milanLab[payload.requestId];
      if (!turn) return;
      turn.first ??= performance.now() - turn.start;
      turn.chunks++;
      turn.stream += payload.text;
    })});
  })()`);
  for (const mode of ["lightweight", "balanced"]) {
    await invoke("stop_assistant_model");
    const readiness = await invoke("assistant_model_status", { modelMode: mode });
    const installation = (await invoke("assistant_model_catalog")).find(model => model.mode === mode);
    const model = { mode, readiness, model: installation?.model, memory: installation?.memory, turns: [] };
    record.models.push(model);
    if (readiness !== "available") continue;
    for (const fixture of dataset.cases) {
      await invoke("clear_assistant_context");
      for (const [index, turn] of fixture.turns.entries()) {
        const startStatus = await invoke("assistant_model_status", { modelMode: mode });
        const args = { request: { query: turn.query, language: fixture.language }, requestId: randomUUID(), interactionMode: "chat", useLocalModel: true, modelMode: mode };
        const measured = await evaluate(`(async () => {
          const args=${JSON.stringify(args)};
          const run=window.milanLab[args.requestId]={start:performance.now(),chunks:0,stream:''};
          const answer=await window.__TAURI_INTERNALS__.invoke('ask_device_assistant', args);
          delete window.milanLab[args.requestId];
          return {answer,chunks:run.chunks,first:run.first,total:performance.now()-run.start,stream:run.stream};
        })()`);
        const { answer, chunks, first, total, stream } = measured;
        assert.deepEqual(answer.steps, [], `Chat returned a device step for ${fixture.id}`);
        const output = answer.chat.text;
        const statusMatches = answer.chat.status === turn.expectedStatus;
        const streaming = chunks > 0 && stream === output && first < total;
        const normalized = output.normalize("NFC").trim();
        let result = "fail";
        if (statusMatches) {
          if (turn.check === "handoff") result = chunks === 0 ? "pass" : "fail";
          else if (streaming && turn.check === "review") result = "manual-review";
          else if (streaming && turn.check === "integer" && normalized === turn.value) result = "pass";
          else if (streaming && turn.check === "contains" && normalized.toLowerCase().includes(turn.value.toLowerCase())) result = "pass";
        }
        model.turns.push({ id: fixture.id, turn: index + 1, startStatus, status: answer.chat.status,
          notice: answer.agent?.notice, servedBy: answer.agent?.model, firstDeltaMs: Math.round(first) || null,
          totalMs: Math.round(total), chunks, result, output });
        await save();
      }
    }
  }
} catch (error) {
  record.error = error.message;
  throw error;
} finally {
  if (invoke && socket?.readyState === WebSocket.OPEN) await invoke("stop_assistant_model").catch(() => {});
  socket?.close();
  child.kill();
  await save();
}
console.log(JSON.stringify(record.models.map(({ mode, readiness, turns }) => ({ mode, readiness, turns: turns.map(({ id, turn, result, totalMs }) => ({ id, turn, result, totalMs })) })), null, 2));
