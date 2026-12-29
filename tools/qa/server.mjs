/* PH-S4B-S10 — минимальный статический HTTP-сервер корня репозитория.
 * Используется эталонным QA-раннером для загрузки HTML-фикстур по http://127.0.0.1
 * (Lighthouse требует HTTP, а не file://). Без внешних зависимостей и логов.
 */
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.toml': 'text/plain; charset=utf-8',
  '.md': 'text/markdown; charset=utf-8',
};

export function startServer(port = Number(process.env.PH_QA_PORT || 8765)) {
  const server = http.createServer((request, response) => {
    const rawPath = decodeURIComponent((request.url || '/').split('?')[0]);
    const relative = rawPath === '/' ? 'index.html' : rawPath.replace(/^\/+/, '');
    const resolved = path.resolve(ROOT, relative);
    if (resolved !== ROOT && !resolved.startsWith(ROOT + path.sep)) {
      response.writeHead(403);
      response.end('forbidden');
      return;
    }
    fs.readFile(resolved, (error, data) => {
      if (error) {
        response.writeHead(404);
        response.end('not found');
        return;
      }
      response.writeHead(200, {
        'Content-Type': MIME[path.extname(resolved).toLowerCase()] || 'application/octet-stream',
        'Cache-Control': 'no-store',
      });
      response.end(data);
    });
  });
  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(port, '127.0.0.1', () => {
      const address = server.address();
      resolve({ server, port: typeof address === 'object' && address ? address.port : port });
    });
  });
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { port } = await startServer();
  process.stdout.write(`PH-QA server: http://127.0.0.1:${port}\n`);
}
