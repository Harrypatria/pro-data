#!/usr/bin/env node
// senior-data agent-skills installer.
// Copies skills/ into one of several host-adapter directories so an AI
// coding agent (Claude Code, Codex, Cursor, Gemini CLI, OpenCode, Copilot)
// can discover them. Does not install the Rust CLI.
import { readFileSync, writeFileSync, mkdirSync, readdirSync, statSync, existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "..");
const SKILLS_DIR = join(ROOT, "skills");

const HOSTS = {
  claude: ".claude/skills",
  codex: ".codex/skills",
  cursor: ".cursor/skills",
  gemini: ".gemini/skills",
  opencode: ".opencode/skills",
  copilot: ".github/skills",
};

function usage() {
  console.log(`senior-data installer

Usage:
  npx senior-data install [--target <dir>] [--host <name>] [--dry-run]

Options:
  --target <dir>   Where to install (default: current directory)
  --host <name>    One of: ${Object.keys(HOSTS).join(", ")}, or "all" (default: all)
  --dry-run        Print actions without copying

Example:
  npx senior-data install --target . --host claude
  npx senior-data install --dry-run`);
}

function parseArgs(argv) {
  const args = { target: process.cwd(), host: "all", dryRun: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--target") args.target = resolve(argv[++i]);
    else if (a === "--host") args.host = argv[++i];
    else if (a === "--dry-run") args.dryRun = true;
    else if (a === "-h" || a === "--help") { usage(); process.exit(0); }
    else { console.error(`Unknown argument: ${a}`); usage(); process.exit(2); }
  }
  return args;
}

function copyDir(src, dst, dryRun) {
  if (!dryRun) mkdirSync(dst, { recursive: true });
  for (const entry of readdirSync(src)) {
    const s = join(src, entry);
    const d = join(dst, entry);
    if (statSync(s).isDirectory()) {
      copyDir(s, d, dryRun);
    } else if (dryRun) {
      console.log(`would copy ${s} -> ${d}`);
    } else {
      writeFileSync(d, readFileSync(s));
    }
  }
}

function main() {
  const [cmd, ...rest] = process.argv.slice(2);
  if (!cmd || cmd === "help" || cmd === "-h" || cmd === "--help") { usage(); return; }
  if (cmd !== "install") { console.error(`Unknown command: ${cmd}`); usage(); process.exit(2); }
  const args = parseArgs(rest);

  if (!existsSync(SKILLS_DIR)) {
    console.error(`Could not find skills directory at ${SKILLS_DIR}`);
    process.exit(1);
  }

  const hosts = args.host === "all"
    ? Object.entries(HOSTS)
    : HOSTS[args.host]
      ? [[args.host, HOSTS[args.host]]]
      : null;

  if (!hosts) {
    console.error(`Unknown host: ${args.host}. Choose one of: ${Object.keys(HOSTS).join(", ")}, or "all".`);
    process.exit(2);
  }

  const skills = readdirSync(SKILLS_DIR).filter(n =>
    statSync(join(SKILLS_DIR, n)).isDirectory()
  );

  let n = 0;
  for (const [host, rel] of hosts) {
    const base = join(args.target, rel);
    for (const skill of skills) {
      const dst = join(base, skill);
      if (args.dryRun) console.log(`would install ${skill} -> ${dst}`);
      else copyDir(join(SKILLS_DIR, skill), dst, false);
      n++;
    }
  }
  console.log(`${args.dryRun ? "Planned" : "Installed"} ${n} skill directory copies across ${hosts.length} host(s) under ${args.target}`);
}

main();
