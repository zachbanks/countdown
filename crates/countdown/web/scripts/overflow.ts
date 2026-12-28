/**
 * Fails when a page scrolls sideways on a phone: loads the URL in headless
 * Chrome at 390 px (an iPhone 14/15/16) and compares the page's scroll width
 * with its viewport width. No dependencies: it speaks the DevTools protocol
 * over Node's built-in WebSocket.
 *
 * Usage: node scripts/overflow.ts <url> (set CHROME to pick the browser).
 */
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const PHONE_WIDTH = 390;
const PHONE_HEIGHT = 844;
const TIMEOUT_MS = 30_000;
const BROWSERS = [
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
  "/opt/homebrew/bin/chromium",
];

type Message = { id?: number; method?: string; result?: unknown; error?: { message: string } };
type Overflow = { viewport: number; scroll: number; wide: string[] };

/** Runs in the page: the widths, plus the outermost elements past the right edge. */
function measure(): Promise<Overflow> {
  return document.fonts.ready.then(() => {
    const viewport = document.documentElement.clientWidth;
    const wide: string[] = [];
    for (const el of document.querySelectorAll<HTMLElement>("body *")) {
      const parent = el.parentElement;
      const beyond = (node: Element) => node.getBoundingClientRect().right > viewport + 0.5;
      // Content inside its own scroller (like the top tabs) does not widen the page.
      const scrolls = parent && getComputedStyle(parent).overflowX !== "visible";
      if (beyond(el) && !scrolls && !(parent && parent !== document.body && beyond(parent))) {
        wide.push(`${el.tagName.toLowerCase()}.${el.className} ${Math.round(el.getBoundingClientRect().width)}px`);
      }
    }
    return { viewport, scroll: document.documentElement.scrollWidth, wide };
  });
}

function findBrowser(): string {
  const browser = process.env.CHROME ?? BROWSERS.find((path) => existsSync(path));
  if (!browser) throw new Error(`No Chrome found; set CHROME to its path (tried ${BROWSERS.join(", ")})`);
  return browser;
}

/** Starts headless Chrome and resolves with the DevTools port it prints. */
function launch(browser: string, profile: string) {
  const child = spawn(browser, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`,
    "--no-first-run", "--no-default-browser-check", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const port = new Promise<string>((resolve, reject) => {
    let log = "";
    child.stderr.on("data", (chunk: Buffer) => {
      log += chunk.toString();
      const found = /DevTools listening on ws:\/\/[^:]+:(\d+)\//.exec(log);
      if (found?.[1]) resolve(found[1]);
    });
    child.on("exit", (code) => reject(new Error(`Chrome exited (${code}) before DevTools started:\n${log}`)));
  });
  return { child, port };
}

/** A minimal DevTools client: send(method, params) resolves with the result. */
async function connect(port: string) {
  const target = await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" });
  const { webSocketDebuggerUrl } = (await target.json()) as { webSocketDebuggerUrl: string };
  const socket = new WebSocket(webSocketDebuggerUrl);
  await new Promise((resolve, reject) => { socket.onopen = resolve; socket.onerror = reject; });
  const waiting = new Map<number | string, (message: Message) => void>();
  socket.onmessage = (event) => {
    const message = JSON.parse(String(event.data)) as Message;
    waiting.get(message.id ?? message.method ?? "")?.(message);
  };
  let next = 0;
  const send = (method: string, params: object = {}) => new Promise<Message>((resolve, reject) => {
    const id = ++next;
    waiting.set(id, (message) => (message.error ? reject(new Error(`${method}: ${message.error.message}`))
      : resolve(message)));
    socket.send(JSON.stringify({ id, method, params }));
  });
  const event = (method: string) => new Promise<Message>((resolve) => waiting.set(method, resolve));
  return { send, event, close: () => socket.close() };
}

/** Loads url at phone width and returns the page's widths. */
async function checkOverflow(url: string): Promise<Overflow> {
  const profile = mkdtempSync(join(tmpdir(), "overflow-"));
  const { child, port } = launch(findBrowser(), profile);
  const timer = setTimeout(() => child.kill(), TIMEOUT_MS);
  try {
    const page = await connect(await port);
    await page.send("Emulation.setDeviceMetricsOverride",
      { width: PHONE_WIDTH, height: PHONE_HEIGHT, deviceScaleFactor: 2, mobile: true });
    await page.send("Page.enable");
    const loaded = page.event("Page.loadEventFired");
    await page.send("Page.navigate", { url });
    await loaded;
    const reply = await page.send("Runtime.evaluate",
      { expression: `(${measure.toString()})()`, awaitPromise: true, returnByValue: true });
    page.close();
    return (reply.result as { result: { value: Overflow } }).result.value;
  } finally {
    clearTimeout(timer);
    child.kill();
    rmSync(profile, { recursive: true, force: true, maxRetries: 3 });
  }
}

if (import.meta.main) {
  const url = process.argv[2];
  if (!url) throw new Error("Usage: node scripts/overflow.ts <url>");
  const { viewport, scroll, wide } = await checkOverflow(url);
  if (scroll > viewport) {
    console.error(`${url} is ${scroll - viewport}px wider than a ${viewport}px phone.`);
    console.error(`Too wide:\n  ${wide.join("\n  ")}`);
    process.exit(1);
  }
  console.log(`${url}: no horizontal overflow at ${viewport}px`);
}
