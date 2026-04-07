#!/usr/bin/env node

"use strict";

const { execSync } = require("child_process");
const fs = require("fs");
const path = require("path");
const https = require("https");
const { createGunzip } = require("zlib");

const PACKAGE = require("../package.json");
const VERSION = PACKAGE.version;
const REPO = "dipankar/hubspot-cli";
const BIN_DIR = path.join(__dirname, "..", "bin");

const PLATFORM_MAP = {
  "linux-x64": {
    artifact: "hubspot-cli-linux-x86_64",
    ext: "tar.gz",
  },
  "linux-x64-musl": {
    artifact: "hubspot-cli-linux-x86_64-musl",
    ext: "tar.gz",
  },
  "darwin-x64": {
    artifact: "hubspot-cli-darwin-x86_64",
    ext: "tar.gz",
  },
  "darwin-arm64": {
    artifact: "hubspot-cli-darwin-aarch64",
    ext: "tar.gz",
  },
  "win32-x64": {
    artifact: "hubspot-cli-windows-x86_64",
    ext: "zip",
  },
};

function getPlatformKey() {
  const platform = process.platform;
  const arch = process.arch;
  const key = `${platform}-${arch}`;

  if (PLATFORM_MAP[key]) {
    return key;
  }

  // On Linux, try musl variant if glibc version is too old
  if (platform === "linux" && arch === "x64") {
    try {
      const lddOutput = execSync("ldd --version 2>&1 || true", {
        encoding: "utf8",
      });
      if (!lddOutput.includes("GLIBC") && !lddOutput.includes("glibc")) {
        return "linux-x64-musl";
      }
    } catch {
      // Fall through to default
    }
    return key;
  }

  return null;
}

function fetch(url) {
  return new Promise((resolve, reject) => {
    https
      .get(url, { headers: { "User-Agent": "hubspot-cli-npm" } }, (res) => {
        if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
          return fetch(res.headers.location).then(resolve, reject);
        }
        if (res.statusCode !== 200) {
          return reject(new Error(`HTTP ${res.statusCode} fetching ${url}`));
        }
        resolve(res);
      })
      .on("error", reject);
  });
}

function extractTarGz(stream, destDir) {
  return new Promise((resolve, reject) => {
    const gunzip = createGunzip();
    const chunks = [];

    stream.pipe(gunzip);

    gunzip.on("data", (chunk) => chunks.push(chunk));
    gunzip.on("end", () => {
      const buffer = Buffer.concat(chunks);
      // Simple tar extraction — find the "hubspot" file in the tar archive
      let offset = 0;
      while (offset < buffer.length) {
        const header = buffer.slice(offset, offset + 512);
        if (header.every((b) => b === 0)) break;

        const fileName = header.toString("utf8", 0, 100).replace(/\0/g, "").trim();
        const sizeOctal = header.toString("utf8", 124, 136).replace(/\0/g, "").trim();
        const fileSize = parseInt(sizeOctal, 8) || 0;

        offset += 512; // skip header

        if (fileName === "hubspot" || fileName.endsWith("/hubspot")) {
          const fileData = buffer.slice(offset, offset + fileSize);
          const destPath = path.join(destDir, "hubspot");
          fs.writeFileSync(destPath, fileData);
          fs.chmodSync(destPath, 0o755);
          return resolve(destPath);
        }

        // Advance to next 512-byte block boundary
        offset += Math.ceil(fileSize / 512) * 512;
      }
      reject(new Error("Binary 'hubspot' not found in tar archive"));
    });
    gunzip.on("error", reject);
  });
}

function extractZip(stream, destDir) {
  return new Promise((resolve, reject) => {
    const chunks = [];
    stream.on("data", (chunk) => chunks.push(chunk));
    stream.on("end", () => {
      const buffer = Buffer.concat(chunks);
      // Find the local file header for hubspot.exe
      // PK\x03\x04 signature
      let offset = 0;
      while (offset < buffer.length - 4) {
        if (
          buffer[offset] === 0x50 &&
          buffer[offset + 1] === 0x4b &&
          buffer[offset + 2] === 0x03 &&
          buffer[offset + 3] === 0x04
        ) {
          const fnLen = buffer.readUInt16LE(offset + 26);
          const extraLen = buffer.readUInt16LE(offset + 28);
          const compSize = buffer.readUInt32LE(offset + 18);
          const fileName = buffer.toString("utf8", offset + 30, offset + 30 + fnLen);

          const dataStart = offset + 30 + fnLen + extraLen;

          if (fileName === "hubspot.exe" || fileName.endsWith("/hubspot.exe")) {
            const fileData = buffer.slice(dataStart, dataStart + compSize);
            const destPath = path.join(destDir, "hubspot.exe");
            fs.writeFileSync(destPath, fileData);
            return resolve(destPath);
          }

          offset = dataStart + compSize;
        } else {
          offset++;
        }
      }
      reject(new Error("Binary 'hubspot.exe' not found in zip archive"));
    });
    stream.on("error", reject);
  });
}

async function install() {
  const platformKey = getPlatformKey();
  if (!platformKey) {
    console.error(
      `Unsupported platform: ${process.platform}-${process.arch}\n` +
        "Please install from source: cargo install hubspot-cli"
    );
    process.exit(1);
  }

  const { artifact, ext } = PLATFORM_MAP[platformKey];
  const url = `https://github.com/${REPO}/releases/download/v${VERSION}/${artifact}.${ext}`;

  console.log(`Downloading hubspot-cli v${VERSION} for ${platformKey}...`);
  console.log(`  ${url}`);

  try {
    const stream = await fetch(url);

    if (!fs.existsSync(BIN_DIR)) {
      fs.mkdirSync(BIN_DIR, { recursive: true });
    }

    if (ext === "tar.gz") {
      await extractTarGz(stream, BIN_DIR);
    } else {
      await extractZip(stream, BIN_DIR);
    }

    console.log("hubspot-cli installed successfully!");
  } catch (err) {
    console.error(`Failed to install hubspot-cli: ${err.message}`);
    console.error(
      "You can install manually:\n" +
        "  cargo install hubspot-cli\n" +
        `  or download from https://github.com/${REPO}/releases`
    );
    process.exit(1);
  }
}

install();
