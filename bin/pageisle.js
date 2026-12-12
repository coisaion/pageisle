#!/usr/bin/env node

const { spawn } = require("node:child_process");
const path = require("node:path");
const fs = require("node:fs");

if (process.platform !== "win32") {
  console.error("PageIsle currently supports Windows only.");
  process.exit(1);
}

const executable = path.join(__dirname, "..", "vendor", "PageIsle.exe");
if (!fs.existsSync(executable)) {
  console.error("PageIsle executable is missing from the npm package.");
  process.exit(1);
}

const child = spawn(executable, [], {
  detached: true,
  stdio: "ignore",
  windowsHide: false
});

child.unref();
console.log("PageIsle started.");
