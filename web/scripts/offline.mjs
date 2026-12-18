import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';

// Include assets under the build's own scope, independent of the deployment path.
const files = readdirSync('dist', { recursive: true, withFileTypes: true })
  .filter(entry => entry.isFile() && entry.name !== 'sw.js')
  .map(entry => `${entry.parentPath}/${entry.name}`.replaceAll('\\', '/').slice('dist/'.length))
  .sort();
for (const font of ['fraunces', 'dm-sans']) {
  const name = `LICENSE-${font}.txt`;
  writeFileSync(`dist/${name}`, readFileSync(`node_modules/@fontsource-variable/${font}/LICENSE`));
  files.push(name);
}
const worker = readFileSync('src/worker.js', 'utf8');
const hash = createHash('sha256').update(worker);
for (const file of files) hash.update(file).update(readFileSync(`dist/${file}`));
writeFileSync('dist/sw.js',
  `const revision = '${hash.digest('hex')}';\nconst assets = ${JSON.stringify(files)};\n${worker}`);
