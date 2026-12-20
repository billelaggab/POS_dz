#!/usr/bin/env node

/**
 * RTL Check Script
 * Ensures no physical Tailwind utilities are used in the codebase.
 * Physical utilities: ml-*, mr-*, pl-*, pr-*, left-*, right-*, text-left, text-right
 * Logical utilities (correct for RTL): ms-*, me-*, ps-*, pe-*, start-*, end-*, text-start, text-end
 */

import { readdir, readFile } from 'node:fs/promises';
import { join, extname } from 'node:path';
import { cwd } from 'node:process';

const PHYSICAL_UTILS = [
  /\bml-\w+/,
  /\bmr-\w+/,
  /\bpl-\w+/,
  /\bpr-\w+/,
  /\bleft-\w+/,
  /\bright-\w+/,
  /\btext-left\b/,
  /\btext-right\b/,
];

const FILES_TO_CHECK = ['src/**/*.ts', 'src/**/*.tsx', 'src/**/*.css'];

async function* getFiles(dir) {
  const entries = await readdir(dir, { withFileTypes: true });
  for (const entry of entries) {
    const fullPath = join(dir, entry.name);
    if (entry.isDirectory()) {
      yield* getFiles(fullPath);
    } else if (entry.isFile() && (extname(fullPath) === '.ts' || extname(fullPath) === '.tsx' || extname(fullPath) === '.css')) {
      yield fullPath;
    }
  }
}

async function checkFile(filePath) {
  const content = await readFile(filePath, 'utf-8');
  const violations = [];

  for (const regex of PHYSICAL_UTILS) {
    const matches = content.match(regex);
    if (matches) {
      violations.push({ file: filePath, pattern: regex.source });
    }
  }

  return violations;
}

async function main() {
  const srcDir = join(cwd(), 'src');
  const allViolations = [];

  for await (const file of getFiles(srcDir)) {
    const violations = await checkFile(file);
    allViolations.push(...violations);
  }

  if (allViolations.length > 0) {
    console.error('❌ RTL check failed! Physical Tailwind utilities found:');
    for (const v of allViolations) {
      console.error(`  ${v.file}: found pattern matching "${v.pattern}"`);
    }
    console.error('\nUse logical utilities instead:');
    console.error('  ml-* -> ms-* (margin-inline-start)');
    console.error('  mr-* -> me-* (margin-inline-end)');
    console.error('  pl-* -> ps-* (padding-inline-start)');
    console.error('  pr-* -> pe-* (padding-inline-end)');
    console.error('  left-* -> start-* (or end-* with appropriate direction)');
    console.error('  right-* -> start-* (or end-* with appropriate direction)');
    console.error('  text-left -> text-start');
    console.error('  text-right -> text-end');
    process.exit(1);
  }

  console.log('✅ RTL check passed');
  process.exit(0);
}

main();