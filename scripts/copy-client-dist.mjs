import { cpSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';

function refreshCopy(source, destination) {
  mkdirSync(destination.replace(/[\\/][^\\/]+$/, ''), { recursive: true });
  rmSync(destination, { recursive: true, force: true });
  cpSync(source, destination, { recursive: true });
}

refreshCopy('client/dist', 'desktop-runtime/client/dist');
refreshCopy('server/dist', 'desktop-runtime/server/dist');
refreshCopy('server/db/migrations', 'desktop-runtime/server/db/migrations');
cpSync('server/package.json', 'desktop-runtime/server/package.json');

// Storage and gallery locations are chosen per user by the desktop shell, so
// never ship the developer .env with its machine-specific absolute paths.
rmSync('desktop-runtime/.env', { force: true });
writeFileSync('desktop-runtime/.env', [
  '# Desktop runtime defaults. Data and gallery locations are chosen by the desktop shell.',
  'DERIVATIVE_MODE=lazy',
  'VIDEO_DELIVERY_MODE=streaming',
  'IMAGE_DETAIL_SOURCE=preview',
  'HLS_CACHE_MAX_BYTES=1073741824',
  'HLS_CACHE_MAX_AGE_HOURS=24',
  'HLS_TRANSCODE_CONCURRENCY=1',
  'GALLERY_WATCH_ENABLED=false',
  'SCAN_MEDIA_ERROR_MODE=skip',
  'SCAN_DISCOVERY_CONCURRENCY=2',
  'SCAN_DERIVATIVE_CONCURRENCY=1',
  'PUBLIC_DEMO_MODE=0',
  ''
].join('\n'));
console.log('desktop runtime refreshed (client, server, migrations, env)');
